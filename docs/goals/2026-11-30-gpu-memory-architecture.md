# Historical Boxon memory round (host D3D12)

**Closed without qualifying live DEFAULT placement.** Native Vulkan replaced this backend. The [current residency problem](../memory-residency.md) is not a continuation of its shadow-copy implementation.

At `22aceb1`, the Series X room comparison was 146.85 ms/6.81 FPS versus 142.40 ms/7.02 FPS with unlike draw/drop counts and pressure; neither arm admitted a title DEFAULT owner. Bounded staged L0/DEFAULT partial-write, shifted-alias and two-queue retirement fixtures did pass at the component level. The Navi22 CPU-read control measured plain memcpy at 0.011 GiB/s for visible VRAM versus 4.04 GiB/s cached GTT. Those results distinguish memory contracts and cost; they are not native game results or GPU DMA rates.

The [historical ledger at `fbf8a5e5`](https://github.com/0FL01/Boxon/blob/fbf8a5e5/docs/goals/2026-11-30-gpu-memory-architecture.md) preserves the old measurements and rejected approaches. [Current baseline](../checkpoint.md).
