//! Retained physical pages for a future synchronous sparse eager-landing path.
//!
//! Capturing a page binds bytes, not a guest address. Remapping that address or
//! recycling a physical page number must never retarget an existing owner.
//! This API neither freezes CPU writes nor proves that a CPU copy is clean.

use std::sync::{Arc, OnceLock};

#[cfg(test)]
pub(crate) mod eager;
#[cfg(test)]
pub(crate) mod transport;

/// The physical page size understood by the sparse backing contract.
pub const PHYSICAL_PAGE_BYTES: usize = 64 << 10;

/// An allocation identity that is never reused, and an immutable page in it.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct PhysicalPageIdentity {
    pub section: u64,
    pub index: usize,
}

/// Whether a short owned-view callback can modify the physical bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PhysicalPageAccess {
    Read,
    /// Conservatively publishes a write even if the callback leaves bytes equal.
    ReadWrite,
}

/// One retained, committed physical page. No view lock is held between calls.
///
/// Implementations retain the allocation itself, not its guest VA or recycled
/// page number. Capture must prepare the persistent mapping before returning.
/// Access can still fail temporarily when a participating writer owns the page.
///
/// # Safety
/// Implementors must retain the same committed physical page for the owner's
/// lifetime and return an immutable, never-reused allocation/page identity.
/// Successful access must call its callback exactly once with a pointer valid
/// for the full page throughout the callback: readable for Read, and readable
/// and writable for ReadWrite. Failed access must never call the callback.
/// Participating accesses must obey the short-view exclusion contract without
/// retaining a view lock between calls. Read access must not publish a write.
/// ReadWrite must publish its generation after callback writes, release the
/// view, then invalidate current aliases, including when the callback unwinds.
pub unsafe trait PhysicalPageBacking: Send + Sync {
    fn identity(&self) -> PhysicalPageIdentity;

    /// Runs `access` exactly once on success; never calls it on failure.
    /// A write bumps the physical generation after the callback, releases the
    /// short view, then invalidates current aliases, including during unwind.
    /// This does not serialize ordinary CPU stores or non-participating I/O.
    ///
    /// # Safety
    /// The callback may access only `PHYSICAL_PAGE_BYTES` bytes at the supplied
    /// pointer and must not retain it. `Read` must not write. The callback must
    /// perform only bounded synchronous CPU work: no GPU waits, recursive page
    /// access, mapping changes, or callbacks into memory-watch notification.
    unsafe fn access(&self, mode: PhysicalPageAccess, access: &mut dyn FnMut(*mut u8)) -> bool;
}

pub type PhysicalPageCapture = fn(usize) -> Option<Arc<dyn PhysicalPageBacking + Send + Sync>>;

static CAPTURE: OnceLock<PhysicalPageCapture> = OnceLock::new();

/// Mapping classification for the placement census, not an admission result.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PhysicalMappingClass {
    #[default]
    Other,
    Ordinary,
    MultiAlias,
    Whole,
    Placed,
}

/// One observation of the guest mapping index, without retaining the allocation.
#[derive(Clone, Copy, Debug, Default)]
pub struct PhysicalPageInspection {
    pub identity: Option<PhysicalPageIdentity>,
    pub class: PhysicalMappingClass,
    pub aliases: usize,
    /// Incarnation of the indexed guest view. Zero means untracked.
    pub map_incarnation: u64,
}

type Inspect = fn(&[usize], &mut [PhysicalPageInspection]);
static INSPECT: OnceLock<Inspect> = OnceLock::new();

pub fn set_physical_page_inspector(provider: Inspect) {
    let _ = INSPECT.set(provider);
}

pub(crate) fn inspect_physical_pages(addresses: &[usize]) -> Vec<PhysicalPageInspection> {
    let mut pages = vec![PhysicalPageInspection::default(); addresses.len()];
    if let Some(inspect) = INSPECT.get() {
        inspect(addresses, &mut pages);
    }
    pages
}

/// Registers the runtime provider. Registration performs no captures or I/O.
pub fn set_physical_page_capture(provider: PhysicalPageCapture) {
    let _ = CAPTURE.set(provider);
}

/// Captures a full aligned page, or rejects unsupported/ambiguous backing.
/// Does not establish GPU ownership, alter placement, or stamp VA coherence.
pub fn capture_physical_page(at: usize) -> Option<Arc<dyn PhysicalPageBacking + Send + Sync>> {
    if at == 0 || !at.is_multiple_of(PHYSICAL_PAGE_BYTES) {
        return None;
    }
    CAPTURE.get()?(at)
}
