//! Opt-in probe fill for skin with the non-RT stand-in.
//!
//! Adapted from BrayanOfficiel/VIctory-linux patch 27 (Linox-IDK/LNX-victory
//! 0f9a071), GPL-3.0-or-later. Unlike the donor's shared descriptor ring and
//! global frame dedup, descriptors live until their recording list resets and
//! dedup is list-local: recording order is not submission order in Boxon.

use super::*;
use crate::object::This;

pub(crate) const ATLAS: (u8, u32) = (0, 968);
pub(crate) const LAYERS: (u8, u32) = (1, 80);

pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_SKIN_FILL").is_some_and(|v| v == "1"))
}

pub(crate) fn named(container: &[u8]) -> bool {
    const NAME: &[u8] = b"MATERIAL_SHEEN_ANISOTROPY_SSS";
    container.windows(NAME.len()).any(|w| w == NAME)
}

fn layers(value: &str) -> Option<bool> {
    match value.trim() {
        "off" => None,
        "all" => Some(false),
        _ => Some(true),
    }
}

pub(crate) fn layer_mode() -> Option<bool> {
    static MODE: OnceLock<Option<bool>> = OnceLock::new();
    *MODE.get_or_init(|| layers(&std::env::var("VICTORY_SKIN_LAYERS").unwrap_or_default()))
}

/// Does not change the original RT path, material shaders or unrecognized
/// resources. Caller restores host bindings after true.
pub(crate) fn fill(list: &HostList, image: This, first_only: bool) -> bool {
    if !on() || !super::on() {
        return false;
    }
    let (level, constant) = match set() {
        Set::Off => return false,
        Set::Estimate(level) => (level, 0.0f32),
        Set::Constant(level) => (0.0, level),
    };
    if constant == 0.0 && !KEPT.load(AtomicOrdering::Relaxed) {
        return false;
    }
    let (Some(pass), Some(host), Some(copy)) = (pass(), host(), crate::resource::host_copy(image))
    else {
        return false;
    };
    let texture = &copy.texture;
    // SAFETY: host copy owns a live texture.
    let d = unsafe { texture.GetDesc() };
    let volume = d.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE3D;
    if d.Format.0 != 42
        || d.Flags.0 & D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS.0 == 0
        || !(volume || d.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D)
        || d.SampleDesc.Count != 1
    {
        return false;
    }
    let key = std::sync::Arc::as_ptr(&copy) as usize;
    if list.skin_filled(key) {
        return false;
    }
    // One immutable descriptor per fill, kept by the list, never an in-flight
    // slot overwritten by another worker or a fixed-size ring wrapping around.
    // SAFETY: a valid one-slot shader-visible heap description.
    let Ok(heap) = (unsafe {
        host.device
            .CreateDescriptorHeap::<ID3D12DescriptorHeap>(&D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                NumDescriptors: 1,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                NodeMask: 0,
            })
    }) else {
        return false;
    };
    if !list.first_skin_fill(key) {
        return false;
    }
    let slices = u32::from(d.DepthOrArraySize);
    let view = D3D12_UNORDERED_ACCESS_VIEW_DESC {
        Format: d.Format,
        ViewDimension: if volume {
            D3D12_UAV_DIMENSION_TEXTURE3D
        } else {
            D3D12_UAV_DIMENSION_TEXTURE2DARRAY
        },
        Anonymous: if volume {
            D3D12_UNORDERED_ACCESS_VIEW_DESC_0 {
                Texture3D: D3D12_TEX3D_UAV {
                    MipSlice: 0,
                    FirstWSlice: 0,
                    WSize: slices,
                },
            }
        } else {
            D3D12_UNORDERED_ACCESS_VIEW_DESC_0 {
                Texture2DArray: D3D12_TEX2D_ARRAY_UAV {
                    MipSlice: 0,
                    FirstArraySlice: 0,
                    ArraySize: slices,
                    PlaneSlice: 0,
                },
            }
        },
    };
    list.keep(&heap);
    list.keep(texture);
    crate::list::ensure_state(list, image, D3D12_RESOURCE_STATE_UNORDERED_ACCESS.0 as u32);
    // Boxon queues transitions: they must land before, not after our dispatch.
    list.flush_barriers();
    let mut words = [0u32; 12];
    words[0] = level.to_bits();
    words[1] = constant.to_bits();
    words[11] = f32::from(u8::from(first_only)).to_bits();
    let l = &list.list;
    // SAFETY: live texture, immutable descriptor kept by this list, tracked UAV
    // state; all pass resources/PSOs have process lifetime. No SRV t0 is used.
    unsafe {
        host.device.CreateUnorderedAccessView(
            texture,
            None::<&ID3D12Resource>,
            Some(&view),
            heap.GetCPUDescriptorHandleForHeapStart(),
        );
        l.SetDescriptorHeaps(&[Some(heap.clone())]);
        l.SetComputeRootSignature(&pass.root);
        l.SetComputeRoot32BitConstants(0, 12, words.as_ptr().cast(), 0);
        l.SetComputeRootDescriptorTable(2, heap.GetGPUDescriptorHandleForHeapStart());
        l.SetComputeRootUnorderedAccessView(3, pass.cells_gpu);
        l.SetPipelineState(&pass.fill[usize::from(volume)]);
        l.Dispatch((d.Width as u32).div_ceil(8), d.Height.div_ceil(8), slices);
    }
    uav_barrier(l);
    crate::list::ensure_state(
        list,
        image,
        (D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE.0
            | D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE.0) as u32,
    );
    list.flush_barriers();
    static SAID: std::sync::Once = std::sync::Once::new();
    SAID.call_once(|| {
        tracing::info!(
            "skin probe fill active (optional non-RT approximation; list-owned descriptors)"
        )
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skin_selection_is_narrow_and_layers_are_explicit() {
        assert!(named(b"test_MATERIAL_SHEEN_ANISOTROPY_SSS_test"));
        assert!(!named(b"test_PLAYER_SKIN_test"));
        assert_eq!(layers(""), Some(true));
        assert_eq!(layers("first"), Some(true));
        assert_eq!(layers("all"), Some(false));
        assert_eq!(layers("off"), None);
    }
}
