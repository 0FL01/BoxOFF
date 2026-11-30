# Material decisions and history

[Goal index](../2026-11-29-linux-rdna2-bringup.md) · [Contract](contract.md)

This is completed history, **not a second current checkpoint**. Per-run temporary
PIDs, obsolete pending actions, duplicate counters and superseded approval prompts
were removed from the execution document. Raw evidence stays external and the
original narrative remains in git history through `40890ba`.

| Stage | Result / authority change | Evidence location |
|---|---|---|
| Nov29 initial P0–P5 | Offline compatibility/preparation contract; no game before approval | [R1–R6](compatibility.md) |
| Nov30 first approved game | Damaged 3D, not world/control; failed intro skip removed at user's request | [R3/R7/R8](compatibility.md#r3) |
| Nov30 launch follow-up | User explicitly removed repeated approval prompts; bounded checks still require matching preparation | [Constraints](contract.md#constraints) |
| Wine profiling stage | Matching-commit wineserver-only fix removes dominant mapped-view CPU hotspot, not a proven FPS ratio | [R9](compatibility.md#r9) |
| Correctness/ABI/storage batch | Justified donor transfers and full offline checks precede further games; no RT/xmem package | [R10/R16–R19](compatibility.md#r10) |
| Startup automation | Manual Enter discovered in older recordings; fixed delay disproved, fresh title-prompt matching verified | [R20](compatibility.md#r20) |
| Overnight CPU/memory work | SIMD/counters/retirement improvements; marks-off/sweep/L0 tradeoffs; basic room control verified | [R11–R21 evidence](memory-performance.md#measured-changes-and-negative-results) |
| 09:00 +03 cutoff | Overnight window closed;09:25 check finds no game/build/perf children and both timers done | [R21](memory-performance.md#r21) |
| Separately approved R22 | Official tools/headless reconnaissance, pinned OpenRGP and AMD synthetic cross-validation | [R22](gpu-profiling.md#tools-and-synthetic-gate) |
| RGP preparation diagnosis | Exact-string VKD3D override and RGP-specific RADV key explained cold compilation; repeat-process reuse checked | [Cache policy](gpu-profiling.md#cache-policy-and-repeat-process-reuse) |
| Separately approved R23 | User allows ignored `.artifacts` Mesa builds, not system replacement; matching stock/patched26.3.1, hardware P0 regression and local baseline | [R23](mesa-baseline.md) |
| Patched run103301 | Fresh movement/control gate, first gameplay RGP saved, both SE report lost/incomplete SQTT | [Capture and quality verdict](gpu-profiling.md#gameplay-capture) |
| Documentation cleanup | Original goal becomes index; stable requirement IDs/statuses retained; current next step separated from history | [Goal index](../2026-11-29-linux-rdna2-bringup.md) |

## Validation limits retained

- Native loader tests that parse their ELF as PE and native full-GPU Windows cfg/
  signature blockers are not new runtime regressions. Earlier Windows GPU current
  and clean `414ef60` share the same14 failures; unrelated packed-f16 failure is
  also reproduced on clean. Focused transferred regressions pass.
- No loading-art FPS/memory number is a gameplay improvement. Harness reparse
  failure020457 (exit127 after editing an active script) was not a game crash;
  subsequent runs use immutable launch/helper copies.
- Desktop lock observations refer to those historical runs. At09:27 the observed
  screen-saver state was false; the agent did not unlock/focus/capture the desktop.
  No statement here asserts the desktop's current lock state.
- Closed implementation stages do not close R11/R22/R23 or the broader goal.
  Both positive component results and negative whole-game results are retained.
