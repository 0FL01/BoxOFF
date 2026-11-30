//! Captured-owner eager landing for the first staged placement comparison.

use std::{ops::Range, sync::Arc};

use anyhow::{Context, Result, ensure};

use super::{PHYSICAL_PAGE_BYTES as PAGE, PhysicalPageAccess, PhysicalPageBacking};

/// The original physical destination and the exact bytes uploaded to its slot.
/// Neither the current guest VA nor the current slot is consulted on landing.
/// This token does not lease the GPU slot or establish CPU/GPU ordering.
pub(crate) struct EagerPage {
    owner: Arc<dyn PhysicalPageBacking + Send + Sync>,
    before: Box<[u8]>,
}

impl EagerPage {
    /// Snapshot one page; admission must account for PAGE bytes of retention
    /// and the size of the retained owner separately from staging/GPU backing.
    pub(crate) fn sample(owner: Arc<dyn PhysicalPageBacking + Send + Sync>) -> Result<Self> {
        let mut before = Vec::new();
        before
            .try_reserve_exact(PAGE)
            .context("eager snapshot allocation")?;
        before.resize(PAGE, 0);
        // SAFETY: the callback copies exactly one page into an independent WB buffer.
        let sampled = unsafe {
            owner.access(PhysicalPageAccess::Read, &mut |src| {
                std::ptr::copy_nonoverlapping(src, before.as_mut_ptr(), PAGE);
            })
        };
        ensure!(sampled, "physical owner busy before GPU staging");
        Ok(Self {
            owner,
            before: before.into_boxed_slice(),
        })
    }

    pub(crate) fn before(&self) -> &[u8] {
        &self.before
    }

    /// Publishes the changed bytes from a completed readback into the retained
    /// owner, once. Ranges are sorted, nonoverlapping, nonempty byte ranges
    /// within this page. The caller must order all overlapping writes, including
    /// ordinary guest stores and I/O, against sampling and landing. The diff
    /// cannot represent a same-value store racing an overlapping CPU write.
    pub(crate) fn land(self, after: &[u8], declared: &[Range<usize>]) -> Result<usize> {
        ensure!(after.len() == PAGE, "incomplete eager readback");
        let mut end = 0;
        for span in declared {
            ensure!(
                end <= span.start && span.start < span.end && span.end <= PAGE,
                "invalid eager write footprint"
            );
            end = span.end;
        }
        if !declared
            .iter()
            .any(|span| self.before[span.clone()] != after[span.clone()])
        {
            return Ok(0);
        }
        let mut changed = 0;
        // SAFETY: all accesses are page-bounded; pointer not retained;
        // bytes are copied from distinct retained staging memory.
        let landed = unsafe {
            self.owner
                .access(PhysicalPageAccess::ReadWrite, &mut |dst| {
                    for span in declared {
                        let mut at = span.start;
                        while at < span.end {
                            if self.before[at] == after[at] {
                                at += 1;
                                continue;
                            }
                            let start = at;
                            at += 1;
                            while at < span.end && self.before[at] != after[at] {
                                at += 1;
                            }
                            std::ptr::copy_nonoverlapping(
                                after.as_ptr().add(start),
                                dst.add(start),
                                at - start,
                            );
                            changed += at - start;
                        }
                    }
                })
        };
        ensure!(landed, "physical owner busy during completed GPU landing");
        Ok(changed)
    }
}
