# Goal: Linux/RDNA2 compatibility and controllable-world bring-up

Status: active
Source: user P0–P5 compatibility/Quick Boot work packages and R7–R23 follow-ups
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
| [Compatibility and control](linux-rdna2-bringup/compatibility.md) | Resolved stack/translator/ABI/storage/input outcomes and primary evidence |
| [Memory and performance](linux-rdna2-bringup/memory-performance.md) | R11–R15/R21, measured component fixes and rejected/tradeoff experiments |
| [GPU profiling](linux-rdna2-bringup/gpu-profiling.md) | R22 tools/cache gates, gameplay capture, **data-loss verdict**, attribution and next experiment |
| [Mesa baseline](linux-rdna2-bringup/mesa-baseline.md) | R23 stock/patched builds, coherence regression, local adoption/preparation and deferred donors |
| [Material history](linux-rdna2-bringup/history.md) | Completed milestones, superseded approval boundaries and historical limitations |
| [Technical evidence log](../linux-rdna2.md) | Earlier source comparisons, preparation commands and detailed dated measurements |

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
- **Latest game:** patched-frame103301 completed300 s/124, helpers0/0 and integrity
  checks pass. Fresh movement tutorial and16 recorded L/S pulses confirm coherent
  room control; frame6124 RGP is saved externally (687,084,388 bytes).
- **Critical quality limit:** AMD decoder reports **DATA_LOST + WAVE_INCOMPLETE on
  both SE**. Native OpenRGP full decode times out. Container/SPM/PAL extraction
  works, but there is no validated full occupancy or exact hot guest-shader ranking.
- **Performance:** latest diagnostic run's last10 interval median160.15 ms/f,
  prepare61.3/copy-back22.55 ms; process swap~405 MiB. This is not a controlled
  FPS improvement over older scenes/drivers. CPU copying and expensive GPU work
  remain; SPM/PCIe/register-pressure findings are leads, not a final diagnosis.
- **Execution:** no game, build or analysis job is active at this checkpoint.
  Overnight timers remain done; this documentation cleanup launched no experiment.

## Current checkpoint

- Targets: **R22**, providing evidence for R11/R23 rather than another preset.
- Smallest next experiment: matching preparation and synthetic validation for
  a **coarse, instruction-timing-off capture on both SE**, then at most one
  ordinarily300 s tutorial/control-gated game. Explicit buffer budget; PER_SUBMIT
  stays unset. This candidate was authorized under A3 but **has not been run**.
- Expected evidence: per-SE decoder quality without DATA_LOST, explicit
  incomplete/sample limits, machine-readable SPM/queue/occupancy scope and retained
  labels. Check quality before using measurements or ranking shaders.
- Attribution follow-up, not an untested performance fix: finish the external
  guest-hash→cached DXIL→VKD3D hash/label index and prove
  synthetic joins. [Detailed R22 handoff](linux-rdna2-bringup/gpu-profiling.md#next-checkpoint-and-attribution-work).
- Stop/replan on a failed preparation/scene/quality gate. Do not repeat the same
  timing-heavy capture, extend the bound blindly or write another SQTT decoder.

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

**Not complete.** Preserve the existing outcome IDs/statuses and measured negative
results when updating the linked documents. Close the goal only when the contract
and remaining outcomes are satisfied with current evidence; a saved trace or a
correct synthetic result alone is insufficient.
