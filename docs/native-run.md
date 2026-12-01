# Running Boxon on Linux / Proton / RADV

Run the commands from the repository root. The current target is RX 6700 XT / Navi22
with RADV, using an X11 session or XWayland. See the [Phoenix checkpoint](checkpoint.md)
for the qualified bundle and measured results. The [performance cycle](goals/2026-12-01-performance-vectors.md) records experiments and their final disposition; use the procedure below for comparable runs.

## Configure and build

Install the pinned Rust toolchain/Windows target from [`rust-toolchain.toml`](../rust-toolchain.toml),
`cargo-xwin`, `glslc` (shaderc), Git, CMake and a C/C++17 toolchain. Use a Vulkan 1.3 RADV driver
and a Proton build with Wine's `MemoryWineLoadUnixLibByName` (class 1002). The local
`experimental-11.0-20261112` worked; `proton-11.0-2e` returned `0xc0000003` loading the Unix backend.

```bash
# First setup only; do not overwrite an existing local config.
cp -n tools/vktory.example.conf vktory.conf
# Edit vktory.conf: set VKTORY_GAME_DIR, VKTORY_TITLE_EXE and VKTORY_PROTON.
VKTORY_LOCK=1 VKTORY_JOBS=6 tools/build-dxil-probe.sh
VKTORY_LOCK=1 VKTORY_JOBS=6 tools/build.sh
```

- `vktory.conf` is ignored; `VKTORY_CONFIG` can select another shell config. Give it absolute Linux paths
  for the title dump and Proton directory (the one containing `files/bin/wine`). The title executable
  is relative to the dump. `VKTORY_DATA` defaults to `$HOME/.local/share/boxon-native`, with its own
  prefix (`VKTORY_PREFIX`) and run folders (`VKTORY_RUNS`). Use a fresh native prefix and caches.
- In the shell config or launch environment, **export** `VKB_SHADER_STORE` and `XDG_CACHE_HOME` to separate
  absolute native paths (e.g. `$VKTORY_DATA/shader-store` and `$VKTORY_DATA/cache` when set after the
  data root). These caches do not follow `VKTORY_DATA` automatically.
- Export `VICTORY_BCPACK_TABLES` as an absolute **Wine** path (e.g. `'Z:\home\you\private\bcpack.bin'`)
  to your external tables file. BCPack reads fail without it. Optional `VICTORY_CONFIG` (distinct from
  `VKTORY_CONFIG`) selects the PE TOML based on [`victory.example.toml`](../victory.example.toml); use
  a Wine path for it too. Keep title data, saves, captures and derived shader data outside Git per
  the [asset policy](asset-policy.md).
- The first build script installs the pinned DXIL-to-SPIR-V helper under `$VKTORY_DATA/vkback`; rebuild
  it if the pin changes. The second packages the diagnostics `victory.exe`, native `libvkback_unix.so`,
  `vk-store`, `translate-dir` and `rect-gs` under `VKTORY_BIN`; see `build-logs/` there on failure.

## Launch

```bash
AUTOPRESS=0 tools/play.sh       # fresh profile: handle onboarding manually
tools/play.sh                   # normally taps Enter (pad A) during startup
RUN_SECS=300 tools/play.sh       # wall-clock limit, including title startup
```

The committed launcher takes an optional binary directory, warms the translated shader store unless
`STORE_WARM=0`, and runs Proton through the private mixer-muted route. The configured Proton prefix
is initialized on first use. Open the **printed run folder** for `build.txt`, `store-warm.txt`, PE
`log.txt`, renderer `vk.log`, and capture files. Check the Vulkan device and `presents … shown …`
in `vk.log`; `EXIT` in `log.txt` is the process status. Menu output only qualifies startup/UI.
`build.txt` is the build's commit ID; record any working-tree changes separately for comparisons.

The committed launcher inherits the Vulkan loader environment. Use the normal system RADV setup,
or select an isolated driver with `VK_DRIVER_FILES` pointing at its manifest and separate
`XDG_CACHE_HOME` / `MESA_SHADER_CACHE_DIR` per driver. See the [Mesa build recipe](../tools/mesa/README.md).
Keep the native prefix and translated store; legacy D3D12 environment profiles select different paths.

**Local work in progress, absent from the committed launcher:** `BOXON_MESA_ARM=patched|stock|system`
selects RADV and sets the cache directories; `MANGOHUD=0` disables the otherwise enabled installed
MangoHud layer; `MANGOHUD_CONFIGFILE` can override its user config. `AUTOPRESS=0 SKIP_HOLD=10 tools/play.sh`
queues one pad-A hold after the world-draw gate, independently of startup taps. The gate does not detect
the skip prompt. The native `[controls]` mapping and launcher changes require the corresponding local code;
see [input](input.md) (the local `Native Vulkan controls` section). On the committed launcher, set `MANGOHUD` yourself if needed
and handle cutscene input manually.

## Capture

Press **F9** in the focused title window for a `vkback mark` line and `shot-markN.png`. Set `run` to the
printed absolute run folder to request a screenshot without a key:

```bash
printf '1\n' > "$run/shot.req"    # next shown frame -> shot-K.ppm
```

For a RenderDoc capture, install its Vulkan layer, launch with
`MANGOHUD=0 ENABLE_VULKAN_RENDERDOC_CAPTURE=1 AUTOPRESS=0 tools/play.sh`, then press **F9** or
`touch "$run/shot.rdc"` in a second shell. Confirm the `.rdc` file was written. World captures can pause
the title for minutes and consume many GiB of disk and replay RAM. See the [tools catalog](tools.md)
for source-frame dumps and targeted pixel/GPU probes.

## Measure

Use the same save, [scene](SCENES.md), display settings and scene boundaries for each arm. Warm each
build/driver in the scene first. Keep captures, profiling layers, cutscene automation and competing
work out of the rated window; interleave repeats for small differences. With `VKTORY_LOCK=1`,
`MEASURE=1` holds both the GPU and build locks during play for other jobs that use `tools/lock.sh`.

```bash
trace=$(mktemp -d "${TMPDIR:-$HOME/.cache}/boxon-lat.XXXXXXXX")
VKB_LAT="$trace/lat.txt" VKTORY_LOCK=1 MEASURE=1 RUN_SECS=310 \
  AUTOPRESS=1 SKIP_HOLD=0 MANGOHUD=0 tools/play.sh
# Bounded play normally exits 124. Set run to the printed absolute run folder.
grep -q 'in the world at' "$run/autopress.txt" &&
  cp -p "$run/autopress.txt" "$trace/autorun.txt" &&
  python3 -I -B greenfield/tools/frec/frames.py "$trace" 90 180 -n0 --no-perf
```

Use an absolute, fresh trace path and preserve its mtime on copy; the reader's world anchor uses it
and the real marker with the launch timezone. If no world marker/coverage, do not report the rated
window. Account for fresh shader/pipeline work (`pexl`/`xl`/`pipe`) separately. Report mean,
p50/p90/p95/p99/max and share over 33.3 ms, with the build, driver and scene. The recorder's FPS is renderer
present cadence; its `qpresent` distribution gives display-side submission attempts. Use shown/total
counts and picture evidence when claiming real rendered output. Keep startup, component and donor
numbers separate from measured world FPS.

### Qualification after a full build

Keep all five packaged binaries on one source/compiler state; embedded PE and external translator versions must agree. Record separately preserved local input changes in the manifest. Use two game-only views in a diagnostic run and a capture-free, fully warm world90–180 run before promotion. Check that the native `shown` counter advances throughout the window: the 2026-12-01 D4 run continued renderer cadence while shown progress stopped. A shown counter is still submission-side evidence, not physical scanout. Keep that distinction when reporting FPS.

Wait for the previous controller and its prefix cleanup to finish before starting another run against the same Proton prefix. Promote the exact qualified bundle under both GPU/build locks and retain a complete rollback bundle; a source commit alone does not identify installed files. The [latest cycle](learnings/phoenix-performance-2026-12-01.md) and private context pack record the atomic directory-exchange procedure and post-promotion measurement.
