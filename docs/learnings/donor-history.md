# Historical donor evidence

Boxon's native cutover (`47bc6393`) imported
[VKtory `8a3cb80`](https://github.com/vktory6/VKtory/tree/8a3cb80a510cbf5c05b75c741db83943dcff98b2).
Unless specified otherwise, the November 2026 donor measurements used an RX 9070 XT
(GFX12, 16 GB), 31 GB RAM, Linux 7.3, RADV 26.3.1 and Proton Experimental 11.
These are historical results from their named workloads; see the
[Phoenix index](README.md) for Boxon's Navi22 evidence. The full notes are
[pinned at Boxon `fbf8a5e5`](https://github.com/0FL01/Boxon/tree/fbf8a5e5b1945827bada9e44a414fef985262c6f/docs/learnings).
Offline, use `git show fbf8a5e5:docs/learnings/<file>.md`.

## Measurements and negative results

| Scope / checkpoint | Finding |
| --- | --- |
| Donor D3D12 baseline, 2026-11-26 (`d3d12-path-costs.md`) | Three stationary world runs measured 62–68 ms/frame, with roughly 80–85% in memory sync (upload and copy-back). This was the case for in-place access. First-minute stalls coincided with streaming, RAM pressure and a backup; the run did not separate those causes. |
| Donor native Vulkan, settled prison / boat deck (`cpu-perf-1.md`, base `5a5cfd99`) | Counting all GPU timestamp pairs corrected `g1` from 33.5 to 42.2 ms of GPU busy time per present; later settled cell runs measured about 42–43 ms GPU busy per ~59 ms frame. Larger pool chunks (`a88b8e5f`, 4→64 MiB) cut pool buffer objects from 1,782 to 120 and `vkQueueSubmit` from 2.4 to 0.37 ms/call. The combined package did not separate across the day's prison runs; one ABBA measured ~20.6→21.9 FPS on the boat deck, with no separation over the whole boat run. |
| Donor GFX12, GPU probes and prison profiles (`gpu-time.md`, base `4fd2fc72`) | Dynamic-state invalidation-aware caching (`2a3ab95c`) saved ~2 ms GPU/present in two same-binary pairs under the original timing method. Clamp batching saved 0.03 ms in a synthetic workload; moving the directory/scratch to BAR VRAM showed no gain in one pair. GFX12 DCC remained active across tested image flags and RADV elided the tested L2 flushes; those hardware-specific findings do not establish Navi22 behavior. |
| Donor sparse VA and streaming (`flatva.md`, `memory-timeline.md`) | A loaded-machine probe measured ~0.88 ms/GiB to reserve sparse VA (similar to destroy); bind cost rose with range count, and 124 scattered ranges showed no batching win. The static flat shader probe changed instruction counts but did not establish GPU savings. In prison `71a172ad8`, ~208.9k of ~209.4k texture-hole events were refills, overwhelmingly after title unmaps. Counting them as new missing allocations or a remap race misdiagnosed that run. |
| Donor boat detile and swap experiments (`stream5-detile-rows.md`, `int-merge.md`, `swap-faults.md`) | Row factoring (`e8267548`, integrated at `9d5f4a85`) cut a representative table from 4.19 MB to 21–23 KB and detile-run CPU time from 1,609 to 554 ms over one boat A/B; no FPS gain was demonstrated. A separate boat ABBA disabling game swap cut major faults 15–50×, while frames over 100 ms stayed at roughly 90 per arm. |
| Donor descriptor / cold-cache correctness (`vkback-fix-1.md`, `shader-store.md`) | The descriptor audit saw 619 jobs and 4,282 direct byte writes overtake an in-flight helper batch in the before-boat run; after enforcing order (`5589f4ee`), the counters stayed zero. The audit did not establish a fix for purple leaves or pale faces. Cold-cache draw dropping corrupted later frames because one-time setup results were reused; waiting on missing pipelines kept draws intact, and recording pipeline keys cut total waits from 186.7 to 28.6 s in the cited boat samples. |
| Donor Wine/vkd3d experiment (`vkd3d-fork.md`, vkd3d-proton `2576c0b`) | A fixture exchanged coherent pages between devices in both directions via Wine/KMT dma-buf transport at 4 KiB granularity. The only game run (7.5 FPS versus ~15 on the copy path) had RAM pressure and most copies still outside umem. The fork was closed in favor of native Vulkan. |

The donor prison exposure incident is a separate correctness example:
`e50ec3e4` cached vertex bindings across a pipeline with static strides. RADV
then drew the exposure pass with stride zero and left its ping-pong targets stale.
`38f7df87` restored invalidation on re-entering dynamic strides, following
vkd3d-proton's command recording rule (`exposure-pair.md`). Warm-cache behavior
made the failure easier to reproduce; shader compilation did not cause it.

## Upstream references

- [Marvisak/VIctory](https://github.com/Marvisak/VIctory) and
  [vkd3d-proton `2576c0b`](https://github.com/HansKristian-Work/vkd3d-proton/tree/2576c0b)
  supply D3D12 semantics and implementation comparisons. The donor catalogued
  unaligned-view and indirect-mesh-dispatch gaps in `d3d12-path-gaps.md`.
- The fork review (`upstream-review-1129.md`, base `f258a8dc3`) translated all
  19,112 stored containers without failure. An offline diff still caught
  `889b87182` changing `v_readfirstlane` from the first guest EXEC lane to the
  first host-active lane; that port was dropped. The separate `74b155425` NaN-sign
  change rewrote 13,920 containers, enough to mask other changes in a bulk diff.
  In `fork-compare.md`, the BC7 rotation fix (`6726920a` / `06702fe8`) changed
  no blocks under the title's built-in tables; it did not explain garbled textures.
- Prior-art source snapshots (`prior-art.md`): [shadPS4 `0579998`](https://github.com/shadps4-emu/shadPS4/tree/0579998)
  used host guest-memory backing plus a device-local sparse copy cache;
  AnyPS5 `a4ed870` imported guest RAM in place and used async write protection for
  its host pages. Different mappings and driver behavior matter when comparing
  either with umem. [XCL](https://github.com/ivall/xcl) staged selected guest
  data from RAM to VRAM through D3D12 in the donor review.
- The later [VKtory renderer series `8a3cb80…73ee0ab`](https://github.com/vktory6/VKtory/compare/8a3cb80a510cbf5c05b75c741db83943dcff98b2...73ee0ab03fb2620b1201ce5243ef851661e9f8a5)
  reported donor component improvements in slot reads, command recording and
  descriptor writes. The [Boxon port note](native-renderer-donor-package.md)
  keeps those separate from Phoenix's matched game pair and records why shrinking
  physical descriptor arrays was outside the port's shader ABI.
- [Foxhound `297f58a`](https://github.com/readmet3xt-lab/foxhound/tree/297f58aee64f5141e6601909702ffeaf264565fc),
  [VIctory-NVIDIA #4347](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/4347)
  and [AnyXboxX #472](https://github.com/LooperSalty/AnyXboxX/pull/472) are lighting
  references for replacement algorithms and pass ordering. Their implementations
  do not prove Boxon's exposure units, output identity or removable RT cost;
  [the first native witnesses](native-lighting-first-witnesses.md) record those limits.
