# Open directions — not a work queue

R&D has resumed in the [performance goal](goals/2026-12-01-performance-vectors.md), starting from the [Phoenix checkpoint](checkpoint.md). The directions below remain independent options; measured experiments and their order live in that goal. The old [VKtory roadmap at `8a3cb80`](https://github.com/vktory6/VKtory/blob/8a3cb80a510cbf5c05b75c741db83943dcff98b2/docs/ROADMAP.md) describes a different machine and is not Boxon's plan.

## Lighting and RT chains

- **Known:** native read-only helpers can identify the sky map and Resolve factors cheaply. Ordered bins prove one current trace counter → screen-probe Miss count connection; the payload/selector and packed compositor joins remain open.
- **Rejected:** writable `+176` diffuse witness and selected node-miss are not correct substitutes; visible indirect light worsened, and fast marks didn't establish chain savings. Original RT is shipped. Exposure's historical raster invalidation bug is [separate](learnings/exposure-pair.md).
- **Possible discriminator:** use the [archived diagnostic](learnings/native-rt-bins.md) to identify the actual selector-generation output and final Inject/Resolve reader, then validate one complete replacement chain in two lighting conditions before skipping more work. See the [paused lighting goal](goals/2026-12-31-native-lighting-rt-free.md).

## GPU hardware attribution

- **Known:** the warm GPU window is near continuously active. `gpuprof` can bracket work; ACO ISA can show generated static occupancy/pressure. Neither measures on-chip stalls or route bytes. Stock Navi22 PMU/sysfs and public KHR query counters did not provide exact PCIe byte attribution.
- **Rejected:** coarse native SQTT+SPM overflowed the initial 32 MiB/SE and tried to grow despite a best-effort guard; no usable capture. Legacy SQTT was lossy on both engines. No larger RGP retry is a prerequisite.
- **Possible discriminator:** qualify the [private GCEA-only component seam](research/README.md) with one bounded, fenced checksum workload, same data in cached GTT vs local VRAM, and verified stop/drain. Route request units (`0x39`, `0x37`) are not physical wire bytes. For shader hypotheses, use exact pipeline SHA/ACO ISA and actual execution/timestamps before treating static instruction counts as wins.

## Memory placement and coherence

- **Known:** [owner inventory](goals/2026-11-30-native-memory-residency.md) found large title/arena allocations and smaller explicit renderer owners; the 192 MiB staging removal passed. Some entirely empty arena blocks exist, but partial slack is not reclaimable and per-type spares can erase the net benefit.
- **Rejected/unqualified:** actual DMA-BUF PFNMAP mappings reject stock UFFD MISSING/WP; expanding a cap or moving every shared chunk to BAR is not a coherence strategy. CPU-native DRM-linear import passed a bounded fixture, but sparse-buffer/image mixed aliases and live ownership are not proved. No gameplay migration gain measured.
- **Possible discriminator:** select one genuinely GPU-hot chunk or image class with known CPU/I/O/alias coverage; compare verified native local vs GTT allocation while retaining byte/queue contracts. Alternatively first qualify subrange owner/lifetime and actual empty bytes per type. See [memory architecture](memory-residency.md) and [transport results](learnings/native-memory-transport.md).

## CPU and descriptors

- **Known:** packed state/page cache, list recording reuse and fewer dirty descriptor writes helped; ~235k slot reads and ~33 ms renderer CPU remain. Pending staged and direct BAR writes have different publication constraints. The donor's physical array shrink conflicts with Boxon's null/twin index ABI; remaining aggregate Vulkan limits are real.
- **Possible discriminator:** validate the existing SPIR-V ABI on a tiny legal control vs a private mapped `VK_EXT_descriptor_heap` or mutable-descriptor arm. Then measure slot-processing elimination, real allocation footprint, helper time and CPU frame tails in game. Ash bindings and aggregate limits are open. See [port results](learnings/native-renderer-donor-package.md) and `E/reports/{descriptor-bound,renderer-one-heap-next}.md`.

## Other correctness limits

- **Sparse address window and granule:** production's 128 GiB buffer exceeds the advertised ~4 GiB limit and independent 4 KiB maps can violate the observed 64 KiB bind requirement. Neither blanket rounding nor a driver property-only increase preserves actual access ranges. [Transport](learnings/native-memory-transport.md) and [paused patches](research/README.md) identify smaller discriminators for flat views, raw address seams and candidate driver behavior.
- **Reader lifetime / failed publication / pending I/O:** device-idle synchronization and synchronous invalidation are shipped; prepared old reader borrows, Wine watcher lifecycle, failed-bind downstream admission and pending host writes remain separate. The isolated detach fixture passed but combined teardown was held. See [queue idle](learnings/native-queue-idle.md), [host reads](learnings/native-synchronous-reads.md) and [archived candidates](research/README.md).
- **Coverage:** intro/room and WSI recreate are qualified smoke points, not comprehensive outdoors, night, water, long streaming, or graceful teardown. Use a matched scene and evidence that the game actually reached it. Donor reports are a source of hypotheses, not current Boxon reproduction results.
