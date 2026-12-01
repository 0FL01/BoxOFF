# Phoenix checkpoint — 2026-12-01

**Production checkpoint; R&D resumed.** The [active performance cycle](goals/2026-12-01-performance-vectors.md) tracks new experiments. No new runtime promotion has been qualified yet. [Architecture](architecture.md) · [Build/run](native-run.md) · [Unranked follow-ups](ROADMAP.md) · [Evidence index](learnings/README.md).

## Runtime and evidence boundaries

- **Production runtime: `fbf8a5e5`**, original title RT and exposure. `bin/current` under `~/.local/share/boxon-native` contains its tested five-file bundle, `commit.txt` and `qualification.json`. Its build included separate local input/launcher WIP; it is not a clean-tree binary. D8 (`20261201-123346`) verified actual room rendering across a camera change, not a fully rated performance arm. Writable lighting probes and selected-miss were retired; their checkpoint is `f54f8e26`.
- **Latest comparable game pair: `f11f2f2a` → `dd1c07a4`** on Fedora 45/Ryzen 5700X/32 GiB RAM/RX 6700 XT 12 GB, isolated patched RADV 26.3.1 and Proton Experimental. Original RT, warm world 90–180 s with original cutscenes, no screenshots/profile in window, zero fresh shader/pipeline work. Runs `20261201-122055` / `20261201-122712` (`FpsRegression-{old,current}`). These aren't the D8 diagnostics, an ABBA, or a claim of a speedup.

| Renderer cadence | Earlier | Later |
|---|---:|---:|
| Frames / mean | 1,802 / 49.9 ms | 1,817 / 49.5 ms |
| FPS from renderer intervals | 20.02 | 20.19 |
| p50 / p90 / p95 / p99 / max, ms | 49.5 / 63.3 / 68.6 / 83.9 / 107.2 | 49.3 / 61.2 / 65.6 / 75.3 / 86.6 |
| Frames over 33.3 ms | 93.0% | 94.6% |
| Trace GPU span estimate, ms/frame | 47.7 | 47.8 |
| Renderer on-CPU, ms/frame | 33.67 | 33.24 |

Do not add GPU, CPU and title waits to obtain wall time. `qpresent` counts presentation attempts, not confirmed shown frames. The original-RT FPS regression was not reproduced in this matched pair; earlier skip/capture runs are not controls.

## What limits the baseline

| Boundary | Measured on Phoenix | What remains unknown |
|---|---|---|
| **GPU** | In the later control, 90 pinned samples averaged **97.13% GPU activity** and **9.12% memory busy**; trace GPU span ~47.8 ms/frame. The last serialized RT/GI/BVH attribution was ~15.5 ms (maintainer RECON); an earlier marked-frame split was 9.63 + 4.71 + 2.10 = 16.44 ms. | Activity isn't useful work or cache/stall attribution. Low memory busy doesn't exclude remote-memory latency. Marked spans are not removable frame time. No RT-free chain or physical PCIe bottleneck is proven. |
| **CPU renderer** | **33.24 ms on-CPU**, p95 **39.67**, p99 **44.62**. ~235,784 slot reads/frame (30 complete reports, 1,800 frames), **15.16 ms** own slot processing elapsed, ~82,133 `write_view` path calls, ~9,534 draw/dispatch recording calls per frame. Helper **8.46 ms on-CPU** per matched frame separately. | Counts are not BAR writes/bytes or GPU draws. Current serial renderer work and tails alone leave no margin at 30 FPS even if GPU time falls; helper CPU overlaps and must not be added as wall time. |
| **Memory** | Later control's verified DRM client resident **10.032–10.037 GiB VRAM / 12.158 GiB GTT**. Process `VmSwap` zero, host memory-full PSI **0.0221%** of observed 89 s. Late PSS **3.279 GiB** at world 190.47 s, not window peak. | Application charge, DRM residency, device totals and PSS overlap. These samples do not locate hot resource accesses or justify attributing stable ~20 FPS to swapping. UMA coherence, duplicated images and VRAM locality remain open. |

## Shipped during this cycle

1. `7d34f962`, `823650fe`, `a9244931`: declared sparse DMA-BUF alias contracts, preserved low-overhead telemetry, and charged pending/retiring backing until actual Vulkan free. At a forced 64 MiB cap, real allocations went from 512 MiB VRAM-kind to 64 MiB + 448 MiB WC fallback; total bytes did not shrink.
2. `d51ac711`, `9e729d02`, `d09fb631`, `49da04fa`: fixed the small-pipe self-read path, queue-idle vs sparse submission race, unused mesh feature dependency and post-read invalidation. Not complete reader/watch ownership, 4 KiB sparse conformance or pending I/O coherence.
3. `ca387be3`: retired **one 192 MiB** descriptor staging allocation after checked native direct handoff; left the staged fallback and 472 MiB BAR destinations intact. No demonstrated FPS gain.
4. `f11f2f2a`: integrated the combined VKtory hot-path ports; in the exact pre-final package pair, renderer CPU **36.67→33.01 ms**, helper **11.65→8.65 ms**, slot cost **76.16→65.74 ns/item**. Exact final diagnostic reached 30.49 ms CPU in its own warm window. No layout shrink or GPU FPS claim.
5. `f54f8e26`, `dd1c07a4`, `fbf8a5e5`: checkpointed light/RT instrumentation, retired ten old switch entries, rejected the image-degrading approximate path, restored original rendering and kept one read-only lighting witness. [RT bin result](learnings/native-rt-bins.md) is archived out of the runtime.

Private evidence is under `$HOME/.cache/opencode-tmp/opencode/boxon-memory-rnd-20261130/phoenix/` (`E` in older notes); full game run outputs under the configured native `VKTORY_RUNS`. The durable numbers above come from `E/reports/fps-regression-{cpu.json,memory.json,memory.md}`, the saved `FpsRegression-current` trace / telemetry, and the maintainer's serialized GPU attribution as labelled. Git contains summaries, source-only patches and prior code, not title assets or raw captures.

Closeout removed 15 owned worktrees and 14 transient runtime bundles. Old bundle checksums and logs now live under `E/closeout/bundle-manifests/`; old worktree source-only snapshots and bases under `E/closeout/worktree-sources/`. The retained `E/bin-control`, `E/bin-renderer-pack-final`, `E/bin-native-cleanup` and `E/bin-lighting-recovery` are the original, matched-pair and production witnesses. Older paths in historical experiment notes describe the run as performed, not installed binaries. The separate input/launcher worktree changes, game data, native configs and shader caches were not committed or removed.
