//! Reduce the opaque RayMiss sky view in its raw units and record its local factors.

use super::{BufferInput, Pass, Stage, VulkanBackend, vk};
use crate::dev::Buf;

pub(super) const SETS: u32 = 64;
pub(super) const TOKEN_BYTE: u64 = 32;
pub(super) const REPORT_BYTES: u64 = TOKEN_BYTE + 4;
const STRIDE: u64 = 64;

pub(super) fn token(frame: u64) -> Option<u32> {
    u32::try_from(frame).ok()?.checked_add(1)
}

#[derive(Clone, Copy)]
pub(super) struct Producer {
    pub(super) frame: u64,
    pub(super) slot: usize,
    pub(super) factor: BufferInput,
}

pub(super) struct Sample {
    pub(super) pass: Pass,
    pub(super) resolve: Pass,
    pub(super) buffer: Buf,
    last: Option<Producer>,
    pub(super) resolved_producer: Option<u64>,
}

impl Sample {
    pub(super) fn fresh(&self, frame: u64) -> Option<(&Self, Producer)> {
        let producer = self.last?;
        (producer.frame <= frame && frame - producer.frame <= 1).then_some((self, producer))
    }

    pub(super) fn submitted(&mut self, serial: u64) {
        for b in &mut self.pass.sets {
            b.serial.get_or_insert(serial);
            if let Some(record) = &mut b.resolve { record.serial.get_or_insert(serial); }
        }
    }

    pub(super) fn offset(slot: usize) -> u64 { slot as u64 * STRIDE }

    pub(super) fn readback(&self, offset: u64, size: u64) -> vk::BufferMemoryBarrier2<'static> {
        vk::BufferMemoryBarrier2::default()
            .src_stage_mask(vk::PipelineStageFlags2::COMPUTE_SHADER).src_access_mask(vk::AccessFlags2::SHADER_STORAGE_WRITE)
            .dst_stage_mask(vk::PipelineStageFlags2::HOST).dst_access_mask(vk::AccessFlags2::HOST_READ)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED).dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .buffer(self.buffer.buf).offset(offset).size(size)
    }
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
    fn make_sky_sample(&self) -> Result<Sample, String> {
        let pass = self.make_lighting_pass(include_bytes!(concat!(env!("OUT_DIR"), "/lighting_sky.spv")), true, 20)?;
        let resolve = self.make_lighting_pass(include_bytes!(concat!(env!("OUT_DIR"), "/lighting_contract.spv")), false, 36)?;
        let buffer = self.d.buffer_readback(u64::from(SETS) * STRIDE, vk::BufferUsageFlags::STORAGE_BUFFER)?;
        // Token 0 is invalid even if the first recorded producer never submits.
        unsafe { buffer.ptr.write_bytes(0, buffer.size as usize); }
        Ok(Sample { pass, resolve, buffer, last: None, resolved_producer: None })
    }

    pub(in crate) fn collect_sky_samples(&mut self, done: u64) {
        for i in 0..SETS as usize {
            let Some(sample) = self.lighting.as_mut().and_then(|l| l.sample.as_mut()) else { return };
            let binding = &mut sample.pass.sets[i];
            if !binding.serial.is_some_and(|s| s <= done) { continue; }
            let Some(frame) = binding.sky_frame.take() else { continue };
            let p = unsafe { sample.buffer.ptr.add(Sample::offset(i) as usize) };
            // Host-coherent memory, disjoint slices, completion plus a shader-to-host
            // dependency. A later successful serial may cross a failed submission;
            // an old token is not this frame's report even when its set can be reused.
            let observed = unsafe { p.add(TOKEN_BYTE as usize).cast::<u32>().read_volatile() };
            if Some(observed) == token(frame) {
                let value = unsafe { p.cast::<[f32; 8]>().read_volatile() };
                self.note("lighting sky GPU sample (raw RGB, count, factor words 0-3)", || format!("frame {frame}, {value:?}"));
            } else {
                self.note("lighting sky sample not produced", || format!("frame {frame}"));
            }
        }
        self.collect_resolve_contracts(done);
    }

    pub(super) fn lighting_sky_sample(&mut self, cb: vk::CommandBuffer, id: u64) {
        let probe = self.lighting.as_ref().unwrap();
        // Only the donor's opaque layer, the exact known Miss shader, once per
        // renderer frame. The helper is independent of indirect ray count.
        if probe.sky_unavailable || self.rec.root_const0_if_written(Stage::Compute, 2) != Some(0)
            || probe.sample.as_ref().and_then(|s| s.last).is_some_and(|p| p.frame == self.frame_no)
        { return; }
        let Some(token) = token(self.frame_no) else { return };
        let map = self.lighting_binding(0, 536, 0).and_then(|(_, map, view)| {
            let img = &self.images[&map.resource];
            if img.desc.samples != 1 || img.base != 0
                // Dedicated or arena-backed optimal images only, not title-memory LINEAR aliases.
                || (img.mem == vk::DeviceMemory::null() && !self.arena_of.contains_key(&img.image))
                || map.key.mip != 0 || map.key.min_lod != 0
            { return None; }
            let extent = [u32::try_from(img.desc.width).ok()?, img.desc.height];
            Some((map, view, extent))
        });
        // All four factor words from the first structured element are reported.
        let factor = self.lighting_buffer(0, 176, false, 16);
        self.note("lighting sky input views", || format!("pipeline {id:#x}, sky {:?}, factor {}", map.map(|(p, _, e)| (p.key, e)), if factor.is_some() { "located" } else { "unavailable" }));
        let (Some((map, view, extent)), Some(factor)) = (map, factor) else { return };
        if map.key.fmt != vk::Format::R16G16B16A16_SFLOAT || map.key.ty != vk::ImageViewType::TYPE_2D_ARRAY
            || !extent.iter().all(|&x| (1..=64).contains(&x))
        { return; }

        if self.lighting.as_ref().unwrap().sample.is_none() {
            match self.make_sky_sample() {
                Ok(sample) => self.lighting.as_mut().unwrap().sample = Some(sample),
                Err(e) => {
                    self.note("lighting probe setup unavailable", || e);
                    self.lighting.as_mut().unwrap().sky_unavailable = true;
                    return;
                }
            }
        }
        let done = self.completed_serial();
        self.collect_sky_samples(done);
        let sample = self.lighting.as_mut().unwrap().sample.as_mut().unwrap();
        let Some((i, binding)) = sample.pass.sets.iter_mut().enumerate().find(|(i, b)| {
            b.serial.is_some_and(|s| s <= done) && b.resolve.is_none()
        }) else {
            self.note("lighting sky descriptor pool busy (title output kept)", String::new);
            return;
        };
        let offset = Sample::offset(i);
        sample.last = Some(Producer { frame: self.frame_no, slot: i, factor });
        binding.serial = None;
        binding.image = map.key.image;
        binding.sky_frame = Some(self.frame_no);
        let pass = (sample.pass.pipeline, sample.pass.layout);
        let set = binding.set;
        let diagnostic = sample.buffer.addr + offset;
        let report = sample.readback(offset, REPORT_BYTES);

        let image = [vk::DescriptorImageInfo::default().image_view(view).image_layout(vk::ImageLayout::GENERAL)];
        let writes = [vk::WriteDescriptorSet::default().dst_set(set).dst_binding(0).descriptor_type(vk::DescriptorType::SAMPLED_IMAGE).image_info(&image)];
        unsafe { self.d.dev.update_descriptor_sets(&writes, &[]); }
        let halves = |addr: u64| [addr as u32, (addr >> 32) as u32];
        let [a, b] = halves(factor.location.device_address);
        let [c, d] = halves(diagnostic);
        let push = [a, b, c, d, token].map(u32::to_le_bytes);
        self.dispatch_lighting_sample(cb, "op: lighting sky reduction", pass, Some(set), push.as_flattened(), report);
        self.note("lighting sky reduction recorded", || format!("pipeline {id:#x}, {extent:?}"));
    }
}
