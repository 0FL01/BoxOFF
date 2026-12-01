//! Startup handoff from descriptor copies to mapped descriptor and stride buffers.

use super::{Buf, VulkanBackend, desccheck, vk};

impl VulkanBackend {
    pub(super) fn descriptor_stage(&self) -> &Buf {
        self.stage.as_ref().expect("descriptor staging used after direct handoff")
    }

    /// Live startup only, before command recording. Retain staged writes if precise sync or
    /// BAR memory is unavailable. The descriptor-use rules are unchanged (vkback-live-cpu.md).
    pub(crate) fn use_direct_descriptors(&mut self) {
        if !self.precise || self.direct {
            return;
        }
        if self.lost || self.cb_gen != 0 || self.serial != 0 || self.submitter.is_some() || self.cb.is_some() || self.setup.is_some()
            || !self.ended.is_empty() || self.stage_head != 0 || !self.epoch_copies.is_empty()
        {
            self.note("direct descriptors require startup (staged writes stay)", String::new);
            return;
        }
        if let Some(w) = self.pending.iter().find(|w| self.sel_of(w.buf).is_none()) {
            let off = w.off;
            self.note("unknown bootstrap descriptor destination (staged writes stay)", || format!("+{off:#x}"));
            return;
        }
        let made = (|| -> Result<(Buf, Buf, Buf), String> {
            let u0 = vk::BufferUsageFlags::RESOURCE_DESCRIPTOR_BUFFER_EXT | vk::BufferUsageFlags::TRANSFER_DST;
            let u1 = vk::BufferUsageFlags::SAMPLER_DESCRIPTOR_BUFFER_EXT | vk::BufferUsageFlags::TRANSFER_DST;
            let us = vk::BufferUsageFlags::STORAGE_BUFFER | vk::BufferUsageFlags::TRANSFER_DST;
            let st = self.strides.as_ref().ok_or("no stride table")?;
            Ok((self.d.buffer_bar(self.dbuf0.size, u0)?, self.d.buffer_bar(self.dbuf1.size, u1)?, self.d.buffer_bar(st.size, us)?))
        })();
        let (b0, b1, bs) = match made {
            Ok(x) => x,
            Err(e) => {
                self.note("direct descriptors unavailable (staged writes stay)", || e);
                return;
            }
        };
        let st = self.strides.as_ref().unwrap().buf;
        let pairs = [(self.dbuf0.buf, b0.buf, self.dbuf0.size), (self.dbuf1.buf, b1.buf, self.dbuf1.size), (st, bs.buf, bs.size)];
        let r = self.d.one_shot(|cb| unsafe {
            // Idle proves completion, not visibility of the earlier fills and copies.
            let before = [vk::MemoryBarrier2::default()
                .src_stage_mask(vk::PipelineStageFlags2::ALL_TRANSFER)
                .src_access_mask(vk::AccessFlags2::TRANSFER_WRITE)
                .dst_stage_mask(vk::PipelineStageFlags2::COPY)
                .dst_access_mask(vk::AccessFlags2::TRANSFER_READ)];
            self.vk.cmd_pipeline_barrier2(cb, &vk::DependencyInfo::default().memory_barriers(&before));
            for (src, dst, size) in pairs {
                self.vk.cmd_copy_buffer(cb, src, dst, &[vk::BufferCopy { src_offset: 0, dst_offset: 0, size }]);
            }
            let after = [vk::MemoryBarrier2::default()
                .src_stage_mask(vk::PipelineStageFlags2::COPY)
                .src_access_mask(vk::AccessFlags2::TRANSFER_WRITE)
                .dst_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS | vk::PipelineStageFlags2::HOST)
                .dst_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::HOST_WRITE)];
            self.vk.cmd_pipeline_barrier2(cb, &vk::DependencyInfo::default().memory_barriers(&after));
        });
        if let Err(e) = r {
            self.note("direct descriptors unavailable (staged writes stay)", || e);
            for b in [b0, b1, bs] {
                self.d.free_buf(b);
            }
            return;
        }
        let sentinel_on = desccheck::sentinel_on();
        let canary = if sentinel_on {
            self.sentinel_prepare().map_err(|e| self.note("dbuf0 sentinel not made", || e)).ok()
        } else {
            None
        };
        let retire_stage = !sentinel_on || canary.is_some();
        let old0 = std::mem::replace(&mut self.dbuf0, b0);
        let old1 = std::mem::replace(&mut self.dbuf1, b1);
        let olds = self.strides.replace(bs).unwrap();
        desccheck::set_bases(self.dbuf0.addr, self.dbuf1.addr);
        // Pending flat views name the old buffers; publish their bytes at the replacement
        // addresses in queue order instead of recording copies into the retired destinations.
        for w in std::mem::take(&mut self.pending) {
            let ptr = if w.buf == old0.buf {
                self.dbuf0.ptr
            } else if w.buf == old1.buf {
                self.dbuf1.ptr
            } else if w.buf == olds.buf {
                self.strides.as_ref().map_or(std::ptr::null_mut(), |b| b.ptr)
            } else {
                std::ptr::null_mut()
            };
            if ptr.is_null() {
                self.fail("staged descriptor write to a buffer the direct switch does not know (dropped)", || format!("+{:#x} len {}", w.off, w.len));
                continue;
            }
            // SAFETY: completed one-shot, no recorded users, same-sized mapped destinations.
            unsafe { std::ptr::copy_nonoverlapping(w.data.as_ptr(), ptr.add(w.off as usize), w.len as usize) };
        }
        match canary {
            Some(c) => {
                self.sentinel = Some((old0, c));
                self.d.free_buf(old1);
                self.d.free_buf(olds);
            }
            None => {
                for b in [old0, old1, olds] {
                    self.d.free_buf(b);
                }
            }
        }
        self.direct = true;
        self.desc_ctx_reset();
        // All bootstrap users completed waited one-shots. Failed sentinel setup does not prove
        // that its last transfer completed, so keep the backing in that diagnostic path.
        if retire_stage {
            self.d.free_buf(self.stage.take().expect("descriptor startup owns staging"));
        }
    }
}
