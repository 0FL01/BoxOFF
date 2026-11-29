//! The title's queues: each runs its work in submission order, and holds it
//! back behind a wait (for a fence, or for a value a list waits for in
//! memory) until that is met.
//!
//! Work runs on the thread that submits it, as long as nothing holds the
//! queue back; else the submission returns, and the work runs on the thread
//! that meets the wait. One title thread submits to all queues, waits before
//! what they wait for, so a submission never blocks.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use crate::fence::Held;

/// Lists of one submission still to run.
pub(crate) trait Lists: Send {
    /// How many of the first may run now: those that wait for nothing (what
    /// an earlier one writes counts once that ran).
    fn ready(&self) -> usize;
    fn len(&self) -> usize;
    /// Writes what the first, not ready, writes before its wait, if it does
    /// no work before that; whether it wrote anything. Two queues may meet
    /// this way halfway through a list each.
    fn early(&mut self) -> bool {
        false
    }
    /// Takes the first `n`, to be run.
    fn take(&mut self, n: usize) -> Box<dyn FnOnce()>;
    /// What the first waits for (for the log).
    fn waits(&self) -> String;
    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        None
    }
    fn merge(&mut self, _other: &mut dyn Lists) -> bool {
        false
    }
}

/// One step of a queue's work.
pub(crate) enum Op {
    /// Holds back what follows until the fence reaches the value.
    Wait(Held, u64),
    Signal(Held, u64),
    Lists(Box<dyn Lists>),
    Work(Box<dyn FnOnce() + Send>),
    Present(Box<dyn FnOnce() + Send>),
}

#[derive(Default)]
pub(crate) struct Timeline {
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    ops: VecDeque<Op>,
    /// A thread runs the queue's work.
    busy: bool,
    /// Since when the first op is held back.
    held: Option<Instant>,
}

/// Every queue with a timeline.
static QUEUES: Mutex<Vec<Arc<Timeline>>> = Mutex::new(Vec::new());
/// How many queues are held back.
static HELD: AtomicU64 = AtomicU64::new(0);

/// How long queues may be held back while none of them moves. A wait whose
/// value only comes from later work of the same list, or from work that was
/// dropped, is never met: past this its list runs all the same.
const LIMIT: Duration = Duration::from_secs(2);

/// Whether an unwaited host submission is still to be finished.
fn finishing() -> bool {
    #[cfg(windows)]
    return crate::host::has_in_flight();
    #[cfg(not(windows))]
    false
}

/// Waits for the unwaited host submissions and finishes them.
fn finish() {
    #[cfg(windows)]
    crate::host::wait_in_flight_if_ready();
}

/// Whether a title fence signalled behind an unwaited host submission is
/// signalled when finished (`VICTORY_LATE_SIGNALS=1`, off by default).
fn late() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    cfg!(windows)
        && !cfg!(test)
        && *ON.get_or_init(|| std::env::var_os("VICTORY_LATE_SIGNALS").is_some_and(|v| v == "1"))
}

fn async_wait() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    late()
        && *ON.get_or_init(|| std::env::var_os("VICTORY_ASYNC_WAIT").is_some_and(|v| v == "1"))
}

static LATE: Mutex<VecDeque<(u64, Held, u64)>> = Mutex::new(VecDeque::new());

fn signal_late(fence: Held, value: u64) {
    #[cfg(windows)]
    let target = crate::host::in_flight_fence();
    #[cfg(not(windows))]
    let target = 0;
    {
        let mut owed = LATE.lock().unwrap_or_else(|e| e.into_inner());
        if target != 0 || !owed.is_empty() {
            owed.push_back((target, fence, value));
            drop(owed);
            #[cfg(windows)]
            if crate::host::finished_fence() >= target {
                deliver(crate::host::finished_fence());
            }
            finisher::ask();
            return;
        }
    }
    fence.signal(value);
}

pub(crate) fn deliver(finished: u64) {
    let mut due = Vec::new();
    {
        let mut owed = LATE.lock().unwrap_or_else(|e| e.into_inner());
        while owed.front().is_some_and(|(target, ..)| *target <= finished) {
            due.extend(owed.pop_front());
        }
    }
    if due.is_empty() {
        return;
    }
    for (_, fence, value) in due {
        fence.signal(value);
    }
    crate::fence::wake();
    finisher::ask();
}

mod finisher {
    use std::sync::{Condvar, Mutex, Once};

    static ASKED: Mutex<bool> = Mutex::new(false);
    static MORE: Condvar = Condvar::new();

    pub(super) fn ask() {
        static START: Once = Once::new();
        START.call_once(|| {
            if let Err(error) = std::thread::Builder::new().name("victory-finish".into()).spawn(run) {
                tracing::warn!(%error, "no thread to finish host submissions");
            }
        });
        *ASKED.lock().unwrap_or_else(|e| e.into_inner()) = true;
        MORE.notify_one();
    }

    fn run() {
        loop {
            {
                let mut asked = ASKED.lock().unwrap_or_else(|e| e.into_inner());
                while !*asked {
                    asked = MORE.wait(asked).unwrap_or_else(|e| e.into_inner());
                }
                *asked = false;
            }
            super::pump();
            #[cfg(windows)]
            {
                crate::host::finish_in_flight_apart();
                super::deliver(crate::host::finished_fence());
            }
            super::pump();
        }
    }
}

/// Whether any queue is held back.
pub(crate) fn held() -> bool {
    HELD.load(Ordering::Acquire) > 0
}

/// Whether any queue has work still to run.
pub(crate) fn active() -> bool {
    queues().iter().any(|q| !q.idle())
        || !LATE.lock().unwrap_or_else(|e| e.into_inner()).is_empty()
        || {
            #[cfg(windows)]
            {
                crate::host::has_in_flight()
            }
            #[cfg(not(windows))]
            {
                false
            }
        }
}

/// Submissions and presents queued for the `victory-submit` worker thread.
struct SubmitState {
    asked: u64,
    served: u64,
    pending_runs: usize,
    pending_presents: usize,
    waiters: usize,
    worker_sleeping: bool,
    woke: bool,
}

static SUBMIT_ASKED: AtomicU64 = AtomicU64::new(0);
static SUBMIT_STATE: Mutex<SubmitState> = Mutex::new(SubmitState {
    asked: 0,
    served: 0,
    pending_runs: 0,
    pending_presents: 0,
    waiters: 0,
    worker_sleeping: false,
    woke: false,
});
static SUBMIT_WAKE: std::sync::Condvar = std::sync::Condvar::new();
static SUBMIT_MOVED: std::sync::Condvar = std::sync::Condvar::new();

thread_local! {
    static ON_SUBMIT_THREAD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn submit_depth() -> usize {
    static DEPTH: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *DEPTH.get_or_init(|| {
        std::env::var("VICTORY_SUBMIT_DEPTH")
            .ok()
            .and_then(|v| v.trim().parse::<usize>().ok())
            .unwrap_or(64)
            .max(1)
    })
}

fn submit_frames() -> usize {
    static FRAMES: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *FRAMES.get_or_init(|| {
        std::env::var("VICTORY_SUBMIT_FRAMES")
            .ok()
            .and_then(|v| v.trim().parse::<usize>().ok())
            .unwrap_or(1)
    })
}

/// Whether timeline work runs on a dedicated `victory-submit` worker thread
/// so title recording overlaps host submission `preparing` (`VICTORY_SUBMIT_THREAD=0` disables).
pub(crate) fn submit_off_thread() -> bool {
    if cfg!(test) {
        return false;
    }
    #[cfg(windows)]
    {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ON.get_or_init(|| {
            if !crate::host::relay() {
                return false;
            }
            let enabled = std::env::var_os("VICTORY_SUBMIT_THREAD").is_none_or(|v| v != "0");
            if enabled {
                start_submit_worker()
            } else {
                false
            }
        })
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[cfg(windows)]
fn start_submit_worker() -> bool {
    static STARTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *STARTED.get_or_init(|| {
        let worker = || {
            use windows_sys::Win32::System::Threading::{
                GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL,
            };
            // SAFETY: sets priority on this newly spawned worker thread only.
            unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL) };
            ON_SUBMIT_THREAD.with(|c| c.set(true));
            let mut all: Vec<Arc<Timeline>> = Vec::new();
            loop {
                let asked = {
                    let spin_deadline = Instant::now() + Duration::from_micros(40);
                    loop {
                        let _ = SUBMIT_ASKED.load(Ordering::Acquire);
                        {
                            let s = SUBMIT_STATE.lock().unwrap_or_else(|e| e.into_inner());
                            if s.asked != s.served || s.woke {
                                break;
                            }
                        }
                        if Instant::now() >= spin_deadline {
                            break;
                        }
                        for _ in 0..32 {
                            std::hint::spin_loop();
                        }
                    }
                    let mut s = SUBMIT_STATE.lock().unwrap_or_else(|e| e.into_inner());
                    while s.asked == s.served && !s.woke {
                        s.worker_sleeping = true;
                        if !held() {
                            s = SUBMIT_WAKE.wait(s).unwrap_or_else(|e| e.into_inner());
                        } else {
                            let (g, out) = SUBMIT_WAKE
                                .wait_timeout(s, Duration::from_micros(500))
                                .unwrap_or_else(|e| e.into_inner());
                            s = g;
                            if out.timed_out() {
                                break;
                            }
                        }
                    }
                    s.worker_sleeping = false;
                    s.woke = false;
                    s.asked
                };
                let mut moved = false;
                loop {
                    all.clear();
                    {
                        let mut q = queues();
                        q.retain(|q| Arc::strong_count(q) > 1 || !q.idle());
                        all.extend(q.iter().cloned());
                    }
                    let mut step_moved = false;
                    for queue in &all {
                        step_moved |= queue.step(false);
                    }
                    all.clear();
                    if !step_moved {
                        break;
                    }
                    moved = true;
                    crate::fence::wake();
                }
                if !moved && held() {
                    force();
                }
                let mut s = SUBMIT_STATE.lock().unwrap_or_else(|e| e.into_inner());
                s.served = s.served.max(asked);
                if s.waiters > 0 {
                    SUBMIT_MOVED.notify_all();
                }
            }
        };
        match std::thread::Builder::new()
            .name("victory-submit".into())
            .spawn(worker)
        {
            Ok(_) => {
                tracing::info!(
                    depth = submit_depth(),
                    frames = submit_frames(),
                    "submissions prepared on dedicated victory-submit thread (VICTORY_SUBMIT_THREAD=1)"
                );
                true
            }
            Err(error) => {
                tracing::warn!(%error, "could not spawn victory-submit thread; falling back to inline submit");
                false
            }
        }
    })
}

fn wake_submit() {
    if ON_SUBMIT_THREAD.with(|c| c.get()) {
        return;
    }
    let mut s = SUBMIT_STATE.lock().unwrap_or_else(|e| e.into_inner());
    s.woke = true;
    if s.worker_sleeping {
        s.worker_sleeping = false;
        SUBMIT_WAKE.notify_one();
    }
}

impl Timeline {
    pub(crate) fn new() -> Arc<Timeline> {
        let timeline = Arc::new(Timeline::default());
        queues().push(timeline.clone());
        timeline
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Adds work to the queue and runs what can run, on every queue (or
    /// wakes `victory-submit` when off-thread submission is active).
    pub(crate) fn submit(&self, op: Op) {
        let is_run = matches!(op, Op::Lists(_));
        let is_present = matches!(op, Op::Present(_));
        if submit_off_thread() {
            let merged = {
                let mut st = self.lock();
                if let Op::Lists(mut next) = op {
                    if let Some(Op::Lists(prev)) = st.ops.back_mut()
                        && prev.merge(&mut *next)
                    {
                        true
                    } else {
                        st.ops.push_back(Op::Lists(next));
                        false
                    }
                } else {
                    st.ops.push_back(op);
                    false
                }
            };
            let on_worker = ON_SUBMIT_THREAD.with(|c| c.get());
            SUBMIT_ASKED.fetch_add(1, Ordering::Release);
            let mut s = SUBMIT_STATE.lock().unwrap_or_else(|e| e.into_inner());
            if is_run && !merged {
                s.pending_runs += 1;
            }
            if is_present {
                s.pending_presents += 1;
            }
            s.asked += 1;
            let asked = s.asked;
            if !on_worker {
                s.woke = true;
                if s.worker_sleeping {
                    s.worker_sleeping = false;
                    SUBMIT_WAKE.notify_one();
                }
                if is_run {
                    let depth = submit_depth();
                    if s.pending_runs > depth && s.served < asked {
                        s.waiters += 1;
                        while s.pending_runs > depth && s.served < asked {
                            s = SUBMIT_MOVED.wait(s).unwrap_or_else(|e| e.into_inner());
                        }
                        s.waiters -= 1;
                    }
                } else if is_present {
                    let frames = submit_frames();
                    if s.pending_presents > frames && (!held() || s.served < asked) {
                        s.waiters += 1;
                        while s.pending_presents > frames && (!held() || s.served < asked) {
                            s = SUBMIT_MOVED.wait(s).unwrap_or_else(|e| e.into_inner());
                        }
                        s.waiters -= 1;
                    }
                }
            }
            return;
        }
        self.lock().ops.push_back(op);
        pump();
    }

    /// Whether work submitted now would run at once.
    pub(crate) fn idle(&self) -> bool {
        let s = self.lock();
        s.ops.is_empty() && !s.busy
    }

    /// Runs what can run on this queue; whether anything did. `force`: the
    /// first op runs whether or not its wait is met.
    fn step(&self, mut force: bool) -> bool {
        let mut moved = false;
        loop {
            let mut s = self.lock();
            if s.busy {
                return moved;
            }
            let (popped_lists, is_present_op, work): (usize, bool, Box<dyn FnOnce()>) =
                match s.ops.front_mut() {
                    None => {
                        s.hold(false);
                        return moved;
                    }
                    Some(Op::Wait(fence, value)) => {
                        let met = fence.reached(*value) || {
                            #[cfg(windows)]
                            {
                                crate::host::relay() && fence.queued_reached(*value)
                            }
                            #[cfg(not(windows))]
                            {
                                false
                            }
                        };
                        if !met && !force {
                            // What it waits for may be what an unwaited
                            // submission still owes (its bottom-of-pipe writes):
                            // that one is finished first, then this is looked
                            // at again. Without this the queue stood until the
                            // wait was forced, two seconds a frame.
                            if !finishing() {
                                s.hold(true);
                                return moved;
                            }
                            #[cfg(windows)]
                            if crate::host::relay() {
                                s.hold(true);
                                return moved;
                            }
                            if async_wait() {
                                s.hold(true);
                                drop(s);
                                finisher::ask();
                                return moved;
                            }
                            (0, false, Box::new(finish))
                        } else {
                            let op = s.ops.pop_front();
                            (0, false, Box::new(move || drop(op)))
                        }
                    }
                    Some(Op::Lists(lists)) => {
                        let (ready, len) = (lists.ready(), lists.len());
                        let n = if force { ready.max(1) } else { ready }.min(len);
                        if n == 0 && len > 0 {
                            if lists.early() {
                                progress();
                                moved = true;
                                continue;
                            }
                            // As for a fence above.
                            if !finishing() {
                                s.hold(true);
                                return moved;
                            }
                            #[cfg(windows)]
                            if crate::host::relay() {
                                s.hold(true);
                                return moved;
                            }
                            if async_wait() {
                                s.hold(true);
                                drop(s);
                                finisher::ask();
                                return moved;
                            }
                            (0, false, Box::new(finish))
                        } else if n < len {
                            let work = lists.take(n);
                            (0, false, work)
                        } else {
                            let Some(Op::Lists(mut first)) = s.ops.pop_front() else {
                                unreachable!();
                            };
                            let mut popped = 1usize;
                            loop {
                                match s.ops.front_mut() {
                                    Some(Op::Wait(fence, value))
                                        if fence.reached(*value)
                                            || {
                                                #[cfg(windows)]
                                                {
                                                    crate::host::relay()
                                                        && fence.queued_reached(*value)
                                                }
                                                #[cfg(not(windows))]
                                                {
                                                    false
                                                }
                                            } =>
                                    {
                                        s.ops.pop_front();
                                    }
                                    Some(Op::Lists(_)) => {
                                        if let Some(Op::Lists(next)) = s.ops.front_mut()
                                            && next.ready() == next.len()
                                            && first.merge(&mut **next)
                                        {
                                            s.ops.pop_front();
                                            popped += 1;
                                        } else {
                                            break;
                                        }
                                    }
                                    _ => break,
                                }
                            }
                            let total = first.len();
                            (popped, false, first.take(total))
                        }
                    }
                    Some(Op::Signal(..) | Op::Work(_) | Op::Present(_)) => {
                        match s.ops.pop_front() {
                            Some(Op::Signal(fence, value)) => (
                                0,
                                false,
                                Box::new(move || {
                                    #[cfg(windows)]
                                    if crate::host::relay() {
                                        match crate::host::late_signal(fence, value) {
                                            Ok(()) => return,
                                            Err((fence, value)) => {
                                                crate::host::wait_in_flight_if_ready();
                                                fence.signal(value);
                                                return;
                                            }
                                        }
                                    }
                                    if late() {
                                        return signal_late(fence, value);
                                    }
                                    #[cfg(windows)]
                                    crate::host::wait_in_flight_if_ready();
                                    fence.signal(value);
                                }),
                            ),
                            Some(Op::Work(work)) => (
                                0,
                                false,
                                Box::new(move || {
                                    #[cfg(windows)]
                                    if !crate::host::relay() {
                                        crate::host::wait_in_flight_if_ready();
                                    }
                                    work();
                                }),
                            ),
                            Some(Op::Present(work)) => (
                                0,
                                true,
                                Box::new(move || {
                                    #[cfg(windows)]
                                    if !crate::host::relay() {
                                        crate::host::wait_in_flight_if_ready();
                                    }
                                    work();
                                }),
                            ),
                            _ => return moved,
                        }
                    }
                };
            s.hold(false);
            s.busy = true;
            drop(s);
            work();
            self.lock().busy = false;
            if (popped_lists > 0 || is_present_op) && submit_off_thread() {
                let mut st = SUBMIT_STATE.lock().unwrap_or_else(|e| e.into_inner());
                if popped_lists > 0 {
                    st.pending_runs = st.pending_runs.saturating_sub(popped_lists);
                }
                if is_present_op {
                    st.pending_presents = st.pending_presents.saturating_sub(1);
                }
                if st.waiters > 0 {
                    SUBMIT_MOVED.notify_all();
                }
            }
            progress();
            (moved, force) = (true, false);
        }
    }
}

impl State {
    fn hold(&mut self, hold: bool) {
        match (hold, self.held) {
            (true, None) => {
                self.held = Some(Instant::now());
                HELD.fetch_add(1, Ordering::AcqRel);
                watch();
            }
            (false, Some(since)) => {
                self.held = None;
                HELD.fetch_sub(1, Ordering::AcqRel);
                static COUNT: AtomicU64 = AtomicU64::new(0);
                let count = COUNT.fetch_add(1, Ordering::Relaxed) + 1;
                if count <= 8 || count.is_power_of_two() {
                    let ms = since.elapsed().as_millis();
                    tracing::info!(count, ms, "a queue waited for another's work");
                }
            }
            _ => {}
        }
    }
}

fn queues() -> MutexGuard<'static, Vec<Arc<Timeline>>> {
    QUEUES.lock().unwrap_or_else(|e| e.into_inner())
}

/// Runs what can run on every queue, until none moves: what one ran may be
/// what another waits for.
pub(crate) fn pump() {
    loop {
        // Queues the title released go once they have run everything.
        let all = {
            let mut queues = queues();
            queues.retain(|q| Arc::strong_count(q) > 1 || !q.idle());
            queues.clone()
        };
        let mut moved = false;
        for queue in &all {
            moved |= queue.step(false);
        }
        if !moved {
            return;
        }
        crate::fence::wake();
    }
}

/// When a queue last ran something.
static MOVED: Mutex<Option<Instant>> = Mutex::new(None);

fn progress() {
    *MOVED.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
}

static WAKE_LOCK: Mutex<bool> = Mutex::new(false);
static WAKE_CV: std::sync::Condvar = std::sync::Condvar::new();

pub(crate) fn wake() {
    if submit_off_thread() {
        wake_submit();
        return;
    }
    if held() {
        *WAKE_LOCK.lock().unwrap_or_else(|e| e.into_inner()) = true;
        WAKE_CV.notify_one();
    }
}

/// Starts the thread that looks at what holds queues back: values the CPU
/// writes to memory wake nothing.
fn watch() {
    if submit_off_thread() {
        return;
    }
    static STARTED: AtomicBool = AtomicBool::new(false);
    if STARTED.swap(true, Ordering::Relaxed) {
        return;
    }
    let started = std::thread::Builder::new()
        .name("victory-queues".into())
        .spawn(|| {
            loop {
                {
                    let mut woke = WAKE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
                    if !*woke {
                        if held() {
                            let (g, _) = WAKE_CV
                                .wait_timeout(woke, Duration::from_micros(500))
                                .unwrap_or_else(|e| e.into_inner());
                            woke = g;
                        } else {
                            woke = WAKE_CV.wait(woke).unwrap_or_else(|e| e.into_inner());
                        }
                    }
                    *woke = false;
                }
                if held() {
                    pump();
                    force();
                }
            }
        });
    if let Err(error) = started {
        tracing::warn!(%error, "no thread for held back queues");
    }
}

/// Runs the op held back longest, if nothing moved for `LIMIT`.
fn force() {
    let quiet = MOVED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .is_none_or(|at| at.elapsed() > LIMIT);
    let all = queues().clone();
    if !quiet || all.iter().any(|q| q.lock().busy) {
        return;
    }
    let oldest = all
        .iter()
        .filter_map(|q| Some((q.lock().held?, q)))
        .min_by_key(|(since, _)| *since);
    let Some((since, queue)) = oldest.filter(|(since, _)| since.elapsed() > LIMIT) else {
        return;
    };
    static FORCED: AtomicU64 = AtomicU64::new(0);
    let forced = FORCED.fetch_add(1, Ordering::Relaxed) + 1;
    if forced <= 32 || forced.is_power_of_two() {
        let waits = match queue.lock().ops.front() {
            Some(Op::Lists(lists)) => lists.waits(),
            Some(Op::Wait(_, value)) => format!("a fence to reach {value}"),
            _ => String::new(),
        };
        for (i, q) in all.iter().enumerate() {
            let s = q.lock();
            for (k, op) in s.ops.iter().enumerate().take(12) {
                let text = match op {
                    Op::Lists(lists) => lists.waits(),
                    Op::Wait(_, v) => format!("fence wait {v}"),
                    Op::Signal(_, v) => format!("signal {v}"),
                    Op::Work(_) => "work".into(),
                    Op::Present(_) => "present".into(),
                };
                tracing::info!("queue {i} op {k}: {text}");
            }
        }
        tracing::warn!(
            forced,
            ms = since.elapsed().as_millis(),
            waits,
            "a wait was never met: its work runs all the same"
        );
    }
    queue.step(true);
    crate::fence::wake();
}

#[cfg(test)]
mod tests {
    use super::*;

    type Log = Arc<Mutex<Vec<(u64, u64)>>>;

    /// Lists as (value to wait for at the address, value to write there).
    struct Fake {
        at: Arc<AtomicU64>,
        lists: VecDeque<(u64, u64)>,
        log: Log,
    }

    impl Lists for Fake {
        fn ready(&self) -> usize {
            let value = self.at.load(Ordering::Acquire);
            self.lists.iter().take_while(|l| value >= l.0).count()
        }
        fn len(&self) -> usize {
            self.lists.len()
        }
        fn take(&mut self, n: usize) -> Box<dyn FnOnce()> {
            let run: Vec<_> = self.lists.drain(..n).collect();
            let (at, log) = (self.at.clone(), self.log.clone());
            Box::new(move || {
                for l in run {
                    log.lock().unwrap().push(l);
                    at.fetch_max(l.1, Ordering::AcqRel);
                }
            })
        }
        fn waits(&self) -> String {
            String::new()
        }
    }

    fn op(at: &Arc<AtomicU64>, log: &Log, lists: &[(u64, u64)]) -> Op {
        Op::Lists(Box::new(Fake {
            at: at.clone(),
            lists: lists.iter().copied().collect(),
            log: log.clone(),
        }))
    }

    fn until(what: impl Fn() -> bool) {
        let started = Instant::now();
        while !what() {
            assert!(started.elapsed() < Duration::from_secs(20), "still held back");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// Compute submitted before the graphics it waits for, in two parts
    /// that wait for one another.
    #[test]
    fn work_runs_once_its_wait_is_met() {
        let (compute, graphics) = (Timeline::new(), Timeline::new());
        let at = Arc::new(AtomicU64::new(0));
        let log = Log::default();
        compute.submit(op(&at, &log, &[(1, 2), (3, 4)]));
        let done = Arc::new(AtomicBool::new(false));
        let mark = done.clone();
        compute.submit(Op::Work(Box::new(move || mark.store(true, Ordering::Release))));
        assert!(log.lock().unwrap().is_empty() && !compute.idle());
        graphics.submit(op(&at, &log, &[(0, 1), (2, 3)]));
        // The watching thread may run some of it.
        until(|| compute.idle() && graphics.idle());
        let order = log.lock().unwrap().clone();
        assert_eq!(order, [(0, 1), (1, 2), (2, 3), (3, 4)]);
        assert!(done.load(Ordering::Acquire));
    }

    /// A value the CPU writes wakes the queue, and a wait never met does not
    /// hold it back for good.
    #[test]
    fn queues_move_without_another_submission() {
        let queue = Timeline::new();
        let at = Arc::new(AtomicU64::new(0));
        let log = Log::default();
        queue.submit(op(&at, &log, &[(5, 0)]));
        assert!(log.lock().unwrap().is_empty());
        at.store(5, Ordering::Release);
        until(|| log.lock().unwrap().len() == 1);
        queue.submit(op(&at, &log, &[(6, 0)]));
        until(|| log.lock().unwrap().len() == 2);
        assert_eq!(at.load(Ordering::Acquire), 5);
    }
}
