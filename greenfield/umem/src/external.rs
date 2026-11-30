//! External buffer contract for chunks and the sparse windows aliasing their bytes.
//!
//! VkSparseMemoryBind-memory-02730 requires a handle declared by the exported allocation
//! on the bound resource. Query the exact flags/usage; pooled sparse backing cannot be
//! dedicated to an individual resource. This says nothing about external image support
//! or CPU cache-domain ownership. See docs/learnings/native-memory-transport.md.

use ash::vk;
use crate::{Error, Result};

pub(crate) const HANDLE: vk::ExternalMemoryHandleTypeFlags = vk::ExternalMemoryHandleTypeFlags::DMA_BUF_EXT;

pub(crate) unsafe fn buffer_info(
    instance: &ash::Instance,
    pdev: vk::PhysicalDevice,
    flags: vk::BufferCreateFlags,
    usage: vk::BufferUsageFlags,
) -> Result<vk::ExternalMemoryBufferCreateInfo<'static>> {
    let query = vk::PhysicalDeviceExternalBufferInfo::default()
        .flags(flags).usage(usage).handle_type(HANDLE);
    let mut props = vk::ExternalBufferProperties::default();
    instance.get_physical_device_external_buffer_properties(pdev, &query, &mut props);
    let p = props.external_memory_properties;
    if !p.external_memory_features.contains(vk::ExternalMemoryFeatureFlags::EXPORTABLE)
        || !p.compatible_handle_types.contains(HANDLE)
        || p.external_memory_features.contains(vk::ExternalMemoryFeatureFlags::DEDICATED_ONLY)
    {
        return Err(Error::Setup(format!(
            "umem: DMA_BUF pooled buffer unsupported: flags={flags:?} usage={usage:?} external={:?} compatible={:?}",
            p.external_memory_features, p.compatible_handle_types,
        )));
    }
    Ok(vk::ExternalMemoryBufferCreateInfo::default().handle_types(HANDLE))
}
