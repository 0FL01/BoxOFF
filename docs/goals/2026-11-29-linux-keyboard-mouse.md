# Goal: Linux/Proton keyboard and mouse

**Historical D3D12-era Boxon documentation.** The current implementation is [native Vulkan](https://github.com/0FL01/Boxon/blob/main/docs/goals/2026-11-30-native-vulkan.md); the old source is preserved in [legacy-d3d12](https://github.com/0FL01/Boxon/tree/legacy-d3d12). Input code and old launch procedures are not automatically active in the new backend.

Status: complete
Source: user request “Boxon — Linux-first keyboard & mouse integration”, 2026-11-29
Last updated: 2026-11-29

## Objective
Integrate donor-based configurable PC-style keyboard/mouse controls into Boxon,
preserve input recording/replay, test without the game, cross-build the Windows
runtime and prepare local configuration and a launch command. The user has now
explicitly approved a first game smoke-test ("Разрешаю, жду результат").

## Execution Directive
Complete the frozen Required Outcomes using the listed Change Envelope and Primary Evidence. Work on the smallest unresolved outcome. Do not add requirements from reviews, tests, tools, speculative risks, or optional source text. Finish when every required outcome is resolved and affected constraints remain satisfied. Stop substantive work at a proven external blocker, an approved budget boundary, or when no remaining in-scope action has a falsifiable expected result; record the exact evidence and smallest unlock.

## Frozen Contract

### Required Outcomes
- R1: Compare local ABI/Source/polling/replay and donors D1–D5; attribute reused code.
  - Source: A01, Engineering intent.
  - Acceptance: documented adaptation decisions and donor provenance.
  - Primary evidence: input integration documentation and scoped diff.
  - Status: verified
  - Evidence: docs/input.md provenance/decision comparison covers D1–D5; ABI and
    Source traced before changes. No wholesale donor GameInput replacement.
- R2: Relative mouse camera/aim, PC bindings, virtual pad without hardware,
  physical pad coexistence, foot/ground/air/menu/map/phone/wheel controls.
  - Source: A02–A03, Functional target (manual contexts explicitly allowed).
  - Acceptance: implemented mappings/backend with deterministic no-game tests;
    actual gameplay remains explicitly unverified until approval.
  - Primary evidence: targeted HLE tests and Windows cross-build.
  - Status: verified
  - Evidence: 24 GameInput tests pass (including 15 new control/virtual/replay
    tests); relative Raw Input Windows backend compiled and release linked.
    Gameplay and compositor behavior explicitly remain approval-gated.
- R3: User-editable sensitivity, invert Y and bindings through Boxon configuration.
  - Source: A04.
  - Acceptance: validated victory.toml controls, example and local configuration.
  - Primary evidence: configuration tests and CLI config command.
  - Status: verified
  - Evidence: 13 core tests, input parser validation, example parsing and native
    CLI config pass. Ignored victory.toml/.env.boxon-input prepared; Unix paths
    map to Wine Z: for the Windows consumer. Restart-based configuration chosen.
- R4: Investigate automatic contexts separately; do not import unverified addresses.
  - Source: A05 (separate increment allowed if loader/build dependent).
  - Acceptance: evidence-based decision recorded in input documentation.
  - Primary evidence: donor/local loader comparison.
  - Status: verified
  - Evidence: docs/input.md identifies Vertex registry/action table/hook dependency;
    no local relay or context API. Explicit manual context option implemented.
- R5: Validate normalization, deadzone, short presses, focus, virtual pad and replay.
  - Source: A06; preserve existing input record/replay.
  - Acceptance: relevant new unit coverage and existing HLE tests pass without game.
  - Primary evidence: cargo test -p victory-hle -p victory-core.
  - Status: verified
  - Evidence: native input 24/24 and core 13/13; Windows HLE under Proton 11.0
    149 passed / 0 failed / 1 ignored (physical DualSense). Full native HLE
    64/66: the two unrelated kernel path failures reproduce on isolated HEAD;
    both pass on Windows. Details and unchanged policy failures: docs/input.md.
- R6: Build Windows runtime with pinned toolchain/cargo-xwin; prepare launch command.
  - Source: A07, Deliverable.
  - Acceptance: built executable, local external paths, documented approval boundary.
  - Primary evidence: release cross-build and artifact path; no game execution.
  - Status: verified
  - Evidence: final release and diagnostics cargo-xwin builds pass; both Windows
    executables also pass `config` under Proton 11.0 using the prepared external
    prefix. Artifacts in target/x86_64-pc-windows-msvc/{release,diag}/victory.exe.
    Local .env.boxon-input and victory.toml are git-ignored; launch command in
    docs/input.md. No game execution.
- R7: Execute the approved first gameplay smoke-test and report observed results.
  - Source: follow-up user approval, "Разрешаю, жду результат".
  - Acceptance: launch the prepared runtime, collect startup/input evidence,
    distinguish observed behavior from untested feel/contexts; diagnose any
    launch blocker far enough to identify the next concrete local action.
  - Primary evidence: external runtime log/input recording and observable window.
  - Status: verified
  - Evidence: four approved menu/loading smoke runs, live Raw Input/slot-4
    transport and MangoHud/profile persistence observed. vkd3d 3.2 passed the old
    mesh crash site, then title watchdog terminated (exit 5). Offline offsets and
    byte signatures match existing hooks.rs. docs/input.md distinguishes both
    faults and left in-world input unverified at that smoke-test checkpoint.
    Later basic room control and the current launch authorization are recorded
    in the [runtime bring-up index](2026-11-29-linux-rdna2-bringup.md).
- R8: Enable the installed MangoHud by default using the existing configuration
  and pin a persistent prefix/profile across launches.
  - Source: user follow-ups "mangohud ещё включи" and "префикс ... фиксируем".
  - Acceptance: local launch env enables the existing Vulkan overlay/config and
    reuses the same prefix/data; next run supplies overlay and persistence evidence.
  - Primary evidence: launch environment, window capture and save/profile load log.
  - Status: verified
  - Evidence: ignored local env pins STEAM_COMPAT_DATA_PATH/WINEPREFIX and
    VICTORY_DATA_DIR; MANGOHUD=1 uses installed Vulkan implicit layer with the
    existing Goverlay MangoHud.conf. Captured overlay on the second game run;
    that run bypassed first-run terms and reached the loading illustration.
    Existing Player/SettingsProfileSettings save versions remain in the same
    external data tree. User MangoHud.conf unchanged (SHA-256 recorded externally).

### Constraints
- Single agent; no subagents. Initial smoke tests required explicit approval;
  later bounded runtime work follows the [bring-up contract](linux-rdna2-bringup/contract.md).
- Preserve GameInput ABI/history/callbacks, DualSense/XInput, legacy replay and
  legacy keyboard fallback; do not modify GPU/shared-memory optimizations.
- Game/cache/save paths stay in ignored local configuration or outside repository.
- Minimal donor adaptation, not wholesale replacement; portable source only.

### Non-goals
- Version-dependent native RAGE injection, prompt glyphs, launcher UI, GPU tuning.
- Claiming gameplay, Wayland capture, or game-specific button semantics verified
  from unit tests alone.

## Change Envelope
- Target: GameInput backend and its configuration/recording consumers.
- Paths: victory-hle gameinput and input helper modules/Cargo.toml; victory-core
  config; apps/victory config/run initialization; examples/input documentation.
- Existing workspace serde/toml and windows-sys features may be reused; no new
  runtime service or game patches. Local build tooling may be installed.
- Build prerequisite (R5): remove the Windows-only cfg from descriptor registry
  `is_live`; its unconditional `is_live_words` caller breaks native HEAD compilation.
  This changes no Windows code or GPU/memory algorithm.
- Build prerequisite (R5): gate the existing storage drive-mount test on
  Windows, like the files module and folder() implementation it exercises.

## Current Checkpoint
- R7 closed as a reported smoke-test, not successful gameplay validation.
  Latest evidence and next runtime work: [bring-up index](2026-11-29-linux-rdna2-bringup.md).

## Current State
- HEAD: 885ca1a; workspace initially clean; toolchain 1.98.1 installed.
- Donors downloaded outside repo to opencode temporary cache (D1–D5).
- Baseline HLE/core test failed before input edits: E0599 at descriptor.rs:1319,
  unconditional is_live_words called Windows-only is_live. Minimal cfg fix applied.
- Host suite compiles: 64 pass / 2 kernel path tests fail on Linux. Input tests:
  24/24; core: 13/13; Windows HLE: 149 pass / 0 fail / 1 ignored. Isolated HEAD
  reproduces both native kernel failures with only the two prerequisite cfg fixes.
- Asset policy check reports only three unchanged HEAD violations: lower.rs
  exceeds 512 KiB, and existing placed-layer .c/.json.in types are not allowed.
- cargo-xwin 0.24.2 installed successfully with pinned toolchain.
- Native d3dcompiler_47 prerequisite installed only in the new external runtime/
  Proton prefix from Microsoft's SDK CAB (Winetricks recipe); builtin backed up.
- Proton config CLI works with runinprefix and shows correct Z: translations.
- Final release and diag builds and both Proton config checks passed after the
  last implementation change. Runtime paths and game file existence checked
  without reading or executing the title.
- Shared idempotent lifecycle hook covers both title and runtime fallback windows;
  its hidden-window test passes under Proton. No second input wndproc introduced.
- Source now additionally exposes a resolved virtual pad, recorded as slot 4;
  old physical/key recordings retain their existing path and semantics.
- Vertex context detection requires keyboard_events relay and build-specific RAGE
  addresses absent locally. Manual contexts chosen as explicitly allowed.
- No game started before approval. First two approved runs reached menu/loading;
  menu/image and input evidence outside repo. Both exited code 3 at first 3D
  pipeline creation; cause not established merely from the exit code.
- Live XTest input on run 2: F5 Vehicle/Foot logged; relative motion reached
  slot-4 recording, released-capture reverse motion did not, recaptured motion
  did. This verifies the real Wine transport, not camera feel inside the world.
- MangoHud overlay visible on run 2, existing config/profile retained.

## Material Decisions
- 2026-11-29: user explicitly approved the first game run. Added R7; R1–R6 retain
  their no-game evidence and are not re-opened as an unrelated improvement task.
- 2026-11-29: user requested default MangoHud and a fixed prefix/profile. Reuse
  installed Vulkan layer and existing MangoHud.conf (including 165 FPS cap),
  with persistent prefix/data already selected; do not overwrite that config.
- 2026-11-29: game startup exposed old d3dcompiler_47 vs_5_1 incompatibility in
  host depth-twin setup. A synthetic no-game probe returns 0x8876086c with the
  previous SDK DLL and S_OK with installed Microsoft 10.0.26100.3916, copied from
  an existing external installation to the Boxon runtime/prefix only. Original
  builtin and SDK DLL backed up; no game or GPU source modified.
- 2026-11-29: D1 Linux-compatible capture/mappings as baseline, D2 pure control
  processing/read-time normalization, D3 radial and context-specific mouse ideas.
  Keep native action injection separate; record virtual pad after mapping so
  mouse and mode results survive replay without reinterpreting bindings.

## Checkpoint History
- 2026-11-29: recon established source/replay seam and automatic-context boundary.
- 2026-11-29: implemented configurable donor-based controls, one Raw Input sink,
  persistent virtual pad, capture lifecycle hook, slot-4 recording/replay, manual
  contexts and documentation. Input/core/config checks pass; first release built.
- 2026-11-29: closed R5/R6: final native input/core and Windows HLE tests pass on
  their supported surfaces; release/diag link and run config under Proton.
  Baseline-only native kernel/policy failures isolated and documented, not hidden.

## Completion
- Resolved outcomes: R1–R6 verified for the explicitly no-game delivery phase.
- Commands/artifacts: docs/input.md validation table; logs outside repository in
  ~/.cache/opencode-tmp/opencode/boxon-input-*.log. Release SHA-256:
  09b569e46634dee7c3ace37a39dafc425ed6d74b4bfd5f8e468bb023129e49d0;
  diag SHA-256: 92eafe6f85a1c9d2a71bdae77e27516fba681f2c2ceadd1916165a8805b81818.
- Constraint/diff check: only input/config/window-hook/docs and two native cfg
  prerequisites; GPU/memory algorithms untouched. No game assets/code imported;
  personal paths and Microsoft runtime DLL outside tracked source; no subagents
  or commits. Formatting/diff checks passed. No game launched.
- R1–R8 resolved for this input integration/smoke-report contract. Code committed
  in 73365cc. Live transport and profile/overlay verified; subjective in-world
  controls remain unverified. Fourth run passed old Vulkan crash site and hit
  the deliberate title watchdog; prefix/runtime backups retained. Latest user
  instruction requires new approval before any further game launch.
