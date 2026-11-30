// SPDX-License-Identifier: GPL-3.0-or-later
//! CPU-only comparison of the actual umem radix lookup with a 64 KiB
//! flat-index candidate. Stable mapping snapshots only, not a pager.
#![allow(dead_code)]
#[path = "../../greenfield/umem/src/lockwait.rs"]
mod lockwait;
#[path = "../../greenfield/umem/src/lookup.rs"]
mod lookup;
use lookup::{Lookup, RecordData};
use std::{hint::black_box, time::Instant};

const UNIT: u64 = 65536;
const WINDOW: usize = (1usize << 37) / UNIT as usize;
const BASE: u64 = 1 << 32;
const COUNT: usize = 16384;
const QUERIES: usize = 2_000_000;
const FALLBACK: u32 = u32::MAX;

// 0 means hole; 1.. records; MAX means a mixed 64 KiB unit must use radix.
struct Index {
    slots: Vec<u32>,
    records: Vec<RecordData>,
}
impl Index {
    fn new() -> Self {
        Self { slots: vec![0; WINDOW], records: Vec::new() }
    }
    fn add(&mut self, r: RecordData) {
        let k = (r.start / UNIT) as usize;
        assert!(r.start + r.len <= ((k + 1) as u64) * UNIT);
        if r.start % UNIT == 0 && r.len == UNIT {
            assert_eq!(self.slots[k], 0);
            self.records.push(r);
            self.slots[k] = self.records.len() as u32;
        } else {
            assert!(self.slots[k] == 0 || self.slots[k] == FALLBACK);
            self.slots[k] = FALLBACK;
        }
    }
    fn get(&self, radix: &Lookup, at: u64) -> Option<RecordData> {
        let slot = *self.slots.get((at / UNIT) as usize)?;
        match slot {
            0 => None,
            FALLBACK => radix.get(at),
            n => Some(self.records[n as usize - 1]),
        }
    }
}
fn rec(at: u64, len: u64, owner: u64) -> RecordData {
    RecordData { start: at, len, buffer: 1, buffer_offset: at,
        device_base: 1 << 40, run: len, backing: (1 << 42) + owner * UNIT,
        memory: owner / 64 + 1, memory_off: owner % 64 * UNIT,
        memory_size: 64 * UNIT, kind: owner % 3 }
}
fn random(s: &mut u64) -> u64 {
    *s ^= *s << 13; *s ^= *s >> 7; *s ^= *s << 17; *s
}
fn measure(q: &[u64], mut get: impl FnMut(u64) -> Option<RecordData>) -> (f64,u64) {
    let start = Instant::now();
    let mut sum = 0u64;
    for &at in q {
        if let Some(r) = black_box(get(black_box(at))) {
            sum = sum.wrapping_add(r.backing + at - r.start + r.memory_off + r.kind);
        }
    }
    (start.elapsed().as_secs_f64()*1e9/q.len() as f64, black_box(sum))
}
fn main() {
    for mixed in [false,true] {
        let radix = Lookup::new();
        let mut idx = Index::new();
        let start = Instant::now();
        let mut live = 0;
        for k in 0..COUNT {
            if k % 7 == 0 { continue; }
            let a = BASE + k as u64 * UNIT;
            // Two different VA regions can refer to the same physical owner.
            let owner = (k % (COUNT/2)) as u64;
            let rs = if mixed && k % 5 == 0 {
                vec![rec(a,4096,owner),rec(a+32768,16384,owner)]
            } else { vec![rec(a,UNIT,owner)] };
            for r in rs { radix.insert(r).unwrap(); idx.add(r); live += 1; }
        }
        println!("setup mixed={mixed} records={live} index_bytes={} record_bytes={} setup_ms={:.3}",
            idx.slots.len()*4, idx.records.capacity()*std::mem::size_of::<RecordData>(),start.elapsed().as_secs_f64()*1000.);
        let mut seed=0x123456789abcdefu64;
        for scattered in [false,true] {
            let q:Vec<u64>=(0..QUERIES).map(|n|{
                let v=random(&mut seed);
                let k=if scattered {v as usize % COUNT} else {(n/64)%COUNT};
                BASE+k as u64*UNIT+(v>>32)%UNIT
            }).collect();
            for &a in &q { assert_eq!(radix.get(a),idx.get(&radix,a)); }
            for trial in 0..4 {
                let (a,b)=if trial%2==0 {
                    (measure(&q,|a|radix.get(a)),measure(&q,|a|idx.get(&radix,a)))
                } else {
                    let b=measure(&q,|a|idx.get(&radix,a));
                    (measure(&q,|a|radix.get(a)),b)
                };
                assert_eq!(a.1,b.1);
                println!("mixed={mixed} scattered={scattered} trial={trial} radix_ns={:.3} flat_ns={:.3} checksum={}",a.0,b.0,a.1);
            }
        }
    }
}
