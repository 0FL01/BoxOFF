//! The renderer's reads of this process's own memory (title memory): `read_self` and `peek_small`
//! (moved from live.rs), and per-site costs of them under `VKB_FAULT_SITES=1`.
//!
//! `VKB_FAULT_SITES` (debug). Owner: streaming-3. Reason: the renderer takes 100-340 major and
//! 13-26k minor page faults per 5 s in the streaming dip (getrusage), and perf records none of the
//! major ones: they are taken in the kernel (process_vm_readv's get_user_pages, the pipe write's
//! copy from user), which perf_event_paranoid 2 does not show. Here each read's time, slow calls
//! (over 100 µs) and getrusage fault deltas are counted per site; the profile prints them. Remove
//! when the dip's faults are placed and dealt with.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

struct Site {
    name: &'static str,
    calls: AtomicU64,
    ns: AtomicU64,
    slow: AtomicU64,
    slow_ns: AtomicU64,
    minflt: AtomicU64,
    majflt: AtomicU64,
}

impl Site {
    const fn new(name: &'static str) -> Site {
        const Z: AtomicU64 = AtomicU64::new(0);
        Site { name, calls: Z, ns: Z, slow: Z, slow_ns: Z, minflt: Z, majflt: Z }
    }
}

static READ_SELF: Site = Site::new("read_self (process_vm_readv)");
static PEEK_SMALL: Site = Site::new("peek_small (pipe)");

fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VKB_FAULT_SITES").is_some_and(|v| v == "1"))
}

fn faults() -> (u64, u64) {
    let mut ru: libc::rusage = unsafe { std::mem::zeroed() };
    unsafe { libc::getrusage(libc::RUSAGE_THREAD, &mut ru) };
    (ru.ru_minflt as u64, ru.ru_majflt as u64)
}

fn measured<R>(s: &Site, f: impl FnOnce() -> R) -> R {
    if !on() {
        return f();
    }
    let f0 = faults();
    let t0 = std::time::Instant::now();
    let r = f();
    let ns = t0.elapsed().as_nanos() as u64;
    let f1 = faults();
    s.calls.fetch_add(1, Relaxed);
    s.ns.fetch_add(ns, Relaxed);
    if ns > 100_000 {
        s.slow.fetch_add(1, Relaxed);
        s.slow_ns.fetch_add(ns, Relaxed);
    }
    s.minflt.fetch_add(f1.0 - f0.0, Relaxed);
    s.majflt.fetch_add(f1.1 - f0.1, Relaxed);
    r
}

thread_local! {
    /// This thread's fault counts at its last `attribute`, and the faults per profile label since the line.
    static LAST: std::cell::Cell<(u64, u64)> = const { std::cell::Cell::new((0, 0)) };
    static BY_LABEL: std::cell::RefCell<Vec<(&'static str, u64, u64)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// With `VKB_FAULT_SITES=1`, at each profile label's end (`pf_add`): the faults this thread took since its
/// previous label ended go to `label`. Labels nest, so a fault is given to the first label that ends after
/// it (the innermost one around it, or the next one after an outer label's own code): a placement, not a
/// split. Expensive: a getrusage per label took the settled cell from 16.8 to 8.8 fps (t1); for placing
/// faults only, never for frame times.
pub fn attribute(label: &'static str) {
    if !on() {
        return;
    }
    let now = faults();
    let was = LAST.with(|l| l.replace(now));
    let (mi, ma) = (now.0.saturating_sub(was.0), now.1.saturating_sub(was.1));
    if mi + ma == 0 {
        return;
    }
    BY_LABEL.with(|b| {
        let mut b = b.borrow_mut();
        match b.iter_mut().find(|e| std::ptr::eq(e.0, label)) {
            Some(e) => {
                e.1 += mi;
                e.2 += ma;
            }
            None => b.push((label, mi, ma)),
        }
    });
}

/// The profile line (with `VKB_FAULT_SITES=1`): per site since the last call, all threads.
pub fn line() -> Option<String> {
    if !on() {
        return None;
    }
    let parts: Vec<String> = [&READ_SELF, &PEEK_SMALL]
        .iter()
        .map(|s| {
            format!(
                "{} {} calls {:.1} ms, over 100 us {} ({:.1} ms), faults {} minor {} major",
                s.name,
                s.calls.swap(0, Relaxed),
                s.ns.swap(0, Relaxed) as f64 / 1e6,
                s.slow.swap(0, Relaxed),
                s.slow_ns.swap(0, Relaxed) as f64 / 1e6,
                s.minflt.swap(0, Relaxed),
                s.majflt.swap(0, Relaxed)
            )
        })
        .collect();
    let mut by = BY_LABEL.with(|b| std::mem::take(&mut *b.borrow_mut()));
    by.sort_by(|a, b| (b.2, b.1).cmp(&(a.2, a.1)));
    let labels: Vec<String> = by.iter().take(8).map(|(l, mi, ma)| format!("{l} {ma} major {mi} minor")).collect();
    Some(format!("  reads of own memory since the last line: {}\n  renderer faults by the profile label ending next: {}", parts.join("; "), labels.join(", ")))
}

/// umem, for the reads' placement check ([`read_self`]).
pub(crate) static UMEM: std::sync::OnceLock<Arc<umem::Memory>> = std::sync::OnceLock::new();

/// Reads `out.len()` bytes at `addr` of this process; false when any of it is not mapped, or is
/// VRAM / write-combined GTT (umem's checked entry point: counted and warned, never read).
pub fn read_self(addr: u64, out: &mut [u8]) -> bool {
    measured(&READ_SELF, || read_self_inner(addr, out))
}

fn read_self_inner(addr: u64, out: &mut [u8]) -> bool {
    if addr == 0 || out.is_empty() {
        return out.is_empty();
    }
    if UMEM.get().is_some_and(|m| !m.cpu_read_ok(addr as usize, out.len() as u64, "vkback live read_self")) {
        return false;
    }
    let local = libc::iovec { iov_base: out.as_mut_ptr().cast(), iov_len: out.len() };
    let remote = libc::iovec { iov_base: addr as *mut libc::c_void, iov_len: out.len() };
    let n = unsafe { libc::process_vm_readv(libc::getpid(), &local, 1, &remote, 1, 0) };
    if n == out.len() as isize {
        return true;
    }
    // umem's own mappings (VRAM, write-combined GTT) are PFN mappings process_vm_readv refuses;
    // they are never read by the CPU here (0.02-0.16 GB/s): the GPU fills textures from them.
    false
}

/// Reads a few bytes (a label, a fence value) at `addr` of this process, umem's mappings included:
/// through a pipe, whose write copies from our own address space with the kernel's fault-safe
/// copy (EFAULT, never a signal) and, unlike `process_vm_readv`, works on umem's PFN mappings. For
/// small reads only: from VRAM it is slow per byte, which does not matter for 8.
pub fn peek_small(addr: u64, out: &mut [u8]) -> bool {
    measured(&PEEK_SMALL, || peek_small_inner(addr, out) || peek_backing(addr, out))
}

/// Reads through umem's backing ([`peek_small`] after the plain read failed): a GPU-only view (umem
/// `pool_view_gpu_only`, the title's 0x800 view spaces) has no CPU mapping, yet the GPU writes values
/// there that vkback waits on. Counted ([`backing_reads`]).
fn peek_backing(addr: u64, out: &mut [u8]) -> bool {
    let ok = UMEM.get().is_some_and(|m| m.read_backing(addr as usize, out).is_ok());
    if ok {
        BACKING_READS.fetch_add(1, Relaxed);
    }
    ok
}

static BACKING_READS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Small reads served from umem's backing so far ([`peek_backing`]).
pub fn backing_reads() -> u64 {
    BACKING_READS.load(Relaxed)
}

fn peek_small_inner(addr: u64, out: &mut [u8]) -> bool {
    static PIPE: Mutex<Option<Peeker>> = Mutex::new(None);
    let mut p = umem::lockwait::lock(&PIPE).unwrap_or_else(|e| e.into_inner());
    if p.is_none() {
        *p = Peeker::new();
    }
    p.as_ref().is_some_and(|p| p.peek(addr, out))
}

/// A pipe for fault-safe reads of this process's memory ([`peek_small`] has one behind a lock; a
/// diagnostic thread that reads a lot takes its own, so it never holds the renderer's up).
pub(crate) struct Peeker {
    r: i32,
    w: i32,
    capacity: usize,
}

impl Peeker {
    pub(crate) fn new() -> Option<Peeker> {
        let mut fds = [0i32; 2];
        // SAFETY: `fds` takes the two descriptors.
        if unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_NONBLOCK | libc::O_CLOEXEC) } != 0 {
            return None;
        }
        let mut p = Peeker { r: fds[0], w: fds[1], capacity: 0 };
        // Linux may give a new pipe less than 32 KiB (e.g. at the user's pipe-page soft limit).
        // Reproduction and scope: docs/learnings/fault-safe-self-reads.md.
        // Query once: this private pipe is never resized, and small reads still need just write/read.
        // SAFETY: `p.r` is this pipe's descriptor; F_GETPIPE_SZ takes no extra argument.
        let capacity = unsafe { libc::fcntl(p.r, libc::F_GETPIPE_SZ) };
        if capacity <= 0 {
            return None; // `p` closes both descriptors on query failure, too.
        }
        p.capacity = capacity as usize;
        Some(p)
    }

    /// Reads `out.len()` bytes (at most 32 KiB) at `addr`; false when any of it is not mapped.
    pub(crate) fn peek(&self, addr: u64, out: &mut [u8]) -> bool {
        if addr == 0 || out.is_empty() || out.len() > 32768 {
            return false;
        }
        let (r, w) = (self.r, self.w);
        let mut offset = 0;
        for chunk in out.chunks_mut(self.capacity) {
            let n = chunk.len();
            // SAFETY: the kernel copies from our address space with its fault-safe copy (EFAULT,
            // never a signal). Address arithmetic stays numeric, even for an invalid input address.
            let wrote = unsafe { libc::write(w, addr.wrapping_add(offset) as *const libc::c_void, n) };
            if wrote <= 0 {
                return false;
            }
            // Drain even a partial EFAULT write, including after earlier chunks succeeded. Otherwise
            // unread bytes would poison later peeks. A successful small peek still takes two syscalls.
            let mut read = 0;
            while read < wrote as usize {
                // SAFETY: the positive write count is at most `n`, so the remaining bytes fit `chunk`.
                let got = unsafe { libc::read(r, chunk.as_mut_ptr().add(read).cast(), wrote as usize - read) };
                if got < 0 && std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
                    continue;
                }
                if got <= 0 {
                    return false;
                }
                read += got as usize;
            }
            if wrote != n as isize {
                return false;
            }
            offset += n as u64;
        }
        true
    }
}

impl Drop for Peeker {
    fn drop(&mut self) {
        // SAFETY: the descriptors are this pipe's own.
        unsafe {
            libc::close(self.r);
            libc::close(self.w);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::peek_small;

    fn small_pipe(capacity: usize) -> super::Peeker {
        let mut p = super::Peeker::new().expect("pipe");
        // SAFETY: both fcntl operations act only on this test's private pipe. No kernel tuning.
        unsafe {
            assert_eq!(libc::fcntl(p.w, libc::F_GETPIPE_SZ), p.capacity as i32);
            assert_eq!(libc::fcntl(p.w, libc::F_SETPIPE_SZ, capacity as i32), capacity as i32);
            let actual = libc::fcntl(p.w, libc::F_GETPIPE_SZ);
            assert_eq!(actual, capacity as i32);
            p.capacity = actual as usize; // Refresh the cache after the test-only resize.
        }
        p
    }

    fn assert_pipe_empty(p: &super::Peeker) {
        let mut byte = 0u8;
        // SAFETY: `byte` holds the byte requested; this pipe is nonblocking and private to the test.
        assert_eq!(unsafe { libc::read(p.r, (&mut byte as *mut u8).cast(), 1) }, -1);
        assert_eq!(std::io::Error::last_os_error().raw_os_error(), Some(libc::EAGAIN));
    }

    #[test]
    fn valid_peeks_up_to_32_kib_do_not_require_a_32_kib_pipe() {
        let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as usize;
        let source: Vec<u8> = (0..32768).map(|i| (i % 251) as u8).collect();
        for capacity in [page, 2 * page] {
            let p = small_pipe(capacity);
            for len in [1, 8, 32, capacity - 1, capacity, capacity + 1, 32767, 32768] {
                let mut out = vec![0; len];
                assert!(p.peek(source.as_ptr() as u64, &mut out), "capacity={capacity} len={len}");
                assert_eq!(out, source[..len]);
                assert_pipe_empty(&p);
            }
            assert!(!p.peek(source.as_ptr() as u64, &mut vec![0; 32769]));
            assert_pipe_empty(&p);
        }
    }

    #[test]
    fn a_partial_fault_after_complete_chunks_leaves_a_small_pipe_empty() {
        let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as usize;
        let p = small_pipe(2 * page);
        // Keep the inaccessible tail reserved: another test cannot remap a hole into readable memory.
        // SAFETY: these are our own anonymous pages, never game or umem memory.
        let at = unsafe { libc::mmap(std::ptr::null_mut(), 8 * page, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS, -1, 0) };
        assert_ne!(at, libc::MAP_FAILED);
        unsafe {
            std::ptr::write_bytes(at.cast::<u8>(), 0x5a, 5 * page);
            assert_eq!(libc::mprotect(at.cast::<u8>().add(5 * page).cast(), 3 * page, libc::PROT_NONE), 0);
        }
        let mut out = vec![0u8; 8 * page];
        // Establish that the third chunk really has a positive partial write, not only -1/EFAULT.
        let wrote = unsafe { libc::write(p.w, at.cast::<u8>().add(4 * page).cast(), 2 * page) };
        assert_eq!(wrote, page as isize);
        assert_eq!(unsafe { libc::read(p.r, out.as_mut_ptr().cast(), page) }, page as isize);
        for _ in 0..40 {
            assert!(!p.peek(at as u64, &mut out));
            assert_pipe_empty(&p);
            assert!(!p.peek(at as u64 + (5 * page) as u64, &mut out[..8]));
            assert_pipe_empty(&p);
            // A different payload detects stale bytes, not just a failure to refill the pipe.
            let source = [0xa5u8; 32];
            assert!(p.peek(source.as_ptr() as u64, &mut out[..32]));
            assert_eq!(out[..32], source);
        }
        assert!(p.peek(at as u64, &mut out[..5 * page]));
        assert!(out[..5 * page].iter().all(|b| *b == 0x5a));
        assert_pipe_empty(&p);
        assert_eq!(unsafe { libc::munmap(at, 8 * page) }, 0);
    }

    /// boat30-3 (C2): a GPU wait value in a GPU-only view (nothing mapped for the CPU there) is read through
    /// umem's backing, with its real value, not taken as unreadable ("met"). Needs the GPU (umem's device):
    /// `cargo test -p vkback --lib -- --ignored gpu_only`.
    #[test]
    #[ignore = "needs the GPU (umem device)"]
    fn gpu_only_wait_value_is_read_through_umem() {
        let cfg = umem::Config { chunk_size: 16 << 20, ..Default::default() };
        let mem = std::sync::Arc::new(umem::Memory::new(cfg).expect("umem"));
        let w = umem::reserve(Some(0x2a00_0000_0000), 256 << 20).expect("reserve");
        let pool = mem.create_pool(umem::Kind::GttCached, 64 << 20, 4 << 20).unwrap();
        let (cpu, gpu) = (w, w + (128 << 20));
        mem.pool_view(pool, 0, 64 << 10, cpu).unwrap();
        mem.pool_view_gpu_only(pool, 0, 64 << 10, gpu, None).unwrap();
        // The value as the GPU (or another view) left it in the page.
        unsafe { ((cpu + 256) as *mut u64).write_volatile(0x0123_4567_89ab_cdef) };
        let _ = super::UMEM.set(mem.clone());
        let mut raw = [0u8; 8];
        assert!(peek_small((gpu + 256) as u64, &mut raw), "a GPU-only wait value must be readable");
        assert_eq!(u64::from_le_bytes(raw), 0x0123_4567_89ab_cdef);
        assert!(super::backing_reads() >= 1);
        // Nothing of umem's there: still unreadable (the caller's rule-32 path).
        assert!(!peek_small((gpu + (64 << 10)) as u64, &mut raw));
        mem.unview(gpu, 64 << 10).unwrap();
        mem.unview(cpu, 64 << 10).unwrap();
        mem.destroy_pool(pool).unwrap();
    }

    /// A range readable only at its start is written into the pipe in part; those bytes must not
    /// stay there (they filled the pipe, and every later peek of the run failed).
    #[test]
    fn a_peek_that_ends_in_unmapped_memory_leaves_the_pipe_empty() {
        const PAGE: usize = 4096;
        // SAFETY: an anonymous mapping of our own, its second half unmapped again.
        let at = unsafe { libc::mmap(std::ptr::null_mut(), 16 * PAGE, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS, -1, 0) };
        assert_ne!(at, libc::MAP_FAILED);
        unsafe {
            std::ptr::write_bytes(at.cast::<u8>(), 0x5a, 8 * PAGE);
            assert_eq!(libc::munmap(at.cast::<u8>().add(8 * PAGE).cast(), 8 * PAGE), 0);
        }
        let mut out = vec![0u8; 8 * PAGE];
        // 7 readable pages, then nothing: more than a pipe holds over the 40 tries if they stayed in it.
        for _ in 0..40 {
            assert!(!peek_small(at as u64 + PAGE as u64, &mut out));
        }
        assert!(peek_small(at as u64, &mut out));
        assert!(out.iter().all(|b| *b == 0x5a));
        unsafe { libc::munmap(at, 8 * PAGE) };
    }
}
