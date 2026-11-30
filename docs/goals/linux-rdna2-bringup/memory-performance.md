# Memory and sustained performance

[Goal index](../2026-11-29-linux-rdna2-bringup.md) · [Contract](contract.md)

## R11

**Physical memory/streaming investigation — in_progress.**
- Source: user RECON P2, EpicCrash05 residency/texture-ahead and Legendary20fps;
  follow-up requests to reduce RAM/VRAM and profile rather than assume a leak.
- Acceptance: correlate live resources, VRAM/GTT, submissions, staging/deferred
  releases and trends; assess budgets/residency/ASK_QUIET/placed memory without
  whole xmem transfer. Apply only a confirmed compatible correction.
- Primary evidence: correlated runtime/resource/perf series and focused lifetime
  regressions for any implementation change.
- State: real pressure and costly copying are measured; no monotonic-leak verdict,
  broad physical-memory fix or sustained playable-FPS result is established.
  Next attribution depends on [R22's quality-gated hardware evidence](gpu-profiling.md).

## R12

**Matching WRITE_MARKS comparison — verified.**
- Source: user A1, EpicCrash05 `31393ec65975` write-marks RECON.
- Acceptance: isolated matching translation/PSO preparation, later same-phase
  geometry/light/copy/frametime comparison; no opaque blob renaming or copied default.
- Primary evidence: marked `034400` and marks-off `035844`, same `79c35db` runtime,
  coherent jail-room tutorial/control in both. Same-phase marks-specific defect
  was not reproduced. Keep marks on; no emitter bisect is justified by these runs.

## R13

**Confirmed pooling gaps — verified.**
- Source: user A2, donor runs122–126.
- Acceptance: trace oversized scratch/readback and allocator/list lifetimes;
  reuse SCRATCH_FREE/existing pools; no duplicate allocator architecture.
- Primary evidence: `23e884d`, three pool checks and exact oversized fallback.
- Result: pool only missing >512 KiB uploads/>4 MiB readbacks, classes through
  32 MiB, 64 MiB free-byte cap; return after existing fence/reset or retirement.
  Allocators already reuse on reset. Whole-game allocation/FPS gain unmeasured.

## R14

**CARD_BUFFERS_MB=1024 experiment — not_applicable to this workload.**
- Source: user A3, separate 12 GB-GPU budget arm.
- Acceptance: preserve other settings and measure actual card placement, eviction,
  staging and copy volume, rather than importing a Windows preset.
- Primary evidence: `024511`, CARD_BYTES and card hash bytes exactly zero in all
  55 samples; no card-placement logs. Sparse buffers bypass CardState. The override
  would be a no-op and was not enabled merely to claim a budget benefit.

## R15

**Relay/card-steps applicability — verified.**
- Source: user A4, donor CARD_STEPS_LEARN/late-write ownership.
- Acceptance: trace actual relay/submission producer/consumer ownership; port only
  missing compatible semantics with fence/lifetime checks.
- Primary evidence: source/default and launch logs: relay_mode=0, relay not enabled.
  Donor relay-only learning is not imported into this baseline.

## R21

**Overnight prototypes and report — verified; timebox closed.**
- Source: user overnight profiling/prototyping/validated-commit-and-push request.
- Acceptance: evidence-led minimal changes and negative results, stop at09:00 +03;
  do not equate the overnight report with the broader goal's completion.
- Primary evidence: `deb2d95`, `1443e77`, `79c35db`, scoped checks and comparisons
  below. At09:25 no game/build/perf children remained; both timers were done.
  They remain closed. R22/R23 have separate post-cutoff authorization.

## Measured changes and negative results

All runs below are historical system-RADV controls. PSS/frametime figures are
sampled or reporting-interval summaries, not atomic or controlled scene ratios.

| Experiment / artifact | Observation | Decision / limit |
|---|---|---|
| SIMD merge `deb2d95`,022110→023342 | 1,152-case parity passes native/Proton; merge self11.03%→2.72%, copy-back28.55→15.30 ms/f | CPU component improvement, not proven peak-RAM/FPS gain; PSS peaks9819.6→9923.3 MiB |
| Accounting `1443e77`,024511 | 891 MiB active sparse snapshots, idle pools/card bytes0; about934.5 MB new snapshots despite1.78 TB declared write ranges | Retention is reused, not automatically leaked/wasted |
| Early marks-off025627 | Active4 MiB + pooled269 vs marked891 active; PSS9334.2 vs9811.6 MiB peak | Copy-back185.6 vs17.9 ms/f; different phases initially prevented a visual verdict |
| Extended marks-off030626 | PSS11241.0 peak→10164.3 last; local12018/system6371 MiB, heaps4832 MiB despite few active snapshots | Snapshot RAM is not the whole pressure problem |
| Same-phase R12: marked034400 / off035844 | PSS last9784.6 /9158.1 MiB; copy20.5 /105.55 and prepare54.45 /178.25 ms/f | Coherent basic control in both; off creates1,498,165.6 MB new snapshot copies over600 s. Keep marks1 |
| Unmapped-only sweep033110 | 12,461 cumulative logical returns =778.8125 MiB capacity; heaps3104 MiB unchanged, no idle heap | Physical saving not established. Keep sweep0; never enable age-only mode1 |
| Retirement `79c35db`,034400 + reverse035154 | Same dual guards/owners,31 Windows checks. Per2M owners: requested83,108,864→16,000,176 bytes, allocations2,000,020→2 | About64 MiB component metadata saving, not whole-game377 MiB or FPS claim; reverse record counts return |
| GPU timestamps041259 | Last10 median126.4 ms/f: indirect51.79,dispatch50.27,mesh12.50,draw8.85; largest named pipeline5.62 | Distributed work. Per-list query waits add overhead; query-mode250 ms/f is not an ordinary-baseline ratio |
| L0-only042018 vs041259 | L1 tiles832→0 MiB; GPU126.4→126.1 ms/f; PSS9726.2→9722.1 MiB; local11964→11444/system4398→5035 | Placement tradeoff without demonstrated memory/FPS benefit. Default tiering retained |

The retirement component preserves submission completion **and** the 32-presented-
frame guard, captured after collecting outgoing owners. Only queue/Box metadata
changes, not GPU resource lifetime. The ordinary reverse-old/new frame medians
201.05/202.35 ms do not show an FPS improvement.

Earlier full resource series show textures/uploads and retirement backlogs both
growing and draining; submissions usually <=1. Tile slots were about99% assigned,
not mostly free/fragmented heaps. ASK_QUIET was rejected because it intentionally
stales writes within a frame. Host-commit admission lacks equivalent retry/
pressure evidence. No further preset or lifetime change follows from those data.

## Current performance boundary

- Marked034400 ordinary interval medians:202.35 ms/f,54.45 preparing,20.5 copy-back,
  123.85 labelled on-GPU. That last field is host execute/wait elapsed time,
  **not** a shader timestamp. Do not add separate diagnostic-mode medians to it.
- Latest patched run103301: last10 interval frame160.15 ms,prepare61.3,copy22.55
  at55 MB; PSS9082.2 MiB last/9832.8 peak; process swap about405 MiB. Scene,
  history, machine pressure and capture overhead preclude a Mesa FPS-ratio claim.
- CPU resource preparation/copying and GPU work are both expensive. The
  [partial RGP/SPM observations](gpu-profiling.md#hardware-observations) suggest
  memory/PCIe and register-pressure leads, not a proven dominant guest shader.
- Preserve the chosen marked/default-placement baseline. Revisit texture churn
  only if hardware/resource evidence supports it; no new memory experiment was
  run during the documentation cleanup.
