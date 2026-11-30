//! The revised buffer-view ABI from vkd3d-proton 71cae091's vkd3d_d3d12.idl.
//! windows 0.62.2 predates these dimensions and OPTIONS22.

use std::mem::{offset_of, size_of};
use std::ptr::from_ref;

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT, DXGI_FORMAT_UNKNOWN};

const OPTIONS22: D3D12_FEATURE = D3D12_FEATURE(65);
const BUFFER_BYTE_OFFSET_SRV: D3D12_SRV_DIMENSION = D3D12_SRV_DIMENSION(12);
const BUFFER_BYTE_OFFSET_UAV: D3D12_UAV_DIMENSION = D3D12_UAV_DIMENSION(9);

#[repr(C)]
#[derive(Default)]
struct Options22 {
    shader_execution_reordering_actually_reorders: i32, // BOOL
    create_byte_offset_views_supported: i32,            // BOOL
    max_1d_dispatch_size: u32,
    max_1d_dispatch_mesh_size: u32,
}

#[repr(C)]
struct Srv {
    format: DXGI_FORMAT,
    dimension: D3D12_SRV_DIMENSION,
    component_mapping: u32,
    padding: u32,
    // The active member of the descriptor's union.
    offset: u64,
    size: u64,
    stride: u32,
    flags: D3D12_BUFFER_SRV_FLAGS,
}

#[repr(C)]
struct Uav {
    format: DXGI_FORMAT,
    dimension: D3D12_UAV_DIMENSION,
    // The active member of the descriptor's union.
    offset: u64,
    size: u64,
    stride: u32,
    padding: u32,
    counter_offset: u64,
    flags: D3D12_BUFFER_UAV_FLAGS,
    end_padding: u32,
}

const _: () = {
    assert!(size_of::<Options22>() == 16);
    assert!(offset_of!(Options22, create_byte_offset_views_supported) == 4);
    assert!(size_of::<Srv>() == 40);
    assert!(offset_of!(Srv, offset) == 16);
    assert!(offset_of!(Srv, size) == 24);
    assert!(offset_of!(Srv, stride) == 32);
    assert!(size_of::<Uav>() == 48);
    assert!(offset_of!(Uav, offset) == 8);
    assert!(offset_of!(Uav, size) == 16);
    assert!(offset_of!(Uav, stride) == 24);
    assert!(offset_of!(Uav, counter_offset) == 32);
    assert!(offset_of!(Uav, flags) == 40);
};

pub(super) fn supported(device: &ID3D12Device) -> bool {
    let mut options = Options22::default();
    // SAFETY: Options22 has the pinned feature query's layout and size.
    let hr = unsafe {
        device.CheckFeatureSupport(
            OPTIONS22,
            std::ptr::from_mut(&mut options).cast(),
            size_of::<Options22>() as u32,
        )
    };
    hr.is_ok() && options.create_byte_offset_views_supported != 0
}

pub(super) fn enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    // host() owns one immutable device for the lifetime of this process.
    *ON.get_or_init(|| {
        std::env::var_os("VICTORY_BYTE_OFFSET_VIEWS").is_some_and(|flag| flag == "1")
            && crate::host::host().is_some_and(|host| supported(&host.device))
    })
}

pub(super) struct Window {
    offset: u64,
    size: u64,
    stride: u32,
}

impl Window {
    /// An exact, nonempty structured view. Do not use size 0 (implicit tail)
    /// or the pinned implementation's unqualified >32-bit byte range.
    pub(super) fn new(offset: u64, count: u32, stride: u32, width: u64) -> Option<Self> {
        if count == 0
            || !(4..=D3D12_REQ_MULTI_ELEMENT_STRUCTURE_SIZE_IN_BYTES).contains(&stride)
            || !stride.is_multiple_of(4)
        {
            return None;
        }
        let alignment = 1u64 << stride.trailing_zeros().min(4);
        let size = u64::from(count) * u64::from(stride);
        if !offset.is_multiple_of(alignment)
            || size > u64::from(u32::MAX)
            || offset.checked_add(size)? > width
        {
            return None;
        }
        Some(Self {
            offset,
            size,
            stride,
        })
    }

    /// SAFETY: the live resource and slot belong to `device`, OPTIONS22 was
    /// checked on it, and this window was validated for this buffer's width.
    pub(super) unsafe fn create_srv(
        &self,
        device: &ID3D12Device,
        buffer: &ID3D12Resource,
        at: D3D12_CPU_DESCRIPTOR_HANDLE,
    ) {
        let desc = Srv {
            format: DXGI_FORMAT_UNKNOWN,
            dimension: BUFFER_BYTE_OFFSET_SRV,
            component_mapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            padding: 0,
            offset: self.offset,
            size: self.size,
            stride: self.stride,
            flags: D3D12_BUFFER_SRV_FLAG_NONE,
        };
        // SAFETY: the ordinary slot receives a pointer to the full revised
        // descriptor, which lives through the call. The old Rust type is
        // used only as a pointer type; the wrapper does not dereference it.
        unsafe { device.CreateShaderResourceView(buffer, Some(from_ref(&desc).cast()), at) };
    }

    /// SAFETY: as for create_srv, and the resource allows unordered access.
    pub(super) unsafe fn create_uav(
        &self,
        device: &ID3D12Device,
        buffer: &ID3D12Resource,
        at: D3D12_CPU_DESCRIPTOR_HANDLE,
    ) {
        let desc = Uav {
            format: DXGI_FORMAT_UNKNOWN,
            dimension: BUFFER_BYTE_OFFSET_UAV,
            offset: self.offset,
            size: self.size,
            stride: self.stride,
            padding: 0,
            counter_offset: 0,
            flags: D3D12_BUFFER_UAV_FLAG_NONE,
            end_padding: 0,
        };
        // SAFETY: as for create_srv. In particular the backing allocation
        // here is 48 bytes, not the 40 bytes of the older UAV descriptor.
        unsafe {
            device.CreateUnorderedAccessView(
                buffer,
                None::<&ID3D12Resource>,
                Some(from_ref(&desc).cast()),
                at,
            )
        };
    }
}
