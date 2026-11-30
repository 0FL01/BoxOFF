# AGENTS.md

## Start here

- [Architecture](docs/architecture.md) — runtime and crate layout.
- [RAM/VRAM residency and coherence](docs/memory-residency.md) — fundamental open architectural problem for sustained 30+ rendered FPS.
- [Active memory R&D goal](docs/goals/2026-11-30-gpu-memory-architecture.md) — current checkpoint, experiments and evidence.
- [Linux/RDNA2 goal index](docs/goals/2026-11-29-linux-rdna2-bringup.md) — target hardware, stack, compatibility and profiling history.
- [Input goal](docs/goals/2026-11-29-linux-keyboard-mouse.md) and [input docs](docs/input.md) — controls.
- [Asset policy](docs/asset-policy.md) — repository content policy.

## How we work

Read the relevant goal and current repository state before acting. The plan is GPS, not rails; the goal document is living research context. Solve root causes, not symptoms. VPM, native Vulkan and changes across Wine, vkd3d, Mesa/RADV and Linux are implementation choices, not fixed destinations.

Use independent `@general` agents throughout R&D. Profile → hypothesize → prototype → implement → build → run → measure → review. Compare equivalent workloads, preserve negative results, commit/push verified improvements, and reprofile the new baseline. Update the relevant goal as evidence changes; keep useful artifacts and clean up temporary research outputs.

Follow the latest user directive and the linked execution context. Do not infer a sustained performance gain from synthetic tests or historical peak FPS.
