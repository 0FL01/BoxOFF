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

## Scene profiling and wineserver-only A/B (P0)

The guarded scene is recognizable but still unplayable. The next user request
prioritizes measured profiling, then separate geometry/skinning and resource
pressure investigations; no further ambient tuning is part of this experiment.

`perf` capabilities were explicitly granted by the user (PERFMON, SYS_PTRACE,
SYSLOG); SELinux stays Enforcing and global kernel limits were not changed.
The baseline `profile-scene-20261130-003642` ends at its 300 s timeout (124).

| Sample | Direct result |
|---|---|
| wineserver only, 35 s | 5,358 CPU-clock samples, 0 lost; `is_valid_view_addr` **55.39%**, `req_unmap_view` **41.56%** of server CPU |
| game + wineserver, 35 s | 10,474 samples, 0 lost; those two functions **51.32% of all sampled CPU**, request-handler call chains confirm map/unmap |
| short late memory series, 36 s | game RSS 10,219,948 → 10,257,472 KiB, peak 10,427,184; Linux VMA count 36,987–37,796 and nonmonotonic |

The CPU bottleneck is established; a memory leak is **not** established or
excluded by that short series. High total RAM/VRAM from the HUD is not the
process's private footprint, and Linux VMA counts are not Wine view counts.
The original game-only perf recording timed out while reading the main
thread's maps; use the later combined recording, which sets
`--proc-map-timeout 30000 -m 16`. The first automatic server discovery also
missed it because Wine omits WINEPREFIX from its server environment; matching
the prefix's device/inode server directory fixes this without sampling another
prefix. Kernel/user samples and interval fault/counter data remain external.

For the isolated B test, a separate **reflink copy of the installed Proton
11.0-2e** replaces only `files/bin/wineserver`. A full tree diff before smoke
checks confirms no other runtime file changed (besides a provenance marker).
The stock install remains untouched. The existing prefix, DLL overrides,
matched vkd3d pair, Mesa, Boxon executable, input, lighting and caches remain.

- Official Proton tag `proton-11.0-2e` names Wine submodule
  `e60892cc2398b0a83c332a2078c7b85e47bdb42b`; **that exact source** is built.
- Applied the four-server-file view-tree patch from BrayanOfficiel/VIctory-linux
  `16ebc914fa83e6557b828c0156cf424e01c4206e`, attributed there to ajsem1337 /
  upstream VIctory issue #340, LGPL-2.1-or-later. Compared CaullenOmdahl's
  `96eb4b02266c` `wineserver-views-rbtree-r23.patch`: same ordered-view lookup
  objective, different tree ownership (global process/base vs per-process).
  Do not stack both patches. The existing zero-size/overflow checks are retained.
- Proton's generated request headers are regenerated as its build does. `cmd`
  protocol smoke, Boxon `config`, and the supported loader suite (**31 passed /
  1 ignored**) work with this client/server pair before any B game launch.
- Stock server SHA-256:
  `ae2550cd7c6c675128cffe938764f2f797eb7163ca6ca9bddf0014d7fb984b4b`.
- View-tree server SHA-256:
  `2212854d03a67768496bc03c5264c9c85e33e19256c580d2b4a58f2fec067043`.
- Autoconf/Perl build prerequisites were prepared in external local directories;
  no system package installation or broader root shell was needed.

The B run `profile-viewtree-20261130-004855` finished at its 300 s timeout (124),
with profiler/recorder exit 0. Its 45 s combined profile has 13K samples, 0 lost:
wineserver's CPU share falls **52.76% → 4.21%**; both former map hot spots are
below 0.5% each. `/proc` confirms the cloned server actually ran. The scene
advances into a night cutscene and one frame summary reaches 283 ms; it is
still unplayable and visually imperfect. This is not a controlled same-scene
FPS ratio: the faster process advances the cinematic and caches evolve.
The ignored local launcher now selects the clone, retaining an explicit stock
rollback path. P1/P2 source changes were not in B. The latest instruction forbids
any further game launch until all justified transfers and offline checks finish.

## Post-P0 correctness/resource transfer batch

Donors are source references, not runtime presets. All changes below precede
any next game launch; synthetic Proton tests do not execute title code.

| Mechanism | Decision and evidence |
|---|---|
| COMPUTE_WAIT | Already present: Wine has a separate 10,000 ms/frame budget and priority lane for compute, including one-shot producer passes. Keep it; no duplicate switch. |
| TABLE_SLOT_WORDS | Already covered by `heap_slot` (including tables/heap indices/phi) and `set_slot_meta` in the dynamic/listed descriptor paths. Reuse this metadata. |
| RAW_TYPED_LOADS | Adapted from weaselrock **2e9b3aaeb29b** in `e813381`: opt-in raw-twin d16 integer UAV loads for compute with stores and group barriers. Keep FLOAT/other widths typed. A new D16 format bit avoids conflating R16G16 with equally sized R8G8B8A8. Flag participates in the translation identity. |
| PUBLISH_SAFE | Adapted from the same donor in `6a9c514`: tag all host textures with the begun-submission generation; stage shared texture SRV/UAV slots until older submissions have finished. Reuse the existing non-shader-visible staging heap, latest-write cancellation and retire ownership. Retry on submission for **all bound heaps**, including table-only shaders. Dynamic/list-owned descriptors stay immediate. Wine default on, Windows default unchanged; explicit `VICTORY_PUBLISH_SAFE=0` disables. No neutral texture or ambient fallback. |
| Drop/wait diagnostics | `3f8f7ec`: separate pending compilation, unsupported translation, failed PSO creation, intentional RT/hair/user omissions, stuck and lost workers. Diagnose the actual format variant without another queue/wait. Log class totals before per-pipeline truncation and graphics/screen/compute wait time separately. |
| Oversized staging | Adapt EpicCrash05 **31393ec65975** run-126 retention in `23e884d`, but only where Boxon lacked reuse: scratch upload **>512 KiB**, readback **>4 MiB**. Power-of-two classes through 32 MiB, **64 MiB total free-byte cap**, exact fallback beyond that. Return at reset after the existing fence wait; never share mappings between active lists; use existing retirement if dropped without reset. Do not duplicate SCRATCH_FREE or normal readback chunks. |

### Producer/consumer boundary

Both direct and indirect compute go through pipeline readiness before dispatch;
a pending/failed producer can otherwise be omitted while later consumers and
title queue signals still proceed. More waiting only helps **pending** work:
the 35 observed SGPR-address translation failures cannot become ready by waiting,
and are not all relabelled intentional RT omissions. Existing UAV/group barriers
still order dispatched work. The raw d16 regression exchanges data across the
halves of a 64-thread group after a group barrier, through dynamic table slots,
for UINT/SINT/FLOAT, with raw mode both on and off. All six cases pass under
Proton (two tests). This is evidence for that producer/consumer mechanism, not
proof that every live skinning dependency is now correct. The new drop classes
and wait counters need a later bounded scene observation.

### Memory pressure, not a leak verdict

The completed P0 B log already contains 55 resource samples over about 288 s:

| Metric | Peak | Last sample |
|---|---:|---:|
| Host textures | 9,308 MiB / 82,429 objects* | 6,724 MiB / 48,524 |
| Upload buffers | 2,031 MiB | 1,295 MiB |
| Texture staging | 379 MiB | 261 MiB |
| Readback buffers | 16 MiB | 16 MiB |
| Command lists | 657 | 657 |
| Driver local usage | 11,927 MiB | 11,083 / 12,081 MiB budget |
| Driver system usage | 5,074 MiB | 4,994 MiB |
| Buffer copies / tile heaps | 3,772 / 4,288 MiB | 3,772 / 4,288 MiB |

\* Byte/count maxima are separate samples, not one simultaneous snapshot.
Texture and upload totals fall materially; memory pressure and tile-heap
retention are real, but this is **not proof of an unreleased-object leak**.
The old short RSS/VMA series likewise cannot settle a long-session leak.
New cumulative buffer create/free counters distinguish churn from live bytes;
the resource log also includes outstanding/finished submissions, in-flight and
retired-object backlogs, oversized-pool reuse/free bytes and held/shown texture
publication. The external sampler now collects PSS/SwapPss, host memory pressure,
global VRAM/GTT and deduplicated process DRM fdinfo where exported. It is prepared
and smoke-checked without a game, not yet a post-transfer memory measurement.

Source-guided decisions for the remaining donor mechanisms:

- **Residency:** EpicCrash05's `residency.rs` controls speculative texture
  admission from **host RAM/commit**, not VRAM residency. It relies on that fork's
  prefetch queue retry and pressure-driven pool trimming. No observed allocation
  refusal/critical available-commit series here justifies delaying additional
  textures during correctness bring-up. Do not transplant its thresholds or
  bypass Boxon's existing texture retry path. Revisit only with correlated
  available-commit/staging/backlog evidence.
- **Texture budgets/placed memory:** already have 50 ms DXGI budget sampling,
  streamed-texture mip caps, texpool shared texture/staging slabs, eviction on
  title-memory invalidation and frame/submission-based retirement. Card buffers
  already reject new placement above 88% of local budget and have an explicit
  total cap. No new xmem/placed layer or blanket texture-quality preset.
- **ASK_QUIET:** Legendary **778f49bef290**, `watch.rs`, explicitly permits a
  CPU write after the first query of a frame to remain invisible to a later
  submission until the next frame. Reject for this correctness-first baseline;
  do not trade fresh one-shot skinning/geometry input for fewer memory queries.
  Boxon's existing ASK_ONCE remains submission-scoped and `ask_once_wrote`
  journals its own mid-submission writes. Donor FPS numbers are not ours.
- **Command allocators/lazy lists:** new HostLists eagerly create their main
  and prelude allocators; reset reuses them, it does not create allocators every
  frame. The B count grows 626→657, unlike a per-frame unbounded list leak.
  No measured allocator-creation hot path supports adding a second lazy-list
  lifecycle now. The confirmed oversized upload/readback allocation hole is
  covered separately above.
- **CARD_STEPS_LEARN:** applies to the donor relay's late-write snapshots.
  Boxon relay mode defaults to 0 and was never enabled in these launches; the
  baseline uses the existing submission refresh/copy-back/fence ownership.
  Do not enable relay or import its learning scheme just to exercise this knob.

### Isolated next-run arms and cache preservation

Ignored local configurations retain the same Proton, prefix, title settings,
input/replay and MangoHud. Baseline explicitly selects RAW_TYPED_LOADS=1,
PUBLISH_SAFE=1 and WRITE_MARKS=1. `.env.boxon-input.marks-off` changes only
WRITE_MARKS to 0 and its cache root; `.env.boxon-input.card1024` changes only
CARD_BUFFERS_MB to 1024. The budget arm shares baseline's identical translation
and PSO namespace: a memory cap does not change shader bytes. It can have no
effect unless actual card-buffer placement is used. B's `(0)` buffer-copy count
is the count of committed Shadow objects, not a direct card-byte counter; it
also has no card-engine activation line. Confirm actual placement rather than
claiming an automatic VRAM saving from the cap.

Baseline/marks-off use new dedicated cache roots so the normal two-namespace
pipeline pruning cannot remove **any existing pre-transfer caches**. Only
declarative `used-pipelines.bin` recipes are revalidated into new namespaces;
no opaque host library/early-pipeline cache is renamed or copied. Native and
Wine keys, target waves/native16/views and WRITE_MARKS/RAW flags must match.

### Offline validation checkpoint

- Native shader library: **268 passed / 6 ignored**, formats **40 / 5 ignored**.
- RAW typed/table tests: **2 passed**; exact integer-format metadata: **1 passed**.
- Drop classification: **1 passed**; oversized pool isolation/bounds/reuse:
  **3 passed**, existing exact oversized fallback **1 passed**.
- Publication completion/retry and latest-slot/dynamic-slot tests: **2 passed**.
- Full Windows diagnostics GPU suite: **287 passed / 14 failed / 5 ignored**.
  A separate clean checkout at pre-transfer **414ef60**, same Proton, produces
  **281 passed / the identical 14 failures / 5 ignored**. No new failure names.
  Failures include old global-state/descriptor-table expectations, Wine atomic
  rename sharing, query/queue timing and guard/write-watch assumptions. Do not
  call this a clean full-suite pass or weaken these tests to make it one.
- Release/diagnostics builds and final variant preparation are still running
  at this checkpoint; a game launch is not yet an allowed next action.

## Fresh Brayan translator batch 26

User follow-up pins BrayanOfficiel/VIctory-linux **9bd3565d2eaf**, file
`scripts/bases/victory-corgi/26-translator-batch.patch` (GPL-3.0-or-later), SHA256
`712105e1b8e516eac40dafe0177ad34481a5163cbe196eebfdfcea6a81294afb`.
Audit against Boxon `6a9c514`/`4d35c9f`, not a blind patch application:

| Hunk | Boxon decision |
|---|---|
| Signed scalar SCC | Missing: add signed overflow for `s_add_i32`, `s_addk_i32`, `s_sub_i32`; preserve unsigned carry/borrow. Regression consumes SCC and checks arithmetic results against Rust overflowing operations. |
| DS permute wave classification | Missing: `ds_permute_b32`/`ds_bpermute_b32` operate independently in 32-lane halves on RDNA2. Classify as half-local without changing the existing force-wave64 default or unrelated whole-wave operations. |
| DS bpermute | Missing: mask addresses to 5 bits within the current half; ballot EXEC/participating sources and avoid undefined DXIL reads from inactive lanes. |
| DS scatter | Missing entirely: implement `ds_permute_b32`, highest active sender wins each destination within its own half, zero when no sender. No LDS allocation or new barrier subsystem. |
| DS swizzle | Compute active-source check missing; adapt ballot/zero path but retain Boxon's separate pixel/mesh quad and console-flow paths. |
| Div-fixup | Missing priority: operand zero/infinity rules precede a NaN quotient; input numerator/denominator NaNs and invalid zero/zero or inf/inf retain their higher priority. |
| Wide scalar raw loads | No matching wide-load optimization in Boxon: `view_dwords` already emits scalar loads with mask 1 per requested dword. Donor `count > 1` guard has no applicable path to fix here. |
| Packed signature interpolation | Partial equivalent completed: extend Boxon's existing pass to integer/front-face forcing and non-pixel outputs. No second normalizer. New regression fails before (smooth used float next to an integer), passes after. |
| Image resinfo | Fix non-cube unused extents from 1 to zero. Preserve Boxon's newer explicit **cube face count 6**, not donor's old fallback 1; preserve UAV level count 1 and MSAA mip handling. GPU regression fails before with `[3,2,1,1]`, passes after with `[3,2,0,1]`. |

The adapted `batch_tests` fixtures use Boxon's emitter/target API and existing
Proton GPU harness, not donor-only exchange/flow helpers. Before the fix, native
tests reproduce missing signed SCC and rejected split-host permutes; GPU tests
reproduce `NaN q / finite denominator / zero numerator → infinity` instead of
zero. Standalone synthetic tests must run with `VICTORY_WRITE_MARKS=0` (their
existing default): their mini-root bindings do not provide the runtime's write
bitmap. An initial invocation inherited the production `WRITE_MARKS=1` profile
and caused a GPUVM fault; the corrected harness invocation reproduces the
semantic failures without that binding fault. This is not evidence about the
in-game WRITE_MARKS comparison, which remains a separately prepared arm.

Implementation and adapted regressions are committed/pushed as **50561d9**.
Final native library suite: **273 passed / 6 ignored**. Windows/Proton batch
filter: **9 passed** (including actual hardware wave32 and wave64 gather/scatter,
partial groups, divergent EXEC, collisions and repeated scatter); 2D resinfo
**1 passed**; both packed-signature tests pass; existing split/console-flow suite
**10 passed**. No faults in the corrected final batch invocation.

The broader `packed_` filter is **15 passed / 1 failed**:
`packed_add_selects_halves_of_inline_constants` returns `823669016` vs `12568`.
The same test on the clean **414ef60** baseline fails with the **same exact
inputs/results**; no unrelated f16 change or weakened expectation was added.

The prior batch's release/diagnostics builds completed. Its now-obsolete offline
preparation was stopped before replacing binaries, with caches/logs retained;
it cannot validate the new translator namespace. The ignored profiles now use
a fresh batch-26 root to preserve even the earlier preparation's caches.
Native release, Windows release and diagnostics rebuilds have now succeeded
for 50561d9. That preparation was subsequently superseded by the fresh review
below and stopped, preserving all artifacts, rather than continuing redundant
archive scans while the final source-based identity changes. The no-game gate
remains closed until the refreshed preparation results have been checked.

## Fresh ABI, storage and execution review

### ResourceDesc1 (1398977)

Adapt weaselrock/Victory-RDNA3-LINUX **ddbe09896aa0**, `resource.rs`
(GPL-3.0-or-later). The Xbox-facing device method at slot **0x360** accepts an
array of the newer descriptor. Boxon nested the **56-byte** `ResourceDesc`, then
appended the 12-byte feedback region: **72-byte** stride, region at 56. The flat
field order in the donor and public
[D3D12_RESOURCE_DESC1 SDK definition](https://learn.microsoft.com/en-us/windows/win32/api/d3d12/ns-d3d12-d3d12_resource_desc1)
has flags at **48**, region at **52**, total **64**. The first feedback word
occupies the old descriptor's tail padding; nesting is not ABI-equivalent.

The corrected flat structure has compile-time size/offset checks and converts
fields to the original descriptor by value while iterating, without a temporary
allocation. Original `ResourceDesc` stays 56 bytes; placement/alignment policy
does not change. The regression independently encodes **three 64-byte external
records**, verifies SDK offsets on Windows, and checks total/per-resource sizes,
alignments, offsets and returned output pointer. **11 Windows resource tests
pass.** Native GPU unit-test compilation is blocked by the pre-existing ungated
Windows host calls/signature mismatches in list/queue tests; this is not reported
as a native test pass. No live corruption or FPS gain is inferred from this fix.

### DirectStorage Close: semantics confirmed before change (df05b57)

The public **Xbox Series**, not desktop-only, contract is explicit:
[IDStorageQueueX::Close](https://learn.microsoft.com/en-us/gaming/gdk/docs/reference/system/dstorage/interfaces/idstoragequeuex/methods/idstoragequeuex_close)
"blocks until all enqueued requests either complete or fail" (`dstorage_xs.h`).
After it returns no more requests complete. Existing Boxon cleared unsubmitted,
held and submitted-not-started requests/statuses and waited only for running
reads. This contradicts the confirmed contract, not merely a donor preference.

Adapt ddbe09896aa0 to Boxon's extra held-command and waiter-count paths: reject
new work, submit both deferred queues, wake workers and wait for every earlier
read/status to finish. Preserve counted file/status ownership and condvar waiter
accounting. A deterministic regression has **two held and two unsubmitted
commands** at Close; before the fix status 1 remains E_PENDING, afterwards all
earlier data/statuses complete and post-Close work stays rejected. Two old tests
were corrected to distinguish draining earlier work from rejecting later work.
Full Windows HLE suite: **150 passed / 1 ignored**.

Old game logs have no Close queue counts, so whether this occurred in the
observed scene remains unknown. New nonempty-Close lines report unsubmitted,
held, submitted, status and running counts for the next bounded observation.
No claim that this explains the current geometry or memory pressure.

### Actual wave execution, no empty zip (ed5ee0d)

The review correctly found that returning an empty Vec for an unsupported width
could vacuously satisfy `zip`. Unsupported widths are now explicitly excluded
before scheduling, at least one supported width is required, and every scheduled
batch checks exact input/readback cardinality and output dword count. `--nocapture`
records supported widths and completed dispatch counts. On this RX 6700 XT:

- **wave32: 24 gather + 12 scatter = 36 actual GPU dispatches**;
- **wave64: 24 gather + 12 scatter = 36 actual GPU dispatches**;
- **29** additional scalar/fixup/swizzle dispatches; **9 batch tests pass**;
- native shader library: **273 passed / 6 ignored**.

This test-only edit still changes the repository's source-based shader identity;
use matching rebuilt native/Wine preparation, not renamed opaque caches.

### Tile occupancy, not total VRAM (360a23d)

Source audit: sparse tiles are uniform **64 KiB**, allocated independently from
**32 MiB** heaps. Free eligible tiles are reused before growing heaps. Heaps in
`TILES.heaps` are retained for the pool's lifetime, so committed capacity is a
high-water mark, not live occupancy. Since mappings may use arbitrary individual
tiles, this is not a contiguous-range allocator's external-fragmentation problem.
Partially occupied and fully idle retained heaps still matter for residency.

New nonblocking diagnostics separately report assigned slots, reusable returns,
fence-deferred returns, never-used head capacity, committed slots, fully idle
heaps and heaps with <=25% assigned capacity. Assigned includes tiles still held
by retirement outside the pool; deferred slots are not called releasable just
because their assigned count is zero. The decomposition regression and existing
unmap-fence reuse regression both pass. Allocation/reuse/release policy remains
unchanged. Actual post-transfer occupancy distributions need the later game log;
the previously collected VRAM figures do **not** establish a monotonic leak.

### WRITE_MARKS evidence and original RT boundary

EpicCrash05 **b4ae3a77a9cc** narrows its darker image to conditional atomic OR
after reading the same bitmap. Boxon's `lower/marks.rs::emit_load_or_atomic_or`
has that load → needs-bit comparison → conditional atomic pattern in both the
coalesced and divergent paths. This establishes a relevant hypothesis, **not**
the defect on this driver/title scene. Continue baseline vs WRITE_MARKS=0 using
their matching isolated namespaces; compare geometry/light, copy-back and frame
time. Only if that confirms a local defect consider keyed emission-only bisects
(`none`/`load`/`select`). No donor emitter/bisect switches were imported now.

The spilled-root/BVH all-or-none readiness donor package remains separate future
original-RT work, conditional on a stable non-RT baseline. The current scene has
not met that condition; the 35 unsupported translations are still explicit.
All fresh source changes are committed/pushed. Native release, Windows release
and diagnostics builds now pass for code through 360a23d; the separate review
cache roots have now completed preparation, with the checks below.

## Final post-review offline gate: verified

| Arm | Shader/PSO namespace | Native translations | Recipe revalidation |
|---|---|---|---|
| Baseline (WRITE_MARKS=1) | `d31e24d39693c6e1` | 25,735 successful; 0 hits / 25,735 misses | 2,265 all matched; 2,042 built / 188 loaded; **0 missing shaders**, 35 unsupported |
| WRITE_MARKS=0 | `261fa3ce7c86b0a8` | 25,735 successful; 0 hits / 25,735 misses | Same 2,265 matched; 2,042 built / 188 loaded; **0 missing shaders**, 35 unsupported |
| CARD_BUFFERS_MB=1024 | baseline key, unchanged | shares baseline | shares baseline |

Both full scans retain the known **250 unsupported programs** (198 standalone
stage combinations and 52 SGPR-address builder programs). Neither batch exit 0
nor warm completion is a claim of original-RT support or a completely prepared
world. All **2,577 referenced container hashes** were found. Runtime recipe
translation used **2,542 cached shaders / 0 misses** in each namespace; the
remaining 35 are the explicit unsupported translations.

Full target parity is checked, not only the short build key: native and Wine
settings plus the actual `victory-gpu` host in warm agree on **32–64 lanes,
2,294,784 view slots, 2,048 samplers, native16=true**. The standalone shader-test
host used by CLI `translate --pipelines` intentionally has no indexed heaps or
native16 and is not a substitute for the runtime capability line. Empty-input
diagnostics checks use explicit matching settings; no opaque entries are copied.
Release/native/diagnostics binary SHA manifests all validate; `config` passes.

The source-transfer/offline gate is now satisfied. Next is an externally bounded
**300 s** baseline with the existing window-only capture, input recording and
profiler, followed separately by marks-off if baseline permits. Prefix, saves,
settings and MangoHud are unchanged. This gate completion is not yet an in-game
correctness, control, WRITE_MARKS, occupancy or FPS result.

## Post-transfer baseline: memory pressure and CPU attribution

The 300 s diagnostic baseline (`review-baseline-20261130-015813`, source
`9c59768`, exit **124**) preserved the actual RX 6700 XT target and existing
input/window-only recorder. It reached a moving but still defective cutscene,
not a correctly rendered controllable world. The input record contains manual
Enter at **18.565 s** (and later 147.639 s); startup was **not** unattended.

55 resource samples and 58 OS/DRM samples distinguish several costs:

| Surface | Observed peak → final sample | Interpretation |
|---|---|---|
| Process PSS | 9,929.9 → 9,382.2 MiB | Falls late; not proof of monotonic leakage |
| Process swap | peak 0.621 MiB | No evidence of process swap thrashing |
| Host texture accounting | 9,388 → 6,667 MiB | Significant resources are actually released |
| Upload accounting | 2,352 → 1,622 MiB | Retention/churn is not exclusively growth |
| Driver local usage | 11,956 → 11,339 MiB | Real pressure on a 12 GB device |
| Driver system usage | 5,452 → 5,170 MiB | Separate from process PSS; do not add overlapping mapped memory |
| Tile heaps | 3,840 → 3,840 MiB | Primarily assigned copies, not empty-heap retention |
| Retirement records | 2,358,084 → 907,360 | Very large transient backlog, demonstrably also drains |

Final tile occupancy is **60,931 / 61,440 assigned 64 KiB slots**, zero reusable,
zero deferred, 509 unused, **zero idle heaps**, one heap at <=25% assignment.
Trimming empty heaps would not recover the main observed footprint. GPU
submission completion normally trails by at most one and reported in-flight
queue does not grow. No nonempty DirectStorage Close drain was observed; do not
infer actual pending-close behavior or a memory win from the offline regression.

The late CPU capture contains **13,499 samples, zero lost**, about 28 s before
the external bound interrupted its planned 35 s interval. Wine thread shares:
title-main **45.62%**, pipeline worker **10.68%**, wineserver **2.14%**. A
GUID-matched external runtime PDB (local/global procedure records, not only
public symbols) attributes **1,096 / 13,499 = 8.12%** of all CPU samples to
`shadow::merge_gpu_writes_mut_avx2`; safe AVX2 copy contributes 3.34%. Windows
unwinding is incomplete and some DLL/JIT addresses remain unresolved, so this
is self CPU attribution, not an inclusive callgraph or a GPU utilization claim.
Typical later frame intervals still cost hundreds of ms, with CPU prep/copy-back
and intermittent compute-pipeline waits; one final interval spends **1,232 ms/f**
waiting for compute pipelines. Memory pressure is not established as the sole
cause of low FPS. The 35 SGPR-address translation failures still drop producer work.

The separate marks-off arm (`review-marks-off-20261130-020457`) saved video,
input, memory series and CPU data, but the launch script was edited while Bash
was blocked in the game command. On return it re-parsed a shifted file offset,
ran a command fragment and truncated its runtime log. **Exit 127 is harness
failure, not game failure.** Its late profile also lost two event chunks and
overlapped an offline build. Do not use it as a clean FPS/correctness A/B. A
repeat needs immutable launch scripts and serialized build/profile work.

### Overnight execution boundary

The user explicitly requests overnight profiling/prototypes, autonomous startup
Enter, and tested commits/pushes. The same agent resumes every 20 minutes until
**09:00 local (+03)**; no new experiments after 08:45, and a morning stop/report
is scheduled. Each game run stays externally bounded (normally 300 s), with one
run at a time and all private artifacts external. The initial focused-X11 attempt
found the desktop locked and the game window unmapped, so it sent **no** key and
produced no usable scene comparison. The desktop lock remains untouched. The
revised driver reuses existing `VICTORY_KEYS=20:Enter` (one 200 ms per-process
pulse, included in input recording) and `VICTORY_KEYS_FILE`, not desktop key
injection or a new input mechanism. Existing diagnostics `VICTORY_CAPTURE` and
one-shot `want` files capture only the game's presented resource even with an
unmapped desktop window. Revised `night-merge-before-internal-022110` records
Enter at **20.422 s**: internal frame 679 before the pulse is black, frame 2048
after it is the loading illustration. This confirmed unattended loading once,
but follow-up `022642` records the same Enter/A pulse at 20.524 s and still
remains on the actual **ACCOUNT PICKER / PLAYER A** prompt. Its 165 fps, low RAM
and missing Resolve event are **not** a performance win or a merge regression
diagnosis. The profiler correctly refuses to call it a scene sample.

The revised input observer uses a fresh internal frame and the confirmed
account-selection footer (external-only image template; glyph overlap plus
colour difference) before appending **one** Enter to existing `VICTORY_KEYS_FILE`.
Offline checks accept two actual prompt frames and reject black, loading art
and damaged 3D. Actual `night-merge-after-prompt-023342` rejects the15 s black
frame and matches the25 s account footer (glyph IoU1, colour error0), then asks
for one Enter. Input recording has Enter/A at23.900 s and release24.105 s;
the run reaches **Resolve at02:34:47.426+03**. This verifies prompt-aware
unattended title loading, not control/correct rendering. No input-source change,
XTest/focus injection, desktop unlock, continuous spam or intro/movie bypass.

### Profile-led copy-back prototype

`merge_gpu_writes_mut_avx2` already vector-compared each 32-byte block, but a
single changed byte sent the whole block through scalar byte loads/stores.
That is particularly costly for its mapped WC/GPU-upload input. The prototype
keeps the loaded vectors and blends GPU-changed bytes with unchanged title CPU
bytes, updates both shadows, and obtains the **exact** dirty-byte interval from
the resulting equality mask. GPU-wins conflict priority, min-slice bounds,
unaligned operation, scalar fallback and tail behavior remain unchanged. No
write-mark, memory budget, lifetime, sweep or submission policy changes.

The existing 1,152-case scalar-parity matrix passes natively (extracted exact
production functions and unchanged test) and in the Windows GPU test binary
under Proton. Release and diagnostics cross-builds succeed. An ordinary cached
RAM microbenchmark (64 KiB, not mapped WC and not a game result) measured:

| GPU-changed byte stride | Previous merge | Vector blend |
|---|---:|---:|
| 1 | 80.286 us | 6.258 us |
| 7 | 98.955 us | 4.419 us |
| 64 | 43.690 us | 2.428 us |

Serialized before/after observation is now complete: old runtime
`night-merge-before-internal-022110`, vector merge runtime
`night-merge-after-prompt-023342`. Both end at300 s (124), observers/profilers
exit0; same marked namespace/target/settings, no builds during profiling.

| Metric | Old merge | Vector blend |
|---|---:|---:|
| Late30 s CPU samples (99 Hz) | 6,725, zero lost | 6,648, zero lost |
| Merge self CPU samples | 742 (**11.03%**) | 181 (**2.72%**) |
| Last10 interval median copy-back | **28.55 ms/f** | **15.30 ms/f** |
| Last10 interval median copied back | 35.90 MB/f | 36.35 MB/f |
| Last10 interval median frame time | 224.05 ms | 175.60 ms |
| Process PSS peak | 9,819.6 MiB | 9,923.3 MiB |
| Final tile heaps | 3,936 MiB | 3,840 MiB |

This supports the scoped CPU-copy improvement on the actual workload, **not**
a memory-leak fix or a controlled same-scene FPS ratio: startup confirmation
timing, cache history and scene progression differ, and interval medians are
not frame-weighted. Late captures still do not establish a correctly rendered,
controllable world. The invalid165 fps account-menu arm is excluded entirely.

### Next memory measurement: distinguish three missing components

The diagnostic prototype does not change allocation or eviction policy:

- Read the actual `CARD_BYTES` buffer/hash pair, including exact bytes. A zero
  parenthesized committed-shadow count was never a valid card-budget measurement.
- One-shot `wantcensus` in the diagnostics capture folder logs the **existing**
  live texture census without `wantall`'s full render-target dumps/readbacks.
- Nonblocking live/pooled sparse tile snapshot capacities. Existing `snapshots`
  in the memory line is only free large-buffer `POOL`, **not** `TILE_POOL` or
  sparse `before` maps. With write-mark filtering, `copy_back_done` deliberately
  retains those maps after pending writes drain. Thus `snapshots0 MiB` does not
  demonstrate zero snapshot RAM, and neither a fix nor a leak is inferred yet.

First card/census-only builds succeeded and are retained externally. Extended
v2 release/diagnostics builds, configs, exact prepared keys/targets and binary/
PDB SHA checks now pass too. Marked baseline `night-memory-baseline-024511`
completed at300 s (124), observers/profilers0/0 and no concurrent build:

- **55 resource samples**, **52 nonbusy snapshot samples**. Active sparse
  snapshots grow to **891 MiB** and remain there; idle tile-snapshot and large
  snapshot pools stay0. Busy snapshot samples are omitted, not reported as zero.
- PSS observed peak **9811.6 MiB**, last **9003.4 MiB**, process swap0. Texture
  accounting **9366→6553 MiB**, uploads **2268→1381 MiB** peak-to-last. These
  releases and the891 MiB persistent component must not be collapsed into a
  blanket “everything leaks” or “no memory problem” conclusion.
- Final tile heaps **3744 MiB**, **58958/59904 assigned** slots, zero reusable/
  deferred and no idle heap at the final sample. Empty-heap trimming is not the
  main available saving.
- Actual card buffers **0 bytes**, hash tables **0 bytes in all55 samples**;
  default sparse routing is in use and there is no card-engine/placement log.
  The prepared1024 MiB cap would be a **no-op for this workload**, not a memory
  optimization. Its ignored config/cache identity are retained for future use.
- `wantcensus` consumed twice at160/260 s, each logging40 groups plus summary,
  with no target-dump filenames. Target/write-flag texture accounting is stable
  **4178→4179 MiB**. The largest streamed BC1 group (2048²,10 mips) instead falls
  **1075→542 MiB**, while textures of64 KiB each total541→705 MiB. These are live
  wrapper allocation figures, not a second independent DRM-residency total.

The read-only diagnostic increment **1443e77** is runtime-validated and pushed;
allocation, GPU fences, 32-frame retirement and all pools remain unchanged.
No unsafe age-only sweep, forced card placement or default change;
original-RT/xmem packages remain deferred.

### Isolated write-marks comparison: retention buys less copying

`night-memory-marks-off-025627` completed at **300 s (124)**, observer/profiler
**0/0**, using the same v2 diagnostics executable and prepared marks-off
`261fa3ce7c86b0a8` target. No build overlapped profiling; one prompt-matched
process-contained Enter is recorded at23.253 s. Baseline is marked024511:

| Measurement | Marks on | Marks off |
|---|---:|---:|
| Active sparse snapshots, final nonbusy sample | 891 MiB | 4 MiB |
| Free tile-snapshot pool, final nonbusy sample | 0 MiB | 269 MiB |
| Process PSS peak / last | 9811.6 / 9003.4 MiB | 9334.2 / 8637.6 MiB |
| Process swap peak | 0 MiB | 57.6 MiB |
| Cumulative newly copied snapshot bytes | 934.5 MB | 664079 MB |
| Last10 interval median copy-back | 17.9 ms/f | 185.6 ms/f |
| Last10 interval median copy-back volume | 38.25 MB/f | 40.8 MB/f |

The on-arm declares about1.78 TB of overlapping sparse write ranges yet reuses
its retained snapshots. With marks off, `copy_back_done` drains those snapshots;
the next submission re-copies them and copy-back must compare unfiltered ranges.
Its late30 s profile has **22399 samples, zero lost**: `sse2_memmove` **40.98%**
plus `slices_equal_avx2` **28.24%** self CPU. The lower sampled RAM is therefore
not a free memory optimization, nor evidence that891 MiB was a leak. Scene
progression differs substantially, so neither frame medians nor whole-run PSS
differences establish a controlled same-scene performance/memory ratio.

Both300 s runs have recognizable hands-up frames. It would be invalid to call
the earlier, clearer marks-off frame a correctness fix from different phases.
The separately bounded **600 s** marks-off extension `marks-off-phase600-030626`
has now completed (124, helpers0/0), reaching car exterior5157, a white5512 and
a clear **office close-up5677**. The marked5667 overexposed close-up was previously
mislabelled as car interior. Phase/transition/exposure alignment is not yet
proved; next is a marked300 s correctness-only capture burst every10 s from170
to290 s. It retains the v2 executable, prepared baseline identity and all policies;
extra screenshot readback overhead precludes a clean performance comparison.
Keep marks on as the baseline default; no emitter change or `none/load/select`
bisect yet.

The600 s arm has109 resource and84 nonbusy snapshot samples: final active0 /
free278 MiB snapshots but **11241.0→10164.3 MiB PSS** peak-to-last,137.8 MiB
peak process swap, **4832 MiB tileheaps,76868/77312 assigned**, no idle heap.
Final driver local/system usage12018/6371 MiB; target/write textures4178→4177→
4210 MiB over three censuses. New snapshot copying totals1293763.2 MB. Lower
snapshot retention does not prevent later streaming/physical pressure. Its CPU
sample is still at the ordinary late-profile trigger, not at600 s; do not describe
it as an end-of-extended-run profile.

### Marked phase-validation result: gameplay tutorial reached

`night-office-marked-031735` completed300 s (124), helpers0/0. Dense captures
5220–5842 instead show a coherent jail-room view;5404–5459 display **Move around /
Move the camera**. The previous expected office sequence is not the current
starting state. Persistent title progression and cache history invalidate
cross-launch frame-number/time matching. No save/settings file was manually
edited or restored, and input contains only the one startup Enter.

This is stronger than a clear cutscene still, but is **not yet verified control**.
It also prevents attributing persistent corruption to marks emission: marks on
can render this gameplay view coherently. No emission bisect is justified yet.
Next is a baseline300 s, process-contained control probe gated by this observed
tutorial, with finite camera and movement pulses, recorded pad outputs and fresh
game-resource before/after captures. No runtime/shader/lifetime policy changes.

56 resource /52 nonbusy snapshot samples:878 MiB active snapshots, no idle pool;
PSS9984.5→9953.7 MiB peak-to-last, swap0; tileheaps2912 MiB,46160/46592 assigned,
no idle heap; textures9022→7693, upload2964→1040 MiB. These different live-scene
figures are not an optimization result. Denser captures add readback overhead.

### Basic camera and locomotion: verified in the jail room

`night-world-control-032404` completed300 s (124), observer/profiler0/0. The
unchanged v2 marked runtime uses the prepared baseline namespace. Eight fresh
pre-gameplay images are rejected;5579 matches the confirmed movement tutorial
(glyph IoU1, colour error0.67). Existing `VICTORY_KEYS_FILE` receives **eight L
then eight S pulses**, no desktop keys: input recording has slot4 **rx=1** at
218.696–222.917 s, **ly=-1** at224.902–229.139 s, with releases/neutral state.
Game-only5611/5640/5708/5901 show camera rotation and the character turning and
moving away from the window into the room. This verifies **basic scene control**,
not a full gameplay/input-matrix pass, all-scene rendering correctness or playable
performance: late intervals are still4.1–5.1 fps. Earlier cutscene corruption and
35 unsupported recipes are not silently closed by this success.

PSS last/peak10161.5 MiB, swap0; active886 MiB snapshots, free0. Tileheaps3264
MiB with51790/52224 assigned; textures8883→7697/upload2738→1092 MiB. Next is
an isolated **existing `SWEEP_TILES=2`**300 s comparison, same startup and finite
tutorial-gated control schedule. Four existing fence/reinsert/occupancy tests
pass under Proton; config and exact full target/key match the prepared baseline.
It may reclaim only old tiles backed by already-unmapped title memory. Preserve
600-frame eligibility, submission drain, unmap fence and retirement; no mode1,
card-budget or marks changes. Judge eligible tile returns and occupancy separately
from retained heap capacity; do not claim RAM/VRAM savings before measurement.

### Unmapped-only tile sweep: logical returns, not a physical-memory fix

`night-sweep-unmapped-033110` completed300 s (124), helpers0/0. It uses the same
v2 marked executable, tutorial gate and finite control sequence as032404, with
only existing `SWEEP_TILES=2` changed. Captures show coherent gameplay and the
same camera/locomotion response. Four targeted tests and full prepared identity
pass;600-frame age, submission drain, unmap fence and retirement are unchanged.

The sweep logs **12461 cumulative tile returns =778.8125 MiB slot capacity**;
this is not unique resident bytes released to the driver. Sampled assigned slots
fall49603→46834 with2769 reusable; heaps remain3104 MiB, final idle heaps0.
Active snapshots remain885 MiB. PSS9883.0→9854.7 MiB peak-to-last, driver local
12023/system3653 MiB final; copy-back20.3 ms/f / late frame208.4 ms interval
medians. Different live resources/cache history and capture/input overhead prevent
a controlled physical-memory/FPS attribution. Keep sweep2 experimental, not a
default. Never use mode1 or weaken age/fences to improve these figures.

The next narrow R11 prototype targets **retirement metadata**, not earlier GPU
release: coherent-scene backlog is still2.26 million individually boxed records.
`keep_owner_batch` already accumulates displaced owners in two vectors, only to
enqueue every element separately. Retaining those vectors as one tuple through
the existing retirement queue can remove per-owner records/boxes without dropping
any owner early; the guard is captured after collection. Validate ownership and
both existing guards, then compare actual PSS/CPU, not merely fewer containers.

### Descriptor-owner retirement prototype: component saving validated

The prototype retains the two existing `keep_owner_batch` outgoing vectors as
one tuple in the existing retirement queue, instead of allocating a separate
`Box` and queue record for every element. All owners remain held. The unchanged
submission/32-presented-frame predicate is shared with a new ownership/boundary
regression; **1 new +30 existing descriptor tests pass** under Proton. Serialized
release/diagnostics builds, configs, full prepared baseline identity and matching
binary/PDB manifests pass. No shader, input, sweep, resource-eviction or budget change.

`night-retire-batch-034400` completed300 s (124), helpers0/0, preserving prompt-gated
camera/locomotion and coherent room captures. Compared with old032404: retirement
containers peak **2223852→974701**, sampled PSS peak **10161.5→9784.6 MiB**.
However final tileheaps **3264→3008 MiB**, upload **1092→988 MiB**, textures
**7697→7754 MiB** differ; whole-run PSS is not an isolated377 MiB patch saving.
Snapshots remain885 MiB and no GPU-lifetime guard was shortened. Interval frame
medians209.85→202.35 ms are not a controlled FPS result.

An external native counting-allocator component check uses the exact production
Retired layout/guard with **the same2M pointer-sized owners** in both arms:
live requested allocation bytes **83108864→16000176**, about **64 MiB less
metadata**; enqueue allocation calls **2000020→2**. Every owner remains held
until submission completion AND32 frames; all references release afterwards.
This excludes allocator bookkeeping/RSS and is not a whole-game RAM measurement.
The reverse old-v2 run `retire-old-reverse-035154` now completes300 s (124),
helpers0/0, preserving the same tutorial-gated control response. Records return
to **2218085 peak /2201898 last**, versus **974701 /971214** with batching.
PSS is **9930.2 peak /9827.4 last MiB**, versus **9784.6 /9784.6** with batching;
final anon6910.7 versus6880.8 MiB. The initial old arm's much larger PSS is partly
history/workload drift, not a repeatable377 MiB saving. Reverse-old frame201.05
versus new202.35 ms interval medians show **no established FPS improvement**.
The narrow metadata reduction is supported by the component allocator measurement
and repeatable container-count change, with control/lifetimes preserved. No broad
leak or VRAM fix is claimed.

Next, a600 s marks-off check with this same validated new binary (and freshly
rechecked prepared marks-off identity) seeks the **same jail-room tutorial phase**
to finish R12's visual comparison, rather than compare unrelated office/night
frames. Longer observation is solely for slower unfiltered-copy progression;
no extension beyond600 s or emitter bisect without a confirmed local defect.

### Final marks comparison: same gameplay phase, no reproduced emitter defect

`night-marks-off-world600-035844` completed600 s (124), helpers0/0, with the same
79c35db executable and freshly verified prepared marks-off target. It reaches
**the same jail-room tutorial** as marked034400:5456 matches glyph IoU0.9996 /
colour error0.62; recorded finite L/S pulses and5471/5486 show camera/locomotion.
Later6201 shows a coherent guard/room view. Both marks settings render this phase
coherently; no persistent marks-specific geometry/light defect is reproduced.
R12 comparison is complete; do **not** introduce `none/load/select` emitter bisects.

111 resource/74 nonbusy snapshot samples: snapshots last265 active+14 pooled MiB
(last nonbusy sample, not end-of-run atomic state); PSS9169.1 peak→9158.1 last,
swap0; textures9026→7714/upload2310→870 MiB; tileheaps2912 MiB,46255/46592
assigned, no idle heap. Card/hash bytes0 throughout. Snapshot copying totals
1498165.6 MB. Late interval medians copy-back105.55 / prepare178.25 ms/f,
versus marked20.5 /54.45; final interval frame450.7 vs202.35 ms is not a
controlled frame-weighted FPS ratio. Ordinary late CPU profile has19491 samples:
memmove35.73% +slice comparison25.00% self; its190–220 s timing is earlier than
the final600 s view. Keep **marks on**, **sweep off**, budgets unchanged. Reduced
snapshot RAM has a demonstrated high copying cost, not a free baseline win.

### Remaining marked frametime: timestamp attribution next

Marked034400's last10 interval medians include123.85 ms labelled on-GPU in
202.35 ms/frame; the source measures host Execute/wait elapsed time there, not
individual shader execution. Existing `VICTORY_GPU_TIMING` already records GPU
timestamps before noted commands and aggregates them by command/pipeline. Reuse
that diagnostic for one300 s baseline observation after the existing host-clock
test and unchanged full-key/config checks; no new profiler/driver is needed.
It intentionally waits each list and allocates query readbacks/notes, so its
memory/FPS cannot be compared directly with the normal baseline. Keep DRED/STEP,
pipeline skipping, marks-off and sweep out of this diagnostic. Its falsifiable
output is nonzero named command timings in the observed scene, not a speedup.

`night-gpu-timing-041259` now completes300 s (124), helpers0/0; the host-clock
test passes, config/full-key match and tutorial-gated control remains coherent.
50 timing reports; last10 medians: **126.4 ms/frame** timestamp sum, indirect
51.79, dispatch50.27, mesh12.50, draw8.85 ms/frame. Those correspond to about
6425/3871/1056/512 noted commands per frame, not necessarily actual nonzero draws.
The largest named pipeline is vertex25ebc92075b62822/pixel48e74d16cbfa45e3 at
5.62 ms/f; largest compute34fb51b8a0312e82 is3.55 ms/f. No single safe shader
fix or pass skip follows from this distributed cost. Query-mode frame250 ms
cannot be called a regression versus ordinary202 ms without accounting for its
deliberate per-list waits and notes/readbacks.

The baseline really uses **960 MiB sparse L1 VRAM tiles**, unlike zero-byte
CardState (4506 demotions/954 promotions; local11909 of12272 MiB in034400).
One next placement A/B uses existing `VRAM_TILES_MB=0` with the same query mode,
binary, namespace and control schedule. It starts tiles in cached L0 rather than
evicting live data; GPU lifetime and fences do not change. Measure zero L1 usage,
GPU timestamps and VRAM/GTT/CPU-copy cost before considering any default. This
is not the inapplicable CARD_BUFFERS budget experiment or a new allocator.

### L0-only result and overnight handoff

`night-tiles-l0-timing-042018` completed300 s (124), helpers0/0; config/full target
matched and tutorial-gated camera/locomotion stayed coherent. Compared to the
matched query-mode041259 arm: actual L1 tiles **832→0 MiB**, GPU timestamp sum
**126.4→126.1 ms/f**, last PSS **9726.2→9722.1 MiB**. Driver local **11964→11444**
but system **4398→5035 MiB**; reported local budget also differs12272→11967 MiB.
This is not a controlled memory saving or meaningful GPU improvement. Keep normal
tile placement; all overrides were process-local. No lifetime guard changed.

Overnight source results are pushed: **deb2d95** lowers measured copy-back merge
self CPU; **1443e77** distinguishes real card/snapshot memory; **79c35db** removes
per-owner retirement metadata, with31 Windows tests, matched builds/keys and
old/new/reverse control checks. Basic camera/locomotion is verified, but ordinary
gameplay remains around5 fps;35 unsupported recipes and earlier cutscene defects
are not claimed fixed. Marks remain on, sweep off, budgets/driver unchanged.

Further narrow correction is not supported by these distributed command timings.
The overnight stage paused pending an **isolated AMD RDTS/RGP analyzer**, not a
driver package. At that checkpoint no analyzer was installed. Official AMD documentation confirms
RADV's integrated `MESA_VK_TRACE=rgp` capture path can use the existing driver;
normal RDP capture is not supported with RADV. A synthetic capture plus usable
headless/export analysis must pass before collecting another game trace. Nothing
had been downloaded/installed or traced for this step, and the desktop was locked.
Overnight continuation paused rather than inventing more presets or unverifiable
captures; this was not completion of the bring-up goal.

References: [AMD RGP README](https://github.com/GPUOpen-Tools/radeon_gpu_profiler),
[Mesa trace controls](https://docs.mesa3d.org/envvars.html#envvar-MESA_VK_TRACE).

### Morning stop and separately approved RGP stage

At09:25+03 no active game/build/perf/RGP children remained. Both overnight
automations are `done`; neither is recreated. No post-cutoff experiment had started.
The tested source remains **deb2d95 /1443e77 /79c35db**, with evidence/docs pushed
through **f3f45c9**. Prompt-aware Enter is verified in the input record; fixed-delay
Enter is not reliable. Basic tutorial-gated camera/locomotion works in a coherent
room; ordinary gameplay is still about5 fps, with35 unsupported SGPR/root-address
recipes and unresolved broader visual/performance correctness. SIMD lowers merge
self CPU11.03→2.72% and interval copy-back28.55→15.30 ms/f, not proven peak RAM.
Retirement's identical-owner component reduces requested metadata by~64 MiB per2M
owners, not a measured whole-game saving/FPS gain. Marks-off, sweep and L0 negatives
and their non-matched workload/measurement limitations above remain authoritative.

The latest user explicitly authorizes a **new post-cutoff RGP E2E stage** focused
on machine-readable autonomous R&D, including alternative existing RGP/RDF parsers
if official export is insufficient. First official-tool inventory plus synthetic
capture/structured offline analysis, then a bounded existing tutorial-gated game
trace after matching config/cache validation. No Mesa/driver/settings changes,
desktop input/capture or new profiler. Tools, binaries and traces remain external.
ScreenSaver.GetActive returned false at09:27; this agent performed no unlock or
lock change and continues using only process-contained input and game captures.

### R22 headless gate: pinned OpenRGP and AMD cross-validation

Official RDTS2026-10-02-1872 (RGP2.7.1) is unpacked outside the repo with archive
SHA256. No installer/setup/service/root script ran. Its RGP documentation describes
GUI analysis/exports; RDP CLI documents headless **capture**, not offline analysis.
RGP `--help` with bundled offscreen Qt fails (plugin absent); isolated system-Qt
offscreen runs but times out without help. Do not call either a usable analysis API.

User-selected [FireBurn/OpenRGP](https://github.com/FireBurn/OpenRGP) is pinned to
**655a855433e33de5a846ed3f67be1bd3dadff2b3** in external `boxon-rgp/OpenRGP`.
`cmake ... -DOPENRGP_GUI=OFF -DCMAKE_BUILD_TYPE=Release` and `--build ... -j4`
pass. Full `ctest` is **2/3**: RDNA2/RDNA4 decode tests pass; `container_walk`
hardcodes two absent author-local captures, not a decode regression. No upstream
source was changed to mask it. Bundled `radv_rdna2_vkcube.rgp` has **55 traced
waves,4016 instructions,4 dispatch events**. Existing `tools/rtd/rtd_summary.cpp`,
linked externally with official AMD **rocprof-trace-decoder0.1.6**, matches every
wave identity/lifetime/exec/wait/stall, category and instruction time/duration/stall.

Existing Boxon bindless GPU regression passed under Proton with synthetic-only
`WRITE_MARKS=0`, existing RADV `MESA_VK_TRACE=rgp`, instruction timing and
`PER_SUBMIT=1`. Three traces are saved: submit0 has **2 traced waves/34 instructions**,
submit1/2 have zero traced waves (tiny work missed selected CU/SIMD), not missing
GPU work. AMD0.1.6 exactly matches all three. Native quality fields show **no desync,
unknown tokens or incomplete waves**, all2 SE streams decoded. ASIC metadata is
NAVI22/gfx10.3,2 SE×20 CU×2 SIMD,16 wave slots/SIMD,12 GiB VRAM; wave32/64 and
per-stage register/LDS/scratch metadata are available in embedded PAL notes via
the official bundled LLVM reader. Generic GNU readelf silently yields nulls in
the earlier Python parser; it is not valid resource evidence.

OpenRGP JSON plus CSV waves/insts/occupancy/dispatches/SPM exports and ISA-backed
kernels/cycles work headlessly. Use the **native SqttDecode quality fields**, not
legacy CLI `tokens` counts (different older tokenizer); a thin external API exporter
exposes only existing fields, no new decoder/profiler. Detailed artifacts and
`decoder-cross-validation.json` are under external `boxon-rgp`. Earlier Python
parser `be7a9ba` provides container/loader/PSO/ELF reads but its RDNA3/4 SQTT lane
is not used. AMD source decoder0.2.3 was also built externally, then superseded by
the requested0.1.6 oracle; no ROCm installation or driver change.

Next: one300 s gameplay trace, same validated79c35db executable and baseline
namespace, fresh config/full-key/SHA checks first. Existing observer triggers the
RADV file only after tutorial-gated finite input completes. **Unset PER_SUBMIT**
for gameplay; it captures every submission regardless of trigger. No source fix
or FPS gain is claimed by this tooling checkpoint.

`night-rgp-frame-093848` ended at300 s/124, observer0/profiler1. Fresh baseline
config/full identity (`d31e24d39693c6e1`, lanes32–64/views2294784/samplers2048/
native16=true) and archived binary SHA passed. Enter at33720 ms followed a fresh
account-footer match. Captures remain loading art; no Resolve/tutorial match,
no finite L/S probe, **no trigger and no .rgp**. The CPU profiler correctly refuses
a scene sample. Runtime logs show hundreds of pending pipelines and20–34 s
pipeline waits while translated-shader cache reports hits with0 misses. Profiling
pipeline preparation is not equivalent to ordinary warming. Sampled RSS/PSS last
9348.8/8421.7 MiB, swap0; driver local10559 of11137/system3546 MiB last. These
loading figures cannot be compared to gameplay as a memory or performance gain.

The initial matching warm was safely stopped (verified timeout1114979, targeted
SIGINT, exit130), after finding the actual pinned VKD3D cause in
`device_workarounds.c:467–476`: exact string `MESA_VK_TRACE=rgp` forces DEBUG_UTILS
**and APP_CACHE_ONLY/NO_SERIALIZE_SPIRV/IGNORE_SPIRV**. Warming alone cannot remove
that cross-process cache override. No cache was deleted or manually rewritten.

Synthetic `rgp-list-094733` validates a process-local alternative: Mesa's equivalent
one-element list **`MESA_VK_TRACE=rgp,`**, explicit **`VKD3D_CONFIG=debug_utils`**.
The same bindless test passes, RADV captures3 submits, while actual VKD3D info logs
normal disk-cache load/merge and no exact-string forced override. Native/AMD0.1.6
wave/category/timing comparison passes again. Keep tracing backend/instruction
timing unchanged; this is not a driver/runtime patch. Full offline warm with these
same flags is the next gate, then a bounded tutorial-gated run. Do not call this a
gameplay performance improvement or extrapolate synthetic bottlenecks.

The list-mode matching warm now passes: **2851/2851 recipes matched,2816 loaded,
35 unsupported,0 built/missing shaders/shader misses;3074 shader hits**. Fresh
config/full-key/SHA checks pass again. One300 s `rgp-list-frame` gameplay run is
active; normal bound retained after resolving the cache-policy cause. The new
tiny list-mode synthetic trace has0 sampled instructions (AMD agrees); the earlier
2-wave/34-instruction and55-wave/4016-instruction cross-checks remain the nonzero
timing evidence. External offline workflow smoke checks pass for both sampled and
unsampled captures: valid JSON/CSV,60 exact code-object/PSO/loader hash joins,
and explicit `cycles.available=false` when no sampled/identified kernel exists.

#### Reusable machine-readable interface (external tools only)

Ignored `.env.boxon-rgp` locates the external tooling root and records the tested
process-local flags; it does not edit `.env.boxon-input`. Source it only for an
authorized bounded profiling stage. `analyze-capture.sh CAP OUTPUT_DIR` serially
runs the pinned OpenRGP CLI and thin exports of its existing C++ API, plus the
official bundled LLVM PAL-note reader. No Qt, daemon, ROCm installation or custom
SQTT implementation is required. Both sampled/unsampled smoke directories have
`validation.json`; `decoder-cross-validation.json` records the AMD0.1.6 comparisons.

Outputs: `quality.json` (all-SE/desync/unknown/incomplete/sample gates),
`export.json`, CSV `export.{waves,insts,occupancy,dispatches,spm}`,
`kernels.json` (existing OpenRGP signature/CO/ISA + per-mnemonic counts/cycles/stalls),
`cycles-status.json`, `codeobjects/codeobjects.json` (full per-stage VGPR/SGPR/LDS/
scratch/wave metadata + exact PSO/loader hash joins), `codeobjects/queues.json`,
input SHA256/revisions and `completed.txt`. A partial directory without the footer
is not a successful analysis. Missing instruction samples/ISA identity are explicit
capability limits, never a zero GPU-cost conclusion.

OpenRGP wave-to-ISA matching accepts an80% category walk and first-best candidate;
it is **heuristic**, without uniqueness proof. Semantic labels such as matmul/norm
are generic pattern guesses, not GTA pass names. Keep exact CO/PSO/loader links,
heuristic ISA signatures and unidentified guest hashes separate. Wave cycles and
summed overlapping wave lifetimes are not frame time; occupancy/gaps cover the
observed hardware scope, inferred dispatch boundaries are not exact API events.

#### R22 fresh-process reuse and failed gameplay trigger gates

The new-process repeat warm passes **2874 matched /2839 loaded /35 unsupported,
3094 Boxon DXIL hits /0 misses**. Recipes grew during the preceding game, so this
is not an immutable equal-workload startup timing comparison. Existing VKD3D
`pipeline_library_log` supplies stronger evidence than ID3D12PipelineLibrary load:
**4189 cached SPIR-V stage loads,2541 successful module-identifier creations,
11 COMPILE_REQUIRED fallbacks**. Those identifier paths request
`FAIL_ON_PIPELINE_COMPILE_REQUIRED`; backend reuse is real but not universal.
2552 global pipeline-creation feedback records lack the **application** cache-hit
bit; this does not exclude RADV's internal/disk cache. Their durations total1624.29
ms, median0.315/max645.91 ms, across parallel jobs, NOT total warm wall time.
`time -v` measures the Proton launcher, not the reparented Wine child CPU/RSS.
Machine summary: external `game-gate/repeat-warm-summary.json`.

Mesa26.2.6 `radv_device.c:1277–1280` enables `capture_shader_stats` for RGP;
`radv_pipeline.c:100–105` includes that in `keep_statistic_info`. Thus ordinary
and RGP warm keys can differ even after removing VKD3D's exact-string override.
Preserve other required VKD3D_CONFIG tokens when appending debug_utils. Never
enable VKD3D_SHADER_DUMP_PATH in the main arm: pinned device_workarounds.c:422–427
forces IGNORE_SPIRV for it. Exact label→DXIL→guest indexing remains pending;
existing wave-to-ISA matching is still heuristic, not guest identity.

`rgp-list-frame-095051` reaches coherent room/tutorial but records Enter17863 ms
without an observer request (keys.txt empty). The external observer incorrectly
required its own `sent` flag even to check the tutorial. Removing that dependency
preserves the fresh tutorial/control matcher; a mock regression proves exactly
one probe/trigger with no observer Enter, and actual4915 scores IoU1/error0.10
while loading4379 is rejected. `rgp-fixed-gate-100308` then ends300 s/124,
helpers0/0, binary/HUD integrity passes. Its observer Enter23856 ms is recorded,
but **all13 fresh tutorial checks refuse**, no probe actions/trigger/.rgp. Images
show room progression; input also has other keys not requested by the observer.
Do not label that autonomous control, a GPU trace, or a measured FPS improvement.
No blind repeat or weakened tutorial threshold follows. The user's next instruction
prioritizes the isolated Mesa correctness baseline below; R22 is not complete.

### R23 isolated Mesa/RADV correctness baseline (in progress)

Latest user approval allows Mesa sources/builds/artifacts under ignored
`.artifacts/`, never a system Mesa installation. `tools/mesa/build-radv.sh` builds
**matching26.3.1 stock and26.3.1-boxon-nir-image-mm** with identical RADV-only,
Release, x11, no LLVM/OpenGL options, `-j4`. Both builds and prefix-local installs
pass; archive SHA256 is verified and the P0 patch is byte-for-byte AnyXboxX
`4309c955035f632239b30ceaa66a2a2d064bcd77` (PR409). P1's26.3.1 stock control is
therefore also available, without a patch-versus-version confound in the pair.
System26.2.6 remains a separate historical RGP control, not one of that pair.
Both new drivers load on RX6700XT via explicit VK_DRIVER_FILES and advertise
VK_EXT_descriptor_heap. Build options, driver/input hashes, completion footers,
logs and local-only dependencies are under `.artifacts/mesa`.

Actual pinned VKD3D logs already prove **descriptor_heap enabled (64/16 size)**.
There is another version-sensitive path: device_workarounds.c:879–884 forces
legacy memory model for coherent images on RADV **before26.3.1**. It is active on
the system26.2.6; the26.3.1 pair removes that fallback equally. Do not infer P0's
effect by comparing different Mesa versions or shader-cache policies alone.

Next: adapted donor cross-wave texel-buffer reproduction plus a storage-image
case,1024 threads/16 wave64 waves, odd9-wave reader distance,8 rounds×20 dispatches;
typed and RAW_TYPED_LOADS arms remain separate. Both must actually execute on
hardware with validated output sizes; no unavailable-host vacuous pass. Also run
the existing bindless/typed-raw GPU regressions with separate driver/VKD3D caches.
These are synthetic-only test changes; the archived79c35db gameplay executable is
unchanged. Shader-source fingerprinting includes test files, so any **newly built
runtime** will need fresh matching translation/preparation; do not silently reuse
the old namespace for a new binary. RAW_TYPED_LOADS stays enabled for gameplay.

No lazy-L2/aliasing/xmem/udmabuf patch is in this driver. Lazy-L2 remains separate:
the donor only postpones the unknown-resource storage-write L2 flush when
can_skip_buffer_l2_flushes allows it, retains explicit image flushes, requests WB
for non-L2 destination consumers (including indirect/host/transfer), and drains
pending WB at command-buffer end. Navi22 eligibility depends on the measured
tcc_rb_non_coherent field, not merely GFX10.3. Queue/secondary-buffer/readback
correctness and actual RGP writeback cost are unvalidated; do not enable it here.

#### P0 hardware result and baseline adoption

Final `coherence-sentinel-results.json` (not the earlier exploratory build) proves
all1024 lanes finished8 rounds in each of20 dispatches, per case. Each lane writes
a nonzero completion marker into a separate output half; readback lengths, markers
and stale-count bounds are checked. Missing hardware is an error, not a skip.

| Same test executable / RX6700XT | Stock26.3.1 stale /163840 | Patched26.3.1 stale /163840 |
|---|---:|---:|
| Typed R16_UINT texel-buffer | 68608 | **0** |
| Same program, RAW_TYPED_LOADS enabled | 67584 | **0** |
| Storage-image cross-wave case | 0 | **0** |

Stock exits101 with exactly the two texel-buffer failures; patched has **3/3
passing**. Initial pre-sentinel counts were69632/70656; scheduling-dependent counts
are not deterministic or performance metrics. Existing bindless **1/1** and d16
typed/raw **2/2** pass on each driver. Native shader suite **273 passed,6 ignored**;
the Windows shader test binary cross-build passes. Test commands/logs/binaries and
SHA manifests are in `.artifacts/mesa/tests`; synthetic-only WRITE_MARKS=0 preserves
the existing test binding ABI, not a gameplay change. This reproduces a real
coherence failure missed by the small existing d16 test; it does not prove every
image format or in-game mouth deformation is fixed. RAW_TYPED_LOADS remains on.

The ignored default input profile now chooses **26.3.1-boxon-nir-image-mm** via
VK_DRIVER_FILES (and matching VK_ICD_FILENAMES), with separate external Mesa,
VKD3D and Boxon cache roots. `.env.boxon-mesa` selects the retained stock/patched
arms; `.env.boxon-input.system-radv` preserves the old profile. Explicitly unset
inherited VK_DRIVER_FILES/VK_ICD_FILENAMES when selecting the system control.
System driver SHA is unchanged. The marks-off experiment points to a new,
**unprepared** PSO namespace rather than invalidating its historical cache.
Only declarative used-pipelines.bin is copied for preparation; no old opaque
driver, shader or pipeline blobs are moved/renamed between namespaces.
The archived79c35db game binary/PDB/SHA stays fixed; new tests do not rebuild it.
Matching ordinary/RGP/new-process-repeat warm is running before a patched game.
No gameplay FPS or RGP hardware gain is claimed by this adoption checkpoint.

Patched offline preparation has now completed: all**2877 recipes matched**,35
known unsupported,0 missing shaders. Fresh namespace ordinary warm builds2554 /
loads288 host PSOs and translates3096 needed DXIL entries. Matching RGP warm then
builds0 /loads2842 with**3096 DXIL hits,0 misses**, and a new-process repeat gives
the same counts. Repeat VKD3D feedback:4193 cached SPIR-V stage loads,2544 successful
module-identifier creations,10 compile-required fallbacks;2554 feedback durations
sum822.19 ms, median0.271/max1.681 ms. No application-cache-hit bit is set; internal
driver caching and parallel duration/wall-time limits still apply. This is warm
of recorded recipes, not all possible future pipelines or zero backend compilation.

New-driver synthetic `synthetic-patched-103241` bindless check passes and saves3
RGP traces. Every SE decodes without desync/unknown/incomplete waves; native/AMD0.1.6
agree exactly, but all3 tiny captures have**zero instruction samples**. This proves
capture/backend/container compatibility, not a new nonzero timing cross-check or
zero GPU work. Prior sampled55-wave/4016-instruction validation remains separate.
One300 s patched gameplay attempt is active after fresh config/full-target/binary
and driver SHA checks. Keep timing1/128 MiB per SE and `rgp,`+debug_utils, no
PER_SUBMIT/shader dump/GPU_TIMING/DRED/STEP. An exact alternate cellmate-tutorial
template supplements the movement prompt (2 positives,5 menu/loading/cutscene
negatives pass with unchanged thresholds); only a fresh match and the existing
finite process-contained control probe may touch the trigger. No trace is assumed.

`night-rgp-patched-frame-103301` has now completed300 s/124, helpers0/0,
binary/driver/HUD/template integrity all pass. Observer Enter23706 ms is recorded.
Fresh **movement** tutorial6051 matches IoU1/error1.08;16 L/S pulses at~219–229 s
are recorded and6088/6119 show coherent camera/room response. Trigger at10:36:54
produces **diag.exe frame6124 RGP,687084388 bytes**, retained outside the repo.
The alternate cellmate template was not needed for this successful control gate.
This is the first confirmed gameplay hardware capture, not yet a validated decode.

Native OpenRGP quality export (16 GiB virtual-memory bound) **times out after180 s
with no JSON/stderr**. Container-only `info` succeeds:2 SE/528895712 bytes SQTT,
2005 code objects/loader/PSO records,394 queue events and14 derived-SPM counters.
A separate25 s CPU diagnosis has72.53% self in decode_sqtt, already6.84 GiB RSS;
container reading is not the blocker. Official AMD0.1.6 via the existing donor
adapter completes in**9.60 s,1.34 GiB RSS**,112238 traced waves/124645705
instructions. It reports3 INFO records and unidentified PCs: expose/check the
codes per SE before claiming quality or interpreting instruction percentages.
The full native multi-export/ISA walk is not an appropriate next step at this
trace size. Keep OpenRGP for container/SPM, official AMD adapter for streaming
decode and existing LLVM PAL reader for metadata; no replacement SQTT code.

Latest last10 interval medians: frame160.15 ms,prepare61.3,copy-back22.55 ms at55 MB;
RSS10215.5/PSS9082.2 MiB last, PSS9832.8 peak. Process swap reaches~405 MiB,
unlike earlier zero-swap controls; whole-machine pressure/scene progression and
capture overhead prevent a driver FPS-ratio claim. Basic control/correctness in
this room is verified, not universal rendering correctness or playable performance.

#### P2/P3 applicability decisions (no transfer)

Actual RADV device info: **Navi22,12 TCC blocks,8 RB,tcc_rb_non_coherent=1**.
The exact xmem `cd811c1b5ce8` lazy-L2 guard requires GFX9 or GFX10+ with
`!tcc_rb_non_coherent`; it is therefore **false here**. Importing those two diff
sections would be a no-op on this card. Do not remove the guard to manufacture
an experiment; there is no RGP writeback-cost evidence yet. No lazy-L2 code or
option is enabled in the new baseline, and no indirect/queue/readback correctness
claim is inferred from a dormant path.

P3 donor anoyarou/rx9070xt-wine pinned at
`8ca47229ef9aad7f1d333f7c5dffff3a2a8ff785` has three coupled Wine/VKD3D patches:
sealable section memfds, host external_memory_dma_buf enablement, udmabuf section
import plus OpenExistingHeapFromFileMapping importing the section rather than a
temporary userptr view. This preserves existing section backing and requires
matching handle/size/seal/lifetime semantics in Wine and VKD3D; having /dev/udmabuf
alone is not verification. Boxon's optional port_placed instead maps a new L0
allocation over a title reservation using map_memory_placed; it does not import
an existing arbitrary section. Xmem's custom RADV alias pNext/GPU mirror arena is
a third, non-equivalent ABI. P0 requires none of them; no shim, Wine, VKD3D or
placed-memory mode changed. Keep this future memory-backend lead separate.
