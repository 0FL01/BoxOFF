//! Read-only operand sample after the exact stock Resolve. Reuse the tail of
//! the matching producer's sky report; no image descriptor is bound here.

use super::{BufferInput, Published, VulkanBackend, sky, vk};

const OUTPUTS: [u32; 5] = [176, 184, 152, 160, 168];
const MAIN_BYTE: u64 = 44;
const SECONDARY_BYTE: u64 = 672;
const REPORT_END: u64 = 60;

type Output = (u32, Option<(u32, Published, vk::ImageView)>);

pub(super) struct Record {
    frame: u64,
    pub(super) serial: Option<u64>,
    pipe: u64,
    event: u64,
    cb_gen: u64,
    list: Option<u64>,
    mark: Option<u32>,
    producer: sky::Producer,
    producer_serial: Option<u64>,
    inputs: [BufferInput; 3],
    outputs: [Output; OUTPUTS.len()],
}

impl VulkanBackend {
    pub(super) fn lighting_resolve_contract(&mut self, cb: vk::CommandBuffer, id: u64) {
        let Some((sample, producer)) = self.lighting.as_ref().and_then(|l| l.sample.as_ref()).and_then(|s| s.fresh(self.frame_no)) else {
            self.note("lighting Resolve contract needs a fresh sky producer", String::new);
            return;
        };
        if sample.resolved_producer == Some(producer.frame) { return; }
        let Some(token) = sky::token(self.frame_no) else { return };
        let outputs = OUTPUTS.map(|offset| (offset, self.lighting_binding(1, offset, 1)));
        let inputs = [
            self.lighting_buffer(0, 184, false, 8),
            self.lighting_buffer(1, 224, true, 48),
            // Both stock CBV accesses load the whole vec4. Check its full range
            // even though the helper needs only one word of each.
            self.lighting_buffer(0, 960, true, SECONDARY_BYTE + 16),
        ];
        let [Some(factor), Some(main), Some(secondary)] = inputs else {
            let frame = self.frame_no;
            self.note("lighting Resolve contract inputs unavailable", || format!("frame {frame}, pipe {id:#x}, sky frame {}, inputs {inputs:?}, UAVs {outputs:?}", producer.frame));
            return;
        };
        let sample = self.lighting.as_mut().unwrap().sample.as_mut().unwrap();
        let offset = sky::Sample::offset(producer.slot);
        let host = sample.readback(offset + sky::REPORT_BYTES, REPORT_END - sky::REPORT_BYTES);
        let binding = &mut sample.pass.sets[producer.slot];
        let mark = self.marks.last().and_then(|&(index, label, generation)| {
            (self.marks_on && self.marks.len() < crate::MK_CAP as usize
                && label == "op: dispatch" && generation == self.cb_gen).then_some(index)
        });
        binding.resolve = Some(Record {
            frame: self.frame_no,
            serial: None,
            pipe: id,
            event: self.cur_seq,
            cb_gen: self.cb_gen,
            list: self.status.last().map(|s| s.list),
            mark,
            producer,
            producer_serial: binding.serial,
            inputs: [factor, main, secondary],
            outputs,
        });
        sample.resolved_producer = Some(producer.frame);
        let pass = (sample.resolve.pipeline, sample.resolve.layout);
        let addresses = [factor.location.device_address,
            main.location.device_address + MAIN_BYTE,
            secondary.location.device_address + SECONDARY_BYTE,
            sample.buffer.addr + offset + sky::TOKEN_BYTE];
        let mut push = [0u32; 9];
        for (pair, addr) in push.chunks_exact_mut(2).zip(addresses) {
            pair.copy_from_slice(&[addr as u32, (addr >> 32) as u32]);
        }
        push[8] = token;
        let bytes = push.map(u32::to_le_bytes);

        self.dispatch_lighting_sample(cb, "op: lighting Resolve contract sample", pass, None, bytes.as_flattened(), host);
    }

    pub(super) fn collect_resolve_contracts(&mut self, done: u64) {
        for i in 0..sky::SETS as usize {
            let Some(sample) = self.lighting.as_mut().and_then(|l| l.sample.as_mut()) else { return };
            let slot = &mut sample.pass.sets[i].resolve;
            let Some(serial) = slot.as_ref().and_then(|r| r.serial).filter(|&s| s <= done) else { continue };
            let r = slot.take().unwrap();
            let p = unsafe { sample.buffer.ptr.add(sky::Sample::offset(i) as usize) };
            let words = unsafe { p.cast::<[u32; REPORT_END as usize / 4]>().read_volatile() };
            let [sky_token, observed_sky_token, token] = [words[8], words[13], words[14]];
            let producer = r.producer.frame;
            let producer_serial = r.producer_serial.unwrap_or(serial);
            if Some(token) != sky::token(r.frame) || Some(sky_token) != sky::token(producer) || observed_sky_token != sky_token {
                self.note("lighting Resolve contract sample not produced", || format!(
                    "frame {} serial {serial} token {token}, sky frame {producer} serial {producer_serial} token {sky_token} observed {observed_sky_token}", r.frame));
                continue;
            }
            let sky: [u32; 8] = words[..8].try_into().unwrap();
            let factors = [f32::from_bits(words[9]), f32::from_bits(words[10])];
            self.note("lighting Resolve contract GPU sample", || format!(
                "frame {} serial {serial} token {token} pipe {:#x} event {} cb_gen {} list {:?} dispatch_mark {:?}; sky frame {producer} serial {producer_serial} token {observed_sky_token} {:?} (RGB/count/M0..M3), Miss factor {:?}; R0/R1 {factors:?} bits {:08x?}; selectors main/secondary {:08x?}; inputs (0+184, 1+224, 0+960) {:?}; UAVs root1 {:?}",
                r.frame, r.pipe, r.event, r.cb_gen, r.list, r.mark, sky.map(f32::from_bits), r.producer.factor, &words[9..11], &words[11..13], r.inputs, r.outputs));
        }
    }
}
