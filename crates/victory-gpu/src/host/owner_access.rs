//! Read-only inventory of a submission's recorded title-memory access hints.
//!
//! These are guest VA spans, not physical identities, actual accesses, or a
//! complete hazard plan. This does not resolve aliases, inspect GPU commands,
//! materialize descriptors, or touch title bytes. Recording-time reads, title
//! and I/O accesses, native image use, and address-dependent GPU access can be
//! absent from this metadata.

use std::ops::Range;

use super::{HostAccess, HostList, Step};

pub(super) struct Inventory {
    /// One entry per input run occurrence, in submission order.
    pub(super) runs: Vec<RunAccess>,
    /// Global FIRST uploads are outside the lists. This says nothing about
    /// whether the queue is empty or what concurrent publishers may add.
    pub(super) first_uninspected: bool,
}

#[derive(Default)]
pub(super) struct RunAccess {
    pub(super) ranges: Vec<Access>,
    pub(super) unknown_host_callbacks: usize,
    /// A record that could not be described as a checked VA range. It does not
    /// imply no access.
    pub(super) invalid_ranges: usize,
    /// Directly indexed heaps are evidence of unresolved accesses, including
    /// CPU bounce reads. This inventory does not build or sample their plans.
    pub(super) bindless_heaps: usize,
    pub(super) writable_bindless_heaps: usize,
}

pub(super) struct Access {
    pub(super) span: Range<usize>,
    pub(super) kind: AccessKind,
}

pub(super) enum AccessKind {
    CpuRead,
    CpuWrite,
    /// Potential CPU refresh of this GPU representation from title memory.
    ShadowRefresh,
    /// Declared GPU write range, with potential CPU initialization/landing on
    /// the legacy path. `unmarked` means no shader marks for this writer.
    GpuWrite {
        unmarked: bool,
    },
    /// Potential CPU read of title texture bytes for detiling.
    TextureSource,
    /// CPU write of the rows of a linear texture readback into title memory.
    /// `span` is the bounding interval; bytes between rows are not written.
    TextureReadback,
    /// Potential CPU read and write of the title texture during retile/merge.
    TextureBack,
    /// The wait can be evaluated before a host submission is prepared.
    ControlRead,
    /// List bottom-of-pipe writes, including query/timestamp and early writes.
    ControlWrite,
}

impl RunAccess {
    fn push(&mut self, at: usize, len: usize, kind: AccessKind) {
        if len == 0 {
            return;
        }
        if let Some(end) = at.checked_add(len) {
            self.ranges.push(Access {
                span: at..end,
                kind,
            });
        } else {
            self.invalid_ranges += 1;
        }
    }
}

/// Collects recorded access hints without running preparation or consuming any
/// queues. The output is grouped by run for attribution, not execution order:
/// post-submit readbacks and control records do not have positions in `Step`.
pub(super) fn inventory(runs: &[&HostList]) -> Inventory {
    let mut inventory = Inventory {
        runs: Vec::with_capacity(runs.len()),
        first_uninspected: true,
    };
    for list in runs {
        let deferred = list.deferred();
        let mut run = RunAccess {
            bindless_heaps: deferred.bindless.len(),
            writable_bindless_heaps: deferred
                .bindless
                .iter()
                .filter(|(_, writes)| *writes)
                .count(),
            ..RunAccess::default()
        };
        for step in &deferred.copies {
            match *step {
                Step::Copy(dst, src, len) => {
                    run.push(src, len, AccessKind::CpuRead);
                    run.push(dst, len, AccessKind::CpuWrite);
                }
                Step::Fill(_, src, len) => run.push(src, len, AccessKind::CpuRead),
                Step::Refresh(_, at, len) => {
                    run.push(at, len, AccessKind::ShadowRefresh);
                }
                Step::Host(HostAccess::Unknown, _) => run.unknown_host_callbacks += 1,
                Step::Host(HostAccess::HostOnly, _) => {}
                Step::Host(HostAccess::Read { at, len }, _) => {
                    run.push(at, len, AccessKind::CpuRead)
                }
                Step::GpuWrite(_, at, len, unmarked) => {
                    run.push(at, len, AccessKind::GpuWrite { unmarked });
                }
                Step::Texture(ref staging, _) => {
                    let (at, len) = staging.memory();
                    run.push(at, len, AccessKind::TextureSource);
                }
            }
        }
        for rb in &deferred.readbacks {
            if rb.lines == 0 || rb.row_bytes == 0 {
                continue;
            }
            let Some(len) = (rb.lines - 1)
                .checked_mul(rb.dst_pitch)
                .and_then(|prefix| prefix.checked_add(rb.row_bytes))
            else {
                run.invalid_ranges += 1;
                continue;
            };
            run.push(rb.dst, len, AccessKind::TextureReadback);
        }
        for back in &deferred.texture_backs {
            let (at, end) = back.range();
            run.push(at, end - at, AccessKind::TextureBack);
        }
        for &(_, wait) in &deferred.waits {
            run.push(wait.address, wait.bytes, AccessKind::ControlRead);
        }
        for &(at, _, len) in &deferred.writes {
            run.push(at, len, AccessKind::ControlWrite);
        }
        inventory.runs.push(run);
    }
    inventory
}
