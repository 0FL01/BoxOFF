# Boxon architecture

Linux/RADV native Vulkan on Navi22. The title still speaks D3D12.X; no host D3D12 backend is used. See [checkpoint](checkpoint.md) for what has actually been qualified and [native-run](native-run.md) for configuration.

```text
title code (native x86-64) under Wine/Proton
  PE loader and imports → victory-hle (memory, files, storage, input, audio)
  guest GPU commands → victory-gpu recording → Wine unixlib → vkback
  Xbox shader container → victory-shader → DXIL → dxil-spirv → SPIR-V → RADV
  title VA mappings ↔ umem BOs / DMA-BUF CPU mappings / Vulkan sparse GPU windows
```

| Area | Source and boundary |
|---|---|
| Bootstrap | `apps/victory`, `crates/victory-{loader,pe,core}`: map the executable, bind HLE/allowed host exports, install title hooks and configure the private data root. |
| Console APIs | `crates/victory-hle/src/modules`: console imports, virtual drives and consumers of title memory. A synchronous read invalidates after writing; pending I/O has a separate unresolved ownership problem. |
| Guest GPU stream | `crates/victory-gpu`: D3D12.X objects, recorded lists and PE dispatch. `greenfield/wine/vkback-unix` owns the native receiver and fence-watcher handoff. |
| Shared backing | `greenfield/umem`: CPU mappings and capture/replay sparse GPU addresses, chunk classification and admission, bind order, separate bind and reader retirement. Stable addresses do not imply immutable backing or physical locality. |
| Renderer | `greenfield/vkback`: Live receives lists/slot updates; `ListRec` records roots and passes; `tape.rs` carries commands to submission. Descriptor jobs prepare views; startup can retire staging after the direct BAR handoff. Images can have separate backing, authority and lifetime from the address they represent. |
| Shader path | `crates/victory-shader`: guest ISA, lane semantics, resource/root provenance and lowering. `vkback` uses pinned `dxil-spirv` via `dxil-probe`; store warm-up is optional, not part of game loading semantics. |
| Presentation and observation | vkback uses Vulkan WSI with Wine/X11 (XWayland works). `greenfield/frame`, `greenfield/vicrec` and `greenfield/tools` decode project-owned traces. Presentation attempts, confirmed shown frames and GPU spans are different metrics. |

Root Cargo builds the PE and platform crates; `greenfield/Cargo.toml` builds native components and tests; `greenfield/wine/Cargo.toml` builds the Unix bridge. Use `tools/build.sh` to produce a matching artifact bundle. The separate [legacy backend](https://github.com/0FL01/Boxon/tree/legacy-d3d12) and [upstream](https://github.com/vktory6/VKtory) are reference material.

The outstanding boundaries are [memory coherence and placement](memory-residency.md), [lighting outputs](goals/2026-12-31-native-lighting-rt-free.md) and [descriptor scaling](ROADMAP.md#cpu-and-descriptors). The [exposure regression](learnings/exposure-pair.md) is in a raster producer, not an instruction to tune global exposure.
