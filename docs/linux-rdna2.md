# Linux/RDNA2 compatibility and preparation

Boxon remains the runtime. Local machine paths belong in ignored configuration;
game data, translated shaders, crash dumps and runtime DLLs stay outside the
repository. **No new game launch is authorized by these preparation commands.**

## Quick Boot (startup movies only)

Adapted from [KLBF Lab v26.11.17 movies.rs](https://github.com/PastiiJay/klbf-lab/blob/v26.11.17/crates/victory-loader/src/movies.rs)
at `1483910f9b6ca32d2f28b86cb0db622089dcc188` (GPL-3.0-or-later), using the
existing `WithTitleDlls` import seam and Bink's own `BinkGoto` before next decode.
No asset is removed/modified and audio, decode, async and pause remain with Bink.

```sh
# Opt-in, exact paths in the observed startup order; semicolon-separated.
# Set this only after an approved observation has confirmed those paths.
export VICTORY_SKIP_INTRO=end
export VICTORY_INTRO_MOVIES="$CONFIRMED_STARTUP_PATHS"
```

- Default is **off**. Empty/invalid/duplicate/wildcard lists and unknown modes
  skip nothing. Only `end` is supported; the donor's session-wide `open` and
  `fast` behaviors are deliberately not exposed (KLBF issue #141).
- Matching is whole-path, ASCII-case-insensitive, with slash normalization,
  **not** a basename, substring, extension or “first N movies” heuristic.
- Each listed movie can seek once. Any other/unreadable movie open permanently
  cancels startup skipping and clears armed handles. After the list is consumed,
  no later open can arm a handle, even if a startup movie is replayed from menus.
  Close removes the handle before Bink can reuse its address. There is no claim
  that an arbitrary Present/frame count proves that the menu has appeared.
- Unlisted story movies keep their original open/next/close behavior. This
  avoids the donor's story-cutscene regression without inventing a title hook.
- `VICTORY_MOVIE_LOG=1` logs Bink opens (including unrecognized/opaque names)
  while leaving playback normal when skip is off. Logs may contain local paths;
  keep them external. No confirmed startup path list is available from previous
  runs, so the prepared local environment does **not** enable skipping by default.
  The next approved run can observe opens to confirm a list; until then a real
  startup-time improvement from this feature is unverified.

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

Further stack/prewarm/lighting decisions are recorded here as checks complete.
