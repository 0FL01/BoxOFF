# Original versus production native memory checkpoints

## Decision, 2026-12-01

Keep the sparse-alias, raw-retirement cap, small-pipe and queue-idle fixes for
the **independently demonstrated correctness defects** they repair. The quiet
comparison of the combined checkpoints does not establish a repeatable FPS
gain, regression, or reduction in physical memory. It does measure the
current production behavior relative to the original native control.

## Quiet game runs on Phoenix

`A = E/bin-control` (`27e21de` runtime), `B = E/bin-idle` (runtime of
`9e729d0`, all five active artifacts byte-identical to the rebuilt `bin/current`).
Both include the same preserved original input/launcher source. Same native
launcher/config, Proton, patched RADV 26.3.1, shader stores and unskipped scene.
Each arm ran 300 s with the GPU/build locks, real autopress marker, no shots,
validation, tracing, competing builds, or active pressure stop. Frame window
is world 90–180 s; the anchor is approximate and is not equal simulation time.
Each window has 90 valid 1 Hz pinned-process/DRM samples, no read errors or
missed intervals. New DRM clients are outside that sampler's coverage.

| Arm | Frames | Mean ms / fps | p50 | p90 | p95 | p99 | Max | >33.3 ms | Fresh work |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| C0A1 original | 1,623 | 55.5 / 18.03 | 54.8 | 74.8 | 82.4 | 95.1 | 113.4 | 93.0% | none |
| C0B1 production | 1,777 | 50.6 / 19.75 | 50.3 | 64.4 | 69.8 | 83.2 | 100.1 | 93.1% | one 51 ms frame excluded; 1 pipeline, 0 translations |
| C0B2 production | 1,758 | 51.2 / 19.53 | 51.0 | 67.2 | 73.9 | 86.2 | 122.7 | 91.2% | none |
| C0A2 original | 1,861 | 48.4 / 20.68 | 48.5 | 59.0 | 62.2 | 71.8 | 91.1 | 95.5% | none |

Production beat the first original arm by 4.9 ms mean and 11.9 ms p99;
against the last original arm it lost 2.8 ms mean and 14.4 ms p99. The same
original binary moved 7.1 ms mean and 23.3 ms p99. B1 is not fully warm.
Do not pool this opposite paired direction into a causal speedup. Unmarked
GPU-busy estimates (47.3–53.0 ms) and renderer busy (36.5–42.0 ms) overlap;
neither is a calibrated memory-stall attribution. `qpresent` records attempts,
not confirmed displayed frames. Images were checked in separate game runs.

## Non-additive memory and pressure evidence

| Arm | Device VRAM / GTT sampled max GiB | Pinned DRM resident VRAM / GTT max GiB | Process swap GiB, window | Late PSS GiB | Host memory.full PSI |
| --- | ---: | ---: | ---: | ---: | ---: |
| C0A1 | 11.255 / 13.103 | 10.068 / 12.119 | 0.915–0.922 | 2.350 | 0.283% |
| C0B1 | 11.133 / 13.064 | 9.815 / 12.117 | 0.082–0.436 | 2.825 | 0.350% |
| C0B2 | 11.237 / 13.104 | 10.048 / 12.115 | 0.005 | 3.294 | 0.281% |
| C0A2 | 11.089 / 13.141 | 10.061 / 12.111 | 0 | 3.231 | 0.012% |

PSS is one point at world ~190.5–190.7 s, **not** window PSS or a maximum.
Host PSI uses ~89 s of observed gauge edges, not exact 90-second endpoints;
host swap page-in/out was 3,696/6,999, 3,151/9,966, 9,629/5,839, and 1,115/319
across different fully covered log intervals. These are not title-only swap
counts. Host state changed across runs; that does not prove which mechanism
caused the frame spread. Do not sum application charge, PSS/RSS, client DRM and
whole-device counters. The on-card cap discriminator tests allocation class,
not this game's physical placement at fine granularity.

Private evidence: `E/quiet/C0{A1-original,B1-prod9e,B2-prod9e,A2-original}`;
`E/reports/quiet-original-vs-production9e-clean.{md,json}`. The earlier generated
report had stale prose from another cohort; the regenerated report was checked
to preserve all frame, telemetry and analysis values. `E` is the goal's private
evidence root. No title artifacts are stored here in Git.
