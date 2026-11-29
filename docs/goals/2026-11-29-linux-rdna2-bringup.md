# Goal: Linux/RDNA2 compatibility and Quick Boot

Status: active
Source: user work packages P0–P5, “Boxon — Linux/RDNA2 compatibility, Quick Boot & donor integration”
Last updated: 2026-11-30

## Objective
Prepare donor-based compatibility/correctness increments, optional startup-only
Quick Boot, persistent shader/pipeline preparation and release/diag runtimes for
the next approved GTA VI Linux/RDNA2 gameplay experiment. A controllable world
remains the ultimate objective; this phase stops before game execution for
approval and must not claim that objective from offline tests.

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
    milestones, cold/warm provenance and real Rockstar-logo end behavior.
  - Primary evidence: approved runtime log, input recording and game-only captures.
  - Status: in_progress
  - Evidence: approved release run completed at its 300 s limit (exit 124),
    without the old crash. Opening 3D scene/characters rendered, but severe white
    overexposure and purple lighting remain; control not verified. Live thread
    snapshot finds RADV compute/NIR compilation. User supplied matching images
    and requested investigation; no further game approval granted yet.
- R8: Remove nonworking intro skipping from source and local launch settings.
  - Source: user follow-up "скип интро убери, он не сработал".
  - Acceptance: no movie module/redirection or skip flags, Bink unchanged.
  - Primary evidence: loader Windows suite and build, scoped source/config diff.
  - Status: verified
  - Evidence: movie module and resolver hook removed, ignored local env clears
    former movie switches; Windows loader test binary rebuilt, 31 passed / 1
    ignored under the retained Proton prefix. Input/replay is untouched.

### Constraints
- One agent, no subagents. New game launch requires fresh explicit approval.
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
- Close R8 (remove intro); investigate the observed white/purple world under
  R7/P5, comparing actual fallback dispatch paths and RDNA2 wave assumptions.
- No new game launch without approval. Prefer source/offline reproductions;
  do not apply unrelated performance presets or claim a visual fix from PSO creation.

## Current State
- Starting HEAD b4ac64b, clean main tracking origin/main; input is committed.
- Local docs lag the final previous experiment: vkd3d 3.2 passed the former
  Vulkan crash site; latest captured crash is title null-write at +0x23cf683
  (exit 5), not the prior Unix-call exception (exit 3).
- Previous interrupted pinned-runtime HLE check was incomplete (Wine init only).
  That result is superseded by the completed follow-up suites below; no surviving
  runtime/test process. Both older pairs/backups remain external.
- Follow-up verification completed: supported Windows HLE/loader and affected
  GPU checks pass with the prepared pair, release/diag artifacts built. Prefix,
  saves, settings, input/replay and MangoHud config retained.
- Full offline preparation performed without title code execution. 841 recipes
  reuse host pipelines on repeat; 32 fail existing BVH addressing translation.
  No valid/controllable world frame has been observed in this work.

## R&D Handoff
- Confirmed: latest null-write offsets/bytes are the deliberate watchdog.
  Existing hook can suppress timeout, not an actual deadlock. Both mesh-only
  offline reproductions pass; prepared dxil-spirv includes #371 and recipe
  compilation finishes without pipeline-worker stack overflow.
- Cause unknown: the historical linked-pipeline Unix-call fault is not
  reproduced by its mesh container alone; #371 causality is not established.
  Underlying title long stall/controllable world still unverified.
- Run next: approved bounded release smoke-test, current checkpoint. No
  speculative memory/GPU edits or additional automatic game reruns. Unsupported
  BVH shader translation is reported separately, not counted as prewarmed.
- Check result at: docs/linux-rdna2.md and external boxon-compat-recon logs;
  next approved run must distinguish logo/menu/loading/world/control milestones.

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

## Completion
- Prelaunch increments committed/pushed; artifact paths and validation in
  docs/linux-rdna2.md. R1–R6 verified for preparation, not gameplay.
- R7 approved and in progress. No controllable frame, visual fix or Quick Boot
  timing gain claimed without direct observation.
