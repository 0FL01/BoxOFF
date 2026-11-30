# AGENTS.md

- [Active native Vulkan goal](docs/goals/2026-11-30-native-vulkan.md) — current checkpoint and direction.
- [RAM/VRAM residency and coherence](docs/memory-residency.md) — fundamental open architecture problem.
- [Architecture](docs/architecture.md), [donor roadmap](docs/ROADMAP.md), [learnings](docs/learnings/README.md) — source map and measured donor evidence.
- [Legacy D3D12 closeout](docs/goals/2026-11-30-gpu-memory-architecture.md) and [Linux/RDNA2 history](docs/goals/2026-11-29-linux-rdna2-bringup.md) — historical, not a second backend.
- [Asset policy](docs/asset-policy.md).

Target RX 6700 XT / Navi22 / 12 GB, Ryzen 5700X, 32 GiB RAM, Linux/RADV. Native Vulkan only; retire obsolete D3D12 paths instead of developing compatibility between the two. Wine, RADV, AMDGPU/kernel and shader compiler changes are available design surfaces.

The plan is GPS, not rails; the goal document is clay. Use independent `@general` agents throughout R&D. Profile → prototype → implement → build → run → measure → review → commit/push → reprofile. Fix root causes. Keep evidence and useful failures; clean temporary research outputs. Distinguish component results, donor measurements and real rendered FPS. Use the current launch/config procedure.
