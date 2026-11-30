//! Explicit sparse-buffer tiles and staging for the synchronous eager cohort.
//!
//! This module transports bytes; it does not select a cohort, track guest aliases,
//! own content versions, or serialize access to a renderer queue.

use std::ptr::NonNull;

use anyhow::{Context, Result, ensure};
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;

use super::PHYSICAL_PAGE_BYTES;

const TILE_BYTES: u64 = PHYSICAL_PAGE_BYTES as u64;
const MAX_TILES: u32 = 256;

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

/// One contiguous, one-to-one mapping. Several resource views can bind the same
/// heap tiles by submitting their mappings separately.
#[derive(Clone, Copy)]
pub(crate) struct TileRun {
    pub(crate) resource_tile: u32,
    pub(crate) heap_tile: u32,
    pub(crate) tiles: u32,
}

/// A buffer-only heap with no placed or CPU-mapped payload view. Both arms use
/// identical staged copies; CUSTOM L0 may still be internally mapped by vkd3d.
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

    /// Queues one mapping update, or returns `Ok(false)` without changing it if
    /// any old use is still outstanding. A queued bind is not a completed bind:
    /// subsequent consumers need queue order or a signalled point from this queue.
    ///
    /// # Safety
    /// The buffer is a reserved raw buffer on the same device as this heap and
    /// queue. Serialize mapping changes with new submissions. `last_uses` must
    /// cover all old users of the target coordinates and any old use being
    /// invalidated at the heap offsets, including via other views or queues.
    /// Keep old/new heaps and resources alive through the mapping update and all
    /// relevant uses. Supply the appropriate alias/data barriers separately.
    pub(crate) unsafe fn bind(
        &self,
        queue: &ID3D12CommandQueue,
        buffer: &ID3D12Resource,
        runs: &[TileRun],
        last_uses: &[FencePoint<'_>],
    ) -> Result<bool> {
        ensure!(
            !runs.is_empty() && runs.len() <= self.tiles as usize,
            "invalid sparse tile run count"
        );
        // SAFETY: the caller supplies a live reserved buffer.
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
        for &point in last_uses {
            if !point.completed()? {
                return Ok(false);
            }
        }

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
        Ok(true)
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
        let bytes = tile_bytes(tiles)?;
        let desc = buffer_desc(bytes, D3D12_RESOURCE_FLAG_NONE);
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
                    &desc,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backing::eager::EagerPage;
    use crate::backing::{PhysicalPageAccess, PhysicalPageBacking, PhysicalPageIdentity};
    use std::ffi::c_void;
    use std::mem::ManuallyDrop;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};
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

    fn reserved(device: &ID3D12Device, tiles: u32) -> Result<ID3D12Resource> {
        let desc = buffer_desc(
            tile_bytes(tiles)?,
            D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
        );
        let mut resource: Option<ID3D12Resource> = None;
        // SAFETY: a raw-buffer descriptor and a valid resource out pointer.
        unsafe {
            device.CreateReservedResource(&desc, D3D12_RESOURCE_STATE_COMMON, None, &mut resource)
        }?;
        resource.context("no reserved raw buffer returned")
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

    fn alias_barrier(
        list: &ID3D12GraphicsCommandList,
        before: &ID3D12Resource,
        after: &ID3D12Resource,
    ) {
        // SAFETY: barrier members borrow live resources without releasing them.
        unsafe {
            list.ResourceBarrier(&[D3D12_RESOURCE_BARRIER {
                Type: D3D12_RESOURCE_BARRIER_TYPE_ALIASING,
                Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
                Anonymous: D3D12_RESOURCE_BARRIER_0 {
                    Aliasing: ManuallyDrop::new(D3D12_RESOURCE_ALIASING_BARRIER {
                        pResourceBefore: std::mem::transmute_copy(before),
                        pResourceAfter: std::mem::transmute_copy(after),
                    }),
                },
            }]);
        }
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
        const PAGES: u32 = 3;
        const PATCH_AT: u64 = 7 * 4096;
        const PATCH_BYTES: u64 = 4096;
        const PATCH_SOURCE: u64 = 2 * TILE_BYTES + PATCH_AT;
        const CPU_VIEW_BYTES: usize = 3 * PHYSICAL_PAGE_BYTES;
        const OWNER_OFFSET: usize = PHYSICAL_PAGE_BYTES;
        const COMMON: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_COMMON;
        const DEST: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_COPY_DEST;
        const SOURCE: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_COPY_SOURCE;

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

        let heap = SparseTileHeap::new(device, placement, PAGES)?;
        check_vulkan_placement(device, &heap.heap, placement)?;
        let root = reserved(device, PAGES)?;
        let alias = reserved(device, 2)?;
        let mut staging = SparseStaging::new(device, PAGES)?;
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
            staging.write_upload(0, eager.before())?;
            staging.write_upload(TILE_BYTES, &expected[PHYSICAL_PAGE_BYTES..])?;
        }
        let initialize = record(device, |list| {
            transition(list, &root, COMMON, DEST);
            // SAFETY: initialized staging and entire root bound by queue order.
            unsafe { staging.record_upload(list, &root, 0, 0, PAGES as u64 * TILE_BYTES) }?;
            transition(list, &root, DEST, COMMON);
            Ok(())
        })?;
        let produce = record(device, |list| {
            transition(list, &root, COMMON, DEST);
            // SAFETY: the root is bound and staging still contains the initial pattern.
            unsafe { staging.record_upload(list, &root, PATCH_AT, PATCH_SOURCE, PATCH_BYTES) }?;
            transition(list, &root, DEST, COMMON);
            Ok(())
        })?;
        let consume = record(device, |list| {
            alias_barrier(list, &root, &alias);
            transition(list, &alias, COMMON, SOURCE);
            // SAFETY: second alias tile is bound to root tile zero; offset zero is unbound.
            unsafe { staging.record_readback(list, &alias, TILE_BYTES, 0, TILE_BYTES) }?;
            transition(list, &alias, SOURCE, COMMON);
            Ok(())
        })?;
        let mut pending = PendingFixture(true);
        // SAFETY: all lists and mappings are live through the tracked points.
        unsafe {
            ensure!(
                heap.bind(
                    &producer,
                    &root,
                    &[TileRun {
                        resource_tile: 0,
                        heap_tile: 0,
                        tiles: PAGES,
                    }],
                    &[]
                )?,
                "initial root bind rejected"
            );
            ensure!(
                heap.bind(
                    &producer,
                    &alias,
                    &[TileRun {
                        resource_tile: 1,
                        heap_tile: 0,
                        tiles: 1,
                    }],
                    &[]
                )?,
                "initial alias bind rejected"
            );
            producer.ExecuteCommandLists(&[Some(initialize.list.clone())]);
            producer.ExecuteCommandLists(&[Some(produce.list.clone())]);
            producer.Signal(&producer_done, 1)?;
            consumer.Wait(&producer_done, 1)?;
            consumer.Wait(&gate, 1)?;
            consumer.ExecuteCommandLists(&[Some(consume.list.clone())]);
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
        let rebind = [TileRun {
            resource_tile: 1,
            heap_tile: 2,
            tiles: 1,
        }];
        // SAFETY: both prior queue users are named; the gated consumer is still live.
        let early = unsafe { heap.bind(&producer, &alias, &rebind, &last_uses) };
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
        ensure!(
            !early?,
            "rebind accepted after producer completion with outstanding consumer"
        );
        pending.0 = false;
        let (mut guest, late_a) = remapped?;
        let patch = PATCH_AT as usize..(PATCH_AT + PATCH_BYTES) as usize;
        let patch_source_start = PATCH_SOURCE as usize;
        expected.copy_within(
            patch_source_start..patch_source_start + PATCH_BYTES as usize,
            patch.start,
        );
        let mut actual = vec![0; PHYSICAL_PAGE_BYTES];
        // SAFETY: the consumer fence completed the full-page readback.
        unsafe { staging.readback_into(0, &mut actual) }?;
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

        // Reuse both staging slabs after both fences. Rebind the old alias to
        // tile two, write through it, then inspect the entire root (including
        // tile zero's previous value and the unrelated guard tile one).
        let new_patch = vec![0xc5; PATCH_BYTES as usize];
        // SAFETY: all old users retired.
        unsafe { staging.write_upload(0, &new_patch)? };
        let produce = record(device, |list| {
            alias_barrier(list, &root, &alias);
            transition(list, &alias, COMMON, DEST);
            // SAFETY: the alias maps replacement tile two by producer queue order.
            unsafe { staging.record_upload(list, &alias, TILE_BYTES + PATCH_AT, 0, PATCH_BYTES) }?;
            transition(list, &alias, DEST, COMMON);
            Ok(())
        })?;
        let consume = record(device, |list| {
            alias_barrier(list, &alias, &root);
            transition(list, &root, COMMON, SOURCE);
            // SAFETY: the root remains fully resident and readback slab is free.
            unsafe { staging.record_readback(list, &root, 0, 0, PAGES as u64 * TILE_BYTES) }?;
            transition(list, &root, SOURCE, COMMON);
            Ok(())
        })?;
        let mut pending = PendingFixture(true);
        // SAFETY: queue order covers the rebind and Wait orders alias writes before the read.
        unsafe {
            ensure!(
                heap.bind(&producer, &alias, &rebind, &last_uses)?,
                "completed two-queue rebind not accepted"
            );
            producer.ExecuteCommandLists(&[Some(produce.list.clone())]);
            producer.Signal(&producer_done, 2)?;
            consumer.Wait(&producer_done, 2)?;
            consumer.ExecuteCommandLists(&[Some(consume.list.clone())]);
            consumer.Signal(&consumer_done, 2)?;
        }
        wait(FencePoint {
            fence: &consumer_done,
            value: 2,
        })?;
        pending.0 = false;
        // SAFETY: the fence is complete, the entire readback is initialized, and the device is live.
        unsafe {
            device.GetDeviceRemovedReason()?;
            actual.resize(expected.len(), 0);
            staging.readback_into(0, &mut actual)?;
        }
        expected[patch_source_start..patch_source_start + PATCH_BYTES as usize]
            .copy_from_slice(&new_patch);
        ensure!(
            actual == expected,
            "rebound alias wrote the wrong slot, or a neighboring byte changed"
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
