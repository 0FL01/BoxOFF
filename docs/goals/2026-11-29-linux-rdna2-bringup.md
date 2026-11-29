# Goal: Linux/RDNA2 compatibility and controllable-world bring-up

Status: active
Source: user work packages P0–P5, “Boxon — Linux/RDNA2 compatibility, Quick Boot & donor integration”
Last updated: 2026-11-30

## Objective
Reach a correctly rendered, controllable GTA VI world under Boxon/Linux/RDNA2
using scoped donor-based fixes and persistent preparation. A bounded run has
reached damaged 3D, not that objective. The user removed the failed intro-skip
experiment. The latest user instruction authorizes further game checks without
repeated approval prompts; keep experiments bounded and evidence-driven.

## Execution Directive
Complete the frozen Required Outcomes using the listed Change Envelope and Primary Evidence. Work on the smallest unresolved outcome. Do not add requirements from reviews, tests, tools, speculative risks, or optional source text. Finish when every required outcome is resolved and affected constraints remain satisfied. Stop substantive work at a proven external blocker, an approved budget boundary, or when no remaining in-scope action has a falsifiable expected result; record the exact evidence and smallest unlock.

## Frozen Contract

### Required Outcomes
- R1 (P0): Audit the actual graphics stack and latest experiments; isolate the
  mesh fault with no-game evidence where possible. Prepare the smallest supported
  runtime correction or document the remaining blocker without guessing cause.
  - Acceptance: DLL pair/provenance, versions/features, dxil-spirv #371 status,
    diagnostic result and precise next approved experiment documented.
  - Primary evidence: synthetic/offline pipeline check and runtime inventory.
  - Status: verified
  - Evidence: docs/linux-rdna2.md actual stack/mesh section. Matched vkd3d
    71cae091 pair includes dxil-spirv #371, unlike installed 2576c0b4; Wine and
    driver unchanged. Minimal synthetic mesh draws and the old fault's mesh
    container compiles standalone with both old/new pairs. Historical full
    linked-pipeline failure not reproduced, cause not attributed to #371.
    Existing watchdog signatures match latest exit-5 crash; hook prepared.
- R2 (P1): Adapt BC7 dictionary index fix and the two named regression tests.
  - Acceptance: no skipped dictionary index; other BC formats keep passing.
  - Primary evidence: `cargo test -p victory-formats`.
  - Status: verified
  - Evidence: adapted BrayanOfficiel/VIctory-linux 8a79f3b546ea semantics (no
    comparison-only environment toggle); both named tests; victory-formats
    40 passed / 5 ignored, including synthetic BC1–BC7 layout round trips.
- R3 (P2): Optional `VICTORY_SKIP_INTRO=end` (or equivalent), donor Bink seam,
  restricted to the confirmed startup Rockstar logo; all other movies unchanged
  (user clarification during execution).
  - Acceptance: no session-wide movie bypass or asset changes; regression
    coverage distinguishes intro/story and default-off behavior; replay reused
    rather than a second input mechanism for optional Continue.
  - Primary evidence: loader tests and Windows build.
  - Status: superseded
  - Evidence: approved run selected no Bink movie (four opens unreadable as
    filename strings). User then explicitly requested "скип интро убери, он не
    сработал". Remove the adapter rather than broaden it to unknown/story videos.
- R4 (P3): Prepare available shaders and recorded pipelines offline, preserving
  persistent caches and explaining invalidation/reuse and missing recipes.
  - Acceptance: commands/artifacts and cold/warm limitations documented; no
    claim of full prewarm without recipes.
  - Primary evidence: translate/warm output and cache implementation comparison.
  - Status: verified
  - Evidence: raw embedded DXBC extent/hash mismatch fixed (synthetic CLI
    regression passes); 25,735 successful translations cached, unchanged repeat
    25,735 hits/0 misses; corrected raw keys need 37 one-time misses. Final warm
    finds all 998 containers/873 recipes; repeat builds 0, loads 841; 32 existing
    BVH-address translation failures reported explicitly, not full world prewarm.
- R5 (P4–P5): Compare named RDNA2/lighting donors against Boxon; port missing,
  compatible, evidence-supported fixes as independent increments.
  - Acceptance: provenance and apply/already-present/defer decisions; affected
    tests; no wholesale Windows presets, disabled passes passed off as fixes,
    or unsupported claims of visual correctness.
  - Primary evidence: source comparison, scoped patches and package checks.
  - Status: verified
  - Evidence: RDNA2 donor matrix in docs/linux-rdna2.md; missing ambient
    descriptor-kind guard ported, ambient Windows tests 6/6 including pipeline
    construction. Optional skin probe fill adapted with list-owned immutable
    descriptors and list-local dedup, not donor's unsafe shared ring/frame stamp.
    Ambient checks 7/7 including array/volume PSO creation. No Windows preset
    imported; original rays and existing reflection/NaN guards preserved.
    Follow-up after the damaged 3D run found missing alpha/history guards in
    donor patch 24: ported as opt-ins, confirmed local container bindings and
    direct/indirect post-dispatch coverage; ambient checks now 8 passed. Also
    reproduced/fixed host-wave64 mask-SCC dropping lanes 32–63; regression fails
    before/passes after, full native shader suite 268/0/6 ignored plus 3/0/1
    integration checks. These are not claims of proven in-game visual recovery.
- R6: Test changed packages, build release and diagnostics, prepare unchanged
  persistent local profile for approval, commit/push increments to origin.
  - Acceptance: build artifacts, test report, Quick Boot parameters, remaining
    blocker and launch milestones/cold-warm procedure; game not started.
  - Primary evidence: package tests, cross-build logs, git remote commit IDs.
  - Status: verified
  - Evidence: formats 40/0/5 ignored; Windows HLE 149/0/1 ignored, loader
    34/0/1 ignored, affected ambient 7/0 plus list reset 1/0; release and diag
    builds/config checks pass. Input source unchanged. Known native/platform and
    asset-policy baseline failures documented. Subsystem commits through
    2ccdaa4 pushed to origin; final report records provenance, results and limits.
- R7: Demonstrate the requested controllable world and visual/startup milestones
  in a separately approved game run; do not substitute offline success.
  - Source: user's Objective and explicit game-launch approval boundary.
  - Acceptance: direct world/control/visual observations, distinct startup
    milestones and cold/warm provenance. Intro skipping superseded by R8.
  - Primary evidence: approved runtime log, input recording and game-only captures.
  - Status: in_progress
  - Evidence: approved release run completed at its 300 s limit (exit 124),
    without the old crash. Opening 3D scene/characters rendered, but severe white
    overexposure and purple lighting remain; control not verified. Live thread
    snapshot finds RADV compute/NIR compilation. User supplied matching images
    and requested investigation. User subsequently authorized further launches
    without repeated approval prompts ("игру потом запускай ... yolo granted").
- R8: Remove nonworking intro skipping from source and local launch settings.
  - Source: user follow-up "скип интро убери, он не сработал".
  - Acceptance: no movie module/redirection or skip flags, Bink unchanged.
  - Primary evidence: loader Windows suite and build, scoped source/config diff.
  - Status: verified
  - Evidence: movie module and resolver hook removed, ignored local env clears
    former movie switches; Windows loader test binary rebuilt, 31 passed / 1
    ignored under the retained Proton prefix. Input/replay is untouched.

### Constraints
- One agent, no subagents. Latest user instruction authorizes further game
  launches without repeated prompts; preserve bounded diagnostic runs.
- Preserve commit 73365cc keyboard/mouse, record/replay, diagnostics, local
  Proton prefix, saves, settings, MangoHud configuration and persistent caches.
- Boxon stays the runtime; isolate graphics-stack changes, donor attribution,
  atomic subsystem commits and pushes. No game-file edits or tracked assets,
  private paths, dumps, screenshots or proprietary binaries.
- Priority: compatibility → correctness → startup latency → sustained performance.

### Non-goals
- Whole xmem integration; architecture/performance R&D before bring-up.
- Inferring gameplay progress from Present/FPS/loading screens.
- Session-wide skipping of story movies; inventing game phase/address hooks.

## Change Envelope
- Loader import resolver/Bink adapters, formats BC decoder, GPU/shader cache and
  narrowly supported RDNA2/lighting fixes, runtime CLI/preparation scripts/docs.
- Donor sources and diagnostic/proprietary artifacts stay in external cache;
  personal game/profile/runtime paths stay in ignored configuration.
- Runtime stack experiments use synthetic programs or offline recipes only;
  preserve DLL backups and never replace the whole Wine/driver stack at once.

## Current Checkpoint
- R8 closed; follow-up mask-SCC and complementary alpha/history fixes are built.
  Source-key-correct shader translation and declarative-recipe revalidation
  under R4/R6 finished; continue R7 using the user's latest ongoing authorization.
- Next game observation: one 300 s guarded release
  run, skin fill off; require per-role runtime logs and comparable game-only
  captures. No driver-wave preset or broader graphics-stack swap.

## Current State
- Pinned vkd3d pair/Wine/RADV, prefix, saves, input/replay and MangoHud retained.
  Approved run timed out at 300 s, exit 124; game/recorder/debugger processes ended.
  Game-only video is intact. 3D characters/vehicle appear through extreme white
  and purple contamination; no valid/controllable world frame confirmed.
- Intro module/import hook removed; loader 31 passed / 1 ignored. Release and
  diag rebuilt and pass config. GPU ambient selection/HLSL/PSO checks: 8 passed.
- Mask-SCC regression passes natively/under Proton. Windows wave filter 25/1:
  one unchanged legacy uniform-wave64 PSV expectation conflicts with the
  existing force-wave64 default. It passes alone with the legacy auto-wave
  override, which instead breaks another default-sensitive test in that group.
- Live run had 35 unsupported compute-address translations; previous offline
  recipe set had 32 failures. These are not warmable pipelines or fixed RT.
- Follow-up namespace 64b704f754fe7910: revalidated the 1,722 declarative recipes
  now recorded after the first game run, with no old host/early blob copied.
  All matched; 1,565 built / 122 loaded / 35 unsupported, library 300,536 bytes.
  Native full translate: 25,735 successful, 215 hits / 25,520 misses, same 250
  unsupported. Both follow-up preparation commands completed successfully.

## R&D Handoff
- Confirmed: latest null-write offsets/bytes are the deliberate watchdog.
  Existing hook can suppress timeout, not an actual deadlock. Both mesh-only
  offline reproductions pass; prepared dxil-spirv includes #371 and recipe
  compilation finishes without pipeline-worker stack overflow.
- Confirmed follow-up: host-mask SCC lost the high ballot half; alpha/history
  resource bindings exist in locally recorded containers and lacked the donor
  guards. Missing indirect-role coverage is fixed without removing RayMiss.
- Cause unknown: contribution of each fix to the full white/purple frame is not
  measured. The NIR thread snapshot is not a deadlock proof; late frame logs
  also show large upload/texture/copy-back time. Historical #371 fault attribution
  remains unproven. No playable-world/performance claim from these checks.
- Run next: current checkpoint, then one authorized bounded game observation.
  Logs must show actual Resolve/Alpha/History activity, not merely recipe presence;
  compare visible surfaces/air/history with prior captures and confirm control.
- Check result at: docs/linux-rdna2.md; external compat-approved run artifacts
  and boxon-light-wave / light-wave-* logs. All proprietary artifacts stay external.

## Checkpoint History
- 2026-11-29: contract frozen after named local docs/config and latest experiment
  inspection. Latest user instruction revokes automatic further game launches.
- 2026-11-29: R2 verified; BC7 reads all 32 words after widths for every entry.
  Existing BC layout/decoder checks pass; no game textures required.
- 2026-11-29: R3 adapter validated with synthetic Bink headers/fake exports on
  Windows; no session-wide skip. No confirmed startup names in captured evidence:
  next approved observation must supply the external allowlist before enabling.
- 2026-11-30: user clarified R3 is only the startup Rockstar logo. Narrowed to
  one once-only exact path; offline phase-0 metadata identified the stinger and
  ignored local env now targets it. No other startup/story video is selected.
- 2026-11-30: R1/R4 completed offline: verified paired-runtime provenance/#371,
  mesh-only A/B passes, corrected raw container extents; final warm repeat
  0 built / 841 loaded, 32 existing translation failures. No game started.
- 2026-11-30: R5/R6 verified: optional skin fill and descriptor-kind fix, targeted
  GPU/lifecycle checks, Windows HLE/loader, release/diag build/config. Stop at R7.
- 2026-11-30: user approved the prepared 300 s game run ("запускай"); R7 active.
- 2026-11-30: run ended at timeout (124); reached damaged 3D, not valid world.
  User requested removing failed intro skipping and investigating white/purple
  imagery. R8 verified in e219fe1; mask-SCC fix bd72584; donor guards 807303c.
- 2026-11-30: user explicitly removed the repeated-approval boundary:
  "игру потом запускай, и апрув больше не спрашивать, доступ yolo granted".
  Continue scoped bounded game experiments after cache preparation.

## Completion
- Prelaunch increments committed/pushed; artifact paths and validation in
  docs/linux-rdna2.md. R1–R6 verified for preparation, not gameplay.
- R8 verified; first R7 run completed without satisfying world/control.
  Follow-up game experiments authorized; no full visual recovery or startup
  speedup claimed before direct evidence.
