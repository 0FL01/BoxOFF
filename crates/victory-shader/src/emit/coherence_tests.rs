//! Cross-wave texel-buffer coherence across a group barrier, including the
//! image intrinsics used by RADV's descriptor-heap backend. Adapted from
//! AnyXboxX4309c955, third_party/victory/.../emit/coherence_tests.rs (PR409).
//! Keep typed and RAW_TYPED_LOADS arms separate; neither test changes defaults.

use super::host::{Dispatch, Host, Root, View};
use super::{HostShader, Target, emit};
use crate::native::{
    ComputeIo, HwStage, NativeProgram, ResourceType, RootParam, RootType, StageIo, UsedResource,
};
use crate::{Container, dxbc, io, ir, resource, structure};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_R16_UINT, DXGI_FORMAT_R32_TYPELESS};

const THREADS: u32 = 1024;
const ROUNDS: u32 = 8;
const RUNS: usize = 20;

fn mubuf_idxen(op: u32, vdata: u32, vaddr: u32, srsrc: u32) -> [u32; 2] {
    [
        0x38 << 26 | op << 18 | 1 << 13,
        0x80 << 24 | (srsrc >> 2) << 16 | vdata << 8 | vaddr,
    ]
}

/// Sixteen wave64 waves, with the reader nine waves away (opposite parity).
/// An even wave distance can hide a cross-CU L0-coherence defect on a WGP.
fn shader(image: bool) -> HostShader {
    const WAIT_VM: u32 = 0xBF8C_3F70;
    const WAIT_LGKM: u32 = 0xBF8C_C07F;
    let mut w = vec![
        0xBE85_0380, // s_mov_b32 s5, 0
        0x3D << 26 | (if image { 0x03 } else { 0x02 }) << 18 | 8 << 6 | 2,
        125 << 25, // table[0] -> s[8:11]
        0x3D << 26 | 0x02 << 18 | 24 << 6 | 2,
        125 << 25 | 32, // table[1] -> s[24:27]
        WAIT_LGKM,
        0x4A04_00FF,
        576, // v2 = (thread + 576) & 1023
        0x3604_04FF,
        THREADS - 1,
        0x7E0A_0280, // v5 = stale count
        0xBE94_0380, // s20 = round
    ];
    if image {
        w.extend([
            0x7E20_0302, // v16 = neighbour x (v2)
            0x7E22_0280, // v17 = y = 0
            0x7E24_0300, // v18 = our x (v0)
            0x7E26_0280, // v19 = y = 0
        ]);
    }
    let load = if image {
        [0xF000_0000 | 1 << 3 | 1 << 8, 16 | 6 << 8 | 2 << 16]
    } else {
        mubuf_idxen(0x80, 6, 2, 8)
    };
    let store = if image {
        [
            0xF000_0000 | 8 << 18 | 1 << 3 | 1 << 8,
            18 | 3 << 8 | 2 << 16,
        ]
    } else {
        mubuf_idxen(0x87, 3, 0, 8)
    };
    let top = w.len();
    w.extend(load);
    w.push(WAIT_VM);
    if image {
        // Normal f32 bit patterns, not denormals subject to store flushing.
        w.extend([0x8015_FF14, 0x3F80_0001]);
    } else {
        w.push(0x8015_8114); // s21 = round + 1
    }
    w.extend([0x7E06_0215, 0x7E08_0215]);
    w.extend(store);
    w.extend([WAIT_VM, 0xBBFD_0000, 0xBF8A_0000]); // wait stores; s_barrier
    w.extend(load);
    w.push(WAIT_VM);
    if !image {
        w.extend([0x360C_0CFF, 0xFFFF]);
    }
    w.extend([
        0x7D8A_0C15, // neighbour's word != round + 1
        0x500A_0A80, // increment v5 for mismatching lanes
        0xBF8A_0000, // finish all reads before next round's writes
        0x8014_8114,
        0xBF0A_8814, // round < 8
    ]);
    let back = top as i32 - (w.len() as i32 + 1);
    w.push(0xBF85_0000 | (back as u32 & 0xFFFF));
    w.push(0x3412_0082); // byte offset = thread * 4
    w.extend([
        0x38 << 26 | 0x1C << 18 | 1 << 12,
        0x80 << 24 | 6 << 16 | 5 << 8 | 9,
        0x7E0C_0214, // v6 = final round count; proves every lane executed
        0x4A12_12FF, // v9 += THREADS * 4 (second half of raw output)
        THREADS * 4,
        0x38 << 26 | 0x1C << 18 | 1 << 12,
        0x80 << 24 | 6 << 16 | 6 << 8 | 9,
        0xBF81_0000,
    ]);
    let used = |off, stride| UsedResource {
        kind: ResourceType::Uav,
        root: RootType::Table,
        table_offset_dwords: off,
        lower_bound: off / 8,
        stride,
        dwords: 4,
        user_data: 4,
        slot: 0,
    };
    let n = NativeProgram {
        stage: HwStage::Cs,
        wave64: true,
        vgprs: 24,
        layout: vec![RootParam {
            root: RootType::Table,
            table_offset_dwords: 0,
            sgprs: 1,
            base_register: 0,
            user_data: 4,
            slot: 0,
        }],
        used: vec![
            UsedResource {
                dwords: if image { 8 } else { 4 },
                ..used(0, if image { 0 } else { 4 })
            },
            used(8, 1),
        ],
        io: StageIo::Cs(ComputeIo {
            rsrc2: 5 << 1,
            threads: [THREADS, 1, 1],
        }),
        code: w.iter().flat_map(|x| x.to_le_bytes()).collect(),
    };
    let p = ir::build(&n.code, n.wave64, n.vgprs).expect("ir");
    let res = resource::track(&p, &n.layout, n.stage).expect("resources");
    let io = io::raise(&p, &n).expect("io");
    let st = structure::structure(&p).expect("structure");
    let bytes = dxbc::build(&[]);
    let c = Container::parse(&bytes).expect("container");
    emit(&c, &n, &p, &st, &io, &res, Target::ANY).expect("emit")
}

fn cross_wave_reads(raw: bool, image: bool) {
    static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let shader = super::with_raw_typed_loads(raw, || shader(image));
    // This regression must not succeed by silently skipping the hardware path.
    let host = Host::new(false).expect("SM 6.6 hardware device required");
    let (root, pso) = host.compute_pipeline(&shader).expect("pipeline");
    let words = vec![0u32; THREADS as usize / 2];
    let zeros = vec![0u32; 2 * THREADS as usize];
    let views = [
        if image {
            View::TextureUav(THREADS, 1)
        } else {
            View::TypedUav {
                data: &words,
                format: DXGI_FORMAT_R16_UINT,
                elem_bytes: 2,
            }
        },
        View::TypedUav {
            data: &zeros,
            format: DXGI_FORMAT_R32_TYPELESS,
            elem_bytes: 4,
        },
    ];
    let mut stale = 0u64;
    for _ in 0..RUNS {
        let mut roots = vec![(
            0,
            Root::Constants(vec![0; shader.user_data_dwords().max(1) as usize]),
        )];
        if shader.stride_table {
            let mut strides = vec![2 | super::VIEW_INTEGER | super::VIEW_D16, 1];
            strides.resize(256, 0);
            roots.push((
                1,
                Root::View {
                    srv: true,
                    data: strides,
                },
            ));
        }
        let out = host
            .dispatch(
                &root,
                &pso,
                &Dispatch {
                    roots,
                    views: &views,
                    samplers: &[],
                    groups: [1, 1, 1],
                },
            )
            .expect("dispatch");
        assert_eq!(out.len(), 2);
        assert_eq!(out[1].len(), 2 * THREADS as usize);
        let (counts, completed) = out[1].split_at(THREADS as usize);
        assert!(
            completed.iter().all(|&n| n == ROUNDS),
            "every lane must finish all rounds"
        );
        assert!(counts.iter().all(|&n| n <= ROUNDS));
        stale += counts.iter().map(|&n| u64::from(n)).sum::<u64>();
    }
    eprintln!(
        "image={image} raw={raw}: {stale} stale reads / {} ({RUNS} dispatches, {THREADS} threads, {ROUNDS} rounds)",
        RUNS as u32 * THREADS * ROUNDS
    );
    assert_eq!(
        stale, 0,
        "cross-wave texel-buffer reads must see preceding writes"
    );
}

#[test]
fn typed_texel_buffer_is_coherent_across_waves() {
    cross_wave_reads(false, false);
}

#[test]
fn raw_typed_workaround_is_coherent_across_waves() {
    cross_wave_reads(true, false);
}

#[test]
fn storage_image_is_coherent_across_waves() {
    cross_wave_reads(false, true);
}
