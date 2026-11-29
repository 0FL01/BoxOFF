//! Regression fixtures adapted from BrayanOfficiel/VIctory-linux 9bd3565d2eaf,
//! victory-corgi batch 26 (GPL-3.0-or-later). Synthetic GFX10 code only.

use super::{HostShader, Target};
use crate::native::{
    ComputeIo, HwStage, NativeProgram, ResourceType, RootParam, RootType, StageIo, UsedResource,
};

fn program(body: &[u32], threads: u32, wave64: bool) -> NativeProgram {
    let mut words = vec![
        0xbe85_0380, // s5 = 0; s4 is the table's user SGPR
        0xf408_0202,
        0xfa00_0000, // s_load_dwordx4 s[8:11], s[4:5], 0
        0x7e02_0200,
        0x7e04_0201,
        0x7e06_0202,
        0x7e08_0203, // v1..4 = s0..3
    ];
    words.extend_from_slice(body);
    words.push(0xbf81_0000);
    NativeProgram {
        stage: HwStage::Cs,
        wave64,
        vgprs: 16,
        layout: vec![
            RootParam {
                root: RootType::Constants,
                table_offset_dwords: 0,
                sgprs: 4,
                base_register: 0,
                user_data: 0,
                slot: 0,
            },
            RootParam {
                root: RootType::Table,
                table_offset_dwords: 0,
                sgprs: 1,
                base_register: 0,
                user_data: 4,
                slot: 1,
            },
        ],
        used: vec![UsedResource {
            kind: ResourceType::Uav,
            root: RootType::Table,
            table_offset_dwords: 0,
            lower_bound: 0,
            stride: 0,
            dwords: 4,
            user_data: 4,
            slot: 1,
        }],
        io: StageIo::Cs(ComputeIo {
            rsrc2: 5 << 1,
            threads: [threads, 1, 1],
        }),
        code: words.into_iter().flat_map(u32::to_le_bytes).collect(),
    }
}

fn valu(body: &[u32]) -> NativeProgram {
    let mut words = body.to_vec();
    words.extend([0xe070_0000, 0x8002_0000]); // buffer_store_dword v0, off, s[8:11], 0
    program(&words, 1, false)
}

fn lower(p: &NativeProgram, width: Option<u32>) -> HostShader {
    let target = match width {
        Some(w) => Target {
            lanes_min: w,
            lanes_max: w,
            ..Target::ANY
        },
        None => Target::ANY,
    };
    super::tests::emit_for(p, target).expect("batch fixture lowers")
}

fn signed_scalar() -> NativeProgram {
    valu(&[
        0x8106_0100,
        0x8507_8081, // add_i32, s7 = SCC ? 1 : 0
        0x7e0a_0206,
        0xe070_0004,
        0x8002_0500,
        0x8186_0100,
        0x850c_8082, // sub_i32, s12 = SCC ? 2 : 0
        0x7e0a_0206,
        0xe070_0008,
        0x8002_0500,
        0x8807_0c07,
        0xbe86_0300,
        0xb786_0001,
        0x850c_8084, // addk +1
        0x7e0a_0206,
        0xe070_000c,
        0x8002_0500,
        0x8807_0c07,
        0xbe86_0300,
        0xb786_ffff,
        0x850c_8088, // addk -1
        0x7e0a_0206,
        0xe070_0010,
        0x8002_0500,
        0x8807_0c07,
        0x7e00_0207,
    ])
}

#[test]
fn signed_scalar_scc_lowers_without_missing_flags() {
    assert!(!lower(&signed_scalar(), None).dxil.is_empty());
}

fn div_fixup() -> NativeProgram {
    // q, denominator, numerator are independent root inputs, not a precomputed
    // division sequence which could hide a NaN-q / zero-or-infinity corner.
    valu(&[0xd55f_0000, 0x040e_0501]) // v_div_fixup_f32 v0, v1, v2, v3
}

#[test]
fn div_fixup_corner_program_lowers_without_gpu() {
    assert!(!lower(&div_fixup(), None).dxil.is_empty());
}

fn bpermute(threads: u32, offset: u16, branch: bool) -> NativeProgram {
    let mut body = vec![
        0x4a02_00ff,
        1000, // v1 = local thread ID + 1000
        0x3a04_0000,
        0x3404_0482, // v2 = (v0 ^ s0) << 2
        0x7e06_02ff,
        0x5555_5555, // sentinel v3
        0x7d88_0001,
        0xbe8c_246a, // EXEC = v0 < s1, saved in s12:13
    ];
    if branch {
        body.push(0xbf88_0002);
    }
    body.extend([
        0xdacc_0000 | u32::from(offset),
        0x0300_0102,
        0xbefe_040c, // restore EXEC
        0x3408_0082,
        0xe070_1000,
        0x8002_0304, // UAV[v0] = v3
    ]);
    program(&body, threads, true)
}

#[test]
fn bpermute_is_half_local_on_native_and_split_hosts() {
    for width in [32, 64] {
        assert!(!lower(&bpermute(128, 4, true), Some(width)).dxil.is_empty());
    }
}

fn scatter(threads: u32, collide: bool, twice: bool) -> NativeProgram {
    let mut p = bpermute(threads, 0, collide && !twice);
    let mut code: Vec<u32> = p
        .code
        .chunks_exact(4)
        .map(|w| u32::from_le_bytes(w.try_into().unwrap()))
        .collect();
    let distinct_halves = threads == 64 && !collide;
    if collide || distinct_halves {
        let addr = code.iter_mut().find(|w| **w == 0x3a04_0000).unwrap();
        *addr = if distinct_halves {
            0x2c04_0085
        } else {
            0x7e04_0280
        };
    }
    let op = code.iter().position(|&w| w == 0xdacc_0000).unwrap();
    code[op] = 0xdac8_0000;
    if twice {
        code.splice(op + 2..op + 2, [0x3404_0082, 0xdac8_0004, 0x0300_0302]);
    }
    p.code = code.into_iter().flat_map(u32::to_le_bytes).collect();
    p
}

#[test]
fn scatter_lowers_without_an_lds_allocation_on_native_and_split_hosts() {
    for width in [32, 64] {
        assert!(
            !lower(&scatter(128, true, true), Some(width))
                .dxil
                .is_empty()
        );
    }
}

#[cfg(windows)]
mod gpu {
    use super::super::host::{Dispatch, Host, Root, View};
    use super::*;

    fn run(
        p: &NativeProgram,
        width: Option<u32>,
        inputs: &[[u32; 4]],
        dwords: u32,
    ) -> Vec<Vec<u32>> {
        let host = Host::new(false).expect("hardware adapter required for batch regression");
        assert!(!inputs.is_empty(), "a GPU regression must execute inputs");
        if let Some(width) = width {
            assert!(
                host.target().runs(width),
                "requested unsupported hardware wave{width}"
            );
        }
        let mut cs = lower(p, width);
        if let Ok(mut v) = super::super::validator::Validator::load(
            super::super::validator::Validator::default_path().as_deref(),
        ) {
            v.validate(&mut cs.dxil).expect("valid batch DXIL");
        }
        let (root, pso) = host.compute_pipeline(&cs).expect("batch PSO");
        let results: Vec<Vec<u32>> = inputs
            .iter()
            .map(|input| {
                let mut data = vec![0; cs.user_data_dwords().max(1) as usize];
                for u in &cs.user_data {
                    data[u.index as usize] = match (u.root, u.slot) {
                        (RootType::Constants, 0) => input[u.dword as usize],
                        (RootType::Table, 1) => 0,
                        _ => panic!("unexpected fixture user data"),
                    };
                }
                host.dispatch(
                    &root,
                    &pso,
                    &Dispatch {
                        roots: vec![(0, Root::Constants(data))],
                        views: &[View::RawUav(dwords)],
                        samplers: &[],
                        groups: [1, 1, 1],
                    },
                )
                .expect("batch dispatch")[0]
                    .clone()
            })
            .collect();
        assert_eq!(results.len(), inputs.len(), "no vacuous input/readback zip");
        for result in &results {
            assert_eq!(
                result.len(),
                dwords as usize,
                "every GPU readback is complete"
            );
        }
        eprintln!(
            "GPU executed wave={width:?}: {} cases, {dwords} output dwords each",
            results.len()
        );
        results
    }

    fn supported_widths() -> Vec<u32> {
        let host = Host::new(false).expect("hardware adapter for wave regression");
        let target = host.target();
        let mut widths = Vec::new();
        for width in [32, 64] {
            if target.runs(width) {
                widths.push(width);
            } else {
                eprintln!("hardware lacks wave{width}; that width is explicitly skipped");
            }
        }
        assert!(!widths.is_empty(), "no hardware width executed");
        eprintln!("GPU wave regression widths actually scheduled: {widths:?}");
        widths
    }

    #[test]
    fn signed_scalar_arithmetic_preserves_scc() {
        let unsigned = valu(&[
            0x8006_0100,
            0x8507_8081,
            0x7e0a_0206,
            0xe070_0004,
            0x8002_0500,
            0x7e00_0207,
        ]);
        assert_eq!(run(&unsigned, None, &[[u32::MAX, 1, 0, 0]], 2)[0], [1, 0]);
        let cases = [
            (i32::MAX, 1),
            (i32::MAX, -1),
            (i32::MIN, 1),
            (i32::MIN, -1),
            (i32::MAX, i32::MAX),
            (i32::MIN, i32::MIN),
            (0, i32::MIN),
            (-1, 1),
            (0, 1),
            (1, -1),
            (0, 0),
        ];
        let inputs = cases.map(|(a, b)| [a as u32, b as u32, 0, 0]);
        for ((a, b), got) in cases
            .into_iter()
            .zip(run(&signed_scalar(), None, &inputs, 5))
        {
            let (sum, add) = a.overflowing_add(b);
            let (diff, sub) = a.overflowing_sub(b);
            let (inc, up) = a.overflowing_add(1);
            let (dec, down) = a.overflowing_add(-1);
            let flags =
                u32::from(add) | u32::from(sub) << 1 | u32::from(up) << 2 | u32::from(down) << 3;
            assert_eq!(
                got,
                [flags, sum as u32, diff as u32, inc as u32, dec as u32],
                "a={a} b={b}"
            );
        }
    }

    #[test]
    fn div_fixup_corners_prioritize_operands_over_nan_quotient() {
        let cases = [
            (0x7fc00000, 0x3f800000, 0x00000000, 0x00000000),
            (0x7fc00000, 0xbf800000, 0x00000000, 0x80000000),
            (0x7fc00000, 0xbf800000, 0x80000000, 0x00000000),
            (0x7fc00000, 0x7f800000, 0x3f800000, 0x00000000),
            (0x7fc00000, 0xff800000, 0x40400000, 0x80000000),
            (0x7fc00000, 0x00000000, 0x3f800000, 0x7f800000),
            (0x7fc00000, 0x3f800000, 0x7f800000, 0x7f800000),
            (0x7fc00000, 0x3f800000, 0x3f800000, 0x7f800000),
            (0x7fc00000, 0x00000000, 0x00000000, 0xffc00000),
            (0x7fc00000, 0x7f800000, 0x7f800000, 0xffc00000),
            (0x40000000, 0x3f800000, 0x7fa00000, 0x7fe00000),
            (0x40000000, 0xffa00000, 0x3f800000, 0xffe00000),
        ];
        let inputs = cases.map(|(q, d, n, _)| [q, d, n, 0]);
        for ((q, d, n, expected), got) in cases.into_iter().zip(run(&div_fixup(), None, &inputs, 1))
        {
            assert_eq!(got, [expected], "q={q:#x} den={d:#x} num={n:#x}");
        }
    }

    #[test]
    fn ds_swizzle_reads_only_active_compute_lanes() {
        let value = 0xdead_beef;
        for (offset, threads, narrow, expected) in [
            (0x041f, 1, false, 0),
            (0x041f, 2, true, 0),
            (0x80b1, 2, true, 0),
            (0x041f, 2, false, value),
            (0x80b1, 2, false, value),
        ] {
            let mut words = vec![0x7e0a_0280]; // v5 = 0
            if narrow {
                words.push(0x7da4_0080);
            } // EXEC = local ID == 0
            words.extend([0xd8d4_0000 | offset, 0x0500_0001]);
            words.extend([0x7da4_0080, 0x7e00_0305, 0xe070_0000, 0x8002_0000]);
            assert_eq!(
                run(
                    &program(&words, threads, false),
                    None,
                    &[[value, 0, 0, 0]],
                    1
                )[0],
                [expected],
                "offset={offset:#x} threads={threads} narrowed={narrow}"
            );
        }
    }

    #[test]
    fn bpermute_reads_active_sources_within_each_half() {
        let widths = supported_widths();
        for (threads, offset, branch) in [
            (64, 0, false),
            (64, 128, false),
            (32, 4, false),
            (17, 0, false),
            (96, 0, true),
            (128, 4, true),
        ] {
            let inputs = [(32, threads), (31, threads), (1, threads - 5), (31, 13)]
                .map(|(mask, limit)| [mask, limit, 0, 0]);
            for &width in &widths {
                for (input, got) in inputs.into_iter().zip(run(
                    &bpermute(threads, offset, branch),
                    Some(width),
                    &inputs,
                    threads,
                )) {
                    let [mask, limit, _, _] = input;
                    let want: Vec<u32> = (0..threads)
                        .map(|t| {
                            if t >= limit {
                                return 0x5555_5555;
                            }
                            let src = (t & !31)
                                + (((t ^ mask).wrapping_mul(4).wrapping_add(u32::from(offset))
                                    >> 2)
                                    & 31);
                            if src < threads && src < limit {
                                src + 1000
                            } else {
                                0
                            }
                        })
                        .collect();
                    assert_eq!(
                        got, want,
                        "wave{width} threads={threads} offset={offset} branch={branch} inputs={input:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn scatter_selects_the_highest_active_sender_per_half() {
        let widths = supported_widths();
        for (threads, collide, twice) in [
            (32, false, false),
            (64, false, false),
            (64, true, false),
            (128, true, true),
        ] {
            let inputs = [threads, threads - 5, 1].map(|active| [1, active, 0, 0]);
            for &width in &widths {
                for (input, got) in inputs.into_iter().zip(run(
                    &scatter(threads, collide, twice),
                    Some(width),
                    &inputs,
                    threads,
                )) {
                    let active = input[1];
                    let step = |data: &[u32], second: bool| {
                        let mut out = vec![0x5555_5555; threads as usize];
                        out[..active as usize].fill(0);
                        for sender in 0..active {
                            let addr = if second {
                                sender + 1
                            } else if threads == 64 && !collide {
                                sender >> 5
                            } else if collide {
                                0
                            } else {
                                sender ^ 1
                            };
                            let dst = (sender & !31) | (addr & 31);
                            if dst < active {
                                out[dst as usize] = data[sender as usize];
                            }
                        }
                        out
                    };
                    let mut want = step(&(1000..1000 + threads).collect::<Vec<_>>(), false);
                    if twice {
                        want = step(&want, true);
                    }
                    assert_eq!(
                        got, want,
                        "wave{width} threads={threads} active={active} collide={collide} twice={twice}"
                    );
                }
            }
        }
    }
}
