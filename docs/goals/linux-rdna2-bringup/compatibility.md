# Compatibility and control: resolved outcomes

[Goal index](../2026-11-29-linux-rdna2-bringup.md) · [Contract](contract.md)

These are completed stages, not a claim of universal rendering correctness or
playable FPS. Detailed source comparisons and earlier logs are in
[the technical evidence log](../../linux-rdna2.md).

## R1

**Stack provenance and historical mesh fault — verified.**
- Source: original P0 stack/mesh audit.
- Acceptance: identify actual DLL pair, Wine/RADV/features and dxil-spirv #371;
  isolate the fault offline where possible; state the remaining blocker.
- Primary evidence: stack inventory and synthetic/isolated mesh pipeline checks.
- Result: matched VKD3D `71cae091b06571e51446cf2a937f0b04c237c04d` includes
  dxil-spirv `b540c8a2484eecc7c2155994c806bbd8a8706f41` with #371. Minimal mesh
  and the old fault's isolated container compile with old/new pairs. The historical
  full linked-pipeline fault is not reproduced or attributed to #371. Later exit-5
  signatures match the intentional watchdog; its guarded hook is not a deadlock fix.

## R2

**BC7 dictionary correction — verified.**
- Source: original P1, BrayanOfficiel/VIctory-linux `8a79f3b546ea`.
- Acceptance: no skipped dictionary index; both named regressions and other BC
  formats continue to pass, without a comparison-only toggle.
- Primary evidence: `cargo test -p victory-formats`: 40 passed, 5 ignored;
  synthetic BC1–BC7 layout round trips included.

## R3

**Optional startup intro skip — superseded by R8.**
- Source: original P2, later narrowed to the confirmed Rockstar startup logo only.
- Original acceptance: default-off, no story/session-wide movie bypass, no asset
  edits; distinguish intro/story and reuse existing input replay for Continue.
- Primary evidence: loader tests/build and the approved runtime observation.
- Result: synthetic adapter checks passed, but no live Bink call matched the
  allowlist. User explicitly requested removal; no intro-skip feature remains.

## R4

**Persistent offline preparation — verified for the recorded recipe set.**
- Source: original P3.
- Acceptance: preserve caches, explain invalidation/reuse and missing recipes;
  do not claim full prewarm without recipes.
- Primary evidence: translate/warm output and cache-source comparison.
- Result: raw DXBC extent/hash mismatch fixed; 25,735 successful translations,
  repeat 25,735 hits/0 misses. Initial corrected warm matched 998 containers /
  873 recipes, repeat 0 built/841 loaded; 32 unsupported then, 35 in later sets.
  Current driver-specific preparation is recorded in [R23](mesa-baseline.md).

## R5

**Applicable RDNA2/lighting donor fixes — verified as scoped transfers.**
- Source: original P4–P5 and follow-up damaged-3D investigation.
- Acceptance: provenance and apply/already-present/defer decisions, focused tests;
  no wholesale presets, pass skips or unsupported visual claims.
- Primary evidence: donor/source comparison, affected GPU/translator checks/builds.
- Result: ambient descriptor-kind guard; skin fill with list-owned descriptors;
  opt-in alpha/history guards; host-wave64 mask-SCC correction. Ambient checks
  reached 8/8; mask regression fails before/passes after. Original rays retained;
  optional skin fill remains off. These checks do not prove all scenes correct.

## R6

**Prelaunch builds and delivery — verified at that stage.**
- Source: original validation/Quick Boot/commit-and-push deliverable.
- Acceptance: affected checks, release/diagnostics builds, persistent profile,
  milestones and cold/warm limitations documented before the first launch.
- Primary evidence: package/build/config logs and commits through `2ccdaa4`.
- Result: formats 40/0/5 ignored; Windows HLE 149/0/1, loader 34/0/1 and affected
  GPU checks passed at that revision. Platform/policy baseline failures documented.
  The original no-launch boundary was subsequently superseded by explicit approval.

## R7

**Basic world control — verified, not universal correctness.**
- Source: requested controllable world and explicit game-launch approval.
- Acceptance: direct scene, control and visual evidence, not offline success.
- Primary evidence: `world-control-032404` game-only captures and input recording.
- Result: 300 s/124, helpers 0/0; tutorial5579 IoU1/error0.67, eight L + eight S
  pulses produce recorded slot4 camera/locomotion and coherent room captures.
  Late intervals 4.1–5.1 FPS were not playable. Patched-Mesa control is also
  confirmed in [the RGP run](gpu-profiling.md#gameplay-capture).

## R8

**Remove nonworking intro skipping — verified.**
- Source: user “скип интро убери, он не сработал”.
- Acceptance: no movie adapter/redirection/flags; Bink and record/replay unchanged.
- Primary evidence: `e219fe1`, rebuilt Windows loader suite 31 passed/1 ignored.

## R9

**Scene CPU attribution and scoped correction — verified.**
- Source: unplayable-FPS profiling request and granted perf capabilities.
- Acceptance: distinguish compiler/render/Wine costs before a scoped fix and
  bounded comparison; do not equate clearer images with playable performance.
- Primary evidence: combined game/server perf profiles, zero lost samples.
- Result: mapped-view functions were 51.32% of combined CPU samples. A donor
  view-tree patch in matching Wine `e60892cc2398` reduced wineserver CPU share
  52.76% → 4.21%; protocol/config/loader smokes pass. Stock Proton retained.
  Scene/cache drift prevents a controlled FPS-ratio claim.

## R10

**Producer/consumer and Linux correctness transfer — verified.**
- Source: RECON P1, weaselrock `2e9b3aaeb29b784b6c1f312c76ed06bfe2230361`.
- Acceptance: compare COMPUTE_WAIT/TABLE_SLOT_WORDS/RAW_TYPED_LOADS/PUBLISH_SAFE;
  distinguish pending, unsupported, failed and intentional skips; trace ownership.
- Primary evidence: source comparison and focused Proton GPU regressions.
- Result: wait budget/table paths already exist; no duplicates. `e813381` adds
  RAW_TYPED_LOADS and metadata/cache identity; typed/raw UINT/SINT/FLOAT checks pass.
  `3f8f7ec` classifies drops/waits. `6a9c514` delays shared-view publication until
  prior submissions finish, retries all bound heaps, preserves locks/lifetimes.
  Unsupported programs still require translation, not another wait switch.

## R16

**Brayan translator batch 26 — verified.**
- Source: Brayan `9bd3565d2eaf`, `26-translator-batch.patch`; patch SHA256
  `712105e1b8e516eac40dafe0177ad34481a5163cbe196eebfdfcea6a81294afb`.
- Acceptance: signed SCC overflow, independent 32-lane DS halves/EXEC masking,
  scatter, div-fixup NaN priority; assess remaining hunks and refresh preparation.
- Primary evidence: fail-before/pass-after checks, serialized builds/full target.
- Result: `50561d9` also covers applicable swizzle/resinfo/packed-signature gaps;
  scalar wide-load guard not applicable. Native 273/0/6 ignored; Windows batch9,
  resinfo1, signatures and ten flow checks pass. Unrelated packed-f16 failure
  reproduces on clean `414ef60`. Both marked/marks-off namespaces prepared.

## R17

**ResourceDesc1 ABI — verified.**
- Source: review P0, weaselrock `ddbe09896aa0`.
- Acceptance: flat 64-byte layout, flags48/mip-region52; independent multi-entry
  allocation_info2 regression; ResourceDesc remains 56 bytes.
- Primary evidence: `1398977`, SDK/layout comparison, Windows resource suite11/11.

## R18

**DirectStorage Close — verified.**
- Source: review P2 and Xbox IDStorageQueueX::Close documentation.
- Acceptance: all enqueued work completes/fails, including held/unsubmitted work;
  do not import donor semantics without confirmation.
- Primary evidence: `df05b57`, fail-before/pass-after pending/status regression;
  Windows HLE150 passed/1 ignored. Existing waiter accounting retained; no old
  runtime Close counts were available for a performance claim.

## R19

**Nonvacuous GPU execution and tile accounting — verified.**
- Source: review P4.
- Acceptance: empty results cannot pass; report actual widths/cases and distinguish
  live/committed/free tile capacity from total VRAM.
- Primary evidence: `ed5ee0d`, wave32 36 + wave64 36 gather/scatter dispatches and
  29 other cases; batch9/9. `360a23d` adds nonblocking occupancy counters/tests.
- Result: 60,931/61,440 slots assigned, zero reusable/deferred, 509 unused and
  no idle heaps in that baseline: not mostly empty retained heaps or proof of leak.

## R20

**Process-contained startup Enter — verified.**
- Source: user request to autonomously continue loading with Enter.
- Acceptance: existing per-process key source and recording, before/after title
  captures, one confirmed pulse; no desktop input, unlock, spam or movie skip.
- Primary evidence: prompt-aware `023342`, Enter/A23.900 s/release24.105 s and
  subsequent Resolve; patched run103301 also records observer Enter23.706 s.
- Result: earlier runs contained manual Enter; fixed-delay Enter worked once but
  failed `022642`. Fresh account-footer matching replaced the unreliable delay.
  Basic in-world control is R7, not inferred from this startup/loading check.
