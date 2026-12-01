//! Opt-in native diffuse witness. Original title passes still run; neither
//! this witness nor `probe` enables a BVH/traversal skip. See the Lighting goal.

use super::{Translated, ViewKey, VulkanBackend, viewdesc, vk};
use crate::fx::HashMap;
use ash::vk::Handle;
use frame::backend::Stage;

mod sky;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Role { Resolve, Radiance, Air, Miss }

impl Role {
    fn of(hash: &str) -> Option<Self> {
        // Full shader-store ids; the two Resolve variants have the same
        // native resource-use coordinates. Unmatched title versions stay original.
        Some(match hash {
            "34fb51b8a0312e82127cfd2c2d8ac550" | "2bed88a03a2f5558d05dc33c6be42f98" => Self::Resolve,
            "e6d8226a6870f57749602d8a28260d7b" => Self::Radiance,
            "b7de1a805fbbac3c306d162e4c201e97" => Self::Air,
            "06bb6e728c7c99bf4c9fc1630e9b902b" => Self::Miss,
            _ => return None,
        })
    }

    fn output_dwords(self) -> u32 {
        match self { Self::Resolve => 176, Self::Radiance => 16, Self::Air => 32, Self::Miss => 104 }
    }
}

#[derive(Clone, Copy)]
struct Published { addr: u64, resource: u64, binding: u32, key: ViewKey }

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
    /// None is recorded but not yet part of the list submission that owns it.
    serial: Option<u64>,
    images: [vk::Image; 2],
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
    witness: bool,
    pass: Option<Pass>,
    sky: Option<sky::Mode>,
}

impl Lighting {
    pub(super) fn configured() -> Option<Self> {
        // Diagnostic: remove when the actual RT replacement is qualified.
        let value = crate::envc!("VKB_LIGHTING").ok()?;
        let witness = match value {
            "probe" => false,
            "witness" | "sky" => true,
            "off" | "0" => return None,
            _ => {
                umem::loud::fail("unknown VKB_LIGHTING mode (title lighting kept)", || value.to_owned());
                return None;
            }
        };
        Some(Self { published: Default::default(), witness, pass: None, sky: (value == "sky").then(sky::Mode::default) })
    }

    pub(super) fn publish(&mut self, slot: u32, addr: u64, resource: u64, binding: u32, key: ViewKey) {
        self.published.insert(slot, Published { addr, resource, binding, key });
    }

    pub(super) fn forget(&mut self, slot: u32) {
        self.published.remove(&slot);
        if let Some(sky) = &mut self.sky { sky.exposure_views.remove(&slot); }
    }

    pub(super) fn exposure_view(&mut self, slot: u32, table_addr: u64, addr: u64) {
        if let Some(sky) = &mut self.sky { sky.exposure_views.insert(slot, (table_addr, addr)); }
    }

    pub(super) fn submitted(&mut self, serial: u64) {
        if let Some(p) = self.pass.as_mut() {
            for b in &mut p.sets { b.serial.get_or_insert(serial); }
        }
        if let Some(sample) = self.sky.as_mut().and_then(|s| s.sample.as_mut()) {
            for b in &mut sample.pass.sets { b.serial.get_or_insert(serial); }
        }
    }

    pub(super) fn pins(&self, image: vk::Image, done: u64) -> bool {
        self.pass.iter().chain(self.sky.iter().filter_map(|s| s.sample.as_ref().map(|s| &s.pass))).any(|p| p.sets.iter().any(|b| {
            b.serial.is_none_or(|s| s > done) && b.images.contains(&image)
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

    fn lighting_view(&self, root: u32, offset: u32, binding: u32) -> Option<(u32, Published, [u32; 2])> {
        let (slot, addr) = self.lighting_slot(root, offset)?;
        let p = *self.lighting.as_ref()?.published.get(&slot)?;
        let img = self.images.get(&p.resource)?;
        if p.addr != addr || p.binding != binding || img.image != p.key.image
            || self.shown.0.get(slot as usize).copied() != Some(p.key.image.as_raw())
            || !self.views.contains_key(&p.key) || img.desc.samples != 1 || img.base != 0
            // Dedicated or arena-backed optimal images only, not title-memory LINEAR aliases.
            || (img.mem == vk::DeviceMemory::null() && !self.arena_of.contains_key(&img.image))
            || p.key.mip != 0 || p.key.min_lod != 0
        {
            return None;
        }
        Some((slot, p, [u32::try_from(img.desc.width).ok()?, img.desc.height]))
    }

    fn make_lighting_pass(&self, code: &[u8], types: &[vk::DescriptorType], push_size: u32) -> Result<Pass, String> {
        const SETS: u32 = sky::SETS;
        let stage = vk::ShaderStageFlags::COMPUTE;
        let bindings: Vec<_> = types.iter().enumerate().map(|(i, &ty)| vk::DescriptorSetLayoutBinding::default().binding(i as u32).descriptor_type(ty).descriptor_count(1).stage_flags(stage)).collect();
        let words: Vec<u32> = code
            .chunks_exact(4).map(|w| u32::from_le_bytes(w.try_into().unwrap())).collect();
        let mut p = Pass { dev: self.d.dev.clone(), pipeline: vk::Pipeline::null(), layout: vk::PipelineLayout::null(),
            set_layout: vk::DescriptorSetLayout::null(), pool: vk::DescriptorPool::null(), sets: vec![] };
        (|| -> ash::prelude::VkResult<()> { unsafe {
            p.set_layout = p.dev.create_descriptor_set_layout(&vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings), None)?;
            let layouts = [p.set_layout];
            let push = [vk::PushConstantRange::default().stage_flags(stage).size(push_size)];
            p.layout = p.dev.create_pipeline_layout(&vk::PipelineLayoutCreateInfo::default().set_layouts(&layouts).push_constant_ranges(&push), None)?;
            let module = p.dev.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&words), None)?;
            let ci = vk::ComputePipelineCreateInfo::default().stage(vk::PipelineShaderStageCreateInfo::default().stage(stage).module(module).name(c"main")).layout(p.layout);
            let made = p.dev.create_compute_pipelines(vk::PipelineCache::null(), &[ci], None);
            p.dev.destroy_shader_module(module, None);
            p.pipeline = match made {
                Ok(pipelines) => pipelines[0],
                Err((partial, e)) => { for pipe in partial { p.dev.destroy_pipeline(pipe, None); } return Err(e); }
            };
            let sizes: Vec<_> = types.iter().map(|&ty| vk::DescriptorPoolSize::default().ty(ty).descriptor_count(SETS)).collect();
            p.pool = p.dev.create_descriptor_pool(&vk::DescriptorPoolCreateInfo::default().max_sets(SETS).pool_sizes(&sizes), None)?;
            let layouts = [p.set_layout; SETS as usize];
            p.sets = p.dev.allocate_descriptor_sets(&vk::DescriptorSetAllocateInfo::default().descriptor_pool(p.pool).set_layouts(&layouts))?
                .into_iter().map(|set| Binding { set, serial: Some(0), images: [vk::Image::null(); 2] }).collect();
            Ok(())
        } })().map_err(|e| e.to_string())?;
        Ok(p)
    }

    pub(super) fn lighting_after_dispatch(&mut self, cb: vk::CommandBuffer, id: u64, direct: Option<(u32, u32, u32)>, counted: Option<[u32; 3]>, tr: &[Translated]) {
        let Some(role) = self.pipelines.get(&id).and_then(|p| {
            let [(stage, idx)] = p.shaders.as_slice() else { return None };
            if stage != "compute" { return None; }
            Role::of(&self.cfg.shaders.get(*idx as usize)?.1)
        }) else { return };
        let output = self.lighting_view(1, role.output_dwords(), 1);
        let category = match role {
            Role::Resolve => "lighting probe Resolve",
            Role::Radiance => "lighting probe Radiance",
            Role::Air => "lighting probe Air",
            Role::Miss => "lighting probe Miss",
        };
        self.note(category, || format!("pipeline {id:#x}, groups {direct:?}, output {:?}", output.map(|(i, p, e)| (i, p.key, e))));
        if role == Role::Miss {
            if self.batch && self.direct && self.lighting.as_ref().is_some_and(|l| l.sky.is_some()) {
                self.lighting_sky_sample(cb, id);
            }
            return;
        }
        if role != Role::Resolve { return; }
        let Some((light, out, extent)) = output.filter(|(_, p, e)| {
            p.key.fmt == vk::Format::R32_UINT && p.key.ty == vk::ImageViewType::TYPE_2D
                && p.key.layer == 0 && p.key.layers == 1 && e.iter().all(|&x| x > 1)
        }) else {
            self.note("lighting Resolve output not admitted (title output kept)", || format!("pipeline {id:#x}"));
            return;
        };
        // Both admitted variants fetch red from +688 for the pixel's reverse-Z
        // background test. The donor's usual +464 can hold stencil here.
        let depth = self.lighting_view(0, 688, 0).filter(|(_, p, e)| {
            *e == extent && p.key.ty == vk::ImageViewType::TYPE_2D && p.key.layer == 0 && p.key.layers == 1
                && p.key.comps & viewdesc::STENCIL_ASPECT == 0
                && matches!(viewdesc::mapping(p.key.comps).r, vk::ComponentSwizzle::IDENTITY | vk::ComponentSwizzle::R)
                && self.images[&p.resource].depth && p.key.image != out.key.image
        });
        let Some((depth, depth_view, _)) = depth else {
            self.note("lighting Resolve depth not admitted (title output kept)", || format!("pipeline {id:#x}, {extent:?}"));
            return;
        };
        let depth_offset = (depth_view.addr - self.rec.root_table(Stage::Compute, 0)) / 4;
        self.note("lighting Resolve typed inputs", || format!("pipeline {id:#x}, root0+{depth_offset} {:?}, output {light} {extent:?}", depth_view.key.fmt));
        let nonempty = direct.zip(tr.first().and_then(|t| t.threads)).is_some_and(|((x, y, z), g)| {
            z == 1 && g[2] == 1 && x != 0 && y != 0 && x.saturating_mul(g[0]) >= extent[0] && y.saturating_mul(g[1]) >= extent[1]
        });
        if !nonempty || counted.is_some_and(|n| n[0] < extent[0] || n[1] < extent[1] || n[2] != 1)
            || !self.batch || !self.direct || !self.lighting.as_ref().is_some_and(|l| l.witness) { return; }
        let (sky, producer) = if let Some(mode) = self.lighting.as_ref().and_then(|l| l.sky.as_ref()) {
            let Some(sample) = mode.sample.as_ref().filter(|s| s.last_frame.is_some_and(|f| f <= self.frame_no && self.frame_no - f <= 1)) else {
                self.note("lighting sky not fresh (title output kept)", String::new);
                return;
            };
            (sample.buffer.addr, sample.last_frame)
        } else { (0, None) };
        if self.lighting.as_ref().unwrap().pass.is_none() {
            let types = [vk::DescriptorType::SAMPLED_IMAGE, vk::DescriptorType::STORAGE_IMAGE];
            match self.make_lighting_pass(include_bytes!(concat!(env!("OUT_DIR"), "/lighting_resolve.spv")), &types, 24) {
                Ok(pass) => self.lighting.as_mut().unwrap().pass = Some(pass),
                Err(e) => {
                    self.note("lighting witness pipeline unavailable (title output kept)", || e);
                    self.lighting.as_mut().unwrap().witness = false;
                    return;
                }
            }
        }
        let done = self.completed_serial();
        let pass = self.lighting.as_mut().unwrap().pass.as_mut().unwrap();
        let Some(binding) = pass.sets.iter_mut().find(|b| b.serial.is_some_and(|s| s <= done)) else {
            self.note("lighting witness descriptor pool busy (title output kept)", String::new);
            return;
        };
        let (pipeline, layout) = (pass.pipeline, pass.layout);
        let set = binding.set;
        binding.serial = None;
        binding.images = [depth_view.key.image, out.key.image];
        let image = |key| vk::DescriptorImageInfo::default().image_view(self.views[&key]).image_layout(vk::ImageLayout::GENERAL);
        let sampled = [image(depth_view.key)];
        let storage = [image(out.key)];
        let writes = [
            vk::WriteDescriptorSet::default().dst_set(set).dst_binding(0).descriptor_type(vk::DescriptorType::SAMPLED_IMAGE).image_info(&sampled),
            vk::WriteDescriptorSet::default().dst_set(set).dst_binding(1).descriptor_type(vk::DescriptorType::STORAGE_IMAGE).image_info(&storage),
        ];
        unsafe { self.d.dev.update_descriptor_sets(&writes, &[]); }
        let token = producer.and_then(sky::token).unwrap_or(0);
        let words = [sky as u32, (sky >> 32) as u32, extent[0], extent[1], if sky == 0 { 0.15f32 } else { 0.07f32 }.to_bits(), token];
        let bytes = words.map(u32::to_le_bytes);
        let bytes = bytes.as_flattened();
        let sync = |be: &Self, src, dst, read, write| {
            let b = [vk::MemoryBarrier2::default().src_stage_mask(src).dst_stage_mask(dst).src_access_mask(read).dst_access_mask(write)];
            unsafe { be.vk.cmd_pipeline_barrier2(cb, &vk::DependencyInfo::default().memory_barriers(&b)); }
        };
        let all = vk::PipelineStageFlags2::ALL_COMMANDS;
        let cs = vk::PipelineStageFlags2::COMPUTE_SHADER;
        let uses = vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE;
        sync(self, all, cs, uses, vk::AccessFlags2::SHADER_SAMPLED_READ | vk::AccessFlags2::SHADER_STORAGE_READ | vk::AccessFlags2::SHADER_STORAGE_WRITE);
        self.mark(cb, "op: lighting Resolve witness");
        unsafe {
            self.vk.cmd_bind_pipeline(cb, vk::PipelineBindPoint::COMPUTE, pipeline);
            self.vk.bind_compute_set(cb, layout, set);
            self.vk.cmd_push_constants(cb, layout, vk::ShaderStageFlags::COMPUTE, 0, bytes);
            self.vk.cmd_dispatch(cb, extent[0].div_ceil(8), extent[1].div_ceil(8), 1);
        }
        self.bound.1[1] = vk::Pipeline::null();
        self.bound.2[1] = vk::PipelineLayout::null();
        self.mark(cb, "sync: lighting witness visibility");
        sync(self, cs, all, vk::AccessFlags2::SHADER_STORAGE_WRITE, uses);
        let frame = self.frame_no;
        self.note("lighting Resolve witness recorded", || format!("pipeline {id:#x}, depth slot {depth} {:?}, output {light} {extent:?}, consumer frame {frame}, sky producer {producer:?}", depth_view.key.fmt));
    }
}
