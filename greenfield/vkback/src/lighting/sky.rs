//! Opt-in sky input witness. Unlike screen-space radiance, its only image
//! input is the title's sky map. The title's exposure factor can still vary
//! in response to the rendered scene; this is not a feedback-stability proof.

use super::{HashMap, Pass, Stage, VulkanBackend, vk};
use crate::dev::Buf;

pub(super) const SETS: u32 = 64;
const STRIDE: u64 = 64;

pub(super) fn token(frame: u64) -> Option<u32> {
    u32::try_from(frame).ok()?.checked_add(1)
}

#[derive(Default)]
pub(super) struct Mode {
    pub(super) exposure_views: HashMap<u32, (u64, u64)>,
    pub(super) sample: Option<Sample>,
    unavailable: bool,
}

pub(super) struct Sample {
    pub(super) pass: Pass,
    pub(super) buffer: Buf,
    pub(super) last_frame: Option<u64>,
    recorded: [Option<u64>; SETS as usize],
}

impl Drop for Sample {
    fn drop(&mut self) {
        // Same proven device-idle boundary as Pass. No title backing is owned here.
        unsafe {
            self.pass.dev.unmap_memory(self.buffer.mem);
            self.pass.dev.destroy_buffer(self.buffer.buf, None);
            self.pass.dev.free_memory(self.buffer.mem, None);
        }
    }
}

impl VulkanBackend {
    fn lighting_exposure_address(&self, mode: &Mode) -> Option<u64> {
        // NVIDIA #4347's miss_unexpose reads the first float in this structured
        // SRV. Resolve the real view range; read it on the GPU at queue position,
        // never from title CPU memory while the renderer may still write it.
        let (slot, table_addr) = self.lighting_slot(0, 176)?;
        let &(published_at, addr) = mode.exposure_views.get(&slot)?;
        if table_addr != published_at { return None; }
        crate::maporder::check(addr, 16);
        let loc = self.tm.as_ref()?.locate(addr)?;
        (loc.remaining >= 16 && loc.device_address != 0 && loc.device_address % 4 == 0).then_some(loc.device_address)
    }

    fn make_sky_sample(&self) -> Result<Sample, String> {
        let pass = self.make_lighting_pass(
            include_bytes!(concat!(env!("OUT_DIR"), "/lighting_sky.spv")),
            &[vk::DescriptorType::SAMPLED_IMAGE],
            28,
        )?;
        let buffer = self.d.buffer_readback((u64::from(SETS) + 1) * STRIDE, vk::BufferUsageFlags::STORAGE_BUFFER)?;
        // Token 0 is invalid even if the first recorded producer never submits.
        unsafe { buffer.ptr.write_bytes(0, buffer.size as usize); }
        Ok(Sample { pass, buffer, last_frame: None, recorded: [None; SETS as usize] })
    }

    pub(in crate) fn collect_sky_samples(&mut self, done: u64) {
        let Some(sample) = self.lighting.as_mut().and_then(|l| l.sky.as_mut()).and_then(|s| s.sample.as_mut()) else { return };
        let mut reports = [None; SETS as usize];
        for (i, report) in reports.iter_mut().enumerate() {
            if !sample.pass.sets[i].serial.is_some_and(|s| s <= done) { continue; }
            let Some(frame) = sample.recorded[i].take() else { continue };
            let p = unsafe { sample.buffer.ptr.add(((i as u64 + 1) * STRIDE) as usize) };
            // Host-coherent memory, disjoint slices, completion plus a shader-to-host
            // dependency. A later successful serial may cross a failed submission;
            // an old token is not this frame's report even when its set can be reused.
            let observed = unsafe { p.add(32).cast::<u32>().read_volatile() };
            *report = Some((frame, (Some(observed) == token(frame)).then(|| unsafe { p.cast::<[f32; 8]>().read_volatile() })));
        }
        for (frame, value) in reports.into_iter().flatten() {
            if let Some(value) = value {
                self.note("lighting sky GPU sample (raw RGB, count, factor words 0-3)", || format!("frame {frame}, {value:?}"));
            } else {
                self.note("lighting sky sample not produced", || format!("frame {frame}"));
            }
        }
    }

    pub(super) fn lighting_sky_sample(&mut self, cb: vk::CommandBuffer, id: u64) {
        let mode = self.lighting.as_ref().unwrap().sky.as_ref().unwrap();
        // Only the donor's opaque layer, the exact known Miss shader, once per
        // renderer frame. The helper is independent of indirect ray count.
        if mode.unavailable || self.rec.root_const0_if_written(Stage::Compute, 2) != Some(0)
            || mode.sample.as_ref().is_some_and(|s| s.last_frame == Some(self.frame_no))
        { return; }
        let Some(token) = token(self.frame_no) else { return };
        let map = self.lighting_view(0, 536, 0);
        let factor = self.lighting_exposure_address(mode);
        self.note("lighting sky input views", || format!("pipeline {id:#x}, sky {:?}, factor {}", map.map(|(_, p, e)| (p.key, e)), if factor.is_some() { "located" } else { "unavailable" }));
        let (Some((_, map, extent)), Some(factor)) = (map, factor) else { return };
        if map.key.fmt != vk::Format::R16G16B16A16_SFLOAT || map.key.ty != vk::ImageViewType::TYPE_2D_ARRAY
            || !extent.iter().all(|&x| (1..=64).contains(&x))
        { return; }

        if self.lighting.as_ref().unwrap().sky.as_ref().unwrap().sample.is_none() {
            match self.make_sky_sample() {
                Ok(sample) => self.lighting.as_mut().unwrap().sky.as_mut().unwrap().sample = Some(sample),
                Err(e) => {
                    self.note("lighting sky setup unavailable (title output kept)", || e);
                    self.lighting.as_mut().unwrap().sky.as_mut().unwrap().unavailable = true;
                    return;
                }
            }
        }
        let done = self.completed_serial();
        self.collect_sky_samples(done);
        let sample = self.lighting.as_mut().unwrap().sky.as_mut().unwrap().sample.as_mut().unwrap();
        let Some((i, binding)) = sample.pass.sets.iter_mut().enumerate().find(|(_, b)| b.serial.is_some_and(|s| s <= done)) else {
            self.note("lighting sky descriptor pool busy (title output kept)", String::new);
            return;
        };
        let offset = (i as u64 + 1) * STRIDE;
        sample.recorded[i] = Some(self.frame_no);
        sample.last_frame = Some(self.frame_no);
        binding.serial = None;
        binding.images = [map.key.image, vk::Image::null()];
        let (pipeline, layout, set) = (sample.pass.pipeline, sample.pass.layout, binding.set);
        let (buffer, current, diagnostic) = (sample.buffer.buf, sample.buffer.addr, sample.buffer.addr + offset);

        let image = [vk::DescriptorImageInfo::default().image_view(self.views[&map.key]).image_layout(vk::ImageLayout::GENERAL)];
        let writes = [vk::WriteDescriptorSet::default().dst_set(set).dst_binding(0).descriptor_type(vk::DescriptorType::SAMPLED_IMAGE).image_info(&image)];
        unsafe { self.d.dev.update_descriptor_sets(&writes, &[]); }
        let sample_stages = vk::PipelineStageFlags2::COMPUTE_SHADER;
        let before = [vk::MemoryBarrier2::default()
            .src_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
            .src_access_mask(vk::AccessFlags2::MEMORY_WRITE)
            .dst_stage_mask(sample_stages)
            .dst_access_mask(vk::AccessFlags2::SHADER_SAMPLED_READ | vk::AccessFlags2::SHADER_STORAGE_READ | vk::AccessFlags2::SHADER_STORAGE_WRITE)];
        let report = [vk::BufferMemoryBarrier2::default()
            .src_stage_mask(sample_stages).src_access_mask(vk::AccessFlags2::SHADER_STORAGE_WRITE)
            .dst_stage_mask(vk::PipelineStageFlags2::HOST).dst_access_mask(vk::AccessFlags2::HOST_READ)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED).dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .buffer(buffer).offset(offset).size(36)];
        let halves = |addr: u64| [addr as u32, (addr >> 32) as u32];
        let [a, b] = halves(factor);
        let [c, d] = halves(current);
        let [e, f] = halves(diagnostic);
        let push = [a, b, c, d, e, f, token].map(u32::to_le_bytes);
        self.mark(cb, "sync: lighting sky input visibility");
        unsafe { self.vk.cmd_pipeline_barrier2(cb, &vk::DependencyInfo::default().memory_barriers(&before)); }
        self.mark(cb, "op: lighting sky reduction");
        unsafe {
            self.vk.cmd_bind_pipeline(cb, vk::PipelineBindPoint::COMPUTE, pipeline);
            self.vk.bind_compute_set(cb, layout, set);
            self.vk.cmd_push_constants(cb, layout, vk::ShaderStageFlags::COMPUTE, 0, push.as_flattened());
            self.vk.cmd_dispatch(cb, 1, 1, 1);
        }
        self.mark(cb, "sync: lighting sky sample readback");
        unsafe { self.vk.cmd_pipeline_barrier2(cb, &vk::DependencyInfo::default().buffer_memory_barriers(&report)); }
        self.bound.1[1] = vk::Pipeline::null();
        self.bound.2[1] = vk::PipelineLayout::null();
        self.note("lighting sky reduction recorded", || format!("pipeline {id:#x}, {extent:?}"));
    }
}
