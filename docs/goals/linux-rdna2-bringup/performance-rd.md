# Boxon performance R&D: round closeout

[Bring-up index](../2026-11-29-linux-rdna2-bringup.md) · [Execution constraints](contract.md#constraints)

## Closed-round checkpoint (historical)

The later user directive resumed work under the
[GPU memory architecture goal](../2026-11-30-gpu-memory-architecture.md).
The pause and absence of queued work below describe this closed round only.

**Execution paused by user.** The current round, including the final
`COLD_SKIP` series, is closed. No run, build, profile, prototype, or automation
is queued for this objective. Standing launch permission remains on record,
not an instruction to resume. No baseline, prefix, save, driver or cache
migration was adopted.

| Work package | Result at closeout |
|---|---|
| P0: clean reference and ceiling | Local release room baseline measured; reference prep verified, no matched upstream/Legendary gameplay or cross-runtime ceiling |
| P1: fast paths and scaling | Placed B rejected on image; matched cold-skip A/B/A shows no useful gain; other paths source-audited, scaling arms not run |
| P2: existing gameplay RGP | Verified within capture-quality limits; [streaming results](gpu-profiling.md#p2-streaming-aggregation) |
| P3: structural copy elimination | Placed path qualified but not adopted; synthetic demand witness passed, no live title read-demand fraction |

## P0: reference identities and measurement protocol

The ancestry check at fork `2d4de1c` was **55 ahead / 0 behind** pristine
[upstream `885ca1a`](https://github.com/CaullenOmdahl/Boxon/tree/885ca1aa153ba80210462015e77d9d0eb964ff04)
(one docs commit after the reported 54/0). All three manifests use thin LTO /
1 CGU in release vs no LTO / 16 CGU in diag; diagnostic features are an additional
difference. `on the GPU` is host execute/wait elapsed, not shader time.

The local reference used an immutable own save seed, cloned prefix, matching
warm, Series X, 1920×1080 and title-upscaler scale 0.667. Fresh in-game prompt,
tutorial and stationary-room witnesses established the phase. Release one-shot
capture (`9e2568d`) was disarmed before timing; the overlapping meter interval
was excluded. No RGP, GPU timing, DRED or diagnostic build. The ordinary local
runtime/profile was preserved; the bench used external pinned binaries.

`fork-release-A-series-x`: **140.5 ms/frame (~7.1 FPS)** over five whole
intervals in the jail room. Median interval p90 145.1 ms, preparing 46.4 ms,
copy-back 13.8 ms at 38.9 MB/frame, host execute/wait 80.2 ms. About 4,760 draws
and 339 drops/frame, no pipeline wait or active compiler in that window. This
is not a ceiling, a controlled gain over earlier 4K runs or a playable-FPS claim.
Even subtracting the entire measured copy-back bucket with all else fixed would
give ~126.7 ms (~7.9 FPS); that is accounting, not a runtime forecast.

| Independent release | Reached locally | Not established |
|---|---|---|
| Upstream `885ca1a` | 55 s menu smoke; offline-only scanner fix `2ccdaa4` in a disposable export preserved target `b0054b4bd16f92bf` and closed 41 missing recipes: 2,887/2,887, 35 unsupported. Pristine executable/worktree unchanged. | Matched room performance |
| [Legendary `778f49b`](https://github.com/maakiopus/Legendary/tree/778f49bef2905dc8f9175b7dcc8148f7b2044dfe) | 55 s menu smoke using its own pipeline book: 60,680 known descriptions; `warm --used` built the one selected early-used pipeline, zero refusals/process exits. | Room coverage, FPS, reproduction of the donor's [9.2 FPS](https://github.com/maakiopus/Legendary/blob/778f49bef290/docs/20fps.md) on this host |

## P1: what ran and what did not

- **Placed:** one 185 MiB exact-address L0 reservation and direct GPU shadow,
  zero fallbacks; tutorial-gated camera and movement worked. Same-layer controls
  A/A′ measured 143.15/146.75 ms/frame (2.5% spread). B had the same geometry
  but failed the preregistered image gate (room MAE above 7 vs limit 3.5), so
  there is no accepted B time or speedup. An earlier placed-on image matched the
  room; the cause of the lighting difference is not established. Keep off.
- **`COLD_SKIP`:** the instrumented release confirmed **521–528 skipped 64 KiB page walks
  per frame**, 11.1–11.4% of the counter's covered walks in the qualification
  run. Not equivalent bytes copied. Nine existing journal tests passed
  standalone; whole-crate Linux libtest hits unrelated Windows command-list
  compilation errors. The first control was discarded for 124 nonneutral live
  GameInput samples, none sent by the observer. The final series reused the
  existing neutral gated replay for input isolation and one fresh-prompt
  `KEYS_FILE` pulse; no live transport or desktop changes.

`cold-gated-aba-{A,B,A2}` passed the same room/image and input gates, six whole
uncaptured intervals per arm (Series X / 1080p / 0.667). Draw and drop medians
differed by less than 1%; no compiler/pipeline wait, at most one sampled
unfinished submission.

| Meter medians | A (off) | B (on) | A′ (off) |
|---|---:|---:|---:|
| Frame, ms | 149.20 | 148.40 | 149.15 |
| Interval p90, ms | 152.60 | 154.35 | 161.85 |
| Preparing, ms | 52.40 | 51.55 | 51.15 |
| Copy-back, ms / MB | 16.65 / 42.70 | 15.35 / 41.35 | 15.70 / 42.50 |
| Skipped visits/frame | — | 514.5 (11.0%) | — |

B is only 0.78 ms (0.52%) below the midpoint of the controls, with overlapping
interval ranges and preparation between the controls. No practically useful
speedup or consistent memory saving was demonstrated; keep the switch off.
The trial-only release logger from `c98feb5` was removed; original diagnostics
and skip logic are intact. `cold-gated-aba/comparison.json` retains the evidence.

**Untested switches:** relay requires owned async submissions and real worker
activity; submit-thread and thin depend on relay. Card-only relay copy is not
evidence with zero `CardState` bytes. `WC_NO_BACK` also has a sparse path, so
zero card bytes does not exclude it. `HEAP_WORKER` needs actual COPY work and
DIRECT's fence wait, not just a live worker. No group preset or workload-scaling
setting was enabled by default.

## P2: accepted use of the saved trace

[AMD 0.1.6 streaming](gpu-profiling.md#p2-streaming-aggregation) read 124.6M
instruction records without dumping them. Both SE are partial; combined INFO
`3,1,1` means one incomplete-wave message and two `DATA_LOST` messages. VMEM is
46.77% of emitted instruction-stall cycles, a lead about latency/traffic, not
frame time or proof of a dominant guest shader. No additional capture needed
to close P2; no exact guest attribution or whole-GPU occupancy result.

## P3: copy elimination, not a faster copy primitive

The existing [placed host layer](../../../tools/vk-layer-placed/README.md)
worked with the local isolated stack; the synthetic exact-VA host-write test
passed and the path worked in the room. No system layer/driver install, no
GPU-write→CPU coherence or arbitrary remap/reuse proof. Companion source:
[boxon-radv-runtime `96eb4b0`](https://github.com/CaullenOmdahl/boxon-radv-runtime/tree/96eb4b02266ce65e892bf76c59e98e317c54a087).

The external RX 6700 XT/Proton demand fixture passed 1/1. Fenced D3D12 copy and
eager private-section writes preserved bytes across six scripted versions: two
title-read-first, one host-read-censored, one store-censored, one unread full
overwrite, and one unread remap at the same numeric VA. Side-alias reads did
not count as title demand. It is not game evidence. The [lazy-readback donor](https://github.com/LooperSalty/AnyXboxX/pull/574)
was reviewed, not imported.

## Rejected approaches and deferred measurements

| Approach | Disposition |
|---|---|
| Full native OpenRGP instruction export for the saved gameplay trace | Dead end for this capture: 180 s timeout, both SE lossy regardless of parser. Retain bounded streaming and quality limits. |
| Startup/menu/cutscene or input-contaminated footage as a performance sample | Rejected. Fresh game-resource phase and equivalent draw/drop work are required; a fixed delay is not a scene gate. |
| Enable `PORT_PLACED` by default | Rejected for this round. The path operates, but the placed B did not pass the visual gate. Existing opt-in mechanism is retained. |
| Promote `COLD_SKIP` based on avoided walks | Dead end for this scene. It skips about 11% of covered walks without a useful end-to-end gain. No preset or release-only research counters retained. |
| Repeat the stock upstream warm or feed Boxon VPR1 into Legendary | Dead end: incorrect scanner extent in the former, incompatible book in the latter. Keep verified separate prep. |
| Arm live `PAGE_NOACCESS` from `write_beside` or from a post-map callback | Rejected: no mapping lease, alias notification happens after publication, kernel I/O and safe-copy bypass fault observation. No protections were installed. A passive eligibility census and a closed I/O/alias lifetime are prerequisites for measuring title demand, not queued work. |

Raw evidence, immutable launch copies and hashes remain external under
`boxon-performance-pivot` and [the RGP artifact map](gpu-profiling.md#external-interface-and-artifact-map).
Do not treat retained evidence, historical proposals or previously authorized
flags as a plan to resume this round.
