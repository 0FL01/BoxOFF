# Native Vulkan components

- `umem`: exportable BOs, CPU DMA-BUF maps, capture/replay sparse GPU VA, physical chunk admission and retirement. See [RAM/VRAM residency](../docs/memory-residency.md) and [Navi22 transport](../docs/learnings/native-memory-transport.md) for what the mappings do and do not guarantee.
- `vkback`: title command translation, descriptor jobs and Vulkan recording through the tape. `wine/` is the separate Unix bridge workspace. See [architecture](../docs/architecture.md).
- `frame`, `vicrec`, `tools`: private trace, replay, and profiling support. See [tools](../docs/tools.md).

From the repository root, the focused CPU/policy checks are:

```bash
tools/lock.sh build native-core cargo test --manifest-path greenfield/Cargo.toml \
  --locked -p umem -p frame -p vkback --lib --test policy -j 6
```

Use the [normal build/run procedure](../docs/native-run.md) for a matched runtime. On-card tests require the selected RADV driver and GPU lock; passing assertions do not imply clean Vulkan validation. The inherited RX 9070 XT findings are in [the prior greenfield README](https://github.com/0FL01/Boxon/blob/fbf8a5e5/greenfield/README.md), not current hardware requirements.
