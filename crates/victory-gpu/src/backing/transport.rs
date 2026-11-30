//! Explicit sparse-buffer tiles and staging for the synchronous eager cohort.
//!
//! This module transports bytes; it does not select a cohort, track guest aliases,
//! own content versions, or serialize access to a renderer queue.

use std::{collections::HashSet, mem::ManuallyDrop, ptr::NonNull};

use anyhow::{Context, Result, ensure};
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;
use windows::core::Interface;

use super::PHYSICAL_PAGE_BYTES;

const TILE_BYTES: u64 = PHYSICAL_PAGE_BYTES as u64;
pub(crate) const MAX_TILES: u32 = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SparsePlacement {
    L0,
    Local,
}

fn l0_properties() -> D3D12_HEAP_PROPERTIES {
    D3D12_HEAP_PROPERTIES {
        Type: D3D12_HEAP_TYPE_CUSTOM,
        CPUPageProperty: D3D12_CPU_PAGE_PROPERTY_WRITE_BACK,
        MemoryPoolPreference: D3D12_MEMORY_POOL_L0,
        ..Default::default()
    }
}

fn tile_bytes(tiles: u32) -> Result<u64> {
    ensure!(
        (1..=MAX_TILES).contains(&tiles),
        "invalid sparse transport capacity: {tiles} tiles"
    );
    Ok(u64::from(tiles) * TILE_BYTES)
}

fn buffer_desc(bytes: u64, flags: D3D12_RESOURCE_FLAGS) -> D3D12_RESOURCE_DESC {
    D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: bytes,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        Flags: flags,
        ..Default::default()
    }
}

/// A last-use point on one participating queue. No unrelated queue may signal
/// this point. Fence values must increase on each queue and may not be `u64::MAX`.
#[derive(Clone, Copy)]
pub(crate) struct FencePoint<'a> {
    pub(crate) fence: &'a ID3D12Fence,
    pub(crate) value: u64,
}

impl FencePoint<'_> {
    pub(crate) fn completed(self) -> Result<bool> {
        ensure!(
            self.value != 0 && self.value != u64::MAX,
            "invalid sparse last-use fence value"
        );
        // SAFETY: the point borrows a live fence.
        let done = unsafe { self.fence.GetCompletedValue() };
        ensure!(
            done != u64::MAX,
            "device removed while checking sparse last use"
        );
        Ok(done >= self.value)
    }
}

/// One contiguous, one-to-one mapping.
#[derive(Clone, Copy)]
pub(crate) struct TileRun {
    pub(crate) resource_tile: u32,
    pub(crate) heap_tile: u32,
    pub(crate) tiles: u32,
}

/// One reserved buffer's bindings, sorted by resource tile with no overlap.
/// Different coordinates and views may intentionally share a heap slot.
#[derive(Clone, Copy)]
pub(crate) struct TileBinding<'a> {
    pub(crate) buffer: &'a ID3D12Resource,
    pub(crate) runs: &'a [TileRun],
}

/// A buffer-only heap for reserved views. CUSTOM L0 may be internally mapped
/// by vkd3d; the transport always uses staging resources for CPU access.
pub(crate) struct SparseTileHeap {
    heap: ID3D12Heap,
    tiles: u32,
}

impl SparseTileHeap {
    pub(crate) fn new(
        device: &ID3D12Device,
        placement: SparsePlacement,
        tiles: u32,
    ) -> Result<Self> {
        let properties = match placement {
            SparsePlacement::L0 => l0_properties(),
            SparsePlacement::Local => D3D12_HEAP_PROPERTIES {
                Type: D3D12_HEAP_TYPE_DEFAULT,
                ..Default::default()
            },
        };
        let desc = D3D12_HEAP_DESC {
            SizeInBytes: tile_bytes(tiles)?,
            Properties: properties,
            Alignment: 0,
            Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS,
        };
        let mut heap: Option<ID3D12Heap> = None;
        // SAFETY: the descriptor and output slot are valid for the call.
        unsafe { device.CreateHeap(&desc, &mut heap) }
            .with_context(|| format!("create {placement:?} sparse tile heap"))?;
        let heap = heap.context("CreateHeap succeeded without returning a heap")?;
        // SAFETY: read-only query on the newly created heap.
        let actual = unsafe { heap.GetDesc() };
        ensure!(
            actual.SizeInBytes == desc.SizeInBytes
                && actual.Flags == desc.Flags
                && actual.Properties.Type == properties.Type
                && actual.Properties.CPUPageProperty == properties.CPUPageProperty
                && actual.Properties.MemoryPoolPreference == properties.MemoryPoolPreference,
            "wrong D3D12 heap for {placement:?}: {actual:?}"
        );
        Ok(Self { heap, tiles })
    }

    /// Queues all validated updates, or returns `Ok(false)` if any old use is
    /// still outstanding. Consumers need queue order or a point from this queue.
    ///
    /// # Safety
    /// The buffers are reserved raw buffers on the same device as this heap
    /// and queue. Serialize mapping changes with new submissions. `last_uses` must
    /// cover all old users of the target coordinates and any old use being
    /// invalidated at the heap offsets, including via other views or queues.
    /// Keep old/new heaps and resources alive through the mapping update and all
    /// relevant uses. Supply the appropriate alias/data barriers separately.
    pub(crate) unsafe fn map_many(
        &self,
        queue: &ID3D12CommandQueue,
        bindings: &[TileBinding<'_>],
        last_uses: &[FencePoint<'_>],
    ) -> Result<bool> {
        ensure!(!bindings.is_empty(), "no sparse buffers to bind");
        let mut buffers = HashSet::with_capacity(bindings.len());
        for &TileBinding { buffer, runs } in bindings {
            ensure!(
                buffers.insert(buffer.as_raw()),
                "duplicate sparse buffer binding"
            );
            self.validate_runs(buffer, runs)?;
        }
        for &point in last_uses {
            if !point.completed()? {
                return Ok(false);
            }
        }
        for &TileBinding { buffer, runs } in bindings {
            // SAFETY: all ranges and last-use points passed validation before any update.
            unsafe { self.queue_mapping(queue, buffer, runs) };
        }
        Ok(true)
    }

    fn validate_runs(&self, buffer: &ID3D12Resource, runs: &[TileRun]) -> Result<()> {
        ensure!(
            !runs.is_empty() && u32::try_from(runs.len()).is_ok(),
            "invalid sparse tile run count"
        );
        // SAFETY: `buffer` is a live resource handle.
        let desc = unsafe { buffer.GetDesc() };
        ensure!(
            desc.Dimension == D3D12_RESOURCE_DIMENSION_BUFFER
                && desc.Width.is_multiple_of(TILE_BYTES),
            "sparse transport requires a tile-aligned raw buffer"
        );
        let mut end = 0;
        for run in runs {
            ensure!(
                run.tiles != 0 && run.resource_tile >= end,
                "empty, unordered or overlapping sparse tile runs"
            );
            end = run
                .resource_tile
                .checked_add(run.tiles)
                .context("sparse resource tile overflow")?;
            ensure!(
                u64::from(end) <= desc.Width / TILE_BYTES,
                "sparse resource tile out of range"
            );
            ensure!(
                run.heap_tile
                    .checked_add(run.tiles)
                    .is_some_and(|end| end <= self.tiles),
                "sparse heap tile out of range"
            );
        }
        Ok(())
    }

    /// # Safety
    /// The mapping and all GPU ordering have been validated by `map_many`.
    unsafe fn queue_mapping(
        &self,
        queue: &ID3D12CommandQueue,
        buffer: &ID3D12Resource,
        runs: &[TileRun],
    ) {
        let coordinates: Vec<_> = runs
            .iter()
            .map(|run| D3D12_TILED_RESOURCE_COORDINATE {
                X: run.resource_tile,
                ..Default::default()
            })
            .collect();
        let regions: Vec<_> = runs
            .iter()
            .map(|run| D3D12_TILE_REGION_SIZE {
                NumTiles: run.tiles,
                ..Default::default()
            })
            .collect();
        let offsets: Vec<_> = runs.iter().map(|run| run.heap_tile).collect();
        let counts: Vec<_> = runs.iter().map(|run| run.tiles).collect();
        // SAFETY: the arrays describe valid ranges and outlive the call; queue,
        // mapping and lifetime ordering are the caller's responsibility.
        unsafe {
            queue.UpdateTileMappings(
                buffer,
                coordinates.len() as u32,
                Some(coordinates.as_ptr()),
                Some(regions.as_ptr()),
                &self.heap,
                counts.len() as u32,
                None,
                Some(offsets.as_ptr()),
                Some(counts.as_ptr()),
                D3D12_TILE_MAPPING_FLAG_NONE,
            );
        }
    }
}

/// One persistently mapped slab per direction, each capped at the chosen tile
/// capacity. The caller retires every recorded use before CPU access or drop.
pub(crate) struct SparseStaging {
    upload: ID3D12Resource,
    upload_data: NonNull<u8>,
    readback: ID3D12Resource,
    readback_data: NonNull<u8>,
    bytes: u64,
}

// SAFETY: D3D12 resources and their persistent mappings can move to another
// thread. Pointer access is only through the methods' explicit synchronization contract.
unsafe impl Send for SparseStaging {}

impl SparseStaging {
    pub(crate) fn new(device: &ID3D12Device, tiles: u32) -> Result<Self> {
        Self::with_trailer(device, tiles, 0)
    }

    fn with_trailer(device: &ID3D12Device, tiles: u32, trailer: u64) -> Result<Self> {
        let bytes = tile_bytes(tiles)?;
        let desc = buffer_desc(bytes, D3D12_RESOURCE_FLAG_NONE);
        let readback_desc = buffer_desc(bytes + trailer, D3D12_RESOURCE_FLAG_NONE);
        let mut upload: Option<ID3D12Resource> = None;
        let mut readback: Option<ID3D12Resource> = None;
        let readback_heap = D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_READBACK,
            ..Default::default()
        };
        // SAFETY: both descriptions and output slots are valid and the
        // resources have their heap's appropriate initial state.
        unsafe {
            device
                .CreateCommittedResource(
                    &l0_properties(),
                    D3D12_HEAP_FLAG_NONE,
                    &desc,
                    D3D12_RESOURCE_STATE_COMMON,
                    None,
                    &mut upload,
                )
                .context("create sparse host staging upload")?;
            device
                .CreateCommittedResource(
                    &readback_heap,
                    D3D12_HEAP_FLAG_NONE,
                    &readback_desc,
                    D3D12_RESOURCE_STATE_COPY_DEST,
                    None,
                    &mut readback,
                )
                .context("create sparse staging readback")?;
        }
        let upload = upload.context("missing sparse staging upload resource")?;
        let readback = readback.context("missing sparse staging readback resource")?;
        let mut upload_data = std::ptr::null_mut();
        let mut readback_data = std::ptr::null_mut();
        let no_reads = D3D12_RANGE { Begin: 0, End: 0 };
        // SAFETY: both resources are CPU-accessible buffers; the output slots
        // are valid and the resource handles remain live while mapped.
        unsafe {
            upload
                .Map(0, Some(&no_reads), Some(&mut upload_data))
                .context("map sparse staging upload")?;
            if let Err(error) = readback.Map(0, None, Some(&mut readback_data)) {
                upload.Unmap(0, Some(&no_reads));
                return Err(error).context("map sparse staging readback");
            }
        }
        let (Some(upload_data), Some(readback_data)) = (
            NonNull::new(upload_data.cast()),
            NonNull::new(readback_data.cast()),
        ) else {
            // SAFETY: mapped above, with neither mapping used yet.
            unsafe {
                readback.Unmap(0, Some(&no_reads));
                upload.Unmap(0, Some(&no_reads));
            }
            anyhow::bail!("sparse staging map returned a null pointer");
        };
        Ok(Self {
            upload,
            upload_data,
            readback,
            readback_data,
            bytes,
        })
    }

    fn check_range(offset: u64, bytes: u64, capacity: u64) -> Result<()> {
        ensure!(
            bytes != 0 && offset.checked_add(bytes).is_some_and(|end| end <= capacity),
            "sparse transport byte range {offset:#x}+{bytes:#x} exceeds {capacity:#x}"
        );
        Ok(())
    }

    /// # Safety
    /// No submitted GPU command may be reading the staging slice being written.
    pub(crate) unsafe fn write_upload(&mut self, offset: u64, source: &[u8]) -> Result<()> {
        Self::check_range(offset, source.len() as u64, self.bytes)?;
        // SAFETY: checked bounds, valid upload mapping and no GPU access by contract.
        unsafe {
            std::ptr::copy_nonoverlapping(
                source.as_ptr(),
                self.upload_data.as_ptr().add(offset as usize),
                source.len(),
            )
        };
        Ok(())
    }

    /// # Safety
    /// An actual completed copy must have initialized every requested byte,
    /// and no GPU command may be writing the readback slice.
    pub(crate) unsafe fn readback_into(&self, offset: u64, target: &mut [u8]) -> Result<()> {
        Self::check_range(offset, target.len() as u64, self.bytes)?;
        // SAFETY: checked bounds and completed GPU writes by contract.
        unsafe {
            std::ptr::copy_nonoverlapping(
                self.readback_data.as_ptr().add(offset as usize),
                target.as_mut_ptr(),
                target.len(),
            )
        };
        Ok(())
    }

    /// # Safety
    /// Record on a compatible open list with `buffer` in COPY_DEST. Its range
    /// must be bound when the command executes. The upload slab uses COMMON to
    /// COPY_SOURCE promotion. Retain both resources through completion.
    pub(crate) unsafe fn record_upload(
        &self,
        list: &ID3D12GraphicsCommandList,
        buffer: &ID3D12Resource,
        buffer_offset: u64,
        staging_offset: u64,
        bytes: u64,
    ) -> Result<()> {
        Self::check_range(staging_offset, bytes, self.bytes)?;
        // SAFETY: caller supplies a live buffer and valid state/lifetime.
        unsafe {
            Self::check_range(buffer_offset, bytes, buffer.GetDesc().Width)?;
            list.CopyBufferRegion(buffer, buffer_offset, &self.upload, staging_offset, bytes);
        }
        Ok(())
    }

    /// # Safety
    /// Record on a compatible open list with `buffer` in COPY_SOURCE. Its range
    /// must be bound when the command executes. Retain both resources through
    /// completion, and keep all unordered GPU writes to staging disjoint.
    pub(crate) unsafe fn record_readback(
        &self,
        list: &ID3D12GraphicsCommandList,
        buffer: &ID3D12Resource,
        buffer_offset: u64,
        staging_offset: u64,
        bytes: u64,
    ) -> Result<()> {
        Self::check_range(staging_offset, bytes, self.bytes)?;
        // SAFETY: caller supplies a live buffer and valid state/lifetime.
        unsafe {
            Self::check_range(buffer_offset, bytes, buffer.GetDesc().Width)?;
            list.CopyBufferRegion(&self.readback, staging_offset, buffer, buffer_offset, bytes);
        }
        Ok(())
    }
}

impl Drop for SparseStaging {
    fn drop(&mut self) {
        let no_writes = D3D12_RANGE { Begin: 0, End: 0 };
        // SAFETY: these are the live mappings established by new. Callers
        // retain resources through every recorded use.
        unsafe {
            self.readback.Unmap(0, Some(&no_writes));
            self.upload.Unmap(0, None);
        }
    }
}

fn reserved(
    device: &ID3D12Device,
    tiles: u32,
    flags: D3D12_RESOURCE_FLAGS,
) -> Result<ID3D12Resource> {
    let desc = buffer_desc(tile_bytes(tiles)?, flags);
    let mut resource: Option<ID3D12Resource> = None;
    // SAFETY: a raw-buffer descriptor and a valid resource out pointer.
    unsafe {
        device.CreateReservedResource(&desc, D3D12_RESOURCE_STATE_COMMON, None, &mut resource)
    }?;
    resource.context("no reserved raw buffer returned")
}

pub(crate) fn alias_barrier(
    before: Option<&ID3D12Resource>,
    after: Option<&ID3D12Resource>,
) -> D3D12_RESOURCE_BARRIER {
    D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_ALIASING,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            Aliasing: ManuallyDrop::new(D3D12_RESOURCE_ALIASING_BARRIER {
                // SAFETY: these are borrowed COM pointers, never released by the barrier.
                pResourceBefore: before.map_or_else(
                    || ManuallyDrop::new(None),
                    |resource| unsafe { std::mem::transmute_copy(resource) },
                ),
                pResourceAfter: after.map_or_else(
                    || ManuallyDrop::new(None),
                    |resource| unsafe { std::mem::transmute_copy(resource) },
                ),
            }),
        },
    }
}

/// A cohort heap, a permanent one-to-one copy view, and reusable CPU staging.
/// All three use identical slot indices. A batch copies only the dense prefix
/// of slots in use; it never needs to copy through each title view separately.
pub(crate) struct SparseBatch {
    transfer: ID3D12Resource,
    heap: SparseTileHeap,
    staging: SparseStaging,
    queue: ID3D12CommandQueue,
    transfer_bound: bool,
    suffix_epoch: u32,
    suffix_slots: u32,
}

impl SparseBatch {
    pub(crate) fn new(
        device: &ID3D12Device,
        queue: &ID3D12CommandQueue,
        placement: SparsePlacement,
        capacity: u32,
    ) -> Result<Self> {
        let mut queue_device: Option<ID3D12Device> = None;
        // SAFETY: live queue, and the output slot matches the requested interface.
        unsafe {
            ensure!(
                queue.GetDesc().Type == D3D12_COMMAND_LIST_TYPE_DIRECT,
                "sparse batch requires a direct mapping queue"
            );
            queue.GetDevice(&mut queue_device)?;
        }
        ensure!(
            queue_device.as_ref() == Some(device),
            "sparse batch queue device mismatch"
        );
        let mut options = D3D12_FEATURE_DATA_D3D12_OPTIONS3::default();
        // SAFETY: `options` has this feature query's exact layout and size.
        unsafe {
            device.CheckFeatureSupport(
                D3D12_FEATURE_D3D12_OPTIONS3,
                (&raw mut options).cast(),
                size_of_val(&options) as u32,
            )?;
        }
        ensure!(
            options.WriteBufferImmediateSupportFlags.0 & D3D12_COMMAND_LIST_SUPPORT_FLAG_DIRECT.0
                != 0,
            "sparse suffix literal marker unsupported on the mapping queue"
        );
        let heap = SparseTileHeap::new(device, placement, capacity)?;
        let transfer = reserved(device, capacity, D3D12_RESOURCE_FLAG_NONE)
            .context("create sparse batch transfer view")?;
        let staging = SparseStaging::with_trailer(device, capacity, size_of::<u32>() as u64)?;
        Ok(Self {
            transfer,
            heap,
            staging,
            queue: queue.clone(),
            transfer_bound: false,
            suffix_epoch: 0,
            suffix_slots: 0,
        })
    }

    pub(crate) fn heap(&self) -> &ID3D12Heap {
        &self.heap.heap
    }

    /// Validates every view before queuing any updates, including the permanent
    /// transfer-view bind on the first successful call. Returns `Ok(false)`
    /// without changing mappings if one of the supplied points is still live.
    ///
    /// # Safety
    /// Provide reserved buffers on this device and serialize mapping updates
    /// with submissions. The points must cover all outstanding uses of the
    /// affected coordinates and heap slots, on every participating queue. Keep
    /// the resources and old/new heaps alive through the update and their uses.
    /// Consumers must follow the update on this queue or wait on its signal.
    pub(crate) unsafe fn map_many(
        &mut self,
        queue: &ID3D12CommandQueue,
        bindings: &[TileBinding<'_>],
        last_uses: &[FencePoint<'_>],
    ) -> Result<bool> {
        ensure!(queue == &self.queue, "sparse batch mapping queue mismatch");
        ensure!(
            !bindings.is_empty(),
            "no title views to bind in sparse batch"
        );
        if self.transfer_bound {
            // SAFETY: the caller orders the use of every affected coordinate and slot.
            return unsafe { self.heap.map_many(queue, bindings, last_uses) };
        }

        let transfer_run = [TileRun {
            resource_tile: 0,
            heap_tile: 0,
            tiles: self.heap.tiles,
        }];
        let mut all = Vec::with_capacity(bindings.len() + 1);
        all.push(TileBinding {
            buffer: &self.transfer,
            runs: &transfer_run,
        });
        all.extend_from_slice(bindings);
        // SAFETY: the transfer view is new; the caller orders every other use.
        self.transfer_bound = unsafe { self.heap.map_many(queue, &all, last_uses) }?;
        Ok(self.transfer_bound)
    }

    fn slot_offset(&self, slot: u32, bytes: usize) -> Result<u64> {
        ensure!(
            slot < self.heap.tiles,
            "sparse staging slot out of range: {slot}"
        );
        ensure!(
            bytes == PHYSICAL_PAGE_BYTES,
            "sparse staging requires a full tile per slot"
        );
        Ok(u64::from(slot) * TILE_BYTES)
    }

    /// # Safety
    /// No submitted command may still read this upload slot.
    pub(crate) unsafe fn write_upload_slot(&mut self, slot: u32, bytes: &[u8]) -> Result<()> {
        let offset = self.slot_offset(slot, bytes.len())?;
        // SAFETY: the caller ensures this upload slot has no in-flight readers.
        unsafe { self.staging.write_upload(offset, bytes) }
    }

    /// Poisons the previous completion marker and sets the next suffix's
    /// exact extent and literal marker. A queue signal alone cannot tell
    /// whether a void ExecuteCommandLists call actually enqueued that list.
    ///
    /// # Safety
    /// Every previous use of the staging resources has retired.
    pub(crate) unsafe fn arm_suffix(&mut self, slots: u32) -> Result<()> {
        self.active_bytes(slots)?;
        self.suffix_epoch = self
            .suffix_epoch
            .checked_add(1)
            .context("sparse suffix epoch exhausted")?;
        self.suffix_slots = slots;
        let trailer = self.staging.bytes as usize;
        // SAFETY: this batch reserved a u32 trailer after the page-aligned
        // payload in the mapped readback buffer. No GPU can access it.
        unsafe {
            self.staging
                .readback_data
                .as_ptr()
                .add(trailer)
                .cast::<u32>()
                .write_volatile(0);
        }
        Ok(())
    }

    /// # Safety
    /// The queue point for this suffix has completed, regardless of whether
    /// the device accepted the suffix. No GPU may write during the CPU copy.
    pub(crate) unsafe fn readback_slot(&self, slot: u32, target: &mut [u8]) -> Result<()> {
        ensure!(
            slot < self.suffix_slots,
            "sparse readback slot outside active suffix"
        );
        let offset = self.slot_offset(slot, target.len())?;
        // SAFETY: the queue point has completed and this aligned trailer is
        // part of the live mapping, not a view into the payload.
        let marker = unsafe {
            self.staging
                .readback_data
                .as_ptr()
                .add(self.staging.bytes as usize)
                .cast::<u32>()
                .read_volatile()
        };
        ensure!(
            self.suffix_epoch != 0 && marker == self.suffix_epoch,
            "sparse suffix did not publish the expected epoch"
        );
        // SAFETY: the caller supplies a completed readback and excludes GPU writers.
        unsafe { self.staging.readback_into(offset, target) }
    }

    fn active_bytes(&self, slots: u32) -> Result<u64> {
        ensure!(
            slots <= self.heap.tiles,
            "sparse batch exceeds its staging capacity"
        );
        tile_bytes(slots)
    }

    /// Records one upload from slot zero through `slots - 1`. The aliasing
    /// barrier after it publishes the copy to all root and shifted views.
    ///
    /// # Safety
    /// Record on an open direct list on this device. Submit after `map_many`
    /// and the CPU uploads, then run the title work and suffix in GPU order.
    /// The transfer view must enter in COMMON. Retain this batch and keep all
    /// participating mappings and staging bytes valid through completion.
    pub(crate) unsafe fn record_prefix(
        &self,
        list: &ID3D12GraphicsCommandList,
        slots: u32,
    ) -> Result<()> {
        let bytes = self.active_bytes(slots)?;
        const COMMON: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_COMMON;
        const DEST: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_COPY_DEST;
        let view = &self.transfer;
        // SAFETY: live resources in the appropriate states, as required above.
        unsafe {
            list.ResourceBarrier(&[
                alias_barrier(None, Some(view)),
                crate::host::transition(view, COMMON, DEST),
            ]);
            self.staging.record_upload(list, view, 0, 0, bytes)?;
            list.ResourceBarrier(&[
                crate::host::transition(view, DEST, COMMON),
                alias_barrier(Some(view), None),
            ]);
        }
        Ok(())
    }

    /// Records one readback of the same dense range after the ordered title
    /// work. Only this transfer view's resource state is changed.
    ///
    /// # Safety
    /// Record on an open direct list on this device. The prefix and all title
    /// users must precede this list in GPU order. The transfer view must enter
    /// in COMMON. Retain the batch and mappings through completion, and fence
    /// this work before CPU readback or reuse of these staging slots.
    pub(crate) unsafe fn record_suffix(&self, list: &ID3D12GraphicsCommandList) -> Result<()> {
        ensure!(self.suffix_epoch != 0, "sparse suffix not armed");
        let bytes = self.active_bytes(self.suffix_slots)?;
        let list2: ID3D12GraphicsCommandList2 = list
            .cast()
            .context("sparse suffix marker command unavailable")?;
        // SAFETY: a live buffer with an aligned trailer after its payload.
        let marker_address = unsafe { self.staging.readback.GetGPUVirtualAddress() };
        ensure!(
            marker_address != 0,
            "sparse suffix readback has no GPU address"
        );
        let marker = D3D12_WRITEBUFFERIMMEDIATE_PARAMETER {
            Dest: marker_address + self.staging.bytes,
            Value: self.suffix_epoch,
        };
        const COMMON: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_COMMON;
        const SOURCE: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_COPY_SOURCE;
        let view = &self.transfer;
        // SAFETY: the alias barrier orders title writes before this view's readback.
        unsafe {
            list.ResourceBarrier(&[
                alias_barrier(None, Some(view)),
                crate::host::transition(view, COMMON, SOURCE),
            ]);
            self.staging.record_readback(list, view, 0, 0, bytes)?;
            list.ResourceBarrier(&[crate::host::transition(view, SOURCE, COMMON)]);
            // A literal in the recorded list: replaying an old list cannot
            // certify new bytes by reading a mutable upload marker.
            list2.WriteBufferImmediate(1, &raw const marker, None);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backing::eager::EagerPage;
    use crate::backing::{PhysicalPageAccess, PhysicalPageBacking, PhysicalPageIdentity};
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};
    use windows::Win32::Graphics::Direct3D::{Fxc::D3DCompile, ID3DBlob};
    use windows::core::{GUID, HRESULT, Interface};
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Memory::{
        CreateFileMappingW, FILE_MAP_WRITE, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFileEx,
        PAGE_READWRITE, SEC_COMMIT, UnmapViewOfFile,
    };

    // Test-only, pinned vkd3d-proton ID3D12DXVKInteropDevice3 ABI. Inspect
    // actual allocation flags rather than assuming GetDesc proves placement.
    #[repr(C)]
    struct InteropVtbl {
        before_release: [usize; 2],
        release: unsafe extern "system" fn(*mut c_void) -> u32,
        before_handles: [usize; 4],
        get_handles:
            unsafe extern "system" fn(*mut c_void, *mut u64, *mut u64, *mut u64) -> HRESULT,
        before_heap_info: [usize; 12],
        get_heap_info: unsafe extern "system" fn(
            *mut c_void,
            *mut c_void,
            *mut u64,
            *mut u64,
            *mut u32,
        ) -> HRESULT,
    }

    #[repr(C)]
    struct MemoryType {
        flags: u32,
        heap_index: u32,
    }

    #[repr(C)]
    struct MemoryHeap {
        size: u64,
        flags: u32,
    }

    #[repr(C)]
    struct MemoryProperties {
        type_count: u32,
        types: [MemoryType; 32],
        heap_count: u32,
        heaps: [MemoryHeap; 16],
    }

    fn check_vulkan_placement(
        device: &ID3D12Device,
        heap: &ID3D12Heap,
        placement: SparsePlacement,
    ) -> Result<()> {
        use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};

        const IID: GUID = GUID::from_u128(0x22a70184_a6a4_4c24_bf97_7d6df9f12d8a);
        const DEVICE_LOCAL: u32 = 1;
        const HOST_VISIBLE: u32 = 2;
        const HOST_COHERENT: u32 = 4;
        const HOST_CACHED: u32 = 8;

        let mut interop = std::ptr::null_mut();
        // SAFETY: COM query uses the pinned vkd3d IID and a valid out pointer.
        unsafe { device.query(&IID, &mut interop).ok() }
            .context("fixture requires vkd3d-proton interop3")?;
        ensure!(!interop.is_null(), "interop3 returned a null interface");
        let mut instance = 0;
        let mut physical = 0;
        let mut logical = 0;
        let mut memory = 0;
        let mut heap_offset = 0;
        let mut memory_type = u32::MAX;
        // SAFETY: matching IID gives this vtable on the pinned vkd3d; all out
        // pointers are valid. Return its acquired COM reference in both cases.
        let info = unsafe {
            let vtable = &**interop.cast::<*const InteropVtbl>();
            let info = (vtable.get_handles)(interop, &mut instance, &mut physical, &mut logical)
                .ok()
                .and_then(|()| {
                    (vtable.get_heap_info)(
                        interop,
                        heap.as_raw(),
                        &mut memory,
                        &mut heap_offset,
                        &mut memory_type,
                    )
                    .ok()
                });
            (vtable.release)(interop);
            info
        };
        info.context("query actual sparse VkDeviceMemory")?;
        ensure!(
            physical != 0 && memory != 0,
            "sparse heap is missing Vulkan backing"
        );

        type Query = unsafe extern "system" fn(u64, *mut MemoryProperties);
        // SAFETY: the Vulkan loader is already live on the fixture's device;
        // the queried core function has the Vulkan ABI represented by Query.
        let query: Query = unsafe {
            let mut loader = GetModuleHandleA(c"winevulkan.dll".as_ptr().cast());
            if loader.is_null() {
                loader = GetModuleHandleA(c"vulkan-1.dll".as_ptr().cast());
            }
            ensure!(!loader.is_null(), "fixture has no loaded Vulkan loader");
            let proc = GetProcAddress(
                loader,
                c"vkGetPhysicalDeviceMemoryProperties".as_ptr().cast(),
            )
            .context("missing vkGetPhysicalDeviceMemoryProperties")?;
            std::mem::transmute(proc)
        };
        // SAFETY: the C layout contains only integer fields, all valid at zero.
        let mut properties: MemoryProperties = unsafe { std::mem::zeroed() };
        // SAFETY: the interop physical device is live and the output has the Vulkan layout.
        unsafe { query(physical, &mut properties) };
        ensure!(
            memory_type < properties.type_count,
            "invalid Vulkan memory type {memory_type}"
        );
        let ty = properties
            .types
            .get(memory_type as usize)
            .context("Vulkan memory type outside fixed array")?;
        ensure!(
            ty.heap_index < properties.heap_count,
            "invalid Vulkan heap index {}",
            ty.heap_index
        );
        let heap = properties
            .heaps
            .get(ty.heap_index as usize)
            .context("Vulkan heap outside fixed array")?;
        let flags = ty.flags;
        let local_heap = heap.flags & DEVICE_LOCAL != 0;
        println!(
            "{placement:?}: VkDeviceMemory={memory:#x}, offset={heap_offset:#x}, type={memory_type}, flags={flags:#x}, heap={}, local={local_heap}",
            ty.heap_index
        );
        match placement {
            SparsePlacement::Local => ensure!(
                local_heap && flags & (DEVICE_LOCAL | HOST_VISIBLE) == DEVICE_LOCAL,
                "DEFAULT sparse heap did not select non-host-visible device-local memory"
            ),
            SparsePlacement::L0 => ensure!(
                !local_heap
                    && flags & (DEVICE_LOCAL | HOST_VISIBLE | HOST_COHERENT | HOST_CACHED)
                        == HOST_VISIBLE | HOST_COHERENT | HOST_CACHED,
                "CUSTOM L0 sparse heap did not select cached coherent nonlocal host memory"
            ),
        }
        Ok(())
    }

    struct Commands {
        _allocator: ID3D12CommandAllocator,
        list: ID3D12CommandList,
    }

    fn record(
        device: &ID3D12Device,
        f: impl FnOnce(&ID3D12GraphicsCommandList) -> Result<()>,
    ) -> Result<Commands> {
        // SAFETY: the allocator and command list both have direct queue type.
        let (allocator, list) = unsafe {
            let allocator: ID3D12CommandAllocator =
                device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)?;
            let list: ID3D12GraphicsCommandList =
                device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None)?;
            (allocator, list)
        };
        f(&list)?;
        // SAFETY: recording is complete and the allocator remains live.
        unsafe { list.Close() }?;
        Ok(Commands {
            _allocator: allocator,
            list: list.cast()?,
        })
    }

    fn transition(
        list: &ID3D12GraphicsCommandList,
        buffer: &ID3D12Resource,
        before: D3D12_RESOURCE_STATES,
        after: D3D12_RESOURCE_STATES,
    ) {
        // SAFETY: the fixture controls buffer state at each list boundary.
        unsafe { list.ResourceBarrier(&[crate::host::transition(buffer, before, after)]) };
    }

    fn alias(list: &ID3D12GraphicsCommandList, before: &ID3D12Resource, after: &ID3D12Resource) {
        // SAFETY: barrier members borrow live resources without releasing them.
        unsafe { list.ResourceBarrier(&[alias_barrier(Some(before), Some(after))]) };
    }

    fn invert_shader(device: &ID3D12Device) -> Result<(ID3D12RootSignature, ID3D12PipelineState)> {
        const SHADER: &str = r#"
RWByteAddressBuffer bytes : register(u0);
[RootSignature("UAV(u0)")]
[numthreads(64, 1, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    uint offset = id.x * 4u;
    bytes.Store(offset, ~bytes.Load(offset));
}
"#;
        let mut blob: Option<ID3DBlob> = None;
        // SAFETY: static source and valid compiler output pointer.
        unsafe {
            D3DCompile(
                SHADER.as_ptr().cast(),
                SHADER.len(),
                windows::core::s!("sparse_batch"),
                None,
                None,
                windows::core::s!("main"),
                windows::core::s!("cs_5_1"),
                0,
                0,
                &mut blob,
                None,
            )?;
        }
        let blob = blob.context("no bytecode for sparse batch test shader")?;
        // SAFETY: the blob owns both the shader and its embedded root signature.
        let (root, pso) = unsafe {
            let code =
                std::slice::from_raw_parts(blob.GetBufferPointer().cast(), blob.GetBufferSize());
            let root: ID3D12RootSignature = device.CreateRootSignature(0, code)?;
            let pso: ID3D12PipelineState =
                device.CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::transmute_copy(&root),
                    CS: D3D12_SHADER_BYTECODE {
                        pShaderBytecode: code.as_ptr().cast(),
                        BytecodeLength: code.len(),
                    },
                    ..Default::default()
                })?;
            (root, pso)
        };
        Ok((root, pso))
    }

    fn wait(point: FencePoint<'_>) -> Result<()> {
        let deadline = Instant::now() + Duration::from_secs(15);
        while !point.completed()? {
            ensure!(
                Instant::now() < deadline,
                "timed out at sparse fixture fence {}",
                point.value
            );
            std::thread::sleep(Duration::from_millis(1));
        }
        Ok(())
    }

    // This test runs in its own process. If retirement cannot be established,
    // don't unwind through submitted allocators or enter an unbounded queue
    // destructor with its dependencies already released. The outer timeout
    // remains necessary for calls that never return to the fixture.
    struct PendingFixture(bool);

    impl Drop for PendingFixture {
        fn drop(&mut self) {
            if self.0 {
                eprintln!(
                    "sparse fixture did not establish retirement; aborting the isolated process"
                );
                std::process::abort();
            }
        }
    }

    struct FixtureSection(HANDLE);

    impl FixtureSection {
        fn committed(bytes: u32) -> Result<Self> {
            // SAFETY: INVALID_HANDLE_VALUE selects an unnamed pagefile-backed section.
            let handle = unsafe {
                CreateFileMappingW(
                    INVALID_HANDLE_VALUE,
                    std::ptr::null(),
                    PAGE_READWRITE | SEC_COMMIT,
                    0,
                    bytes,
                    std::ptr::null(),
                )
            };
            if handle.is_null() {
                return Err(std::io::Error::last_os_error())
                    .context("create committed fixture section");
            }
            Ok(Self(handle))
        }
    }

    impl Drop for FixtureSection {
        fn drop(&mut self) {
            // SAFETY: this is the owned section handle, independent of live views.
            let _ = unsafe { CloseHandle(self.0) };
        }
    }

    struct SectionView {
        address: *mut u8,
        bytes: usize,
    }

    // SAFETY: a Win32 view stays mapped when moved to another thread and has a
    // single owner. FixtureOwner serializes access to its retained view.
    unsafe impl Send for SectionView {}

    impl SectionView {
        fn map(
            section: &FixtureSection,
            offset: u32,
            bytes: usize,
            exact: Option<*mut u8>,
        ) -> Result<Self> {
            // SAFETY: the section is live, its offsets are allocation-granularity
            // aligned, and Win32 refuses a fixed view when the address is occupied.
            let address = unsafe {
                MapViewOfFileEx(
                    section.0,
                    FILE_MAP_WRITE,
                    0,
                    offset,
                    bytes,
                    exact.map_or(std::ptr::null(), |pointer| pointer.cast_const().cast()),
                )
                .Value
                .cast::<u8>()
            };
            if address.is_null() {
                return Err(std::io::Error::last_os_error()).with_context(|| {
                    format!("map fixture section offset={offset:#x} bytes={bytes:#x} at {exact:?}")
                });
            }
            let view = Self { address, bytes };
            ensure!(
                exact.is_none_or(|expected| address == expected),
                "fixture map did not retain the exact guest address"
            );
            Ok(view)
        }

        fn unmap(&mut self) -> Result<()> {
            if !self.address.is_null() {
                // SAFETY: this is the base of this view and has not yet been unmapped.
                if unsafe {
                    UnmapViewOfFile(MEMORY_MAPPED_VIEW_ADDRESS {
                        Value: self.address.cast(),
                    })
                } == 0
                {
                    return Err(std::io::Error::last_os_error()).context("unmap fixture section");
                }
                self.address = std::ptr::null_mut();
            }
            Ok(())
        }

        fn write(&mut self, offset: usize, bytes: &[u8]) {
            assert!(
                !self.address.is_null()
                    && offset <= self.bytes
                    && bytes.len() <= self.bytes - offset
            );
            // SAFETY: verified bounds and the caller supplies independent CPU
            // data. Fixture aliases are used synchronously, with no Rust slices
            // borrowing the shared backing across an access.
            unsafe {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), self.address.add(offset), bytes.len())
            };
        }

        fn snapshot(&self) -> Vec<u8> {
            assert!(!self.address.is_null());
            let mut bytes = vec![0; self.bytes];
            // SAFETY: this is a live committed view; the destination is independent.
            unsafe { std::ptr::copy_nonoverlapping(self.address, bytes.as_mut_ptr(), self.bytes) };
            bytes
        }
    }

    impl Drop for SectionView {
        fn drop(&mut self) {
            let _ = self.unmap();
        }
    }

    /// Retains an independent one-page view of the original Win32 section.
    struct FixtureOwner {
        id: PhysicalPageIdentity,
        view: Mutex<SectionView>,
        generation: AtomicU64,
    }

    impl FixtureOwner {
        fn capture(section: &FixtureSection, offset: u32) -> Result<Arc<Self>> {
            static NEXT_SECTION: AtomicU64 = AtomicU64::new(1);
            let view = SectionView::map(section, offset, PHYSICAL_PAGE_BYTES, None)?;
            Ok(Arc::new(Self {
                id: PhysicalPageIdentity {
                    section: NEXT_SECTION.fetch_add(1, Ordering::Relaxed),
                    index: offset as usize / PHYSICAL_PAGE_BYTES,
                },
                view: Mutex::new(view),
                generation: AtomicU64::new(0),
            }))
        }
    }

    struct PublishWrite<'a>(&'a AtomicU64);

    impl Drop for PublishWrite<'_> {
        fn drop(&mut self) {
            self.0.fetch_add(1, Ordering::Release);
        }
    }

    // SAFETY: each captured section has a unique ID and the view retains its
    // committed bytes independent of the guest address or handle. Access uses
    // a short lock and publishes on unwind too. Fixture aliases are views of
    // the same section and have no separate software cache to invalidate.
    unsafe impl PhysicalPageBacking for FixtureOwner {
        fn identity(&self) -> PhysicalPageIdentity {
            self.id
        }

        unsafe fn access(&self, mode: PhysicalPageAccess, access: &mut dyn FnMut(*mut u8)) -> bool {
            let view = self
                .view
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            let _publish =
                (mode == PhysicalPageAccess::ReadWrite).then(|| PublishWrite(&self.generation));
            access(view.address);
            true
        }
    }

    fn exercise(placement: SparsePlacement) -> Result<()> {
        const PAGES: u32 = 4;
        const PATCH_AT: u64 = 7 * 4096;
        const PATCH_BYTES: u64 = 4096;
        const PATCH_SOURCE: u64 = 2 * TILE_BYTES + PATCH_AT;
        const PATCH_B_AT: u64 = PATCH_AT + PATCH_BYTES;
        const CPU_VIEW_BYTES: usize = 3 * PHYSICAL_PAGE_BYTES;
        const OWNER_OFFSET: usize = PHYSICAL_PAGE_BYTES;
        const COMMON: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_COMMON;
        const DEST: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_COPY_DEST;
        const SOURCE: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_COPY_SOURCE;
        const UAV: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;

        let host = crate::host::host().context("no hardware D3D12 host")?;
        let device = &host.device;
        let mut options = D3D12_FEATURE_DATA_D3D12_OPTIONS::default();
        // SAFETY: the probe struct and its size match the feature identifier.
        unsafe {
            device.CheckFeatureSupport(
                D3D12_FEATURE_D3D12_OPTIONS,
                (&raw mut options).cast(),
                size_of::<D3D12_FEATURE_DATA_D3D12_OPTIONS>() as u32,
            )
        }?;
        ensure!(
            options.TiledResourcesTier != D3D12_TILED_RESOURCES_TIER_NOT_SUPPORTED,
            "D3D12 tiled resources unavailable"
        );

        let queue_desc = D3D12_COMMAND_QUEUE_DESC {
            Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
            ..Default::default()
        };
        // SAFETY: standard two direct queues and independent timeline fences.
        let (producer, consumer, producer_done, consumer_done, gate) = unsafe {
            let producer: ID3D12CommandQueue = device.CreateCommandQueue(&queue_desc)?;
            let consumer: ID3D12CommandQueue = device.CreateCommandQueue(&queue_desc)?;
            let producer_done: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
            let consumer_done: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
            let gate: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?;
            (producer, consumer, producer_done, consumer_done, gate)
        };
        ensure!(
            producer.as_raw() != consumer.as_raw(),
            "fixture expected distinct D3D12 queues"
        );
        let mut batch = SparseBatch::new(device, &producer, placement, PAGES)?;
        check_vulkan_placement(device, batch.heap(), placement)?;
        let uav = D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS;
        let root_a = reserved(device, 3, uav)?;
        let shift_a = reserved(device, 2, uav)?;
        let root_b = reserved(device, 4, uav)?;
        let shift_b = reserved(device, 5, uav)?;
        let mut probe = SparseStaging::new(device, 6)?;
        let (signature, invert) = invert_shader(device)?;

        // A's tile zero also appears in B, as happens when two guest GPU
        // regions reach the same physical owner. Each root has other slots.
        let initial = [
            TileBinding {
                buffer: &root_a,
                runs: &[TileRun {
                    resource_tile: 0,
                    heap_tile: 0,
                    tiles: 2,
                }],
            },
            TileBinding {
                buffer: &shift_a,
                runs: &[TileRun {
                    resource_tile: 1,
                    heap_tile: 0,
                    tiles: 1,
                }],
            },
            TileBinding {
                buffer: &root_b,
                runs: &[
                    TileRun {
                        resource_tile: 1,
                        heap_tile: 3,
                        tiles: 1,
                    },
                    TileRun {
                        resource_tile: 3,
                        heap_tile: 0,
                        tiles: 1,
                    },
                ],
            },
            TileBinding {
                buffer: &shift_b,
                runs: &[
                    TileRun {
                        resource_tile: 2,
                        heap_tile: 3,
                        tiles: 1,
                    },
                    TileRun {
                        resource_tile: 4,
                        heap_tile: 0,
                        tiles: 1,
                    },
                ],
            },
        ];
        let replacement_runs = [0, 1, 3, 4, 0].map(|resource_tile| {
            [TileRun {
                resource_tile,
                heap_tile: 2,
                tiles: 1,
            }]
        });
        let replacement_root_a = [
            replacement_runs[0][0],
            TileRun {
                resource_tile: 2,
                heap_tile: 2,
                tiles: 1,
            },
        ];
        let mut rebind = [&shift_a, &root_b, &shift_b]
            .into_iter()
            .zip(&replacement_runs[1..4])
            .map(|(buffer, runs)| TileBinding { buffer, runs })
            .collect::<Vec<_>>();
        rebind.push(TileBinding {
            buffer: &root_a,
            runs: &replacement_root_a,
        });

        let mut expected: Vec<u8> = (0..PAGES as usize * PHYSICAL_PAGE_BYTES)
            .map(|i| (i.wrapping_mul(73) ^ (i >> 6) ^ ((i / PHYSICAL_PAGE_BYTES) * 91)) as u8)
            .collect();
        // Both guest sections have independent pages immediately before and
        // after the target page. They are not imported into the GPU heap.
        let section_a = FixtureSection::committed(CPU_VIEW_BYTES as u32)?;
        let section_b = FixtureSection::committed(CPU_VIEW_BYTES as u32)?;
        let mut expect_a = vec![0x2a; CPU_VIEW_BYTES];
        expect_a[OWNER_OFFSET..2 * OWNER_OFFSET].copy_from_slice(&expected[..PHYSICAL_PAGE_BYTES]);
        expect_a[2 * OWNER_OFFSET..].fill(0x4b);
        let mut expect_b = vec![0x37; CPU_VIEW_BYTES];
        expect_b[OWNER_OFFSET..2 * OWNER_OFFSET].fill(0x71);
        expect_b[2 * OWNER_OFFSET..].fill(0x9d);
        let mut guest = SectionView::map(&section_a, 0, CPU_VIEW_BYTES, None)?;
        guest.write(0, &expect_a);
        let guest_va = guest.address;
        let mut keep_a = SectionView::map(&section_a, 0, CPU_VIEW_BYTES, None)?;
        let mut keep_b = SectionView::map(&section_b, 0, CPU_VIEW_BYTES, None)?;
        keep_b.write(0, &expect_b);
        let owner = FixtureOwner::capture(&section_a, OWNER_OFFSET as u32)?;
        let old = Arc::downgrade(&owner);
        let eager = EagerPage::sample(owner)?;
        ensure!(
            eager.before() == &expected[..PHYSICAL_PAGE_BYTES],
            "owner view did not sample section A's guest bytes"
        );
        // SAFETY: the staging slab hasn't been submitted.
        unsafe {
            batch.arm_suffix(PAGES)?;
            batch.write_upload_slot(0, eager.before())?;
            for (slot, bytes) in expected
                .chunks_exact(PHYSICAL_PAGE_BYTES)
                .enumerate()
                .skip(1)
            {
                batch.write_upload_slot(slot as u32, bytes)?;
            }
        }
        // SAFETY: the full prefix is staged and will follow the initial bind.
        let prefix = record(device, |list| unsafe { batch.record_prefix(list, PAGES) })?;
        let produce = record(device, |list| {
            transition(list, &root_a, COMMON, DEST);
            transition(list, &root_b, COMMON, UAV);
            // SAFETY: A's write and B's read/modify/write are to disjoint slots.
            // B's root UAV points to the 4 KiB patch within its bound tile one.
            unsafe {
                batch
                    .staging
                    .record_upload(list, &root_a, PATCH_AT, PATCH_SOURCE, PATCH_BYTES)?;
                list.SetComputeRootSignature(&signature);
                list.SetPipelineState(&invert);
                list.SetComputeRootUnorderedAccessView(
                    0,
                    root_b.GetGPUVirtualAddress() + TILE_BYTES + PATCH_B_AT,
                );
                list.Dispatch((PATCH_BYTES / (64 * 4)) as u32, 1, 1);
            }
            transition(list, &root_a, DEST, COMMON);
            transition(list, &root_b, UAV, COMMON);
            Ok(())
        })?;
        let consume = record(device, |list| {
            alias(list, &root_a, &shift_a);
            alias(list, &root_a, &shift_b);
            alias(list, &root_b, &shift_b);
            transition(list, &shift_a, COMMON, SOURCE);
            transition(list, &shift_b, COMMON, SOURCE);
            // SAFETY: each expected shifted coordinate is bound by queue order;
            // the probe slots do not overlap with one another or the suffix.
            unsafe {
                probe.record_readback(list, &shift_a, TILE_BYTES, 0, TILE_BYTES)?;
                probe.record_readback(list, &shift_b, 2 * TILE_BYTES, TILE_BYTES, TILE_BYTES)?;
                probe.record_readback(
                    list,
                    &shift_b,
                    4 * TILE_BYTES,
                    2 * TILE_BYTES,
                    TILE_BYTES,
                )?;
            }
            transition(list, &shift_a, SOURCE, COMMON);
            transition(list, &shift_b, SOURCE, COMMON);
            Ok(())
        })?;
        // SAFETY: the consumer waits on the producer before reading the cohort.
        let suffix = record(device, |list| unsafe { batch.record_suffix(list) })?;
        let mut pending = PendingFixture(true);
        // SAFETY: all lists and mappings are live through the tracked points.
        unsafe {
            ensure!(
                batch.map_many(&producer, &initial, &[])?,
                "initial multi-root bind rejected"
            );
            producer.ExecuteCommandLists(&[Some(prefix.list.clone()), Some(produce.list.clone())]);
            producer.Signal(&producer_done, 1)?;
            consumer.Wait(&producer_done, 1)?;
            consumer.Wait(&gate, 1)?;
            consumer.ExecuteCommandLists(&[Some(consume.list.clone()), Some(suffix.list.clone())]);
            consumer.Signal(&consumer_done, 1)?;
        }
        let last_uses = [
            FencePoint {
                fence: &producer_done,
                value: 1,
            },
            FencePoint {
                fence: &consumer_done,
                value: 1,
            },
        ];
        wait(last_uses[0])?;
        ensure!(
            !last_uses[1].completed()?,
            "consumer finished before the guest remap"
        );
        let out_of_range = TileBinding {
            buffer: &shift_b,
            runs: &[TileRun {
                resource_tile: 5,
                heap_tile: 1,
                tiles: 1,
            }],
        };
        // SAFETY: both buffers and fences remain live. The invalid trailing
        // group must leave the valid leading rebind untouched as well.
        let invalid = unsafe { batch.map_many(&producer, &[rebind[0], out_of_range], &last_uses) };
        // SAFETY: both prior queue users are named; the gated consumer is still live.
        let early = unsafe { batch.map_many(&producer, &rebind, &last_uses) };
        // Replace the exact guest VA while the second queue cannot take its
        // readback. Keep A's existing alias and create another A alias after
        // the remap; distinguish each section through real guest stores.
        let remapped = (|| -> Result<_> {
            guest.unmap()?;
            let mut guest = SectionView::map(&section_b, 0, CPU_VIEW_BYTES, Some(guest_va))?;
            let late_a = SectionView::map(&section_a, 0, CPU_VIEW_BYTES, None)?;
            let cpu_neighbor = OWNER_OFFSET + PATCH_AT as usize - 1;
            expect_a[cpu_neighbor] ^= 0xff;
            keep_a.write(cpu_neighbor, &expect_a[cpu_neighbor..cpu_neighbor + 1]);
            let b_marker = OWNER_OFFSET + PATCH_AT as usize;
            expect_b[b_marker] ^= 0xff;
            guest.write(b_marker, &expect_b[b_marker..b_marker + 1]);
            ensure!(
                keep_a.snapshot() == expect_a && late_a.snapshot() == expect_a,
                "retained and late A guest aliases disagreed before landing"
            );
            ensure!(
                guest.snapshot() == expect_b && keep_b.snapshot() == expect_b,
                "exact replacement guest address did not alias only section B"
            );
            ensure!(
                !last_uses[1].completed()?,
                "consumer finished during the guest remap"
            );
            Ok((guest, late_a))
        })();
        // SAFETY: release only the independent fixture gate, never a queue completion fence.
        unsafe { gate.Signal(1) }?;
        wait(last_uses[1])?;
        pending.0 = false;
        ensure!(
            invalid.is_err(),
            "mapping batch accepted an out-of-range trailing group"
        );
        ensure!(
            !early?,
            "rebind accepted after producer completion with outstanding consumer"
        );
        let (mut guest, late_a) = remapped?;
        let patch = PATCH_AT as usize..(PATCH_AT + PATCH_BYTES) as usize;
        let patch_source_start = PATCH_SOURCE as usize;
        expected.copy_within(
            patch_source_start..patch_source_start + PATCH_BYTES as usize,
            patch.start,
        );
        let b_start = (3 * TILE_BYTES + PATCH_B_AT) as usize;
        for byte in &mut expected[b_start..b_start + PATCH_BYTES as usize] {
            *byte = !*byte;
        }
        let mut actual = vec![0; PHYSICAL_PAGE_BYTES];
        for (probe_slot, expected_slot) in [0, 3, 0].into_iter().enumerate() {
            // SAFETY: both queues retired, including the complete alias probe.
            unsafe { probe.readback_into(probe_slot as u64 * TILE_BYTES, &mut actual) }?;
            let at = expected_slot * PHYSICAL_PAGE_BYTES;
            ensure!(
                actual == expected[at..at + PHYSICAL_PAGE_BYTES],
                "root write -> shifted read lost or changed bytes in probe slot {probe_slot}"
            );
        }
        for (slot, bytes) in expected
            .chunks_exact(PHYSICAL_PAGE_BYTES)
            .enumerate()
            .skip(1)
        {
            // SAFETY: the consumer fence completed the full-slab readback.
            unsafe { batch.readback_slot(slot as u32, &mut actual) }?;
            ensure!(actual == bytes, "first batch corrupted slot {slot}");
        }
        // SAFETY: the consumer fence completed the full-page readback.
        unsafe { batch.readback_slot(0, &mut actual) }?;
        ensure!(
            actual == expected[..PHYSICAL_PAGE_BYTES],
            "root write -> alias read lost bytes or touched a neighbor"
        );
        let old = old
            .upgrade()
            .context("eager sample did not retain the original owner")?;
        let changed = eager.land(&actual, std::slice::from_ref(&patch))?;
        ensure!(
            changed == PATCH_BYTES as usize,
            "eager landing did not apply the staged 4 KiB patch"
        );
        expect_a[OWNER_OFFSET + patch.start..OWNER_OFFSET + patch.end]
            .copy_from_slice(&actual[patch]);
        ensure!(
            keep_a.snapshot() == expect_a && late_a.snapshot() == expect_a,
            "old section guest aliases lost GPU bytes, CPU bytes or a neighboring page"
        );
        ensure!(
            old.view.lock().unwrap().snapshot() == expect_a[OWNER_OFFSET..2 * OWNER_OFFSET],
            "retained owned view disagreed with section A's guest aliases"
        );
        ensure!(
            old.generation.load(Ordering::Acquire) == 1,
            "old owner did not publish exactly one write"
        );
        ensure!(
            guest.snapshot() == expect_b && keep_b.snapshot() == expect_b,
            "eager landing touched section B at the remapped guest address"
        );
        guest.unmap()?;
        let guest = SectionView::map(&section_a, 0, CPU_VIEW_BYTES, Some(guest_va))?;
        ensure!(
            guest.snapshot() == expect_a && keep_b.snapshot() == expect_b,
            "exact guest remap B -> A did not restore the landed bytes without touching B"
        );

        // Reuse both slabs after both fences. Move the complete slot-zero
        // route class to slot two and publish a late view at the new epoch.
        // Slot two also has a distinct tile coordinate in root A itself.
        let late = reserved(device, 1, uav)?;
        rebind.push(TileBinding {
            buffer: &late,
            runs: &replacement_runs[4],
        });
        let new_patch = vec![0xc5; PATCH_BYTES as usize];
        // SAFETY: all old users retired.
        unsafe {
            batch.arm_suffix(PAGES)?;
            for (slot, bytes) in expected.chunks_exact_mut(PHYSICAL_PAGE_BYTES).enumerate() {
                bytes[0] ^= 0xff;
                batch.write_upload_slot(slot as u32, bytes)?;
            }
            probe.write_upload(0, &new_patch)?;
        }
        // SAFETY: these lists surround the title work on the mapping queue.
        let prefix = record(device, |list| unsafe { batch.record_prefix(list, PAGES) })?;
        let suffix = record(device, |list| unsafe { batch.record_suffix(list) })?;
        let title = record(device, |list| {
            transition(list, &shift_a, COMMON, DEST);
            transition(list, &shift_b, COMMON, DEST);
            // SAFETY: the shifts write disjoint slots, including the rebound A coordinate.
            unsafe {
                probe.record_upload(list, &shift_a, TILE_BYTES + PATCH_AT, 0, PATCH_BYTES)?;
                probe.record_upload(list, &shift_b, 2 * TILE_BYTES + PATCH_B_AT, 0, PATCH_BYTES)?;
            }
            transition(list, &shift_a, DEST, COMMON);
            transition(list, &shift_b, DEST, COMMON);
            for (view, tile, probe_slot) in [
                (&late, 0, 0),
                (&root_a, 0, 1),
                (&root_a, 2, 2),
                (&root_b, 3, 3),
                (&shift_b, 4, 4),
                (&root_b, 1, 5),
            ] {
                alias(list, &shift_a, view);
                if view != &shift_b {
                    alias(list, &shift_b, view);
                }
                transition(list, view, COMMON, SOURCE);
                // SAFETY: all spans are bound and write disjoint probe slots.
                unsafe {
                    probe.record_readback(
                        list,
                        view,
                        tile * TILE_BYTES,
                        probe_slot * TILE_BYTES,
                        TILE_BYTES,
                    )
                }?;
                transition(list, view, SOURCE, COMMON);
            }
            Ok(())
        })?;
        let mut pending = PendingFixture(true);
        // SAFETY: all uses follow the mapping update on the same queue and
        // the one completion point covers the prefix, title and suffix.
        unsafe {
            ensure!(
                batch.map_many(&producer, &rebind, &last_uses)?,
                "completed two-queue rebind and late view not accepted"
            );
            producer.ExecuteCommandLists(&[
                Some(prefix.list.clone()),
                Some(title.list.clone()),
                Some(suffix.list.clone()),
            ]);
            producer.Signal(&producer_done, 2)?;
        }
        wait(FencePoint {
            fence: &producer_done,
            value: 2,
        })?;
        pending.0 = false;
        // SAFETY: live device after the fence retired.
        unsafe { device.GetDeviceRemovedReason()? };
        expected[patch_source_start..patch_source_start + PATCH_BYTES as usize]
            .copy_from_slice(&new_patch);
        expected[b_start..b_start + PATCH_BYTES as usize].copy_from_slice(&new_patch);
        for (slot, bytes) in expected.chunks_exact(PHYSICAL_PAGE_BYTES).enumerate() {
            // SAFETY: the suffix initialized every active slot under the completed fence.
            unsafe { batch.readback_slot(slot as u32, &mut actual) }?;
            ensure!(actual == bytes, "reused batch corrupted slot {slot}");
        }
        for (probe_slot, expected_slot) in [2, 2, 2, 2, 2, 3].into_iter().enumerate() {
            // SAFETY: the title list completed all late-view and root probes.
            unsafe { probe.readback_into(probe_slot as u64 * TILE_BYTES, &mut actual) }?;
            let at = expected_slot * PHYSICAL_PAGE_BYTES;
            ensure!(
                actual == expected[at..at + PHYSICAL_PAGE_BYTES],
                "shifted write -> root or late-view read corrupted probe slot {probe_slot}"
            );
        }
        // Replay the old list after arming a shorter flight. A nonzero but
        // old GPU-written epoch must not certify any of its bytes.
        // SAFETY: no GPU uses the staging buffers after the checked fence.
        unsafe { batch.arm_suffix(1)? };
        let short = record(device, |list| unsafe { batch.record_suffix(list) })?;
        let mut pending = PendingFixture(true);
        // SAFETY: the previously executed list is retired and still live.
        unsafe {
            producer.ExecuteCommandLists(&[Some(suffix.list.clone())]);
            producer.Signal(&producer_done, 3)?;
        }
        wait(FencePoint {
            fence: &producer_done,
            value: 3,
        })?;
        pending.0 = false;
        actual.fill(0x6f);
        // SAFETY: the replay has retired; the CPU can read the trailer.
        ensure!(unsafe { batch.readback_slot(0, &mut actual) }.is_err());
        ensure!(
            actual.iter().all(|&byte| byte == 0x6f),
            "old epoch escaped the suffix check"
        );
        pending.0 = true;
        // SAFETY: the short list follows the retired replay on the same queue.
        unsafe {
            producer.ExecuteCommandLists(&[Some(short.list.clone())]);
            producer.Signal(&producer_done, 4)?;
        }
        wait(FencePoint {
            fence: &producer_done,
            value: 4,
        })?;
        pending.0 = false;
        // SAFETY: only slot zero was initialized by the short suffix.
        unsafe { batch.readback_slot(0, &mut actual) }?;
        ensure!(actual == expected[..PHYSICAL_PAGE_BYTES]);
        actual.fill(0x6f);
        ensure!(unsafe { batch.readback_slot(1, &mut actual) }.is_err());
        ensure!(
            actual.iter().all(|&byte| byte == 0x6f),
            "inactive slot escaped the suffix check"
        );

        // The queue can reach a new signal even if no suffix list ran.
        // SAFETY: no staging users remain after the previous exact fence.
        unsafe {
            batch.arm_suffix(1)?;
            producer.Signal(&producer_done, 5)?;
        }
        wait(FencePoint {
            fence: &producer_done,
            value: 5,
        })?;
        // SAFETY: no suffix is in flight, so inspecting the trailer is safe.
        ensure!(unsafe { batch.readback_slot(0, &mut actual) }.is_err());
        ensure!(
            actual.iter().all(|&byte| byte == 0x6f),
            "stale payload escaped the suffix check"
        );
        Ok(())
    }

    #[test]
    #[ignore = "requires hardware sparse buffers and pinned vkd3d-proton placement evidence"]
    fn sparse_transport_l0_two_queues() {
        exercise(SparsePlacement::L0).unwrap();
    }

    #[test]
    #[ignore = "requires hardware sparse buffers and pinned vkd3d-proton placement evidence"]
    fn sparse_transport_default_two_queues() {
        exercise(SparsePlacement::Local).unwrap();
    }
}
