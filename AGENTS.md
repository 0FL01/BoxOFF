# Boxon

Native Vulkan only. Target: Linux/RADV, RX 6700 XT / Navi22, Ryzen 5700X, 32 GiB RAM. D3D12.X is the guest API; do not revive the old host D3D12 backend.

- [Performance cycle and handoff](docs/goals/2026-12-01-performance-vectors.md) — completed experiments, maintainer instruction, evidence gates and next hypotheses.
- [Checkpoint](docs/checkpoint.md) — installed production source, exact qualification and current warm measurements.
- [Native build/run](docs/native-run.md) · [architecture](docs/architecture.md) · [open directions](docs/ROADMAP.md).
- [Engineering rules](docs/AGENTS.md) · [asset policy](docs/asset-policy.md) · [Phoenix vs donor evidence](docs/learnings/README.md).

Keep title data, privately derived artifacts and configs outside Git; treat the dump as read-only. Preserve unrelated worktree changes. Use the existing locks and private audio route, leave kernel limits unchanged, build/translate with `-j6` at low priority, and capture only the game window. During quiet measurements, no builds, captures, traces or verbose logging.

Use the tape for new renderer `vkCmd*` calls. Keep placement, content visibility and both sparse retirement dependencies distinct. Verify actual submitted work and rendered output; donor/fixture results and timed GPU marks are not gameplay FPS. At most two active `@general` sessions when R&D resumes.
