# Goal: Linux/RDNA2 compatibility and Quick Boot

Status: active
Source: user work packages P0–P5, “Boxon — Linux/RDNA2 compatibility, Quick Boot & donor integration”
Last updated: 2026-11-29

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
  - Status: in_progress
- R2 (P1): Adapt BC7 dictionary index fix and the two named regression tests.
  - Acceptance: no skipped dictionary index; other BC formats keep passing.
  - Primary evidence: `cargo test -p victory-formats`.
  - Status: verified
  - Evidence: adapted BrayanOfficiel/VIctory-linux 8a79f3b546ea semantics (no
    comparison-only environment toggle); both named tests; victory-formats
    40 passed / 5 ignored, including synthetic BC1–BC7 layout round trips.
- R3 (P2): Optional `VICTORY_SKIP_INTRO=end` (or equivalent), donor Bink seam,
  restricted to confirmed startup movies; unknown/story movies pass unchanged.
  - Acceptance: no session-wide movie bypass or asset changes; regression
    coverage distinguishes intro/story and default-off behavior; replay reused
    rather than a second input mechanism for optional Continue.
  - Primary evidence: loader tests and Windows build.
  - Status: verified
  - Evidence: startup-only end adapter, exact ordered once-only external path
    list, default off, unknown opens cancel, close removes handles. Windows
    loader 34 passed / 1 ignored; native new policy tests pass (three existing
    ELF-as-PE prepare failures). docs/linux-rdna2.md describes safe mode and
    existing replay reuse. Actual startup filenames still require an approved
    observation; no speculative default list or timing speedup claimed.
- R4 (P3): Prepare available shaders and recorded pipelines offline, preserving
  persistent caches and explaining invalidation/reuse and missing recipes.
  - Acceptance: commands/artifacts and cold/warm limitations documented; no
    claim of full prewarm without recipes.
  - Primary evidence: translate/warm output and cache implementation comparison.
  - Status: pending
- R5 (P4–P5): Compare named RDNA2/lighting donors against Boxon; port missing,
  compatible, evidence-supported fixes as independent increments.
  - Acceptance: provenance and apply/already-present/defer decisions; affected
    tests; no wholesale Windows presets, disabled passes passed off as fixes,
    or unsupported claims of visual correctness.
  - Primary evidence: source comparison, scoped patches and package checks.
  - Status: in_progress
  - Evidence: RDNA2 donor matrix in docs/linux-rdna2.md; missing ambient
    descriptor-kind guard ported, ambient Windows tests 6/6 including pipeline
    construction. Lighting fallback comparison next; no Windows preset imported.
- R6: Test changed packages, build release and diagnostics, prepare unchanged
  persistent local profile for approval, commit/push increments to origin.
  - Acceptance: build artifacts, test report, Quick Boot parameters, remaining
    blocker and launch milestones/cold-warm procedure; game not started.
  - Primary evidence: package tests, cross-build logs, git remote commit IDs.
  - Status: pending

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
- Closes R1: verify actual pinned DLL pair, latest crash and no-game tests;
  compare donor minimal mesh/translation guidance before selecting experiments.
- Expected evidence: exact hashes/version lineage, supported device features and
  distinction between the old Vulkan fault and the latest title null write.

## Current State
- Starting HEAD b4ac64b, clean main tracking origin/main; input is committed.
- Local docs lag the final previous experiment: vkd3d 3.2 passed the former
  Vulkan crash site; latest captured crash is title null-write at +0x23cf683
  (exit 5), not the prior Unix-call exception (exit 3).
- Interrupted pinned-runtime HLE log contains only Wine initialization; no
  surviving runtime/test process. Pinned pair/backups exist; tests incomplete.

## R&D Handoff
- Confirmed: latest external crash log records a title null write; compiler
  vs_5_1 issue and older vkd3d crash are separate observations.
- Cause unknown: neither dxil-spirv #371 nor input/GPU memory has yet been
  established as the cause of the current title crash.
- Run next: current checkpoint, no game. Read actual DLL hashes and donor
  versions, then choose minimal synthetic mesh/offline recipe preparation.
- Check result at: compatibility documentation and external diagnostic logs.

## Checkpoint History
- 2026-11-29: contract frozen after named local docs/config and latest experiment
  inspection. Latest user instruction revokes automatic further game launches.
- 2026-11-29: R2 verified; BC7 reads all 32 words after widths for every entry.
  Existing BC layout/decoder checks pass; no game textures required.
- 2026-11-29: R3 adapter validated with synthetic Bink headers/fake exports on
  Windows; no session-wide skip. No confirmed startup names in captured evidence:
  next approved observation must supply the external allowlist before enabling.

## Completion
- Not complete; gameplay approval boundary remains in force.
