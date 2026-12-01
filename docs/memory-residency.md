# RAM/VRAM residency and coherence

**Open architecture problem; R&D paused.** [Measured baseline](checkpoint.md) · [Memory checkpoint](goals/2026-11-30-native-memory-residency.md) · [Historical evidence](learnings/donor-history.md).

The console's shared physical bytes can appear at different CPU/GPU addresses. Navi22 instead has cached GTT, write-combined CPU mappings and VRAM with different latency, visibility and capacity. The native Vulkan implementation removes obligatory buffer shadows with DMA-BUF mappings plus sparse GPU VA. It does not make all GPU accesses local, or all image and buffer aliases coherent. A memory type or stable guest VA does not establish a resource's physical domain, current bytes or lifetime.

Distinguish four things when changing this path:

1. **Identity and visibility:** guest allocation, map epoch, backing/range, byte generation and each representation. CPU partial/same-value stores, GPU writes and asynchronous I/O may all change what can be seen. Neither a CPU-only dirty watch nor mapping rights establish the most recent writer or all consumers.
2. **Lifetime:** every live view, sparse bind and queued reader must retain the exact old range it mentions. Whole-BO retirement does not protect reused subranges. The bind and reader cutoff are separate; device idle is not a proof of drained unsent batches or released host borrows.
3. **Admission and physical pressure:** the umem cap charges reserved/raw/active/retiring bytes through API destruction. Driver heap budget is advisory and does not include all other app/driver owners in that ledger. DRM-client residents, global usage and PSS are different observations, not additive. Partially free arena intervals aren't returned pages.
4. **Access cost:** preserving shared bytes in GTT can incur remote reads; CPU reads through BAR can be slow. Move or replicate only a measured eligible cohort with complete alias/image/I/O closure and rollback/progress under pressure. Validate both the new producer→reader path and the old consumers, then measure frame tails and actual pressure.

The hardware sample does not show enough to name PCIe latency as the cause of the ~48 ms GPU span. More bandwidth or larger VRAM caps alone are not a design. The [transport results](learnings/native-memory-transport.md) distinguish validated sparse buffers, restricted images and failed fault interception. [Lifetime](learnings/native-allocation-lifetime.md) and [staging](learnings/native-descriptor-staging.md) record the shipped accounting and actual owner removal.

Historical D3D12 exploration at [`22aceb1`](https://github.com/0FL01/Boxon/commit/22aceb1683504e8025146736b169a24731b4653b) did not admit a title DEFAULT cohort (6.81 vs 7.02 FPS, different workloads). Its Navi22 CPU-read fixture measured plain memcpy at 0.011 GiB/s BAR vs 4.04 GiB/s cached GTT; this is not GPU DMA throughput. The [long legacy closeout](https://github.com/0FL01/Boxon/blob/fbf8a5e5/docs/goals/2026-11-30-gpu-memory-architecture.md) remains history, not a second plan.
