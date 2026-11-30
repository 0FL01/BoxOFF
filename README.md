# Boxon

> **Clean-room Xbox Series X|S compatibility layer & RDNA2-to-DXIL translation runtime for Linux under Proton (`vkd3d-proton` + Mesa RADV).**

Boxon implements console OS shims, D3D12.X GPU memory & command translation, and RDNA2→DXIL shader compilation so compatible Xbox Series X|S binaries can run on desktop Linux AMD GPUs without modifying game files.

> **No game assets, keys, executables, or downloads are included.** Supply your own legally obtained title files. Boxon is an independent open-source project and is not affiliated with or endorsed by any console manufacturer or game publisher.

---

<!-- BOXON:BENCH:START -->
<!-- boxon_best_fps=38.1 best_label=L284 -->
## Status at a Glance (`2026-11-29`)

**Reference rig:** CachyOS Linux (`7.3.4`) · Custom Wine + `vkd3d-proton` + Mesa RADV · AMD Radeon RX 6800 16 GB (RDNA2) · Ryzen 9 5900X · 62 GiB RAM · Series X profile

| Metric | Current Verified Result (RX 6800 on Linux) |
|--------|--------------------------------------------|
| **Boot & menus** | **60 fps** settled |
| **In-world peak** | **38.1 fps** (`26.2 ms/f`) outdoors on **L284** (`0` GPUVM faults) — **5.69×** over `6.7 fps` release baseline |
| **Next milestone** | **40.0 fps** (`25.0 ms/f`) · Playable target **30.0 fps** (`33.3 ms/f`) |
| **Indoors peak** | Up to **22.9 fps** (`43.6 ms/frame`) |
| **Cutscenes** | Up to **14.6 fps** |
| **Stability** | **0** `0x887A0005` GPUVM / page faults across verified runs |
| **Memory footprint** | `~5.6 GiB` commit (`~10.9 GiB` title private, `~19.9 GiB` mapped) |

### Recent World Loops

| Loop | Peak FPS | Frame Time | CPU Prep | Proton / Sync | GPU (RADV) | Faults |
|------|----------|------------|----------|---------------|------------|--------|
| **L291** | **29.6 fps** | `33.8 ms` | `25.1 ms` | `6.0 ms` | `0.0 ms` | `0` |
| **L290** | **36.4 fps** | `27.5 ms` | `20.7 ms` | `5.1 ms` | `0.0 ms` | `0` |
| **L289** | **37.9 fps** | `26.4 ms` | `21.0 ms` | `3.6 ms` | `0.0 ms` | `0` |
| **L287** | **37.5 fps** | `26.6 ms` | `18.8 ms` | `5.9 ms` | `0.0 ms` | `0` |
| **L286** | **28.4 fps** | `35.2 ms` | `23.3 ms` | `9.9 ms` | `0.0 ms` | `0` |
| **L285** | **31.3 fps** | `32.0 ms` | `21.5 ms` | `8.7 ms` | `0.0 ms` | `0` |
<!-- BOXON:BENCH:END -->

---

## The Boxon Runtime Stack

| Repository | Role | Highlights |
|------------|------|------------|
| [`CaullenOmdahl/Boxon`](https://github.com/CaullenOmdahl/Boxon) | Core HLE, D3D12.X & RDNA2→DXIL translator | Lock-free host memory paths, ReBAR GPU upload heap, relay submit batching, and `VK_LAYER_VICTORY_placed` L0 VRAM placement |
| [`CaullenOmdahl/boxon-radv-runtime`](https://github.com/CaullenOmdahl/boxon-radv-runtime) | Runtime builder & A/B harness | Reproducible `ntdll.so` / `vkd3d-proton` builds, patch exports, and `flock`-serialized A/B benchmarking |
| [`CaullenOmdahl/wine-cachyos-boxon-radv`](https://github.com/CaullenOmdahl/wine-cachyos-boxon-radv) (`victory-radv-rx6800`) | Custom Wine (`cachyos-11.0` base) | 128-way 2 MiB `vm_prot_stripes`, lockless `PAGEMAP_SCAN`, `vm_tree_state` rwlock + AVX2 range queries, native `VK_EXT_map_memory_placed` |
| [`CaullenOmdahl/vkd3d-proton-boxon-radv`](https://github.com/CaullenOmdahl/vkd3d-proton-boxon-radv) (`victory-radv-rx6800`) | Custom `vkd3d-proton` (`3.2.0` base) | `VK_KHR_map_memory2` + `VK_EXT_map_memory_placed` wiring for zero-copy placed heap placement |

---

## Key Optimization Milestones

| Milestone | Highlight | Measured Outdoors Result | Ref |
|-----------|-----------|--------------------------|-----|
| **Relay Stages & CPU Prep** | Loop 226 relay submission stages, `card_awake`, single-submit batching & CPU prep reductions | **16.4 fps** (`0` faults) | `HEAD` |
| **Wait-Free `ShapeArena` & Sharded Kept Slots** | Segmented wait-free `ShapeArena`, word-hash `ViewHash`/`ShapeKey`, and sharded `KeptPiece` | **7.60 fps** med (`131.2 ms/f`, `OTHER 76.5 ms`, `0` faults) | [`1b9633d`](https://github.com/CaullenOmdahl/Boxon/commit/1b9633d) |
| **Lock-Free Watch Bitmap & Batch Release** | Lock-free `PUBLISHED` 64 KiB block bitmap + batched `release_dynamic_batch` (`watches -73.3%`) | **7.45 fps** med (`134.4 ms/f`, `0` faults) | [`75d7242`](https://github.com/CaullenOmdahl/Boxon/commit/75d7242) |
| **Lock Contention Reduction** | Per-pipeline wait `Condvar`, skip `RETIRED` lock when slot keeps same resource | **7.40 fps** med (`-12.2 ms / +8.27%`, `0` faults) | [`a782ba8`](https://github.com/CaullenOmdahl/Boxon/commit/a782ba8) |
| **Pure `--release` Baseline** | `--release` (`lto=thin`) verified on `proton-patched` | **6.70 fps** (`150.0 ms/f`, `0` faults) | [`2c933d7`](https://github.com/CaullenOmdahl/Boxon/commit/2c933d7) |
| **WC Copy-Back Bypass & Placed L0 VRAM** | `VICTORY_WC_NO_BACK=1` (`23.5 → 1.7 ms/f`) + `VK_LAYER_VICTORY_placed` + ReBAR `GPU_UPLOAD` | **7.0–7.2 fps** (`0` faults) | [`271eea4`](https://github.com/CaullenOmdahl/Boxon/commit/271eea4), [`8755d8c`](https://github.com/CaullenOmdahl/Boxon/commit/8755d8c) |
| **Custom Proton Runtime** | `ntdll` `vm_prot_stripes` + lockless `PAGEMAP_SCAN` (`prot lock` `>6×` faster) | **+6–10%** A/B uplift (`copies -33%`, `watches -38%`) | [`boxon-radv-runtime`](https://github.com/CaullenOmdahl/boxon-radv-runtime) |

<details>
<summary>Runtime compatibility fixes &amp; tuning environment flags</summary>

- **Proton (`vkd3d-proton` + Mesa RADV) fixes:** Page-aligned `vkMapMemory` view offsets, batched `UpdateTileMappings`, null-blob `ID3D12PipelineLibrary`, stack unwind guards (`bcd337e`), `LoaderLock` unwind `Drop` guard (`#3001`), and remap/guard/descriptor fixes eliminating `0x887A0005` GPUVM faults.
- **Memory & copy-back flags:** `VICTORY_PORT_PLACED=1` + `ENABLE_VICTORY_PLACED=1`, `VICTORY_WC_NO_BACK=1`, `VICTORY_GPU_UPLOAD` (default on), `VICTORY_COPY_BACK_BESIDE` (default on), `VICTORY_INDIRECT_REST=0`, `VICTORY_COLD_SKIP=1`, `VICTORY_CCD=1`, `VICTORY_CARD_FETCH_INFLIGHT=1`, `VICTORY_HEAP_WORKER=1`.
- **Shader correctness:** `ForceEarlyDepthStencil`, console DXGI formats 189–191, `R9G9B9E5` mapping, directed `f16` rounding, `d16_channels` nearest-even rounding, and 16-bit typed buffer view preservation (`268/268` shader tests passing).

</details>

---

## Quick Start (Linux + Proton)

**Requirements:** Linux x86_64, Rust toolchain (`rust-toolchain.toml`), `cargo-xwin`, a Vulkan 1.3+ GPU with Shader Model 6.6 and mesh shaders (tested on Mesa RADV), and Proton (`vkd3d-proton`).

```bash
# 1. Install asset-policy commit hook and run host tests (no game files required)
cargo xtask install-hooks
cargo test --workspace

# 2. Cross-compile the Windows MSVC binary from Linux
cargo xwin build --release --target x86_64-pc-windows-msvc -p victory
# Or with diagnostics telemetry:
cargo xwin build --profile diag --target x86_64-pc-windows-msvc -p victory --features diagnostics
```

Copy `victory.example.toml` to `victory.toml` (git-ignored) and configure external title/cache paths outside the repository. For best performance, build the companion runtime from [`boxon-radv-runtime`](https://github.com/CaullenOmdahl/boxon-radv-runtime) and launch under Proton with:
- `WINEDLLOVERRIDES="d3d12,d3d12core,dxgi,d3dcompiler_47=n"`
- `VKD3D_SHADER_CACHE_PATH` set outside the repository

```bash
victory.exe run <path/to/title.exe> --execute --console series-x
```

**Input:** PC-style keyboard/mouse controls (relative Win32 Raw Input under Wine/Proton), XInput and DualSense / DualSense Edge. One persistent virtual pad works without hardware and merges a connected controller. Configure sensitivity, inversion and per-context bindings in `[controls]` of `victory.toml`. `F2` captures/releases the cursor, `F5` selects foot/vehicle, `F6` cycles foot/vehicle/menu/map. The original keyboard fallback is retained with `enabled = false`; input recording/replay includes mouse-driven pad states. See [docs/input.md](docs/input.md) for bindings, donor provenance and validation limits.

See [docs/architecture.md](docs/architecture.md) for crate layout and CLI subcommands (`inspect`, `census`, `translate`, `warm`, `config`).

---

## Known Limitations

- **RAM/VRAM residency and coherence remain a fundamental open architectural problem** for sustained performance on discrete GPUs. Zero-copy or a renderer change alone does not resolve GPU-hot data locality, CPU access costs, or memory pressure. See [the durable memory-residency problem statement](docs/memory-residency.md) for evidence and the 30+ rendered FPS objective; historical peak FPS is not a sustained heavy-scene result.
- Ray-traced indirect lighting uses a constant ambient fallback.
- Tested on AMD Radeon RX 6800 under Linux Proton (`vkd3d-proton` + Mesa RADV); untested on NVIDIA or Intel GPUs.
- Long-duration multi-hour stability runs have not yet been formally timed.

---

## Credits & License

- Built on [Belobug/VIctory-Belobug-AMD](https://github.com/Belobug/VIctory-Belobug-AMD) and [Marvisak/VIctory](https://github.com/Marvisak/VIctory) (upstream git history preserved).
- Includes selected fixes referenced from upstream PRs, [DexNom/VIctory](https://github.com/DexNom/VIctory), and [fxceless/victory-fork](https://github.com/fxceless/victory-fork).
- Licensed under **GPL-3.0-or-later**. See [LICENSE](LICENSE).
