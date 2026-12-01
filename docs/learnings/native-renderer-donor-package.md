# Native CPU renderer package from VKtory

## First port, 2026-12-01

Compared [8a3cb80…73ee0ab](https://github.com/vktory6/VKtory/compare/8a3cb80a510cbf5c05b75c741db83943dcff98b2...73ee0ab03fb2620b1201ce5243ef851661e9f8a5).
Ship/check as one runtime, after Boxon's staging checkpoint `ca387be`. The
other donor commits are independent fixes or documentation; do not inherit
their whole runtime or their hardware results.

| Donor | Port | Donor component evidence, not Phoenix |
| --- | --- | --- |
| #13 `bddf0c5` | 16-page slot cache, packed flags, redundant lookup/write removal | Execute slot reads 10.33 → 8.54 ms per frame |
| #14 `e08a481` | Flattened root state, reusable ListRec buffers, stack push/rendering data | Recording 634.5 → 510.5 ns per draw |
| #15 `feb6d04` | Dirty binding masks and ordered null writes | Descriptor helper 8.59 → 6.27 ms per frame |
| #34 `5f394a0` | Shared logical heap configuration and safe admission; physical arrays remain shader-ABI-sized | Physical shrink not portable to the current Boxon shader contract |

The ordered four-port diff applies without textual conflicts. Preserve the
staged writer's tape and command order, and keep `queue_write_raw`'s assertion
against staging after a successful direct handoff. #15 marks flat-view writes
before their pending bytes are replayed into BAR; `desc_ctx_reset` clears only
the cached destination context, not the dirty masks. Initial masks stay zero
for null-filled slots. Canonicalizing zero-address buffer descriptors to
`VK_WHOLE_SIZE` also takes the relevant null part of #23 so startup and dirty
clears use valid null blobs. No texel/sparse usage change is inherited here.

Final review fixed two issues before promotion: address-keyed slot retries
cannot be gated by a flag keyed only by heap-local index, and staged nulling
must keep the full clear mask because a staging overflow can lose a clear.
Direct BAR masks still track ordered writes and pending startup descriptors.

## #34: logical count is not the GPU index domain

The existing shader code clamps ordinary guest view indices to `RAW_TWIN-1`,
its null slot. `emit/lower.rs::raw_twin` clamps and ORs the raw offset, then
skips the ordinary clamp, so a valid generated index can be `2*RAW_TWIN-1`.
The CBV route can also carry a high index. A write census cannot prove GPU read
bounds. Cutting the arrays directly to donor counts would omit these null
slots, even with no change in observed CPU writes. Preserve the physical
counts and keys while moving #34's `VKB_HEAP_SLOTS` parsing and early admission
into their common paths. Admit only logical heaps that fit before the flat
service range and nulled boundary. Backend admission covers replay and Wine.

The remaining layout and stage aggregate limit diagnostics are open, not
waived. Actual physical shrink needs versioned in-range null and raw indices
across the translator, compiler and caches, or a descriptor heap mapping with
those same semantics. The donor's one-array task proposes mutable descriptors
or `VK_EXT_descriptor_heap`; compare both against the same handle/offset ABI
and Navi22's actual limits before selecting the next component. This avenue
is deferred while [lighting and GPU performance](../goals/2026-12-31-native-lighting-rt-free.md)
take priority; no descriptor heap architecture change is part of this package.

## Phoenix: matched warm game pair

One callback-off native pair, 360 s each, world90–180, no pictures/trace
captures or fresh shader work in the measurement window. A is the immutable
`ca387be` staging bundle (`20261201-100408`); B is the combined package
before the two review fixes (`20261201-101013`). The final build has the
same feature set; its separate exact-binary game check is below.

| Metric | A | B |
| --- | ---: | ---: |
| Renderer thread CPU clock, ms/frame | 36.67 | 33.01 |
| Renderer schedstat CPU, ms/frame | 36.70 | 33.00 |
| Descriptor helper schedstat CPU, ms/frame | 11.65 | 8.65 |
| Execute slot reads, elapsed ms/frame | 13.93 | 11.80 |
| List slot reads, elapsed ms/frame | 4.19 | 3.83 |
| Pooled slot-read elapsed ns/read (complete log blocks) | 76.16 | 65.74 |
| Draw/dispatch recording, elapsed ms/frame | 7.82 | 6.41 |
| Draw/dispatch recording, elapsed ns/call | 812 | 668 |
| `run_list` inclusive / own elapsed ms/frame | 17.91 / 5.89 | 16.12 / 5.88 |
| Descriptor helper elapsed ms/frame / submit wait | 12.19 / 1.96 | 9.01 / 0.56 |
| PE heap sync, elapsed ms/frame | 13.39 | 14.26 |
| Renderer frame mean ms / FPS | 50.2 / 19.91 | 49.8 / 20.09 |
| p50 / p90 / p95 / p99 / max, ms | 50.1 / 63.3 / 68.4 / 81.8 / 105.1 | 49.3 / 64.1 / 71.0 / 85.8 / 107.8 |

`rcpu` covers all 1,792/1,808 renderer frames and agrees with the
independent per-task counters within 0.05 ms/frame. CPU work savings for
the two measured threads total about 6.69 ms/frame, not their summed wall
time. Recording reports 9,634 vs 9,602 calls per renderer frame; raw slot
reads are ~238k/frame in both arms (65.1% hits) on 1,740 matched complete
log-block frames each. Per-path slot timers count batches, so ns/read is
reported only pooled. Slot write-path invocations are ~83k/frame on both;
this is not the number of mapped BAR stores or their bytes. The lower
helper CPU time is measured; per-binding traffic is not.

The pair shows a clear CPU cost direction, not a reproducible FPS or
footprint gain. p95/p99 worsened in B and host memory-full PSI differed
(0.046% A vs 0.369% B); no causal attribution. Same-client sampled
GTT residency ~12.18 GiB in both; sampled VRAM max 10.063 → 9.797 GiB.
Late PSS 3.242 → 2.827 GiB is one sample per arm, not a run peak or a
descriptor allocation saving. Physical array capacities are unchanged.
Private reports: `E/reports/renderer-cpu-pair.json` and
`E/reports/renderer-memory-pair.*`.

## Promoted final package

Final build: 151 vkback tests passed, 3 ignored; policy 6/6; runnable
tools built. Exact `E/bin-renderer-pack-final` ran `20261201-101702` for
360 s (normal timeout 124). The intended Unix module was mapped. After
world196 the test requested a scripted cutscene skip, then saved a
game-window image: indoor character, window, texturing, sunlight and
shadow geometry intact. No new heap-admission, staging, device-loss or
panic message was found. Mixer cleanup had an unchanged default sink.

Before interventions, all 1,863 world90–180 frames were warm: **30.49
ms/frame renderer on-CPU**, pooled slots **62.61 ns/read** (complete
blocks) and recording **598 ns/call** elapsed. Frame time 48.3 ms mean
(20.71 fps), p50/90/95/99/max 48.2/58.5/61.5/70.2/107.9 ms. This is
one corroborating final-build diagnostic, not a second controlled pair
or evidence that the two correctness fixes account for the difference.
The paired CPU savings and exact game check support promotion. There is
no claim of consistently sub-33 CPU time across scenes, 30 rendered FPS,
fully conformant descriptor limits, or measured BAR byte traffic.

Private final evidence: `E/quiet/renderer-B-final`,
`E/reports/renderer-cpu-final.json`, and the final bundle's source/binary
manifests. Subsequent Lighting / RT-free work uses this package as its
original-RT control.

Private source and measurement handoff: `E/reports/renderer-donor-deps.md`,
`E/reports/descriptor-bound.md`. `E` is the [goal's](../goals/2026-11-30-native-memory-residency.md)
private evidence root.
