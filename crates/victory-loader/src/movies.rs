//! Startup-only adaptation of KLBF Lab v26.11.17 `movies.rs` (GPL-3.0-or-later).
//!
//! `VICTORY_SKIP_INTRO=end` seeks only an explicitly confirmed, ordered list of
//! startup paths (`VICTORY_INTRO_MOVIES`, semicolon-separated). No default path
//! guesses, wildcards, session-wide skipping or title phase/address assumptions.
//! The first different/unreadable open ends the startup phase permanently.
//! Each listed movie is eligible once; close removes its handle before reuse.
//! `VICTORY_MOVIE_LOG=1` observes opens without changing playback by default.

#![cfg_attr(not(windows), allow(dead_code))]

use std::collections::BTreeSet;
use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};

use victory_pe::ImportSymbol;

type Hbink = *mut c_void;
type OpenFn = unsafe extern "system" fn(*const c_void, *const c_void, u32) -> Hbink;
type NextFn = unsafe extern "system" fn(Hbink);
type GotoFn = unsafe extern "system" fn(Hbink, u32, i32);
type CloseFn = unsafe extern "system" fn(Hbink);

#[derive(Default)]
struct Startup {
    paths: Vec<String>,
    next: usize,
    stopped: bool,
    cancelled: bool,
    armed: BTreeSet<usize>,
}

fn path(name: &str) -> String {
    name.trim().replace('\\', "/").to_ascii_lowercase()
}

impl Startup {
    fn new(mode: &str, names: &str) -> Self {
        let paths: Vec<_> = names
            .split(';')
            .map(path)
            .filter(|p| !p.is_empty())
            .collect();
        let enabled = mode.trim().eq_ignore_ascii_case("end")
            && !paths.is_empty()
            && paths.iter().all(|p| !p.contains(['*', '?']))
            && paths.iter().collect::<BTreeSet<_>>().len() == paths.len();
        Self {
            paths,
            stopped: !enabled,
            ..Default::default()
        }
    }

    fn select(&mut self, name: Option<&str>) -> bool {
        if self.stopped {
            self.cancelled = true;
            self.armed.clear();
            return false;
        }
        if name.map(path).as_ref() != self.paths.get(self.next) {
            self.stopped = true;
            self.cancelled = true;
            self.armed.clear();
            tracing::info!(
                "intro skipping finished: next movie is not the next confirmed startup path"
            );
            return false;
        }
        self.next += 1;
        // No more opens may be skipped, even if the same intro is replayed
        // from a menu later. Already opened startup handles can finish seeking.
        self.stopped = self.next == self.paths.len();
        true
    }
}

#[derive(Clone, Copy)]
struct Bink {
    open: OpenFn,
    next: NextFn,
    goto: GotoFn,
    close: CloseFn,
}

struct Intro {
    bink: Bink,
    startup: Mutex<Startup>,
    log: bool,
}

static INTRO: OnceLock<Option<Intro>> = OnceLock::new();

/// A missing prerequisite leaves *all* imports with the original DLL.
pub(crate) fn redirect(
    dll: &str,
    symbol: &ImportSymbol,
    export: &dyn Fn(&str) -> Option<usize>,
) -> Option<usize> {
    let ImportSymbol::Name { name, .. } = symbol else {
        return None;
    };
    if !dll.eq_ignore_ascii_case("bink2scarlett.dll")
        || !matches!(
            name.as_str(),
            "BinkOpenWithOptions" | "BinkNextFrame" | "BinkClose"
        )
    {
        return None;
    }
    INTRO.get_or_init(|| {
        let mode = std::env::var("VICTORY_SKIP_INTRO").unwrap_or_default();
        let log = std::env::var_os("VICTORY_MOVIE_LOG").is_some_and(|v| v == "1");
        if (mode.is_empty() || mode == "0") && !log {
            return None;
        }
        let startup = Startup::new(&mode, &std::env::var("VICTORY_INTRO_MOVIES").unwrap_or_default());
        if startup.stopped && !mode.is_empty() && mode != "0" {
            tracing::warn!("intro skipping disabled: requires end and a nonempty, unique, exact VICTORY_INTRO_MOVIES list; no movie is skipped");
        }
        // Resolve everything before redirecting anything. Even observation-only
        // mode must forward every original call, including close.
        let (Some(open), Some(next), Some(goto), Some(close)) = (
            export("BinkOpenWithOptions"), export("BinkNextFrame"),
            export("BinkGoto"), export("BinkClose"),
        ) else {
            tracing::warn!("intro hooks unavailable: Bink exports missing; movies unchanged");
            return None;
        };
        // SAFETY: these named exports have the Bink 2 signatures above, as
        // used by the donor and the title. The mapped DLL outlives title calls.
        let bink = unsafe {
            Bink {
                open: std::mem::transmute::<usize, OpenFn>(open),
                next: std::mem::transmute::<usize, NextFn>(next),
                goto: std::mem::transmute::<usize, GotoFn>(goto),
                close: std::mem::transmute::<usize, CloseFn>(close),
            }
        };
        Some(Intro { bink, startup: Mutex::new(startup), log })
    }).as_ref()?;
    Some(match name.as_str() {
        "BinkOpenWithOptions" => open as OpenFn as usize,
        "BinkNextFrame" => next as NextFn as usize,
        "BinkClose" => close as CloseFn as usize,
        _ => return None,
    })
}

/// Bink can take an opaque file/memory handle instead of a filename. Do not
/// dereference it as a C string: probe a bounded ASCII path with the OS reader.
/// Unreadable/opaque/Unicode names cannot match and permanently disarm skipping.
fn movie_name(name: *const c_void) -> Option<String> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::{
            Diagnostics::Debug::ReadProcessMemory, Threading::GetCurrentProcess,
        };
        let mut bytes = Vec::new();
        for offset in 0..1024usize {
            let address = (name as usize).checked_add(offset)?;
            let mut byte = 0u8;
            // SAFETY: ReadProcessMemory validates the source, including null
            // and page boundaries; destination is our writable byte.
            if unsafe {
                ReadProcessMemory(
                    GetCurrentProcess(),
                    address as _,
                    (&raw mut byte).cast(),
                    1,
                    std::ptr::null_mut(),
                )
            } == 0
            {
                return None;
            }
            if byte == 0 {
                return (!bytes.is_empty())
                    .then(|| String::from_utf8(bytes).ok())
                    .flatten();
            }
            if !(0x20..=0x7e).contains(&byte) {
                return None;
            }
            bytes.push(byte);
        }
        None
    }
    #[cfg(not(windows))]
    {
        let _ = name;
        None
    }
}

unsafe extern "system" fn open(name: *const c_void, options: *const c_void, flags: u32) -> Hbink {
    let Some(intro) = INTRO.get().and_then(Option::as_ref) else {
        return std::ptr::null_mut();
    };
    let name_text = movie_name(name);
    let selected = intro
        .startup
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .select(name_text.as_deref());
    if intro.log || selected {
        tracing::info!(movie = ?name_text, flags, selected, "Bink movie open");
    }
    // SAFETY: forward original arguments to Bink, with no lock held.
    let handle = unsafe { (intro.bink.open)(name, options, flags) };
    if !handle.is_null() {
        let mut startup = intro.startup.lock().unwrap_or_else(|e| e.into_inner());
        // Even an unselected open may reuse an address of an earlier handle.
        startup.armed.remove(&(handle as usize));
        if selected && !startup.cancelled {
            startup.armed.insert(handle as usize);
        }
    }
    handle
}

unsafe fn advance(bink: Bink, startup: &Mutex<Startup>, handle: Hbink) {
    let selected = startup
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .armed
        .remove(&(handle as usize));
    if selected && !handle.is_null() {
        // SAFETY: live BINK begins with Width, Height, Frames, FrameNum,
        // LastFrameNum. The donor seeks here before the next decode, not while
        // an asynchronous decode is in flight. Read a shared field once.
        let frames = unsafe { handle.cast::<u32>().add(2).read_volatile() };
        if frames > 1 {
            tracing::info!(frames, "startup movie seek to final frame");
            // SAFETY: DLL's own seek on the live handle; normal decode follows.
            unsafe { (bink.goto)(handle, frames, 0) };
            return;
        }
    }
    // SAFETY: original next-frame arguments.
    unsafe { (bink.next)(handle) };
}

unsafe extern "system" fn next(handle: Hbink) {
    if let Some(intro) = INTRO.get().and_then(Option::as_ref) {
        // SAFETY: original live handle, real exports resolved before binding.
        unsafe { advance(intro.bink, &intro.startup, handle) };
    }
}

unsafe extern "system" fn close(handle: Hbink) {
    if let Some(intro) = INTRO.get().and_then(Option::as_ref) {
        intro
            .startup
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .armed
            .remove(&(handle as usize));
        // SAFETY: original close argument; no lock held across Bink code.
        unsafe { (intro.bink.close)(handle) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[test]
    fn only_confirmed_startup_sequence_once() {
        for mode in ["", "0", "open", "fast", "all"] {
            assert!(!Startup::new(mode, "test:/boot.bk2").select(Some("test:/boot.bk2")));
        }
        assert!(!Startup::new("end", "").select(Some("test:/boot.bk2")));
        assert!(!Startup::new("end", "*.bk2").select(Some("test:/boot.bk2")));
        let mut s = Startup::new("end", "test:/boot.bk2; test:/publisher.bk2");
        assert!(s.select(Some(r"TEST:\BOOT.BK2")));
        assert!(s.select(Some("test:/publisher.bk2")));
        assert!(!s.select(Some("test:/story.bk2")));
        assert!(!s.select(Some("test:/boot.bk2")));
        let mut s = Startup::new("end", "test:/boot.bk2");
        s.armed.insert(17);
        assert!(!s.select(Some("test:/story.bk2")));
        assert!(s.armed.is_empty());
        assert!(!s.select(Some("test:/boot.bk2")));
        assert!(!Startup::new("end", "test:/boot.bk2").select(None));
        assert!(
            !Startup::new("end", "test:/boot.bk2;TEST:/BOOT.BK2").select(Some("test:/boot.bk2"))
        );
    }

    static NEXT: AtomicU32 = AtomicU32::new(0);
    static GOTO: AtomicU32 = AtomicU32::new(0);
    unsafe extern "system" fn fake_next(_: Hbink) {
        NEXT.fetch_add(1, Ordering::Relaxed);
    }
    unsafe extern "system" fn fake_goto(_: Hbink, frame: u32, flags: i32) {
        assert_eq!(flags, 0);
        GOTO.store(frame, Ordering::Relaxed);
    }
    unsafe extern "system" fn fake_open(_: *const c_void, _: *const c_void, _: u32) -> Hbink {
        std::ptr::null_mut()
    }

    #[test]
    fn only_armed_live_handle_seeks_and_then_forwards() {
        let bink = Bink {
            open: fake_open,
            next: fake_next,
            goto: fake_goto,
            close: fake_next,
        };
        let mut movie = [1920u32, 1080, 300, 1, 1];
        let handle = movie.as_mut_ptr().cast();
        let state = Mutex::new(Startup::new("end", "test:/boot.bk2"));
        state.lock().unwrap().armed.insert(handle as usize);
        // SAFETY: synthetic live BINK header and matching fake ABI functions.
        unsafe {
            advance(bink, &state, handle);
            advance(bink, &state, handle);
        }
        assert_eq!(GOTO.load(Ordering::Relaxed), 300);
        assert_eq!(NEXT.load(Ordering::Relaxed), 1);
        assert!(state.lock().unwrap().armed.is_empty());
    }

    #[cfg(windows)]
    #[test]
    fn opaque_names_are_not_dereferenced() {
        assert_eq!(movie_name(std::ptr::null()), None);
        assert_eq!(movie_name(1usize as _), None);
        assert_eq!(
            movie_name(c"test:/boot.bk2".as_ptr().cast()),
            Some("test:/boot.bk2".into())
        );
    }
}
