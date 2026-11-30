//! Count ordinary-owner aliases in the software-published sparse mappings.
//! This does not identify the resources used by a submission, confirm bind
//! completion, or account for alternate texture representations.

use super::*;

#[derive(Default)]
pub(crate) struct ByteComparison {
    pub(crate) compared: usize,
    pub(crate) skipped_l1: usize,
    pub(crate) different_tiles: usize,
    pub(crate) differing_bytes: usize,
    pub(crate) legacy_aliases_differ: bool,
}

/// Compare the would-be staged upload with the legacy mapped L0 payload, for
/// every populated alias. Do not read CPU write-combined L1 in this probe.
///
/// # Safety
/// The caller excludes legacy preparation, writes, reclamation and GPU work
/// on these tiles. In the synchronous census this means the submission lock,
/// confirmed prior completion, and no independent sparse queue.
pub(crate) unsafe fn compare_l0(
    aliases: &[crate::backing::PhysicalPageAlias],
    physical: &[u8; PAGE],
) -> ByteComparison {
    let mut compared = ByteComparison::default();
    let mut first_legacy = None::<Vec<u8>>;
    for alias in aliases {
        let chunk = (alias.at as u64 / CHUNK) as usize;
        let Some(Some(root)) = SPARSE.get(chunk).and_then(|cell| cell.get()) else {
            continue;
        };
        let Some(sparse) = root.sparse.as_ref() else {
            continue;
        };
        let at = ((alias.at - root.start as usize) / PAGE) as u32;
        let tiles = sparse.tiles.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(tile) = tiles.get(&at) {
            if tile.vram {
                compared.skipped_l1 += 1;
                continue;
            }
            // SAFETY: a live cached mapping and no producer per the caller;
            // the tile remains locked through comparison.
            let legacy = unsafe { std::slice::from_raw_parts(tile.data as *const u8, PAGE) };
            let different = legacy.iter().zip(physical).filter(|(a, b)| a != b).count();
            if let Some(first) = &first_legacy {
                compared.legacy_aliases_differ |= first.as_slice() != legacy;
            } else {
                first_legacy = Some(legacy.to_vec());
            }
            compared.compared += 1;
            compared.different_tiles += usize::from(different != 0);
            compared.differing_bytes += different;
        }
    }
    compared
}

#[derive(Default)]
pub(crate) struct RouteCount {
    pub(crate) root_tiles: usize,
    pub(crate) l1_tiles: usize,
    pub(crate) distinct_roots: usize,
    pub(crate) other_potential_root: bool,
    pub(crate) shifted_tiles: usize,
    pub(crate) aliases_without_tile: usize,
    pub(crate) non_sparse_buffer_overlap: bool,
    pub(crate) cross_chunk_buffer: bool,
}

pub(crate) fn count(aliases: impl Iterator<Item = usize>) -> RouteCount {
    let mut count = RouteCount::default();
    let mut roots = [false; SPARSE.len()];
    let mut first_chunk = None;
    for at in aliases {
        let start = at as u64;
        let end = start + PAGE as u64;
        // Ordinary xmem is within the 40-bit title address space. Never
        // initialize a resource or populate a tile in the diagnostic path.
        let root_idx = (start / CHUNK) as usize;
        count.other_potential_root |= *first_chunk.get_or_insert(root_idx) != root_idx;
        if let Some(Some(root)) = SPARSE.get(root_idx).and_then(|cell| cell.get()) {
            let sparse = root.sparse.as_ref().expect("canonical sparse root");
            let tile = ((start - root.start) / PAGE as u64) as u32;
            let tiles = sparse.tiles.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(backing) = tiles.get(&tile) {
                count.root_tiles += 1;
                count.l1_tiles += usize::from(backing.vram);
                count.distinct_roots += usize::from(!roots[root_idx]);
                roots[root_idx] = true;
                count.shifted_tiles += sparse
                    .aliases
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .iter()
                    .filter(|view| view.start <= start && end <= view.start + view.len)
                    .count();
            } else {
                count.aliases_without_tile += 1;
            }
        } else {
            count.aliases_without_tile += 1;
        }
        // Existing non-sparse window/committed copies are alternate routes,
        // not members of the root's sparse mappings. A lack of overlap here
        // does not prove that one cannot be created by later recording.
        {
            let buffers = buffers_read();
            for (&(buffer_start, _), entry) in &buffers.entries {
                if buffer_start < end && start < entry.end {
                    count.cross_chunk_buffer |= buffer_start / CHUNK != (entry.end - 1) / CHUNK;
                    count.non_sparse_buffer_overlap |=
                        entry.shadow.as_ref().is_some_and(|s| !s.is_sparse());
                }
            }
        }
        count.non_sparse_buffer_overlap |= has_direct_in(start, end)
            || LOOSE
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .values()
                .any(|(s, _)| s.start < end && start < s.start + s.len);
    }
    count
}

#[cfg(test)]
use windows::Win32::Graphics::Direct3D12::ID3D12Heap;

#[cfg(test)]
#[derive(Clone)]
pub(super) struct Binding {
    heap: ID3D12Heap,
    slot: u32,
}

#[cfg(test)]
pub(super) fn map_view(
    order: &QueueOrder<'_>,
    buffer: &ID3D12Resource,
    shift: u32,
    tiles: impl Iterator<Item = (u32, Tile)>,
    overrides: &Mutex<BTreeMap<u32, Binding>>,
) {
    use windows::core::Interface;
    let overrides = overrides.lock().unwrap_or_else(|e| e.into_inner());
    let mut shared = BTreeMap::<usize, (&ID3D12Heap, Vec<(u32, u32)>)>::new();
    let mut legacy = Vec::new();
    for (at, tile) in tiles {
        if let Some(view_at) = at.checked_sub(shift) {
            match overrides.get(&at) {
                Some(binding) => shared
                    .entry(binding.heap.as_raw() as usize)
                    .or_insert_with(|| (&binding.heap, Vec::new()))
                    .1
                    .push((view_at, binding.slot)),
                None => legacy.push((view_at, tile)),
            }
        }
    }
    map_tiles_ordered(order, buffer, &legacy);
    for (heap, mut changes) in shared.into_values() {
        map_heap_tiles_ordered(order, buffer, heap, &mut changes);
    }
}

#[cfg(test)]
pub(super) fn map_root(
    order: &QueueOrder<'_>,
    root: &Shadow,
    sparse: &Sparse,
    tiles: &[(u32, Tile)],
    aliases: &[Arc<Shadow>],
) {
    let bindings = sparse.physical_bindings.get().expect("physical overrides");
    map_view(order, &root.buffer, 0, tiles.iter().copied(), bindings);
    for alias in aliases {
        let shift = ((alias.start - root.start) / PAGE as u64) as u32;
        map_view(order, &alias.buffer, shift, tiles.iter().copied(), bindings);
    }
}

#[cfg(test)]
mod tests;
