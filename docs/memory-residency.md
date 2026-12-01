# RAM/VRAM residency and coherence

**Open architecture problem.** [Current qualified checkpoint](checkpoint.md) · [Latest component/game evidence](learnings/phoenix-performance-2026-12-01.md) · [Earlier memory checkpoint](goals/2026-11-30-native-memory-residency.md).

The console's shared physical bytes can appear at different CPU/GPU addresses. Navi22 instead has cached GTT, write-combined CPU mappings and VRAM with different latency, visibility and capacity. Native Vulkan removes obligatory buffer shadows with DMA-BUF mappings plus sparse GPU VA. It does not make every access local or every image/buffer alias coherent. A memory type or stable guest VA does not establish physical domain, current bytes or lifetime.

## Four separate obligations

1. **Identity and visibility:** track guest allocation, map epoch, backing/range, byte generation and every representation. CPU partial/same-value stores, GPU writes and asynchronous I/O can change what a reader sees. A CPU-only dirty watch or mapping rights do not identify every writer/consumer.
2. **Lifetime:** every live view, sparse bind and queued reader must retain the exact old range. Whole-BO retirement does not protect reused subranges. Bind completion and reader cutoff are separate; device idle does not prove unsent batches or host borrows are drained.
3. **Admission and physical pressure:** charge reserved/raw/active/retiring bytes through actual API destruction. Driver budgets are advisory and omit some other owners from that application ledger. DRM-client residents, global usage and PSS overlap. Partial arena slack is not returned physical memory.
4. **Access cost:** shared bytes in GTT can be remote to the GPU; CPU reads through BAR can be slow. Move or replicate only a measured eligible cohort with closed image/buffer/CPU/I/O aliases, a visibility protocol and rollback/progress under pressure. Validate old consumers as well as the new route.

## What the latest experiments establish

On identical 256 MiB checksum inputs, strictly selected cached/coherent non-device-local GTT takes median **9.67704 ms**, while device-local/non-host-visible VRAM takes **1.05396 ms**. Eight measured ABBA blocks provide 16 samples per arm; checksums and guards pass, with no validation warnings/errors. Effective input/kernel throughput is 25.83 versus 237.20 GiB/s.

That roughly 9.18× component difference is a reason to locate hot backing. It is not physical PCIe byte attribution, a title migration result or a direct explanation of the game's roughly 20–22 renderer FPS. Current observations show VRAM pressure with GTT headroom in sampled controls; they do not demonstrate that stable frame time is caused by swapping. Larger caps alone are not a design.

**Long Horizon: ExecuteIndirect's renderer-owned scratch.** About 5,009 clamp assignments per warm present in L01. A standalone fixture runs 4,992 instantiations of the production clamp shader with a real indirect-dispatch consumer, moving only its 2 MiB scratch between WC GTT (type 2) and mapped BAR VRAM (type 3). Across two series of eight measured ABBA blocks, medians are **0.617 / 0.516 ms** and **0.609 / 0.512 ms** (GTT / VRAM); all 16 paired blocks prefer VRAM. A separate synchronization-validation run checks exact consumer output, scratch/input bytes and guards. This is roughly 0.10 ms at the component scale, not a game result or a bandwidth measurement. There are no guest/image/I/O aliases for this owner, but the fixture intentionally does not wrap its ring or qualify game submission retirement. No runtime placement or budget change was made.

The private hardware-BVH sparse experiment found a concrete access-route difference: legal unbound HIGH sparse nodes did not behave like byte-identical mapped zeros. The pinned RADV implementation's existing **read-only LOW alias** passes holes and sequential nonzero remaps with fully fenced bind/read phases. The alias is an exact private driver contract and is not valid for arbitrary BDAs or writes. A 256 KiB legal fixture does not qualify production's 128 GiB window, independent 4 KiB maps against a 64 KiB granule, or concurrent reader retirement.

These are separate findings. Passing the LOW alias fixture does not migrate title memory into VRAM or solve image coherence. The [latest results](learnings/phoenix-performance-2026-12-01.md) and [next discriminators](ROADMAP.md) keep those obligations separate.

## Established work and remaining scope

The [transport results](learnings/native-memory-transport.md) distinguish validated sparse buffers, restricted images and failed stock UFFD fault interception. [Lifetime accounting](learnings/native-allocation-lifetime.md) and [staging removal](learnings/native-descriptor-staging.md) record shipped improvements. Retiring one 192 MiB staging owner reduced real allocation ownership; it did not prove a frame-rate gain or remove the remaining BAR descriptor destinations.

The next useful placement experiment is one actually hot owner with known aliases and consumers. Alternatively, first qualify subrange ownership and truly empty reclaimable blocks by memory type. Avoid broad migration before that evidence exists.

Historical D3D12 work at [`22aceb1`](https://github.com/0FL01/BoxOFF/commit/22aceb1683504e8025146736b169a24731b4653b) did not admit a title DEFAULT cohort (6.81 versus 7.02 FPS on different workloads). Its plain CPU memcpy result, 0.011 GiB/s BAR versus 4.04 GiB/s cached GTT, is not GPU DMA throughput. The [legacy closeout](https://github.com/0FL01/BoxOFF/blob/fbf8a5e5/docs/goals/2026-11-30-gpu-memory-architecture.md) is history, not a second active plan.
