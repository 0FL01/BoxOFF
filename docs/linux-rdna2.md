# Linux/RDNA2 compatibility and preparation

Boxon remains the runtime. Local machine paths belong in ignored configuration;
game data, translated shaders, crash dumps and runtime DLLs stay outside the
repository. **The preparation commands themselves do not execute title code.**

## Intro skipping removed

The first approved run did not identify any Bink open as the configured logo:
all four observed arguments were unreadable as filename strings and the adapter
correctly passed them through. The user then explicitly requested removing skip
intro. The movie module, import redirection and local launch switches have been
removed; Bink runs unmodified. No video/game file was ever removed or edited.
The earlier experimental implementation and KLBF provenance remain in git
history, not as an available feature. Existing input record/replay is unchanged.

## No-game validation

- `cargo test -p victory-formats`: 40 passed / 5 ignored, including BC7 dictionary
  regressions and other BC layout round trips. Dictionary semantics adapted from
  BrayanOfficiel/VIctory-linux `8a79f3b546ea`, patch 23; comparison-only toggle omitted.
- After intro removal, loader tests under Proton on the Windows target:
  **31 passed / 1 ignored**, including the existing PE/TLS tests. The three
  adapter-specific tests were removed with the adapter, not disabled.
- Before adapter removal, native `cargo test -p victory-loader`: 9 passed / 3
  failed. Existing prepare
  tests try to parse their own Linux ELF test binary as a PE (`Unknown file magic`);
  they pass on Windows. These test assumptions predate the movie adapter.

## RDNA2 donor decisions

Compared EpicCrash05/victory-amd-6700xt `31393ec6597564febcc5645ee523d5b6c5d1635b`,
including `a6ed190e0b16` / `4ecfbb145942` and its RX 6700 XT research log.

| Donor finding | Boxon decision |
|---|---|
| Ambient SRV range accepting UAV descriptors (D3D12 error 646) | **Ported** kind-checked table texture selection; never bind the unused t0 range to a placeholder UAV for Radiance/Air. Windows synthetic checks and ambient pipeline creation pass (6 tests). |
| Hash source left in COPY_DEST (error 538) | Boxon's different `card.rs` path explicitly transitions uploaded sources to NON_PIXEL_SHADER_RESOURCE before hashing, then COMMON. A never-uploaded buffer starts COMMON and is promoted for reads; no donor `host/send.rs` path here. No speculative barrier change. |
| Glass early depth | Already present: `early_depth`, ForceEarlyDepthStencil, export/depth/stencil/coverage guards. No duplicate patch. |
| Card steps learning and relay late writes | Donor `host/card_steps.rs` subsystem is absent; Boxon has a different card/snapshot/landing path. Not a drop-in fix. No new relay preset or performance claim without an approved world run. |
| Raw-twin exact descriptors | Donor reports invalid-call device removal on Windows and driver-pointer descriptors; no undocumented descriptor surgery enabled here. |
| i64 dword comparison workaround | Donor's evidence concerns AMD's **Windows** D3D12 compiler, not RADV. Deferred rather than changing translation/cache identity without a failing Linux reproduction. |
| Upload copy queue, allocator/upload pooling, 12 GB caps, pacing | Compare against Boxon's existing card residency/list fences/pooling and frame percentiles, not Windows switch names. Preserve current defaults for the first compatibility experiment. |
| Write marks from 4ecfbb145942 | Explicitly unfinished in donor, darkens images even in check mode. Not imported. Boxon's own write-mark implementation is not replaced. |

Legendary `778f49bef2905dc8f9175b7dcc8148f7b2044dfe` independently documents
RX 6700 XT/RADV single-latch translation, modern compiler, empty-library null
pointer, shader-worker stack and texture recheck issues. Boxon already has
`single_latches`, native compiler support and null-pointer empty library creation.
Its measured Windows/other-fork presets are not performance evidence for Boxon.

CaullenOmdahl/boxon-radv-runtime `96eb4b02266ce65e892bf76c59e98e317c54a087`
and the Wine/vkd3d fork sources describe matching-stack placed-map/view-tree
optimizations. They are not needed to prove basic mesh support and were **not**
mixed into the existing Proton 11 Wine/winevulkan. xmem `88c9c29e2414` bind/alias
and Mesa/vkd3d/Wine patches remain future architectural work, as requested.

## Actual stack and mesh investigation (2026-11-30)

| Layer | Observed / prepared version |
|---|---|
| Wine + winevulkan | Proton 11.0, `proton-11.0-2e-x86_64`, `wine-11.0`; winevulkan remains that build's builtin, not a custom/CachyOS swap |
| Previous vkd3d | Proton 11 pair `212991fc2c26` (3.0), then installed Experimental pair `2576c0b4adfa` (3.2) |
| Previous 3.2 dxil-spirv | `114e664efca4`, **before** PR #371 (32 commits behind its merge) |
| Prepared matched vkd3d pair | `71cae091b06571e51446cf2a937f0b04c237c04d` (3.2), published donor CI package, not a mix of d3d12 versions |
| Prepared dxil-spirv | `b540c8a2484eecc7c2155994c806bbd8a8706f41`, 20 commits after merged #371 (`53aac41815f8`) |
| Vulkan / RADV | loader 1.4.350; device API 1.4.354; Mesa RADV/freeworld 26.2.6, NAVI22 RX 6700 XT |
| Compiler | native Microsoft d3dcompiler_47 10.0.26100.3916; previous SDK 8.1 version cannot compile vs_5_1 |

The package comes from BrayanOfficiel/VIctory-linux's `vkd3d-proton-master`
release, matching its documented fallback when authenticated CI downloads are
unavailable. Its archive matches the GitHub release asset SHA-256 digest;
COMMIT/README and individual DLL hashes are retained beside the external pair.
Only the D3D12 pair changed in the **existing** prefix. Both earlier matched
pairs and the modern compiler are retained externally for rollback. The latest
Wine `+loaddll` log confirms the prefix's **native** d3d12/d3d12core and builtin
winevulkan; no app-local DLL shadows them in the release/diag directories.

Important distinctions:

1. The earlier game run with 3.0 stopped at a mesh pipeline's Vulkan Unix call
   (exit 3). A later approved run with 3.2 passed that site. This is an observed
   compatibility improvement, **not a proven attribution to dxil-spirv #371**.
2. A minimal synthetic translated mesh draws the expected pixels with all three
   matched pairs. The exact mesh container logged immediately before the old
   fault was also located offline and compiled standalone with both 3.0 and the
   prepared pair. Both succeed. The full linked shader/state combination remains
   necessary to reproduce that historical fault; the mesh shader alone is not
   proven invalid SPIR-V. All extracted content/repro artifacts remain external.
3. #371 fixes recursive translation algorithms, a separate donor-observed BVH
   pipeline worker failure. The prepared pair contains it; no stack overflow was
   observed in the offline recipe compilation. It is not asserted to explain
   the old first-mesh crash or the title's long loading stall.
4. The latest prior game exit 5 is the **deliberate watchdog fault**: instruction
   bytes at the crash and caller offsets exactly match existing `loader/hooks.rs`.
   The prepared local env enables its existing hash/byte-checked
   `VICTORY_NO_WATCHDOG=1` hook. This removes an intentional timeout termination,
   not a deadlock; the next approved game test must remain externally bounded.

RADV reports subgroup sizes 32–64 (default subgroup 64), mesh/task shaders,
runtime descriptor arrays, partially bound descriptors and native f16 support.
D3D12 reports SM 6.6–6.8, mesh tier support, host waves 32–64 and the full
2,294,784-view / 2,048-sampler target with native16. Existing synthetic compute
pipeline tests for both wave sizes pass. **Do not blindly force all stages to
wave32:** Boxon's current translator handles/declares wave requirements; the
donor itself excludes wave-splitting builds from that preset. No new RADV wave
flag, memory-placement flag, relay switch or driver install is enabled here.

Follow-up found a real hole in that wave handling: `Lower::mask_any`, used for
SCC of scalar mask writes, read only ballot.x for a console-wave32 program even
under `MaskData::Host`. On a host wave64 with only lanes 32–63 set it reported
false, while the other host-mask comparisons already used both halves. It now
ORs both halves for host masks. The extended existing regression fails before
the fix and passes after it natively and under Proton. This fixes a concrete
translation defect without forcing stage wave sizes; it does **not** by itself
prove the cause of every damaged pixel in the game.

## Shader and pipeline preparation

Use the same configuration and translation switches as the intended run. On
this probed RDNA2 host, native preparation uses `--host-lanes 32-64`; keep the
full view target and native16 enabled. If the host probe changes either, select
the matching CLI options (`--portable-views`, `--no-native16`) instead.

```sh
source .env.boxon-input
# No title code is executed by either command.
target/release/victory translate --cache --host-lanes 32-64 --jobs 8
"$BOXON_PROTON" runinprefix "$BOXON_RUNTIME" warm --used
```

The donor Prepare workflows (EpicCrash05 and Legendary) map onto Boxon's existing
translate/warm commands. No second shader-preparation system was introduced.
A concrete missing reuse fix was necessary: raw embedded DXBC sources included
the whole file suffix, unlike runtime BytecodeLength. They now stop at their
declared container size; a concatenated synthetic-container test checks both
bytes and hashes. After this correction **all 998 referenced containers** are
found, whereas the initial shaders.rpf/exe-only pass found 964.

| Offline check | Result |
|---|---|
| Full native translate/cache first preparation | 25,735 successful unique translations; 992 hits / 24,743 misses, 232 s (existing cache, **not cold**) |
| Identical repeat before raw-extent fix | 25,735 hits / 0 misses, 81.5 s; scanning/decompression still costs time |
| Corrected raw extents | 25,698 hits / 37 misses, 130 s; new raw keys now agree with live pipeline recipe hashes |
| Initial limited recipe pass on prepared stack | 873 recipes; 839 matched; 769 built / 70 loaded; 34 missing |
| Final full-path recipe pass | 873 recipes, all matched; 2 built / 839 loaded, no missing shaders; **32 not built** |
| Final identical recipe repeat | **0 built / 841 loaded**, no missing shaders; same 32 translation failures; 124 s, mostly source scanning |

The 32 unbuilt recipes fail at existing console shader translation: SGPR memory
addresses with no root parameter (BVH-builder containers), not host mesh pipeline
creation. The full translate scan also reports **250 unsupported programs**:
198 stage combinations without a supported standalone program, plus 52 raw
BVH-builder programs with that addressing limitation. These are not “prepared”
and a zero process exit code from the batch does not erase those tallies.
Original RT/unsupported builder translation remains separate work; do not call
this complete prewarming of the world. Only 873 recipes have been recorded from
previous menu/loading progress; unseen world recipes cannot be invented.

Persistence/invalidation already provided by Boxon:

- DXIL entries: source-content hash, translator-source fingerprint, target wave
  range/heaps/native16 and existing translation switches; atomic content cache.
  Renderer/loader-only edits do not invalidate all translated shaders.
- Host pipeline libraries: translator namespace and hashes of translated code,
  root signature and graphics state. D3D12 rejects foreign adapter/driver/runtime
  blobs; an empty library uses a null pointer (already fixed for vkd3d).
- Runtime vkd3d cache is pinned to a separate directory for the prepared revision;
  Mesa's own driver-keyed disk cache remains enabled. Old caches are not erased.
  Source keys/target/settings must match; do not copy a donor's opaque caches.
- Recipes are declarative stage/container/graphics descriptions, not portable
  driver binaries. Current `warm --used` reads its translation namespace only;
  a translator change needs fresh/revalidated recipes, not renaming old blobs.

The mask-SCC fix changes the translator namespace to `64b704f754fe7910`.
Only declarative `used-pipelines.bin` records were carried forward for offline
revalidation: `warm_used` resolves their container hashes/graphics state and
recomputes host keys, ignoring their stored old key. **No old host library or
early-pipeline blob was copied.** The first approved run had grown that input
set to 1,722 recipes. Revalidation matches all of them: **1,565 built / 122
loaded / 0 missing shaders**, 35 unsupported translations (the live-run count).
The newly generated host library is 300,536 bytes. Earlier namespaces/caches
remain intact.
Full native preparation for this namespace completes with **25,735 successful
translations, 215 cache hits / 25,520 misses** (concurrent recipe warming also
populated some entries); the same 250 unsupported programs remain.

## First approved run: damaged 3D, not a controllable-world pass

The separately approved release run completed at its **300 s limit, exit 124**
(timeout), not the old exit-3/5 fault. It loaded the 148,088-byte host pipeline
library and applied both watchdog hooks. The existing profile, Raw Input,
MangoHud and input recording worked; onboarding did not repeat. Only menu
confirmation and an F9 recording bookmark were injected, not movement/fire or
story skipping. No owned game/recorder/debugger process remained afterwards.

| Milestone | Observation, relative to process start |
|---|---|
| Player selection observed / confirmed | about 46 s / 46.4 s |
| Loading illustration captured | about 70 s |
| Captured damaged 3D transition (sky/fence) | about 155 s; not a valid world |
| Characters and vehicle clearly visible | by about 269 s; almost white image, purple contamination |
| First valid world / first controllable frame | **unreached / unverified** |
| Rockstar logo `end` | never selected; adapter subsequently removed at user's request |

The external game-window recording is intact (260 frames at 1 fps, 260 s).
A debugger thread snapshot paused the process for about 1.65 s, so these are
observation bounds, **not clean startup benchmarks**. Two pipeline workers were
in RADV compute/NIR optimization in that snapshot; one sample does not prove
an endless compile or deadlock. The scene kept changing afterwards.

The last frame summaries show roughly 0.2–1 fps, about 148–172 ms GPU time in
three late samples, large CPU upload/texture preparation/copy-back costs, and
565–903 dropped work items without host pipelines. The live log has 35 distinct
compute translation failures, all unsupported SGPR addresses without root
parameters (the offline recorded recipe set had 32). This is not explained away
as pure shader warmup, nor is the damaged cutscene evidence of playable gameplay.

## Authorized follow-up game observation

No second game launch has yet been made. Prefix, saves, settings, MangoHud and
input/replay remain intact. The follow-up fixes below are built, but their
effect on the game image still needs observation. The user has now authorized
further game checks without repeated approval prompts. Keep each run bounded and
optional skin fill **off** to avoid adding another visual variable.

Use an external run directory and bounded launch:

```sh
source .env.boxon-input
# Optional complementary donor guards for this follow-up, not original RT.
export VICTORY_AMBIENT_ALPHA=4 VICTORY_REFLECT_MOST=0.5 VICTORY_SKIN_FILL=0
run_dir="$BOXON_INPUT_DIR/compat-$(date +%Y%m%d-%H%M%S)"
mkdir -p "$run_dir"
printf 'process_start=%s\n' "$(date --iso-8601=ns)" > "$run_dir/milestones.log"
VICTORY_INPUT_RECORD="$run_dir/input.jsonl" \
  timeout --signal=INT --kill-after=15s 300s \
  "$BOXON_PROTON" runinprefix "$BOXON_RUNTIME" \
  run "$BOXON_TITLE" --execute --console series-x > "$run_dir/runtime.log" 2>&1
```

Record separately: process start, logo/intro complete, menu ready, save loading,
first **valid** world frame, first **controllable** frame. Correlate timestamped
input/runtime logs with game-only captures/manual observations. Mark an
unreached milestone as unreached, not inferred from Present count. This prepared
baseline has warm caches; any cold/warm comparison must use named separate cache
directories and the same profile/save/scene, not delete the user's caches/saves.

## Final validation and artifacts

Pinned Rust 1.98.1 / cargo-xwin 0.24.2; both Windows runtime profiles built:

- `target/x86_64-pc-windows-msvc/release/victory.exe`
- `target/x86_64-pc-windows-msvc/diag/victory.exe` (diagnostics feature)

Both rebuilt follow-up artifacts pass `config` under the prepared prefix.
Windows loader: **31 passed / 1 ignored** after removing the movie adapter;
affected ambient GPU checks: **8 passed**, including guard selection/settings
and helper HLSL/PSO creation. The unchanged HLE and list-reset results from the
prelaunch check remain 149 passed / 1 ignored and 1 passed respectively.
The targeted raw-container CLI, mesh draw and wave32/wave64 pipeline checks
also passed in preparation.

The full native shader suite after the mask-SCC fix passes **268 / 0 failed /
6 ignored**, plus 3 integration checks passed / 1 ignored. Its extended host-mask
regression passes under Proton too. A wider Windows `wave` filter gives
**25 passed / 1 failed**: the untouched
`scalars_read_after_a_divergent_loop_ask_for_the_console_wave_size` expects
unconstrained PSV for a uniform wave64 compute shader, whereas the existing
default `force_wave64` intentionally declares 64. That test passes in isolation
with `VICTORY_FORCE_WAVE64=0`; applying that override to the whole filter instead
breaks a different test that explicitly expects the current default. No runtime
default or unrelated test was changed to conceal those conflicting assumptions.

Previous native full HLE had two kernel/path failures (64 pass / 2 fail), and
native loader had three ELF-as-PE test assumptions (9 pass / 3 fail before
adapter removal). Those broad native suites were not rerun for this follow-up;
the supported Windows loader suite above covers the changed import resolver.
`cargo xtask policy` still reports the same three unchanged baseline violations:
oversized `emit/lower.rs` and the existing placed-layer `.c` / `.json.in` types.
No allowlist was weakened. New standalone modules pass rustfmt; diff whitespace
checks pass. Input implementation/config types were not modified in this series.

Reproduction/build/test logs live under the external session temp root in
`boxon-compat-*.log` and `boxon-compat-recon/`; DLL manifests/backups are in the
external runtime directory named by the local environment. The existing
MangoHud config checksum is unchanged. No screenshots/assets/dumps or vendor
DLLs were added to the repository. Independent subsystem commits are pushed to
origin; **the controllable-world objective remains unmet**. Further game checks
are authorized, but offline validation is not visual success.

## Lighting: fallback is not original RT

Compared BrayanOfficiel/VIctory-linux `16ebc914fa83`, patches 24/27 and
`7591da38a164`, and FiveNine/victory-proton `030b1415980d`.

- **Already present / retained:** Boxon's finite-value guards on radiance,
  room mean, air, diffuse light and reflection output; magenta/blue rejection;
  depth-based local estimate and `CS_RayMiss`-specific reflection replacement.
  The first audit incorrectly treated that as sufficient coverage of donor patch
  24: a miss replacement is not a guard on alpha lighting or accumulated history.
- **Follow-up port, complementary opt-ins:** patch 24's alpha-light-volume cap
  (`VICTORY_AMBIENT_ALPHA`, donor experiment 4) and packed reflection-history cap
  (`VICTORY_REFLECT_MOST`, donor experiment 0.5). Both default **off**. History
  desaturates extreme channel outliers and caps luminance relative to the room;
  alpha reuses the existing finite-safe air-volume pass with its own multiple.
  Neither replaces `CS_RayMiss`, skin fill, original RT or the final compositor;
  there is no global final-image brightness clamp.
- Offline inspection of the local recorded shader containers confirms
  `CS_SpatialFilterAlpha_08e7839f` UAV `(1,24)` and
  `CS_UpdateHistory_e877ef6e` UAV `(1,40)`. Their SGD5 namespaces are **outside**
  the container: runtime matching uses basenames plus eight hex digits, not the
  archive's namespace prefix. The format/dimension/descriptor-kind checks remain.
  Their presence in recipes is not a per-run invocation count or visual proof.
- Previously only `Role::Miss` had an indirect post-dispatch hook. All recognized
  roles now follow direct **and** indirect dispatches, restoring compute state
  afterwards; helper-bearing indirect work cannot join a held/merged run.
  Role logging is once per role, not the first five calls (which hid later roles).
  The donor history constant is adapted to an unused role-specific use of `level`,
  preserving Boxon's existing `once` root constant and one-bounce behavior.
- **Ported, opt-in:** patch 27's probe-atlas/layer fill for named skin materials
  that read both confirmed SRV bindings. `VICTORY_SKIN_FILL=1` fills otherwise
  untraced probe inputs from the existing ambient constant or room mean.
  `VICTORY_SKIN_LAYERS=first|all|off` controls the layer image (default `first`,
  meaning a constant harmonic term and zero in higher layers). The atlas is
  filled uniformly. Unknown formats, bindings or material names are untouched.
- The broad `SKIN` name guess and the donor's fixed 64-slot descriptor ring are
  **not** imported. Boxon's async recording can wrap/overwrite such a ring while
  work is in flight. Each fill instead owns an immutable descriptor heap kept by
  its list until the existing fence/reset lifecycle releases it. Dedup is local
  to that list, not a global recording-frame stamp that assumes submission order.
  Queued transitions are flushed before dispatch and bindings restored afterwards.
- Skin fill is off by default and inactive with original rays enabled. It is an
  approximation, **not** restoration of the original RT semantics. Helper HLSL
  compiles and creates both array/volume fill PSOs under Proton; actual faces,
  transparent surfaces and rooms still need an approved visual world test.
- Original RT remains separate: `VICTORY_RAYS`/builder and console intersection
  lowering have their own format/coherency requirements. No pass disabling,
  experimental hardware-RT transplant or xmem stack swap is called a fix here.
