# Boxon — native Vulkan

Boxon runs a console title's x86-64 code on Linux through Wine/Proton. It supplies the platform
loader and system APIs, translates shaders, and records the title's GPU commands into Vulkan.
The native renderer comes from [VKtory](https://github.com/vktory6/VKtory/tree/8a3cb80a510cbf5c05b75c741db83943dcff98b2).
The [old D3D12 backend](https://github.com/0FL01/Boxon/tree/legacy-d3d12) is historical, not an alternative runtime.

**Nothing from the title is included.** You need your own, legally obtained copy of the title. The
repository holds no game files, shaders, captures, saves or data tables (see
[docs/asset-policy.md](docs/asset-policy.md)).

## Status

**Development baseline, not a playable release.** The Phoenix target is RX 6700 XT (Navi22,
12 GB), Ryzen 7 5700X, 32 GiB RAM and Fedora Linux/RADV. Runtime `fbf8a5e5` runs the intro and
room with the title's original RT. The latest comparable warm game window on its immediate
predecessor measured **49.5 ms/frame (20.19 FPS), p99 75.3 ms**. Neither stable 30 FPS, broad
visual parity nor an RT-free renderer has been qualified. There are no distributed builds.

- [Checkpoint and measured bottlenecks](docs/checkpoint.md) — start here to resume work.
- [Architecture](docs/architecture.md) · [Native build and launch](docs/native-run.md) · [Tools](docs/tools.md).
- [Open directions](docs/ROADMAP.md) · [Phoenix evidence and separate donor history](docs/learnings/README.md).

## Building

Requirements:

- Linux on x86-64, Mesa/RADV, a Vulkan 1.3 driver with the extensions vkback asks for (it says
  which one is missing at start).
- Rust via rustup; `rust-toolchain.toml` pins the version and the `x86_64-pc-windows-msvc` target.
- [cargo-xwin](https://github.com/rust-cross/cargo-xwin) for the Windows (PE) side.
- `glslc` (shaderc) for vkback's helper shaders.
- git, cmake, ninja and a C++17 compiler for dxil-probe (built once).
- A Proton build with Wine's `MemoryWineLoadUnixLibByName` (class 1002), such as
  Proton Experimental 11.0 (`experimental-11.0-20261112`). Stock Proton 11.0-2e
  lacks it: `0xc0000003` in the `umem` or `vkback` log means the Unix backend did not load.
- An X11 display (XWayland is fine). vkback presents through Wine's X11 driver.
- Your own copy of the title, and the BCPack format tables (below).

```sh
cp tools/vktory.example.conf vktory.conf   # then set your paths (vktory.conf is git-ignored)
tools/build-dxil-probe.sh                  # once: dxil-spirv + dxil-probe into the data dir
tools/build.sh                             # victory.exe, libvkback_unix.so, translate-dir, rect-gs, vk-store
```

For a first native run, use a fresh prefix and caches. Set `VKB_SHADER_STORE` and `XDG_CACHE_HOME`
to separate paths under `VKTORY_DATA`; the shader store and Vulkan pipeline cache do not follow
`VKTORY_DATA` by default. `VICTORY_CONFIG` can point to a separate native config based on
`victory.example.toml` (use a Wine path such as `Z:\home\you\...`).

Native unit tests of the pure crates:

```sh
cargo test -p victory-shader -p victory-formats -p victory-core -p xtask   # xtask: the asset policy
(cd greenfield && cargo test -p umem -p frame -p vkback --lib)
```

GPU tests and the translator's on-card tests (wave64, VALU, waterfall) need the GPU; the latter run
under Proton (see `tools/proton-run.sh` and [docs/tools.md](docs/tools.md)).

**BCPack tables.** The title's DirectStorage textures are BCPack-compressed. The decoder needs the
format's constant tables (entropy models, rank tables, BC7 control words, dictionaries). They cannot
be derived and are not ours to ship, so they are not in this repository. Point
`VICTORY_BCPACK_TABLES` at a tables file you have using an absolute Wine path (the layout is
documented at `Tables::parse` in `crates/victory-formats/src/bcpack.rs`). Without it, BCPack
reads fail loudly.

## Running

```sh
AUTOPRESS=0 tools/play.sh # first launch on a fresh profile: handle onboarding manually
tools/play.sh            # store warm-up, then the title; press-A is automatic until the world shows
RUN_SECS=300 tools/play.sh
BOXON_MESA_ARM=patched AUTOPRESS=0 SKIP_HOLD=10 tools/play.sh # isolated RADV + skip the opening cutscene
```

**Keyboard and mouse:** WASD to move, mouse to look, LMB/RMB to fire/aim, **F2** to toggle
capture, and **F5** to change between on-foot and vehicle controls. **F6** cycles all contexts.
Hold **Enter** (pad A) to skip a cutscene when the game offers it. `SKIP_HOLD=N` does this
once after the opening world frames appear; use `SKIP_HOLD=0` for an unskipped run. See
[bindings and configuration](docs/input.md#native-vulkan-controls) and [isolated RADV](tools/mesa/README.md#native-vulkan-vkback).

If MangoHud is installed, `tools/play.sh` enables its Vulkan overlay and reads the existing
`~/.config/MangoHud/MangoHud.conf` (or the equivalent under `XDG_CONFIG_HOME`) without modifying it.
Use `MANGOHUD_CONFIGFILE` to choose a different file, or `MANGOHUD=0` for a clean capture.

Each start gets a run folder under `VKTORY_RUNS` with `log.txt` (PE side) and `vk.log` (vkback). F9
in the game window marks a moment: a line in `vk.log` and a screenshot in the run folder. Every
switch (`VKB_*`, `UMEM_*`, `VICTORY_*`) is documented where it is read, and listed in
`greenfield/tools/policy/toggles.txt`.

## Contributing

Read [AGENTS.md](AGENTS.md) and the [engineering notes](docs/AGENTS.md). Report scoped findings
with the hardware, workload and evidence boundary. Keep game files, shader dumps, screenshots,
saves and captures out of Git, issues and pull requests; see the [asset policy](docs/asset-policy.md).

## License

GPL-3.0-or-later, as VIctory. See [LICENSE](LICENSE). Copyright notices in individual files stay as
their authors wrote them; contributors are listed in [CREDITS.md](CREDITS.md).
