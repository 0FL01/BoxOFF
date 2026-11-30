# Goal: Linux/RDNA2 compatibility and controllable-world bring-up

**Historical D3D12-era Boxon documentation.** The current implementation is [native Vulkan](https://github.com/0FL01/Boxon/blob/main/docs/goals/2026-11-30-native-vulkan.md); the old source is preserved in [legacy-d3d12](https://github.com/0FL01/Boxon/tree/legacy-d3d12). Input code and old launch procedures are not automatically active in the new backend.

Status: closed by user; compatibility milestones verified, full objective unmet
Source: user P0–P5 compatibility/Quick Boot work packages, R7–R23 follow-ups and Performance R&D pivot
Last updated: 2026-11-30

## Objective

Reach a correctly rendered, controllable GTA VI world under Boxon/Linux/RX 6700 XT,
then improve startup, physical memory pressure and sustained performance using
measured, scoped corrections. Basic jail-room camera/locomotion is verified;
universal rendering correctness and playable FPS are **not**.

This file is the current execution index, not an experiment diary. Read the
contract before changing runtime, driver, input, caches or profiling scope.

## Index

| Document | Owns |
|---|---|
| [Execution contract](linux-rdna2-bringup/contract.md) | Finish line, R1–R23 status ledger, constraints and change envelope |
| [Performance R&D closeout](linux-rdna2-bringup/performance-rd.md) | P0–P3 results, rejected approaches and unresolved measurements |
| [Compatibility and control](linux-rdna2-bringup/compatibility.md) | Resolved stack/translator/ABI/storage/input outcomes and primary evidence |
| [Memory and performance](linux-rdna2-bringup/memory-performance.md) | R11–R15/R21, measured component fixes and rejected/tradeoff experiments |
| [GPU profiling](linux-rdna2-bringup/gpu-profiling.md) | R22 tools/cache gates, gameplay capture, **data-loss verdict** and attribution limits |
| [Mesa baseline](linux-rdna2-bringup/mesa-baseline.md) | R23 stock/patched builds, coherence regression, local adoption/preparation and deferred donors |
| [Material history](linux-rdna2-bringup/history.md) | Completed milestones, superseded approval boundaries and historical limitations |
| [Technical evidence log](../linux-rdna2.md) | Earlier source comparisons, preparation commands and detailed dated measurements |

## Current execution authority

The 2026-11-30 architecture directive expanded memory/submission scope; the later
user instruction closes execution for all current goals with cleanup/commit/push.
Follow the
[GPU memory architecture goal](2026-11-30-gpu-memory-architecture.md) for current
state; earlier closed rounds below remain historical evidence. No experiment is queued.

## Current state

- **Open outcomes:** R11 physical memory/streaming, R22 usable hardware analysis
  and exact guest attribution, R23 remaining hardware/performance evidence.
  Other requirement statuses are in the contract; R3 is superseded, R14 is
  not_applicable, not silently counted as successful performance fixes.
- **Baseline:** archived `79c35db` gameplay runtime; process-local patched
  Mesa26.3.1-boxon-nir-image-mm, pinned VKD3D71cae091/dxil-spirv b540c8a and
  matching Wine e60892c with the validated wineserver-only view-tree correction.
  System Mesa remains unchanged. Profiles/driver caches are isolated; see R23.
- **Correctness:** patched Mesa removes the reproduced cross-wave texel-buffer
  stale reads (stock68608/67584 → patched0/0); image case and existing regressions
  pass. RAW_TYPED_LOADS1/PUBLISH_SAFE1/marks1/sweep0/default placement remain.
  There are still35 unsupported SGPR/root-address recipes and unverified scenes.
- **Existing gameplay RGP:** patched-frame103301 completed300 s/124, helpers0/0 and integrity
  checks pass. Fresh movement tutorial and16 recorded L/S pulses confirm coherent
  room control; frame6124 RGP is saved externally (687,084,388 bytes).
- **Critical quality limit:** AMD decoder reports **DATA_LOST + WAVE_INCOMPLETE on
  both SE**. Native OpenRGP full decode times out. Container/SPM/PAL extraction
  works, but there is no validated full occupancy or exact hot guest-shader ranking.
- **Performance:** first clean Series X/1080p room reference is 140.5 ms/f
  (~7.1 FPS) with capture disarmed, no diagnostics or RGP, and known dropped
  draws. See [P0 evidence](linux-rdna2-bringup/performance-rd.md#p0-reference-identities-and-measurement-protocol).
  It is not a controlled speedup over the older 4K diagnostic/RGP run or a
  hardware ceiling. CPU copying and GPU work remain; trace findings are leads.
- **Execution:** closed by the latest user instruction after the architecture round.
  Overnight timers remain closed; no game/build/profiling loop should resume on
  standing authorization alone.

## Current checkpoint

See the [architecture closeout](2026-11-30-gpu-memory-architecture.md#latest-round-closeout).
The [round closeout](linux-rdna2-bringup/performance-rd.md#current-checkpoint)
documents the previous round. Open outcomes remain open.

## R&D handoff

- Confirmed: basic room control, Mesa coherence correction, wineserver/CPU-merge
  and retirement-metadata component improvements; matching persistent preparation.
- Negative results: marks-off increases copying; card budget has zero live bytes;
  sweep returns logical slots without physical saving; L0-only changes placement
  without GPU benefit; exact lazy-L2 donor guard excludes this Navi22.
- Evidence: run103301 `rgp/analysis/amd-se{0,1}.stderr`, `spm.txt`, `export.spm`,
  codeobjects/queues JSON, input/capture/integrity files, and `.artifacts/mesa`
  build/test/preparation manifests. All game-derived artifacts stay external.
- Attribution boundary: 2005 exact **CO/PSO/loader** hash joins are not guest
  identity. Current PCs/guest attribution are unidentified; ISA walk is heuristic.

## Completion

**Execution closed; objective not fully met.** Preserve the existing outcome
IDs/statuses and negative results. Verified room control does not establish
universal correctness, sustained playable FPS, or the remaining hardware
measurements. No launch or further analysis is queued.
