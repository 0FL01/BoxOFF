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

Further stack/prewarm/donor decisions are recorded here as checks complete.
