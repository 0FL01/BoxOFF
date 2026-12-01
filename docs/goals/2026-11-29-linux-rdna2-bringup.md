# Historical Linux/RDNA2 bring-up (host D3D12)

**Closed historical round, not a launch guide.** The current renderer and benchmark are in the [Phoenix checkpoint](../checkpoint.md). Older input and Mesa docs may link here.

- Basic controlled room rendering was shown on RX 6700 XT. The 1080p reference was ~140.5 ms/frame (~7.1 FPS) with known dropped draws; it is not comparable to the later native window.
- The saved graphics trace at run 103301 had `DATA_LOST` and `WAVE_INCOMPLETE` on both SEs. Aggregate SPM was useful, but exact PC/guest-shader ranking and complete occupancy were not validated.
- Disabling marks increased copying; logical sweeping did not free physical heaps; L0-only placement did not demonstrate gameplay benefit. No title DEFAULT cohort was admitted in the follow-up.
- [Isolated Mesa coherence fixture](linux-rdna2-bringup/mesa-baseline.md) was a real component correction, not a native Vulkan FPS result.

[Original reports and execution ledger at `fbf8a5e5`](https://github.com/0FL01/Boxon/tree/fbf8a5e5/docs/goals/linux-rdna2-bringup) · [legacy source](https://github.com/0FL01/Boxon/tree/legacy-d3d12) · [final old memory round](2026-11-30-gpu-memory-architecture.md).
