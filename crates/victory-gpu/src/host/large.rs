//! Reuse only the oversized allocations the existing scratch/readback chunks
//! do not cover. Adapted from EpicCrash05 run 126 (31393ec65975,
//! GPL-3.0-or-later), with a process-wide byte bound on free buffers.

use super::{Host, ID3D12Resource, Mutex, Ordering, retire};
use std::sync::atomic::AtomicU64;

const MAX_BUFFER: u64 = 32 << 20;
const KEEP_BYTES: u64 = 64 << 20;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Upload,
    Readback,
}

struct Buffer {
    resource: ID3D12Resource,
    data: usize,
    gpu: u64,
    capacity: u64,
    kind: Kind,
}

// SAFETY: D3D12 buffers are free-threaded. Only the owning list accesses the
// persistent mapping, and it returns the buffer after its existing fence wait.
unsafe impl Send for Buffer {}

#[derive(Default)]
struct Pool {
    free: Vec<Buffer>,
    bytes: u64,
}

impl Pool {
    fn take(&mut self, kind: Kind, capacity: u64) -> Option<Buffer> {
        let at = self
            .free
            .iter()
            .position(|b| b.kind == kind && b.capacity == capacity)?;
        let b = self.free.swap_remove(at);
        self.bytes -= b.capacity;
        Some(b)
    }

    fn keep(&mut self, buffer: Buffer) -> Option<Buffer> {
        if self.bytes + buffer.capacity > KEEP_BYTES {
            return Some(buffer);
        }
        self.bytes += buffer.capacity;
        self.free.push(buffer);
        None
    }
}

static POOL: Mutex<Pool> = Mutex::new(Pool {
    free: Vec::new(),
    bytes: 0,
});
static MADE: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
static REUSED: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

fn capacity(kind: Kind, len: u64) -> Option<u64> {
    let floor = match kind {
        Kind::Upload => super::SCRATCH_CHUNK,
        Kind::Readback => super::READBACK_CHUNK,
    };
    (len > floor).then_some(())?;
    len.checked_next_power_of_two().filter(|&n| n <= MAX_BUFFER)
}

fn make(host: &Host, kind: Kind, capacity: u64) -> Option<Buffer> {
    let (resource, data) = match kind {
        Kind::Upload => host
            .upload_buffer_host(capacity)
            .map(|(b, p)| (b, p as usize))?,
        Kind::Readback => host
            .readback_buffer(capacity)
            .map(|(b, p)| (b, p as usize))?,
    };
    // SAFETY: a live upload buffer; readback buffers have no GPU-address use.
    let gpu = match kind {
        Kind::Upload => unsafe { resource.GetGPUVirtualAddress() },
        Kind::Readback => 0,
    };
    MADE[kind as usize].fetch_add(1, Ordering::Relaxed);
    Some(Buffer {
        resource,
        data,
        gpu,
        capacity,
        kind,
    })
}

#[derive(Default)]
pub(super) struct Held(Vec<Buffer>);

impl Held {
    pub(super) fn get(
        &mut self,
        host: &Host,
        kind: Kind,
        len: u64,
    ) -> Option<(ID3D12Resource, u64, *mut u8)> {
        let capacity = capacity(kind, len)?;
        let old = POOL
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take(kind, capacity);
        let b = match old {
            Some(b) => {
                REUSED[kind as usize].fetch_add(1, Ordering::Relaxed);
                b
            }
            None => make(host, kind, capacity)?,
        };
        let result = (b.resource.clone(), b.gpu, b.data as *mut u8);
        self.0.push(b);
        Some(result)
    }

    /// Only from the list reset, after its last submission fence was waited.
    pub(super) fn reset(&mut self) {
        let mut rejected = Vec::new();
        let mut pool = POOL.lock().unwrap_or_else(|e| e.into_inner());
        for b in self.0.drain(..) {
            if let Some(b) = pool.keep(b) {
                rejected.push(b);
            }
        }
        drop(pool);
        drop(rejected); // Release COM resources outside the pool lock.
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        if !self.0.is_empty() {
            retire(std::mem::take(&mut self.0));
        }
    }
}

pub(super) fn stats() -> ([u64; 2], [u64; 2], u64) {
    let bytes = POOL.lock().unwrap_or_else(|e| e.into_inner()).bytes;
    (
        std::array::from_fn(|i| MADE[i].load(Ordering::Relaxed)),
        std::array::from_fn(|i| REUSED[i].load(Ordering::Relaxed)),
        bytes,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::core::Interface;

    #[test]
    fn only_oversized_bounded_classes_are_kept() {
        assert_eq!(capacity(Kind::Upload, super::super::SCRATCH_CHUNK), None);
        assert_eq!(capacity(Kind::Upload, (512 << 10) + 1), Some(1 << 20));
        assert_eq!(capacity(Kind::Readback, 4 << 20), None);
        assert_eq!(capacity(Kind::Readback, (4 << 20) + 1), Some(8 << 20));
        assert_eq!(capacity(Kind::Upload, MAX_BUFFER + 1), None);
        assert_eq!(capacity(Kind::Upload, u64::MAX), None);
    }

    #[test]
    fn classes_reuse_resources_without_crossing_heap_kinds() {
        let Some(host) = super::super::host() else {
            return;
        };
        let b = make(host, Kind::Upload, 1 << 20).expect("upload");
        let raw = b.resource.as_raw();
        let mut pool = Pool::default();
        assert!(pool.keep(b).is_none());
        assert!(pool.take(Kind::Readback, 1 << 20).is_none());
        let b = pool.take(Kind::Upload, 1 << 20).expect("reuse");
        assert_eq!(b.resource.as_raw(), raw);
        pool.bytes = KEEP_BYTES;
        assert!(pool.keep(b).is_some(), "bounded free bytes");
    }

    #[test]
    fn active_lists_do_not_share_oversized_buffers() {
        let Some(host) = super::super::host() else {
            return;
        };
        let a = host.new_list().unwrap();
        let b = host.new_list().unwrap();
        let (first, _, _) = a.upload(700 << 10).unwrap();
        let (second, _, _) = b.upload(700 << 10).unwrap();
        assert_ne!(first.as_raw(), second.as_raw());
        assert_eq!(a.deferred().large.0.len(), 1);
        a.close();
        a.reset();
        assert!(a.deferred().large.0.is_empty());
        a.close();
        b.close();
    }
}
