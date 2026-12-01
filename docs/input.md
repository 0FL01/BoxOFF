# Keyboard and mouse (Linux/Proton)

## Native Vulkan controls

The current [native Vulkan build](goals/2026-11-30-native-vulkan.md) uses the Raw Input
transport and configurable mappings from legacy Boxon `73365cc`, adapted to its
current GameInput ABI. No D3D12 runtime or title action hooks are used.

- WASD moves; mouse moves the camera; LMB/RMB map to fire/aim. **F2** toggles cursor
  capture; **Esc/P** and **Alt-Tab** release it, and a client-area click recaptures
  without firing. **F5** toggles foot/vehicle. **F6** cycles foot, vehicle, menu/phone,
  and map. **F9** remains the renderer capture mark.
- The binding tables and tuning keys below apply. Edit `[controls]` in the file
  selected by `VICTORY_CONFIG` (under Wine use a `Z:\…` path) and restart. With
  `enabled = false` the old WASD/IJKL keyboard fallback is used, with no capture.
  `VICTORY_ONE_PAD=0` preserves the native separate-controller mode and also opts out
  of the virtual keyboard/mouse pad. The default pad merges XInput; the old HID
  and recording/replay paths were not imported.
- **Enter** maps to pad A by default; hold it at the cutscene skip prompt. For the
  first cutscene, `SKIP_HOLD=10 AUTOPRESS=0 tools/play.sh` queues one 10-second hold
  only after three consecutive world draw-count reports. `SKIP_HOLD=0` disables it.
  The gate does not detect the prompt itself and is not proof a cold run observed
  the hold, so use manual Enter if necessary.

The sections following the binding/configuration reference preserve the historical
D3D12 timing, replay, and validation evidence. The old source is in
[legacy-d3d12](https://github.com/0FL01/Boxon/tree/legacy-d3d12).

Boxon translates PC-style controls to the existing GameInput gamepad ABI. It
does **not** inject native RAGE actions or require a physical controller.
Windows/Wine/Proton is the runtime target; native Linux builds run pure tests
and the configuration/inspection tools, not an evdev input backend.

## Controls

Defaults follow GTA V PC actions mapped to Xbox buttons. Actual GTA VI
1.0.2.1 action semantics, camera tuning and capture on KDE Wayland require a
gameplay test; a successful build is not that test. Xbox button prompts remain.

| Input | On foot | Vehicle / aircraft |
|---|---|---|
| WASD | left stick, round diagonal | W/S RT/LT throttle/brake; A/D steer |
| Mouse | right-stick camera / aim | right-stick camera / aim |
| LMB / RMB | RT fire / LT aim | RT / LT (console context-dependent) |
| Shift (either) | A sprint | unbound (rebind as needed) |
| Space | X jump / climb | RB handbrake |
| F | Y enter/exit vehicle | Y exit vehicle |
| E | D-pad right interaction | LS horn |
| R | B reload / melee | B |
| Q / Tab | RB cover / LB weapon wheel | RB / LB radio/weapon wheel |
| Ctrl (either), C | LS crouch / stealth | LS / RS look behind |
| Alt (left) | walk at `walk_speed` | unbound |
| V / H / MMB | View camera / RS / RS | same |
| Arrows | D-pad; Up opens phone | same |
| Enter / Backspace | A confirm / B cancel | same |
| Esc / P | Menu pause, release cursor | same |
| Wheel up/down | D-pad up/down | same |
| IJKL | right-stick keyboard alternative | same |
| Numpad 8/2/4/6 | unbound | left-stick pitch/roll |
| Numpad 7/9 | unbound | LB/RB yaw (console flight layout) |

**Manual contexts, intentionally not inferred from F:**

- **F5:** foot ↔ vehicle. Select vehicle before driving/flying; use F5 again
  when leaving it. F/E interactions do not silently change the layout.
- **F6:** foot → vehicle → menu/phone → map → foot. The selected context is
  logged as `keyboard/mouse context (manual)` and persists across focus changes.
- Menu/phone: WASD/arrows D-pad, LMB/Enter/Space A, RMB/Backspace B, Q/E LB/RB.
  Mouse motion produces D-pad steps with observed release gaps, wheel steps
  also have a release between presses. Use arrows/Enter/Backspace without
  changing contexts if sufficient for a menu.
- Map: WASD/mouse left stick (pan/cursor), LMB/Enter A, RMB/Backspace B,
  wheel up/down RT/LT zoom. Camera inversion does not invert the map pointer.
- While LB is held in foot/vehicle mode, the mouse becomes a radial selector:
  move toward a weapon/radio entry, then release Tab. Direction remains held
  while the mouse stops; it clears on close. No smoothing tail enters the camera.

Bindings target console **outputs**, not native action IDs. Console controls
that share a button remain shared (e.g. reload/melee). Flight, wheel selection
and map zoom may need per-layout rebinding after checking the title's settings.

## Capture and focus

With `mouse_capture = true`, first focus captures automatically. **F2** toggles;
**Esc/P** releases and pauses, **Alt-Tab** releases immediately through the window
hook and is also checked by polling. A client-area click recaptures. The click
and buttons held across capture are swallowed until released, preventing a
recapture shot. The configured `capture_key` replaces F2. With automatic capture
off, F2 or a client-area click still captures.

The backend uses one message-only window with `RIDEV_INPUTSINK` for relative
mouse and keyboard Raw Input. Events are focus-gated; mouse events additionally
require capture. Absolute tablet/RDP motion is ignored. No `SetCursorPos`, pointer
acceleration, `ShowCursor` counter loop, Linux input-device permission or native
Wayland protocol is involved. `ClipCursor` confines to a checked client rectangle;
`WM_SETCURSOR` hides the cursor on the window thread. A failed confinement releases
it. Wine/XWayland versus Wine's Wayland driver behavior must be checked on the
installed Proton and compositor, including Alt-Tab and click recapture.

## Configuration

Copy `victory.example.toml` to ignored `victory.toml`; edit `[controls]` and its
`on_foot`, `vehicle`, `menu`, `map` tables. `VICTORY_CONFIG` selects another file.
Restart to apply changes; hot reload is **not** implemented. There is no second
INI/keybind file or conflicting environment sensitivity override.

```toml
[controls]
mouse_sensitivity = 1.0
mouse_y_scale = 1.0
mouse_invert_y = false
stick_deadzone = 0.13
stick_curve = 1.6129032
mouse_carry = false
capture_key = 'F2'

[controls.on_foot]
Mouse4 = 'B'
C = 'RS'
# Optional donor-style guess on vehicle entry/exit; failed entries can desync:
# F = ['Y', 'ToggleVehicle']

[controls.vehicle]
Num8 = 'LeftDown'
```

Overrides replace only the named key in that context. `''` or `[]` unbinds.
Names are case-insensitive. Unknown keys/outputs/settings, nonfinite/out-of-range
numbers and binding F9 fail validation before the game is read or mapped.

- Keys: A–Z, 0–9, F1–F24, Num0–Num9, MouseLeft/Right/Middle/4/5,
  WheelUp/Down, Enter, Esc, Tab, Backspace/Back, Space, Pause, CapsLock,
  arrows, Insert/Delete/Home/End/PageUp/PageDown, LShift/RShift, LCtrl/RCtrl,
  LAlt/RAlt (Shift/Ctrl/Alt mean left), NumMultiply/Add/Subtract/Decimal/Divide,
  Semicolon/Equals/Comma/Minus/Period/Slash/Grave/LBracket/Backslash/RBracket/Quote.
  These are Win32 virtual keys, not layout-independent scan-code bindings.
- Outputs: A/B/X/Y, LB/RB/LT/RT/LS/RS, Menu/View, DpadUp/Down/Left/Right,
  LeftUp/Down/Left/Right, RightUp/Down/Left/Right, Walk, ToggleVehicle, CycleMode.
- **F9 stays reserved** for vkback capture marks. OS combinations such as
  Alt-Tab and Alt-F4 are not intercepted.
- `enabled = false` restores the keyboard-only fallback and the current native
  XInput behavior, including the original scripted-key mappings.

`victory.exe config` under Proton validates controls without starting input or
the game. In the native profile use Windows/Wine paths for this PE command and
for paths read by the title; for example `Z:\home\you\boxon-native\victory.toml`.
Keep game/cache/save directories outside the source tree.

## Historical timing, controller coexistence and replay

The 8 ms host poll feeds held state and latches buttons/triggers. Raw keyboard
and mouse down edges additionally preserve complete taps between host polls.
Mouse counts accumulate until the title's GameInput current-pad read, then are
divided by the actual time since the preceding read (up to 1 s). Reads within
2 ms reuse the same full sample and do not consume movement or latches twice.
Deadzone and inverse curve are applied radially; zero input is exactly zero.
Default tuning borrows Vertex's 0.13/0.62 reference, **not a measurement of this
installation's game settings**. Set deadzone 0 and curve 1 to disable compensation.

A virtual stick has a maximum turn rate, unlike native mouse look. Saturated
camera flicks are clipped by default for no sliding tail. `mouse_carry = true`
retains at most 100 ms of excess full-stick travel. Map handling uses separate
distance/rate tuning (`map_counts`, reference full speed 0.6 widths/s and deadzone
0.24) and bounded carry. Unclipped linear motion is FPS-normalized; nonlinear
game response, stalls over 1 s and saturation are not claimed FPS-independent.

PC mode exposes a single persistent device at the existing fallback index 4.
It merges the first connected XInput/DualSense pad: buttons OR, triggers max,
per-stick keyboard/mouse versus active physical-stick ownership (drift below
0.2 does not steal it). Connection changes do not replace the virtual identity.
Extra controllers stay hidden in PC mode; disable it for legacy multi-pad use.
Virtual rumble forwards to the selected physical XInput slot, if any. Slow host
polling never blocks a title read: it retains the previous reading until the
source is available, leaving motion queued.

Existing variables continue to work:

```sh
export VICTORY_INPUT_RECORD="$HOME/.local/share/boxon/input/manual.jsonl"
# or:
# export VICTORY_INPUT_REPLAY="$HOME/.local/share/boxon/input/manual.jsonl"
# VICTORY_INPUT_BOOKMARK=b01, VICTORY_INPUT_START_MS/END_MS,
# VICTORY_INPUT_REPLAY_GATE, VICTORY_INPUT_MENU_SKIP, VICTORY_INPUT_LOOP, ...
```

New recordings add JSONL `slot:4` pad records **after** keyboard/mouse processing,
including mouse, triggers, contexts and physical merges. Replay bypasses live
capture/mapping; later binding changes cannot reinterpret a new recording. Old
slot 0–3/keyboard recordings retain the old fallback behavior. F9 bookmarks,
slice/gate/menu-skip/loop/neutral-at-end semantics remain available. Older Boxon
versions ignore slot 4 and cannot reproduce new mouse recordings. The format is
wall-clock state replay, not deterministic simulation or a guarantee that every
short event is observed at a different playback frame rate.

### Unattended startup confirmation

The existing per-process `VICTORY_KEYS='20:Enter'` debugging input sends one
200 ms Enter pulse 20 seconds after the input source starts. It passes through
the same keyboard-to-pad mapping and `VICTORY_INPUT_RECORD` as ordinary input;
it does not send a desktop key or require an unlocked/focused window. Use a
single scoped pulse for a confirmed startup prompt, not repeated story/menu
skipping. This does not alter live keyboard/mouse focus gating.

A fixed delay is not a readiness check: the observed account-selection prompt
can appear after that pulse. For unattended comparisons, confirm the actual
game prompt from a fresh internal capture, then use the on-demand key file
below. A high-FPS account menu is not successful world loading or an FPS win.

`VICTORY_KEYS_FILE` is the existing on-demand equivalent: append a supported
key name such as `Enter` on a new line; each line is consumed once. Linux
absolute paths use the same Wine Z: resolution as input recordings. Do not
combine these with an active replay unless its gate/scripted semantics are
specifically intended.

On a locked Wayland desktop, Xwayland windows can be unmapped even while
`_NET_ACTIVE_WINDOW` still names the title. That stale property is not permission
to inject XTest input, unlock the desktop or fall back to desktop-wide capture.
Use `VICTORY_CAPTURE` game-resource capture instead, with a Windows/Wine
destination outside the repository. In release, create `want` in the capture
folder for one frame, then create `stop` to disarm capture and marker polling for
the rest of the run. For a benchmark, start the measurement after the
`one-shot frame capture disarmed` log line and exclude the overlapping report
interval. Release does not perform periodic captures, black-frame probes or
target dumps. Diagnostics retain their existing capture behavior. None of these
paths capture the desktop or change its lock state.

## Donor decisions / provenance (GPL-3.0-or-later)

- **D1 FiveNine/victory-proton**, `030b1415980d6ebb986152626c4b1cb161ca35e3`
  and `981ccb10f4bb`: Linux baseline PC mappings, manual vehicle/aircraft keys,
  focus/capture/recapture and held-button suppression. Adapted these policies;
  did not import the cursor-warp/45 ms smoothing implementation because relative
  Raw Input and read-time conversion avoid its FPS/pointer-acceleration issues.
- **D2 Marvisak/VIctory PR [#1529](https://github.com/Marvisak/VIctory/pull/1529)**,
  patch `de7241e61fecdaec34cbed7cda7d8462b7b1b1cd` and its slow-frame follow-up:
  adapted output/layout parser, mouse counts/rate, inverse radial curve, short
  press latches, wheel press/release queue, Raw Input sink, stick ownership.
  Moved the seam into Source instead of replacing Hub/ABI and routed resolved
  virtual readings through Boxon's existing recorder.
- **D3 proneonn/Vertex**, `021a6ea720eef0ae5f0127ea61cf0b9269e3f3bf`,
  `gameinput/mouse.rs`: FrameLook's frame-sample/no-tail policy and tuning,
  WheelStick radius 95/deadzone 0.14, MenuStepper thresholds 56/42 and idle
  reset, MapCursor's distance/rate separation and reference tuning. Adapted the
  small algorithms; no global PAD_FRAME clock or separate overlay/menu added.
  `binds.rs`, `menu.rs` and integration comparison were examined; keep one TOML
  configuration authority instead of Vertex's native/legacy key files and UI.
- **D4 ItsMK1/VIctory-MnK-patches**,
  `727b819526d0ece0380228012ce552570584ced3`, both portable patches examined:
  confirmed small GameInput/lifecycle seam; did not import a second cursor-pixel
  sampler/INI configuration or disable XInput.
- **D5 BrayanOfficiel/VIctory-linux**,
  `8b48e1eff3cb1f119cb425afe6ea39230f26292a`, `12-keybinds-conf.patch` examined:
  per-key rebinding/Linux integration reference. No separate keybinds.conf
  parser or polling-file mechanism imported.

### Why automatic RAGE contexts are deferred

Vertex's `keyboard_events.rs` installs a listener/relay on a title keyboard
registry (RVA 0x9ab14c8), reads an action table at 0xab77bd4/0xab77bd8, and hooks
action activation and the title allocator. Menu/map/wheel/vehicle states depend
on live action flags and that relay. Boxon's loader has no such module or shared
input context API. Matching a nominal version number is not verification of
those pointers, object layouts, hooks or thread safety on this executable.
Porting it is a separate version-validated loader/game increment, not a hidden
dependency of basic mouse look. This implementation adds **no game addresses,
native-action writes, loader changes, prompt rewriting or GPU/memory tuning**.

## Local build and approval boundary

Use the pinned toolchain. On this Fedora installation cargo-xwin and Rust's
llvm-tools component provide the cross-build archiver:

```sh
export PATH="$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin:$PATH"
cargo test -p victory-core
cargo test -p victory-hle gameinput
cargo xwin build --release --target x86_64-pc-windows-msvc -p victory
# Optional diagnostic runtime:
cargo xwin build --profile diag --target x86_64-pc-windows-msvc -p victory --features diagnostics
```

The ignored `.env.boxon-input` in the local workspace holds this machine's
Proton/prefix/runtime/title paths, alongside ignored `victory.toml`. The local
Proton 11.0 prefix has already been initialized. Its native-only compiler
override needs a **modern Windows 10+** x64 `d3dcompiler_47.dll` with Shader Model
5.1 support. Initial CLI checks used an SDK 8.1 DLL from the Winetricks recipe;
the approved game run exposed that it cannot compile `vs_5_1`. The local runtime
and prefix now contain the already-installed Microsoft version 10.0.26100.3916,
which passes a synthetic `D3DCompile(vs_5_1)` probe (S_OK versus 0x8876086c with the
old DLL). Both old builtin/SDK DLLs are backed up outside the repository. No DLL
is added to source control. A fresh prefix with `d3dcompiler_47=n` would need the
modern DLL again; normal launches do not recreate this prepared prefix.

The local launch environment pins one persistent `STEAM_COMPAT_DATA_PATH` and
matching `WINEPREFIX`, plus the same external `VICTORY_DATA_DIR` for every build
profile/run. Per-run log/recording directories never replace that profile.
MangoHud is enabled by default through its Vulkan implicit layer (`MANGOHUD=1`)
and reads the existing user `MangoHud.conf` via `MANGOHUD_CONFIGFILE`; the user's
configuration is not copied or edited. In this installation its F3 HUD toggle
and 165 FPS limit therefore also apply to Boxon.

After sourcing the environment, this is safe and starts **no game**:

```sh
source .env.boxon-input
"$BOXON_PROTON" runinprefix "$BOXON_RUNTIME" config
```

**Only after explicit approval**, the prepared game command is:

```sh
source .env.boxon-input
VICTORY_INPUT_RECORD="$BOXON_INPUT_DIR/manual.jsonl" \
  "$BOXON_PROTON" runinprefix "$BOXON_RUNTIME" run "$BOXON_TITLE" --execute --console series-x
```

Do not enable placed-memory/custom-Wine optimization flags on an unrelated
Proton by copying a benchmark environment. The input backend does not change
graphics defaults. This machine's first gameplay check should cover capture,
Alt-Tab, re-entry without firing, slow/fast aim, foot/car/flight contexts,
wheel/map/phone, and record/replay before performance conclusions.

`runinprefix` uses the prepared prefix directly and preserves the console
output/exit status for validation; Proton 11.0's `run` routes through its Steam
shim instead. Do not substitute a game-executing `run ... --execute` for the
safe `config` check before approval.

## No-game validation (2026-11-29)

| Check | Result |
|---|---|
| Pinned Rust 1.98.1; cargo-xwin 0.24.2 | used for both Windows profiles |
| `cargo test -p victory-core` | 13 passed |
| `cargo test -p victory-hle gameinput` | 24 passed (legacy ABI/callbacks/replay plus new controls) |
| Windows HLE test executable, Proton 11.0, `--test-threads=1` | 149 passed, 0 failed, 1 ignored (physical DualSense) |
| `cargo xwin build --release --target x86_64-pc-windows-msvc -p victory` | passed; `target/x86_64-pc-windows-msvc/release/victory.exe` |
| `cargo xwin build --profile diag --target x86_64-pc-windows-msvc -p victory --features diagnostics` | passed; `target/x86_64-pc-windows-msvc/diag/victory.exe` |
| Native `victory config` | local config valid, paths outside repository |
| Windows release **and diag** `victory.exe config` under Proton | both passed; Linux paths resolved through Z: |

The input coverage includes rate normalization at 8–800 ms frame gaps, no double
consumption within a frame, inverse deadzone/curve, inversion/saturation/carry,
short key/trigger presses, capture policy and recapture-click suppression,
reset across focus/capture, wheel release gaps, manual contexts, radial/map/menu
conversion, physical-pad drift/coexistence, persistent virtual identity/history,
slot-4 record/replay, F9 and gating. A hidden-window Windows test also checks
idempotent installation of the shared lifecycle hook. These are synthetic tests;
they do not establish live Raw Input/capture behavior in the running game.

Two unrelated native Linux failures remain in the full `cargo test -p
victory-hle` run: `kernel::tests::title_images_report_their_original_path` and
`title_dlls_and_pseudo_modules_are_found_by_name` (64 pass / 2 fail). Both were
reproduced on an isolated copy of HEAD 885ca1a, without the input changes, after
applying only the two compile prerequisite cfg fixes below. They pass on the
Windows runtime target. No kernel/path implementation was changed for them.

The starting HEAD did not compile the native HLE suite: `is_live_words` called
a Windows-gated `is_live`, and the storage test referenced the Windows-only
files module. The diff removes that method's cfg (no Windows behavior change)
and Windows-gates that drive-mount test (no production behavior change).

`cargo xtask policy` still reports three pre-existing violations in unchanged
files: oversized `crates/victory-shader/src/emit/lower.rs`, plus `.c` and `.json.in`
placed-layer file types absent from its allowlist. Their contents match HEAD;
the new/changed input/config/docs files add no policy violations. These unrelated
policy issues were not “fixed” by weakening the allowlist.

Full no-game logs live outside the repo in the session's `boxon-input-*.log`
files under `$HOME/.cache/opencode-tmp/opencode`. Those checks preceded approval;
the subsequent approved game observations are recorded below.

## Approved live smoke-test (2026-11-29)

The user explicitly approved a first game run, then requested default MangoHud
using the existing configuration and one persistent prefix/profile.

- The first launch rendered first-run menus and reached loading. Runtime logs
  show one virtual gamepad (device 4), keyboard (device 5), Raw Input registration
  and live slot-4 recording, with no physical gamepad required.
- The second launch visibly displayed MangoHud using the existing user config.
  No MangoHud config was rewritten; the installed Vulkan implicit layer provides
  activation without a separate GL preload wrapper.
- The same prefix/data were reused. The next launch skipped the agreement screen
  and reached the loading illustration; Player and SettingsProfileSettings saves
  exist under the stable external title/user data tree. The agent did not accept
  legal terms, create a replacement prefix, clear saves or rotate user profiles.
- An actual Wine/XWayland transport check injected F5 and relative mouse motion:
  Vehicle → Foot transitions appeared in the runtime log; motion appeared in the
  recorded virtual right stick, reverse motion while F2-released did not, and
  motion after F2-recapture appeared again. This is an OS-level synthetic input
  check, **not** proof of camera behavior inside the game world.
- The game stopped before in-world control testing. A diagnostic run localized
  process exit code 3 to `vkCreateGraphicsPipelines: Exception 0xc0000005 in Unix
  call` when creating the first mesh pipeline. That run used the modern compiler;
  upgrading it fixed the separate vs_5_1 dependency problem, not this Vulkan fault.
  The fault also occurred before MangoHud was enabled. No GPU/memory algorithm
  or title executable was patched for these tests.
- The final (fourth) approved run used the matched vkd3d-proton 3.2 DLL pair
  `2576c0b4adfae4a76d4c89d8cf5ec4f5ca795cff` from installed Proton Experimental,
  retaining Proton 11.0 Wine and the same prefix/profile. It passed that mesh
  pipeline crash site and created further 3D pipelines, then exited **5**, not 3:
  a title null write at `+0x23cf683`, called from `+0x2215c35` / `+0x2215eca`.
  Follow-up **offline** inspection matches the existing loader watchdog hook's
  exact fault/caller offsets and byte signatures (`hooks.rs`). This is the title's
  deliberate watchdog termination after no main-thread progress, not evidence of
  a new arbitrary memory-corruption bug. The underlying long stall is unresolved.
  `VICTORY_NO_WATCHDOG=1` already offers a build/byte-checked compatibility hook;
  it was not enabled in those runs. Disarming it will not cure a real deadlock.
- Both original Proton 11 DLLs and the new matched pair were retained externally.
  The interrupted post-run pinned-runtime HLE check did **not** finish and is not
  additional passing evidence. These were the conditions of the first smoke
  tests. Later bring-up and current standing launch/profiling authorization are
  in the [Linux/RDNA2 goal](goals/2026-11-29-linux-rdna2-bringup.md).

Logs, input recordings and game-only screenshots are outside the source tree,
under the local `BOXON_INPUT_DIR` in `smoke-*` directories. Menu/loading FPS is
not reported as gameplay performance. Later controlled runs verified basic room
camera and locomotion, not aim/fire/vehicles, subjective sensitivity, map/phone
semantics or gameplay replay in a wider scene.
