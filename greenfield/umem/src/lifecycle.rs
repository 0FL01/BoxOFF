//! Whole-chunk application accounting, not physical residency or a renderer-wide budget.
//!
//! `Memory` holds this ledger's mutex through driver query + allocation, and through destruction.
//! It never takes `state` while holding that mutex. Booking/retirement take state -> ledger.
//! Thus a new driver query already sees earlier successful raw allocations: add only the new
//! request, never the application's charge or the caller's already allocated raw chunks.

/// A consistent umem chunk-lifetime snapshot. Driver/kernel retention after vkFreeMemory is separate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChunkAccounting {
    pub reserved_bytes: u64,
    pub raw_bytes: u64,
    pub active_bytes: u64,
    pub retiring_bytes: u64,
    /// Reserved + raw + active + retiring; the hard application cap uses this value.
    pub charged_bytes: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Reserved,
    Raw,
    Active,
    Retiring,
}

/// Unique ownership certificate, moved raw -> Chunk -> Dead. Never cloned, and never independently
/// returned by Drop: a naked ticket must not return credit while its Vulkan allocation still lives.
#[derive(Debug)]
pub(crate) struct Charge {
    kind: usize,
    size: u64,
    phase: Phase,
}

#[derive(Default)]
pub(crate) struct Ledger {
    kinds: [ChunkAccounting; 3],
}

impl Ledger {
    pub(crate) fn snapshot(&self, kind: usize) -> ChunkAccounting {
        self.kinds[kind]
    }

    pub(crate) fn reserve(&mut self, kind: usize, size: u64, limit: Option<u64>) -> Option<Charge> {
        if size == 0 {
            return None;
        }
        let c = &mut self.kinds[kind];
        let total = c.charged_bytes.checked_add(size)?;
        if limit.is_some_and(|limit| total > limit) {
            return None;
        }
        c.reserved_bytes += size;
        c.charged_bytes = total;
        Some(Charge {
            kind,
            size,
            phase: Phase::Reserved,
        })
    }

    pub(crate) fn allocated(&mut self, charge: &mut Charge) {
        self.advance(charge, Phase::Reserved, Phase::Raw);
    }
    pub(crate) fn activate(&mut self, charge: &mut Charge, kind: usize, size: u64) {
        assert_eq!(
            (charge.kind, charge.size),
            (kind, size),
            "booking a different chunk charge"
        );
        self.advance(charge, Phase::Raw, Phase::Active);
    }
    pub(crate) fn retire(&mut self, charge: &mut Charge) {
        self.advance(charge, Phase::Active, Phase::Retiring);
    }

    fn advance(&mut self, charge: &mut Charge, from: Phase, to: Phase) {
        assert_eq!(charge.phase, from, "invalid chunk lifetime transition");
        let c = &mut self.kinds[charge.kind];
        let remaining = phase_bytes(c, from)
            .checked_sub(charge.size)
            .expect("chunk lifetime underflow");
        *phase_bytes(c, from) = remaining;
        *phase_bytes(c, to) += charge.size;
        charge.phase = to;
    }

    /// The caller owns both the certificate and destruction right. Normal reaping also holds state
    /// through its two-timeline eligibility check and this call. Credit follows the completed free,
    /// not burial, eligibility, or the start of destruction. Reserved means allocation never succeeded.
    pub(crate) fn release_after(&mut self, charge: Charge, destroy: impl FnOnce()) {
        assert_ne!(charge.phase, Phase::Active, "active chunk cannot be freed");
        destroy();
        let c = &mut self.kinds[charge.kind];
        let remaining = phase_bytes(c, charge.phase)
            .checked_sub(charge.size)
            .expect("chunk lifetime underflow");
        *phase_bytes(c, charge.phase) = remaining;
        c.charged_bytes = c
            .charged_bytes
            .checked_sub(charge.size)
            .expect("chunk charge underflow");
    }
}

fn phase_bytes(c: &mut ChunkAccounting, phase: Phase) -> &mut u64 {
    match phase {
        Phase::Reserved => &mut c.reserved_bytes,
        Phase::Raw => &mut c.raw_bytes,
        Phase::Active => &mut c.active_bytes,
        Phase::Retiring => &mut c.retiring_bytes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Barrier, Mutex};

    fn phases(l: &Ledger, expected: [u64; 4]) {
        let c = l.snapshot(0);
        assert_eq!(
            [
                c.reserved_bytes,
                c.raw_bytes,
                c.active_bytes,
                c.retiring_bytes
            ],
            expected
        );
        assert_eq!(c.charged_bytes, expected.into_iter().sum());
    }

    #[test]
    fn concurrent_unbooked_chunks_share_one_cap() {
        const SIZE: u64 = 64 << 20;
        let ledger = Arc::new(Mutex::new(Ledger::default()));
        let start = Arc::new(Barrier::new(8));
        // No thread books or frees a successful raw chunk before every admission attempt finishes.
        // The old held-only check admits eight here; shared reservations admit exactly one.
        let jobs: Vec<_> = (0..8)
            .map(|_| {
                let (ledger, start) = (ledger.clone(), start.clone());
                std::thread::spawn(move || {
                    start.wait();
                    let mut l = ledger.lock().unwrap();
                    let mut charge = l.reserve(0, SIZE, Some(SIZE))?;
                    phases(&l, [SIZE, 0, 0, 0]);
                    l.allocated(&mut charge); // simulated vkAllocateMemory, still under admission lock
                    Some(charge) // lock released, but intentionally not booked
                })
            })
            .collect();
        let charges: Vec<_> = jobs.into_iter().filter_map(|j| j.join().unwrap()).collect();
        assert_eq!(charges.len(), 1);
        let mut l = ledger.lock().unwrap();
        phases(&l, [0, SIZE, 0, 0]);
        for c in charges {
            l.release_after(c, || {});
        }
        phases(&l, [0; 4]);
    }

    #[test]
    fn retirement_and_in_progress_free_keep_the_cap() {
        let mut l = Ledger::default();
        let mut c = l.reserve(0, 64, Some(64)).unwrap();
        l.allocated(&mut c);
        l.activate(&mut c, 0, 64);
        l.retire(&mut c);
        phases(&l, [0, 0, 0, 64]);
        assert!(
            l.reserve(0, 1, Some(64)).is_none(),
            "burial must not return credit"
        );
        // Both timelines may be done now: still charged until the destruction closure returns.
        let before_free = l.snapshot(0);
        l.release_after(c, || assert_eq!(before_free.charged_bytes, 64));
        phases(&l, [0; 4]);
        let c = l.reserve(0, 64, Some(64)).unwrap();
        l.release_after(c, || {});
    }

    #[test]
    fn concurrent_admission_cannot_pass_an_unfinished_free() {
        let ledger = Arc::new(Mutex::new(Ledger::default()));
        let mut c = {
            let mut l = ledger.lock().unwrap();
            let mut c = l.reserve(0, 64, Some(64)).unwrap();
            l.allocated(&mut c);
            l.activate(&mut c, 0, 64);
            c
        };
        let destroying = Arc::new(Barrier::new(2));
        let finish = Arc::new(Barrier::new(2));
        let worker = {
            let (ledger, destroying, finish) = (ledger.clone(), destroying.clone(), finish.clone());
            std::thread::spawn(move || {
                let mut l = ledger.lock().unwrap();
                l.retire(&mut c);
                l.release_after(c, || {
                    destroying.wait();
                    finish.wait();
                });
            })
        };
        destroying.wait();
        assert!(
            ledger.try_lock().is_err(),
            "destruction still owns admission, credit is unavailable"
        );
        finish.wait();
        worker.join().unwrap();
        let mut l = ledger.lock().unwrap();
        let c = l.reserve(0, 64, Some(64)).unwrap();
        l.release_after(c, || {});
    }

    #[test]
    fn failed_setup_and_duplicate_raw_cleanup_return_only_their_charge() {
        let mut l = Ledger::default();
        let failed_alloc = l.reserve(0, 32, Some(128)).unwrap();
        l.release_after(failed_alloc, || {});
        let mut a = l.reserve(0, 64, Some(128)).unwrap();
        l.allocated(&mut a);
        let mut duplicate = l.reserve(0, 64, Some(128)).unwrap();
        l.allocated(&mut duplicate);
        l.activate(&mut a, 0, 64);
        l.release_after(duplicate, || {});
        phases(&l, [0, 0, 64, 0]);
        l.retire(&mut a);
        l.release_after(a, || {});
        phases(&l, [0; 4]);
    }

    #[test]
    fn driver_headroom_counts_only_the_new_request() {
        // The production driver query and allocation share the ledger lock. Previous raw chunks
        // already appear in usage, even though no chunk has entered state/held yet.
        let mut l = Ledger::default();
        let (mut usage, budget, size) = (0u64, 256u64, 64u64);
        let mut raw = Vec::new();
        for _ in 0..4 {
            assert!(budget.saturating_sub(usage) >= size);
            let mut c = l.reserve(0, size, Some(budget)).unwrap();
            usage += size;
            l.allocated(&mut c);
            raw.push(c);
        }
        phases(&l, [0, 256, 0, 0]);
        for c in raw {
            l.release_after(c, || {});
        }
    }

    #[test]
    fn kinds_and_overflow_do_not_mutate_failed_admission() {
        let mut l = Ledger::default();
        let a = l.reserve(0, 64, Some(64)).unwrap();
        let b = l.reserve(1, u64::MAX, None).unwrap();
        let before = l.snapshot(1);
        assert!(l.reserve(0, 1, Some(64)).is_none());
        assert!(l.reserve(1, 1, None).is_none());
        assert!(l.reserve(2, 0, None).is_none());
        assert_eq!(l.snapshot(1), before);
        l.release_after(a, || {});
        l.release_after(b, || {});
    }
}
