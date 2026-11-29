# Linux/RDNA2 compatibility and preparation

Boxon remains the runtime. Local machine paths belong in ignored configuration;
game data, translated shaders, crash dumps and runtime DLLs stay outside the
repository. **No new game launch is authorized by these preparation commands.**

## Quick Boot (only the startup Rockstar logo)

Adapted from [KLBF Lab v26.11.17 movies.rs](https://github.com/PastiiJay/klbf-lab/blob/v26.11.17/crates/victory-loader/src/movies.rs)
at `1483910f9b6ca32d2f28b86cb0db622089dcc188` (GPL-3.0-or-later), using the
existing `WithTitleDlls` import seam and Bink's own `BinkGoto` before next decode.
No asset is removed/modified and audio, decode, async and pause remain with Bink.

```sh
# Only the Rockstar logo, not other startup films or story cinematics.
# Set the exact virtual path after confirming it in an approved observation.
export VICTORY_SKIP_INTRO=end
export VICTORY_ROCKSTAR_LOGO="$CONFIRMED_ROCKSTAR_LOGO_PATH"
```

- Default is **off**. Empty/multi-path/wildcard settings and unknown modes
  skip nothing. Only `end` is supported; the donor's session-wide `open` and
  `fast` behaviors are deliberately not exposed (KLBF issue #141).
- Matching is whole-path, ASCII-case-insensitive, with slash normalization,
  **not** a basename, substring, extension or “first N movies” heuristic.
- The one confirmed logo can seek once. Any other/unreadable movie open permanently
  cancels startup skipping and clears armed handles. After the logo is consumed,
  no later open can arm a handle, even if a startup movie is replayed from menus.
  Close removes the handle before Bink can reuse its address. There is no claim
  that an arbitrary Present/frame count proves that the menu has appeared.
- Unlisted story movies keep their original open/next/close behavior. This
  avoids the donor's story-cutscene regression without inventing a title hook.
- `VICTORY_MOVIE_LOG=1` logs Bink opens (including unrecognized/opaque names)
  while leaving playback normal when skip is off. Logs may contain local paths;
  keep them external. Follow-up offline inspection found the dedicated logo
  stinger registered in the local phase-0 mount metadata. Its exact virtual path
  is set **only in the ignored local environment**, with `end` and movie logging;
  it is not embedded in source or copied from the game into this document.
  The next approved run must still verify Bink's actual path spelling and the
  seek. Until then a real startup-time improvement is unverified. An unmatched
  path safely leaves all videos playing normally, including the logo.

Optional Continue/load-save automation uses the existing
[`VICTORY_INPUT_REPLAY` and gating/menu-skip controls](input.md#timing-controller-coexistence-and-replay).
Do not inject blind timers or invent a second key subsystem. A recording made
with intros enabled has different wall-clock timing from one made with skipping;
record/calibrate a separate external replay only after the startup flow is known.

## No-game validation

- `cargo test -p victory-formats`: 40 passed / 5 ignored, including BC7 dictionary
  regressions and other BC layout round trips. Dictionary semantics adapted from
  BrayanOfficiel/VIctory-linux `8a79f3b546ea`, patch 23; comparison-only toggle omitted.
- Loader tests under Proton on the Windows target: 34 passed / 1 ignored. Includes
  exact startup selection, story/unknown/default-off pass-through, one seek then
  normal forwarding, opaque-pointer safety and the existing PE/TLS tests.
- Native `cargo test -p victory-loader`: 9 passed / 3 failed. Existing prepare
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

## Next approved game observation

No game has been started during this work. The stable local prefix, saves,
settings and MangoHud config remain intact; input code/recording is unchanged.
Keep optional skin fill **off** for the first compatibility baseline, then test
it independently on the same captured scene if the world becomes reachable.

After explicit approval only, use an external run directory and bounded launch:

```sh
source .env.boxon-input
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
movie/input/runtime logs with game-only captures/manual observations. Mark an
unreached milestone as unreached, not inferred from Present count. This prepared
baseline has warm caches; any cold/warm comparison must use named separate cache
directories and the same profile/save/scene, not delete the user's caches/saves.

## Final validation and artifacts

Pinned Rust 1.98.1 / cargo-xwin 0.24.2; both Windows runtime profiles built:

- `target/x86_64-pc-windows-msvc/release/victory.exe`
- `target/x86_64-pc-windows-msvc/diag/victory.exe` (diagnostics feature)

Both pass `config` under the prepared prefix. The final Windows HLE suite passes
149 / 0 failed / 1 physical-controller test ignored; loader 34 / 0 failed / 1
benchmark ignored; affected ambient GPU checks 7 / 0 failed, plus list-reset
regression 1 / 0 failed. The targeted raw-container CLI regression also passes
natively. Mesh draw and wave32/wave64 pipeline creation checks pass on RADV.

Native full HLE still has the two previously reproduced kernel/path failures
(64 pass / 2 fail); native full loader has the three existing ELF-as-PE test
assumptions (9 pass / 3 fail). These are not hidden as a passing native suite;
the Windows-target suites above cover their supported runtime behavior.
`cargo xtask policy` still reports the same three unchanged baseline violations:
oversized `emit/lower.rs` and the existing placed-layer `.c` / `.json.in` types.
No allowlist was weakened. New standalone modules pass rustfmt; diff whitespace
checks pass. Input implementation/config types were not modified in this series.

Reproduction/build/test logs live under the external session temp root in
`boxon-compat-*.log` and `boxon-compat-recon/`; DLL manifests/backups are in the
external runtime directory named by the local environment. The existing
MangoHud config checksum is unchanged. No screenshots/assets/dumps or vendor
DLLs were added to the repository. Independent subsystem commits are pushed to
origin; **the controllable-world objective is still approval-blocked, not passed**.

## Lighting: fallback is not original RT

Compared BrayanOfficiel/VIctory-linux `16ebc914fa83`, patches 24/27 and
`7591da38a164`, and FiveNine/victory-proton `030b1415980d`.

- **Already present / retained:** Boxon's finite-value guards on radiance,
  room mean, air, diffuse light and reflection output; magenta/blue rejection;
  depth-based local estimate and `CS_RayMiss`-specific reflection replacement.
  The donor's late reflection clamp is not substituted for this more specialized
  miss/screen-space-resolve path. No extra global luminance clamp is enabled.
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
