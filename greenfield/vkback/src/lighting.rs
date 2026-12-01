//! Read-only probe of the stock RayMiss sky and diffuse Resolve operands.

use super::{ViewKey, VulkanBackend, vk};
use crate::fx::HashMap;
use ash::vk::Handle;
use frame::backend::Stage;

mod contract;
mod sky;

const RAY_MISS: &str = "06bb6e728c7c99bf4c9fc1630e9b902b";
const DIFFUSE_RESOLVE: &str = "34fb51b8a0312e82127cfd2c2d8ac550";

#[derive(Clone, Copy, Debug)]
struct Published { addr: u64, resource: u64, binding: u32, key: ViewKey }

#[derive(Clone, Copy, Debug)]
struct BufferView { table_addr: u64, addr: u64, len: u64, cbv: bool }

#[derive(Clone, Copy)]
struct BufferInput {
    slot: u32,
    view: BufferView,
    location: umem::GpuLocation,
    backing: Option<u64>,
}

impl std::fmt::Debug for BufferInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "slot {} {:?} {:?} backing {:?}", self.slot, self.view, self.location, self.backing)
    }
}

struct Pass {
    dev: ash::Device,
    pipeline: vk::Pipeline,
    layout: vk::PipelineLayout,
    set_layout: vk::DescriptorSetLayout,
    pool: vk::DescriptorPool,
    sets: Vec<Binding>,
}

struct Binding {
    set: vk::DescriptorSet,
    /// Sky submission and image pin. None is recorded but not yet submitted.
    serial: Option<u64>,
    image: vk::Image,
    sky_frame: Option<u64>,
    resolve: Option<contract::Record>, // May still own the report tail after the sky image pin retires.
}

impl Drop for Pass {
    fn drop(&mut self) {
        // SAFETY: the owner calls this after its queue work is idle, or the
        // new pass has never been recorded.
        unsafe {
            self.dev.destroy_descriptor_pool(self.pool, None);
            self.dev.destroy_pipeline(self.pipeline, None);
            self.dev.destroy_pipeline_layout(self.layout, None);
            self.dev.destroy_descriptor_set_layout(self.set_layout, None);
        }
    }
}

pub(super) struct Lighting {
    published: HashMap<u32, Published>,
    buffer_views: HashMap<u32, BufferView>,
    sample: Option<sky::Sample>,
    sky_unavailable: bool,
}

impl Lighting {
    pub(super) fn configured() -> Option<Self> {
        // Native lighting: remove after the Resolve receiving units and route are verified.
        let value = crate::envc!("VKB_LIGHTING").ok()?;
        match value {
            "probe" => {},
            "off" | "0" => return None,
            _ => {
                umem::loud::fail("unknown VKB_LIGHTING mode (title lighting kept)", || value.to_owned());
                return None;
            }
        }
        Some(Self { published: Default::default(), buffer_views: Default::default(), sample: None, sky_unavailable: false })
    }

    pub(super) fn publish(&mut self, slot: u32, addr: u64, resource: u64, binding: u32, key: ViewKey) {
        self.published.insert(slot, Published { addr, resource, binding, key });
    }

    pub(super) fn forget(&mut self, slot: u32) {
        self.published.remove(&slot);
        self.buffer_views.remove(&slot);
    }

    pub(super) fn lighting_buffer_view(&mut self, slot: u32, table_addr: u64, addr: u64, len: u64, cbv: bool) {
        self.buffer_views.insert(slot, BufferView { table_addr, addr, len, cbv });
    }

    pub(super) fn submitted(&mut self, serial: u64) {
        if let Some(sample) = &mut self.sample {
            sample.submitted(serial);
        }
    }

    pub(super) fn pins(&self, image: vk::Image, done: u64) -> bool {
        self.sample.as_ref().is_some_and(|s| s.pass.sets.iter().any(|b| {
            b.image == image && b.serial.is_none_or(|s| s > done)
        }))
    }
}

impl VulkanBackend {
    /// An idle error other than device loss can precede the actual wait.
    /// Preserve the live device, tape pools and image backing rather than
    /// running normal destruction without a completion receipt. This is a
    /// process-exit diagnostic fallback, not recoverable renderer shutdown.
    pub(super) fn keep_lighting_after_failed_idle(&mut self, error: vk::Result) {
        eprintln!("vkback: lighting teardown could not prove device idle ({error}); retaining Vulkan resources");
        self.vk.retain_workers_after_failed_idle();
        std::mem::forget(self.lighting.take());
        std::mem::forget(self.d.keep.take());
        std::mem::forget(self.tm.take());
    }

    fn lighting_slot(&self, root: u32, offset: u32) -> Option<(u32, u64)> {
        let table = self.rec.root_table(Stage::Compute, root);
        let addr = table.checked_add(u64::from(offset) * 4)?;
        let (start, slot) = (self.rec.cbv_heap_start, self.slot_index(addr)?);
        let byte = addr.checked_sub(start)?;
        if table == 0 || start == 0 || byte % 32 != 0 || byte / 32 != u64::from(slot) || slot >= self.cfg.heap_slots {
            return None;
        }
        Some((slot, addr))
    }

    fn lighting_buffer(&self, root: u32, dwords: u32, cbv: bool, end: u64) -> Option<BufferInput> {
        let (slot, table_addr) = self.lighting_slot(root, dwords)?;
        let view = *self.lighting.as_ref()?.buffer_views.get(&slot)?;
        let limit = if cbv { self.d.limits.max_uniform_buffer_range } else { self.d.limits.max_storage_buffer_range };
        if view.table_addr != table_addr || view.cbv != cbv || slot >= crate::RAW_TWIN
            || end > view.len.min(u64::from(limit))
        { return None; }
        view.addr.checked_add(end)?;
        crate::maporder::check(view.addr, end);
        let tm = self.tm.as_ref()?;
        // `locate` ends at this mapping, unlike `locate_span`. Check the
        // bound prefix itself, before deriving a physical pointer into it.
        let location = tm.locate(view.addr)?;
        if location.remaining < end || location.buffer == vk::Buffer::null()
            || location.device_address == 0 || location.device_address % 4 != 0
        { return None; }
        location.device_address.checked_add(end)?;
        let backing = tm.backing(view.addr).map(|(addr, _)| addr);
        Some(BufferInput { slot, view, location, backing })
    }

    /// The actual typed descriptor published for the requested shader coordinate.
    fn lighting_binding(&self, root: u32, offset: u32, binding: u32) -> Option<(u32, Published, vk::ImageView)> {
        let (slot, addr) = self.lighting_slot(root, offset)?;
        let p = *self.lighting.as_ref()?.published.get(&slot)?;
        let image = self.images.get(&p.resource)?.image;
        if p.addr != addr || p.binding != binding || image != p.key.image
            || self.shown.0.get(slot as usize).copied() != Some(image.as_raw())
        { return None; }
        Some((slot, p, *self.views.get(&p.key)?))
    }

    fn make_lighting_pass(&self, code: &[u8], sampled_image: bool, push_size: u32) -> Result<Pass, String> {
        const SETS: u32 = sky::SETS;
        let stage = vk::ShaderStageFlags::COMPUTE;
        let ty = vk::DescriptorType::SAMPLED_IMAGE;
        let bindings = [vk::DescriptorSetLayoutBinding::default().binding(0).descriptor_type(ty).descriptor_count(1).stage_flags(stage)];
        let words: Vec<u32> = code
            .chunks_exact(4).map(|w| u32::from_le_bytes(w.try_into().unwrap())).collect();
        let mut p = Pass { dev: self.d.dev.clone(), pipeline: vk::Pipeline::null(), layout: vk::PipelineLayout::null(),
            set_layout: vk::DescriptorSetLayout::null(), pool: vk::DescriptorPool::null(), sets: vec![] };
        (|| -> ash::prelude::VkResult<()> { unsafe {
            if sampled_image {
                p.set_layout = p.dev.create_descriptor_set_layout(&vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings), None)?;
            }
            let layouts = if sampled_image { std::slice::from_ref(&p.set_layout) } else { &[] };
            let push = [vk::PushConstantRange::default().stage_flags(stage).size(push_size)];
            p.layout = p.dev.create_pipeline_layout(&vk::PipelineLayoutCreateInfo::default().set_layouts(layouts).push_constant_ranges(&push), None)?;
            let module = p.dev.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&words), None)?;
            let ci = vk::ComputePipelineCreateInfo::default().stage(vk::PipelineShaderStageCreateInfo::default().stage(stage).module(module).name(c"main")).layout(p.layout);
            let made = p.dev.create_compute_pipelines(vk::PipelineCache::null(), &[ci], None);
            p.dev.destroy_shader_module(module, None);
            p.pipeline = match made {
                Ok(pipelines) => pipelines[0],
                Err((partial, e)) => { for pipe in partial { p.dev.destroy_pipeline(pipe, None); } return Err(e); }
            };
            if sampled_image {
                let sizes = [vk::DescriptorPoolSize::default().ty(ty).descriptor_count(SETS)];
                p.pool = p.dev.create_descriptor_pool(&vk::DescriptorPoolCreateInfo::default().max_sets(SETS).pool_sizes(&sizes), None)?;
                let layouts = [p.set_layout; SETS as usize];
                p.sets = p.dev.allocate_descriptor_sets(&vk::DescriptorSetAllocateInfo::default().descriptor_pool(p.pool).set_layouts(&layouts))?
                    .into_iter().map(|set| Binding { set, serial: Some(0), image: vk::Image::null(), sky_frame: None, resolve: None }).collect();
            }
            Ok(())
        } })().map_err(|e| e.to_string())?;
        Ok(p)
    }

    fn dispatch_lighting_sample(&mut self, cb: vk::CommandBuffer, op: &'static str,
        (pipeline, layout): (vk::Pipeline, vk::PipelineLayout), set: Option<vk::DescriptorSet>,
        push: &[u8], report: vk::BufferMemoryBarrier2<'_>,
    ) {
        let all = vk::PipelineStageFlags2::ALL_COMMANDS;
        let cs = vk::PipelineStageFlags2::COMPUTE_SHADER;
        let before = [vk::MemoryBarrier2::default().src_stage_mask(all).dst_stage_mask(cs)
            .src_access_mask(vk::AccessFlags2::MEMORY_WRITE)
            .dst_access_mask(vk::AccessFlags2::SHADER_SAMPLED_READ | vk::AccessFlags2::SHADER_STORAGE_READ | vk::AccessFlags2::SHADER_STORAGE_WRITE)];
        // Keep later title writers after these extra reads. Publish only our own report range to the host.
        let after = [vk::MemoryBarrier2::default().src_stage_mask(cs).dst_stage_mask(all)];
        self.mark(cb, "sync: lighting probe inputs");
        unsafe { self.vk.cmd_pipeline_barrier2(cb, &vk::DependencyInfo::default().memory_barriers(&before)); }
        self.mark(cb, op);
        unsafe {
            self.vk.cmd_bind_pipeline(cb, vk::PipelineBindPoint::COMPUTE, pipeline);
            if let Some(set) = set { self.vk.bind_compute_set(cb, layout, set); }
            self.vk.cmd_push_constants(cb, layout, vk::ShaderStageFlags::COMPUTE, 0, push);
            self.vk.cmd_dispatch(cb, 1, 1, 1);
        }
        self.mark(cb, "sync: lighting probe readback");
        unsafe { self.vk.cmd_pipeline_barrier2(cb, &vk::DependencyInfo::default()
            .memory_barriers(&after).buffer_memory_barriers(&[report])); }
        self.bound.1[1] = vk::Pipeline::null();
        self.bound.2[1] = vk::PipelineLayout::null();
    }

    pub(super) fn lighting_after_dispatch(&mut self, cb: vk::CommandBuffer, id: u64, direct: Option<(u32, u32, u32)>, indirect: bool) {
        if !self.batch || !self.direct { return; }
        let nonempty = direct.is_some_and(|(x, y, z)| x != 0 && y != 0 && z != 0);
        let hash = self.pipelines.get(&id).and_then(|p| {
            let [(stage, idx)] = p.shaders.as_slice() else { return None };
            if stage != "compute" { return None; }
            Some(self.cfg.shaders.get(*idx as usize)?.1.as_str())
        });
        match hash {
            // The input-only sky helper is independent of the indirect ray count.
            Some(RAY_MISS) if nonempty || (direct.is_none() && indirect) => self.lighting_sky_sample(cb, id),
            Some(DIFFUSE_RESOLVE) if nonempty => self.lighting_resolve_contract(cb, id),
            _ => {},
        }
    }
}
