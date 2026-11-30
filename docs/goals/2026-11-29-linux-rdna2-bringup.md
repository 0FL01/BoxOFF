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
  - Status: verified
  - Evidence: world-control-032404 completed300 s (124), helpers0/0, same marked
    v2 runtime/prepared target. Fresh game frame5579 matches the move/camera
    tutorial (glyph IoU1, colour error0.67). Eight L pulses218.696–222.917 s
    produce recorded slot4 rx=1; eight S224.902–229.139 s produce ly=-1.
    Captures5611/5640/5708/5901 show camera rotation, character turning/moving
    from the window into the coherent jail room, then neutral input. This
    verifies basic camera/locomotion in this scene, not correct rendering of
    every scene or playable performance (late intervals4.1–5.1 fps). Earlier
    blown-out cutscene frames and35 unsupported recipes remain unresolved.
- R8: Remove nonworking intro skipping from source and local launch settings.
  - Source: user follow-up "скип интро убери, он не сработал".
  - Acceptance: no movie module/redirection or skip flags, Bink unchanged.
  - Primary evidence: loader Windows suite and build, scoped source/config diff.
  - Status: verified
  - Evidence: movie module and resolver hook removed, ignored local env clears
    former movie switches; Windows loader test binary rebuilt, 31 passed / 1
    ignored under the retained Proton prefix. Input/replay is untouched.
- R9: Profile the unplayable scene and identify the dominant bottleneck before
  choosing a scoped performance fix.
  - Source: user follow-up "там 0 фпс и не играбельно, профилируй ... какой то
    ботлнек" and subsequent grant of perf capabilities ("готовой, действуй").
  - Acceptance: scene-specific CPU/kernel evidence, separate compiler/render/
    Wine costs, then an evidence-supported correction and bounded comparison
    where feasible; do not pass a clearer image off as playable performance.
  - Primary evidence: perf samples/counters correlated with runtime frame logs.
  - Status: verified
  - Evidence: user granted perf capabilities; 35 s wineserver profile: 55.39%
    is_valid_view_addr + 41.56% req_unmap_view (5,358 samples, 0 lost). Combined
    scene profile: these two consume 51.32% of all sampled game/server CPU
    (10,474 samples, 0 lost). Matching Proton 11.0-2e Wine commit e60892cc2398
    server built with donor view-tree patch. Protocol/config/loader smokes pass
    (31/0/1 ignored). B profile has game+server, 13K samples, 0 lost:
    wineserver CPU share 4.21% vs A 52.76%; both map hot spots below 0.5% each
    vs A 51.32% combined. B progresses into night cutscene at ~0.3 s/frame in
    one sample, still not playable/correct. Scene progression/caches differ;
    no controlled same-scene FPS ratio claimed. B ended at 300 s (124).
- R10 (latest P1): Audit missing Linux/RADV correctness mechanisms and dropped
  producer work, prioritizing geometry/skinning over more ambient fallback.
  - Source: user RECON P1; weaselrock/Victory-RDNA3-LINUX docs/proton.md.
  - Acceptance: compare COMPUTE_WAIT, TABLE_SLOT_WORDS, RAW_TYPED_LOADS and
    PUBLISH_SAFE with current semantics; distinguish pending compilation,
    unsupported translation, intentional RT skips and failed PSO creation;
    trace producer/consumer dependencies before choosing a scoped fix.
  - Primary evidence: donor/source comparison, existing diagnostics and isolated
    regression or separately measured game experiment for any applied fix.
  - Status: verified
  - Evidence: donor pinned at weaselrock 2e9b3aaeb29b784b6c1f312c76ed06bfe2230361.
    Boxon already has Wine compute budget (VICTORY_COMPUTE_WAIT_MS=10000),
    heap_slot supports tables/phi and dynamic descriptor paths set_slot_meta;
    COMPUTE_WAIT/TABLE_SLOT_WORDS not duplicated. e813381 RAW d16 table loads
    pass typed/raw cross-wave UINT/SINT/FLOAT regression; 3f8f7ec adds drop/wait
    classification; 6a9c514 adapts PUBLISH_SAFE to existing staging/submissions
    with two passing publication/replacement regressions. Producer omissions
    still reach later consumers; unsupported translations need translation,
    not another wait. Post-transfer live correctness is not yet demonstrated.
- R11 (latest P2): Investigate memory pressure/streaming without assuming leak
  from high VRAM use; port only evidence-supported compatible mechanisms.
  - Source: user RECON P2 and leak hypothesis; EpicCrash05 residency.rs /
    texture/ahead.rs and maakiopus/Legendary docs/20fps.md; follow-up
    "нужно выяснить как потребление RAM/VRAM снизить ... и профилируй".
  - Acceptance: correlate live resources, VRAM/GTT, outstanding submissions,
    staging pools/deferred releases and memory trends; assess residency,
    budgets, ASK_QUIET and placed memory without whole xmem integration.
  - Primary evidence: existing diagnostics plus scoped resource/memory series
    correlated with scene/perf observations, then isolated checks if changed.
  - Status: in_progress
  - Evidence: 55 existing B resource samples show real pressure: local usage
    peak 11927 MiB, system 5074 MiB; textures 9308→6724 MiB and upload
    2031→1295 MiB peak-to-last, so high usage is not proof of leak. Added
    cumulative create/free and in-flight/retire/publication/pool counters,
    external VRAM/GTT/PSS/fdinfo sampler. Residency host-commit admission lacks
    pressure evidence/retry equivalence; ASK_QUIET intentionally stales writes
    within a frame and is rejected for correctness. Existing budget/placed
    mechanisms retained. Post-transfer baseline: 58 OS/55 resource samples,
    PSS peak 9929.9 MiB, final sampled 9382.2 MiB; process swap <1 MiB.
    Textures peak-to-last fall, tile slots instead remain ~99% assigned, so
    trimming empty heaps cannot address the observed tile footprint. Retired
    records peak in the millions and later fall; no monotonic-leak verdict.
    Overnight79c35db reduces retirement metadata without early release; marks,
    sweep and actual sparse-L1 comparisons document distinct tradeoffs. Remaining
    broad physical-memory/sustained-performance work stops at the analyzer/tooling
    decision below, not at a claimed leak fix or playable-world completion.
- R12 (A1): Prepare WRITE_MARKS=0 correctness comparison in its own matching
  shader/pipeline namespace; compare geometry/light, copy-back and frametime.
  - Source: user's additional EpicCrash05 31393ec65975 RECON, docs/run-amd-6700xt.md
    lines 847–867. Boxon defaults marks on; donor's different implementation
    is off after measured darkening/copy regressions.
  - Acceptance: isolated on/off preparation and later comparison, not copying
    the donor's default or renaming stale shader/host cache blobs.
  - Primary evidence: cache settings/translation checks, then captured comparison.
  - Status: verified
  - Evidence: final offline namespaces baseline d31e24d39693c6e1 and marks-off
    261fa3ce7c86b0a8 prepared with exact native/Wine/runtime target parity.
    Each: 25735 translations, 2265 recipes all matched, 2042 built/188 loaded,
    35 unsupported/0 missing shaders. Final marks-off-world600-035844 reaches the
    same coherent jail-room tutorial/control phase as marked034400 with the same
    79c35db binary; prompt glyph IoU0.9996 and finite stick pulses/captures verify
    control. No persistent geometry/light defect specific to marks reproduced;
    no emission bisect. Marks-off PSS9158.1 vs9784.6 MiB last, but copy-back
    105.55 vs20.5 ms/f and prepare178.25 vs54.45 ms/f interval medians. Keep marks
    on; this is a measured memory/copy tradeoff, not a controlled FPS ratio.
- R13 (A2): Investigate GPU allocation churn and adapt missing pooling/lazy-list
  mechanisms only if the actual allocation/lifetime path confirms churn.
  - Source: user's donor runs 122–126 / docs/run-amd-6700xt.md lines 473–489.
  - Acceptance: trace scratch_one_off >512 KiB, large readbacks, command allocator
    lifetimes, deferred release and new-buffer rates. Reuse SCRATCH_FREE and
    existing scratch/readback pools; no duplicate allocator subsystem.
  - Primary evidence: source path + existing diagnostics or minimal allocation
    counters, then offline fence/reset/reuse regression for any changed lifetime.
  - Status: verified
  - Evidence: 23e884d covers only the confirmed missing >512 KiB upload and
    >4 MiB readback reuse: classes through 32 MiB, process free bound 64 MiB,
    fence-safe reset and existing retire fallback. Three pool checks plus
    exact oversized fallback pass. Allocators already reuse on reset; list
    count 626→657 in B gives no per-frame creation leak/lazy-list justification.
    Creation/free counters added; runtime overhead benefit is still unmeasured.
- R14 (A3): Prepare CARD_BUFFERS_MB=1024 as a separate 12 GB-GPU experiment.
  - Source: latest user A3.
  - Acceptance: variant preserves other settings, later observes VRAM/GTT,
    eviction, staging and copy volume; do not apply whole Windows presets.
  - Primary evidence: configuration semantics and isolated runtime metrics.
  - Status: not_applicable
  - Evidence: isolated ignored config changes only the budget, shares verified
    baseline key d31e24d39693c6e1 and prepared cache. Applicability is based on
    actual card placement/bytes, not the total committed-Shadow count.
    Actual 024511 baseline now measures CARD_BYTES and card hash bytes as exactly
    zero in all55 samples, matching source sparse-buffer routing and absence of
    card-engine/placement logs. Thus a1024 budget run is a no-op for this workload;
    prepared variant is retained, not enabled merely to claim a budget benefit.
- R15 (A4): Check submission correctness if relay is actually used: late title
  writes, outstanding submissions, and donor CARD_STEPS_LEARN applicability.
  - Source: latest user A4 / EpicCrash05 host/card_steps.rs.
  - Acceptance: trace actual relay/write ownership and producer/consumer path;
    adapt compatible missing semantics only, or document non-applicability.
  - Primary evidence: current source + submission diagnostics and scoped
    regression for any changed fence/write lifetime.
  - Status: verified
  - Evidence: relay_mode=0 by default and not enabled in any local launch.
    CARD_STEPS_LEARN is donor-relay-specific; not imported or enabled in this
    non-relay baseline. Existing refresh/copy-back/fences retained; new backlog
    counters will expose outstanding submissions in the post-transfer run.
- R16: Adapt applicable translator semantics from fresh Brayan batch 26 and
  audit the other hunks for Boxon equivalents without duplicating prior transfers.
  - Source: user fresh RECON BrayanOfficiel/VIctory-linux 9bd3565d2eaf,
    scripts/bases/victory-corgi/26-translator-batch.patch.
  - Acceptance: signed SCC overflow, independent 32-lane RDNA2 DS permute halves
    and EXEC source masking, scatter implementation and div-fixup NaN priority;
    adapted donor regressions, remaining-hunk equivalence decisions, refreshed
    native/Wine builds and offline preparation before any game launch.
  - Primary evidence: fail-before/pass-after isolated translator/GPU checks and
    scoped source comparison, followed by matching namespace preparation.
  - Status: verified
  - Evidence: patch SHA256 712105e1b8e516eac40dafe0177ad34481a5163cbe196eebfdfcea6a81294afb.
    50561d9 implements the four named fixes plus applicable swizzle, resinfo and
    packed-signature gaps; scalar wide-load guard is not applicable. Donor helper
    and wave-flow architecture adapted, cube face count 6 preserved. Native
    273/0/6 ignored, Windows batch 9/0, resinfo 1/0, both packed-signature checks
    and all ten existing split/console-flow checks pass. Signed/split/fixup,
    resinfo and interpolation failures reproduced before. Broad packed filter
    has one unrelated f16 failure, identical on clean 414ef60. Source pushed;
    matching native release/Windows release/diagnostics builds now pass.
    Final post-review preparation completed for code through 360a23d: namespaces
    d31e24d39693c6e1 / 261fa3ce7c86b0a8, actual runtime target 32–64/full heaps/
    native16 confirmed with all supported recipe shader entries hit, no misses.
    Card arm shares baseline identity. Binary SHA manifests validate. Prior
    superseded preparation caches retained, no old opaque blobs copied.
- R17: Correct ResourceDesc1 ABI and allocation_info2 array stride.
  - Source: fresh user review P0; weaselrock ddbe09896aa0 resource.rs.
  - Acceptance: confirm flat 64-byte layout (flags 48, mip region 52), regression
    using several independently encoded descriptors; preserve ResourceDesc ABI.
  - Primary evidence: layout/SDK comparison and allocation_info2 multi-entry test.
  - Status: verified
  - Evidence: 1398977 flat 64-byte ABI, flags 48/mip-region 52, SDK comparison,
    independently encoded three-record allocation regression; Windows resource
    suite 11/0. Original ResourceDesc remains 56 bytes; no temporary Vec needed.
    Native GPU test build still has unrelated existing platform/cfg errors.
- R18: Verify pending work and Xbox DirectStorage Close semantics before changing.
  - Source: fresh user review P2; weaselrock ddbe09896aa0 dstorage.rs.
  - Acceptance: distinguish unsubmitted/held/submitted/running work at Close;
    change completion semantics only with confirmation, not donor guesswork.
  - Primary evidence: Xbox IDStorageQueueX::Close documentation and focused
    pending-read/status regression; later live close counts if reached.
  - Status: verified
  - Evidence: public Microsoft Xbox Series docs explicitly require Close to
    block until ALL enqueued requests complete or fail. Boxon clears pending
    queues/statuses. df05b57 drains unsubmitted/held/submitted/running work and
    statuses with existing waiter accounting. Regression fails before with
    E_PENDING, passes after; full Windows HLE 150/0/1 ignored. Old logs have no
    live Close counts; new lines log each queue category at nonempty Close.
- R19: Eliminate vacuous wave GPU passes and assess tile heap occupancy separately.
  - Source: fresh user review P4.
  - Acceptance: no empty zip masquerades as GPU execution; report actual supported
    widths/case counts. Measure live/committed/free tile capacity rather than
    inferring leak from total VRAM.
  - Primary evidence: batch GPU execution counts and tile allocator source/stats.
  - Status: verified
  - Evidence: ed5ee0d removes empty-vector success and asserts supported-width,
    input/readback/dword counts. Actual hardware: wave32 36 + wave64 36 gather/
    scatter dispatches, 29 other cases; batch 9/0, native 273/0/6 ignored.
    360a23d adds nonblocking tile occupancy decomposition (assigned/reusable/
    deferred/unused/committed and idle/low-occupancy heaps), no allocator change.
    Occupancy and existing fence tests pass. Retained 32 MiB heaps with 64 KiB
    slots are not a monotonic leak verdict. Baseline final occupancy is
    60931/61440 assigned, zero reusable/deferred, 509 unused, zero idle heaps:
    primarily assigned shadow copies, not mostly empty/fragmented retained heaps.
- R20: Make the requested startup Enter reproducible without desktop-wide input.
  - Source: latest user "подумай как там кнопки самому нажимать ... Enter ...
    что бы загрузка в игру пошла".
  - Acceptance: one process-contained Enter through existing Boxon scripted
    input (focused X11 only if unlocked/viewable), captured before/after and
    present in input recording; loading progresses without the user. No movie
    skip, continuous key spam or replay/input replacement; never unlock desktop.
  - Primary evidence: game-only captures, injection log, input JSONL and loading
    milestone in the same bounded run.
  - Status: verified
  - Evidence: earlier records actually contain manual Enter at 18.565 s baseline
    and 31.251 s marks-off. Prior claims of input-free startup were incorrect;
    automated continuation must replace this manual dependency before overnight A/B.
    First night attempt found the user desktop locked and Xwayland window
    unmapped: no X11 key was sent. Existing VICTORY_KEYS=20:Enter / KEYS_FILE
    already feed only the title even without focus and preserve recording;
    existing diagnostics VICTORY_CAPTURE can capture only the game resource.
    Revised night-merge-before-internal-022110 records Enter at 20.422 s;
    frame-679 before the pulse is black, frame-2048 after it is a loading
    illustration. Desktop remained locked; no XTest, focus change, unlock,
    new input mechanism or runtime source edit. This verifies loading only,
    not controllable gameplay.
    Follow-up 022642 disproves fixed-delay reliability: recorded Enter/A at
    20.524 s, but capture remains at actual ACCOUNT PICKER / PLAYER A prompt.
    Never call its 165 fps/low memory a speedup. Driver now waits for a fresh
    internal capture matching that confirmed footer, then appends one Enter to
    existing KEYS_FILE. External template/glyph/colour matcher passes two
    positive prompt frames and three negative black/loading/3D frames. Actual
    night-merge-after-prompt-023342 rejects the black frame at15 s, matches the
    actual account footer at25 s (IoU1/colour error0), requests exactly one
    Enter. Input record has Enter/A at23.900 s and release24.105 s; Resolve
    begins at02:34:47.426+03, with desktop still locked. Verified title loading,
    not control or world correctness.
- R21: Run evidence-driven overnight prototypes, validated commits and pushes.
  - Source: latest user "профилируй/прототипируй и улучшай всю ночь, ставь себе
    там цель ... и коммиты пуши делать".
  - Acceptance: measured resource/frametime causes, smallest supported fixes
    tested and pushed, negative results and unresolved correctness explicit.
    Overnight timebox ends 09:00 local (+03); do not equate it with wider goal completion.
  - Primary evidence: correlated profiles/resource series, targeted regressions,
    bounded isolated comparisons, commit IDs and morning report.
  - Status: verified
  - Evidence: overnight stop inspected at09:25+03: no game/build/profiler children;
    both automations are done, not resumed. Same-session continuation through09:00
    ended; the morning evidence is consolidated in docs/linux-rdna2.md. Earlier:
    no new agents. Tested/pushed SIMD merge deb2d95 reduces measured copy-back
    CPU cost; metadata batching79c35db preserves owner/dual guards, passes31
    Windows checks and old/new/reverse runtime control gates. Native allocation
    component shows about64 MiB less metadata per2M owners; whole-game physical
    savings/FPS remain workload-confounded. Separate marks/sweep negatives and
    coherent basic control are recorded. Early-stop report below preserves the
    unresolved performance goal. R22 is a separately authorized post-cutoff stage.

- R22: Establish an isolated, machine-readable RADV/RGP AgentOps workflow.
  - Source: latest user "RGP isolated — approved ... Продолжай E2E".
  - Acceptance: inspect official AMD RGP/RDTS CLI/API/export/headless support;
    validate synthetic capture and structured offline analysis before one bounded
    tutorial-gated game trace. Investigate occupancy/VGPR/stalls/memory/cache,
    barriers/queues/ISA and pipeline-to-guest-hash mapping, explicitly distinguishing
    unavailable or unvalidated metrics. If official interfaces are insufficient,
    investigate existing RGP/RDF parsers rather than duplicate the profiler.
  - Primary evidence: pinned external tool identities/help, synthetic/game traces,
    JSON/CSV exports and attribution/limitations in docs/linux-rdna2.md.
  - Status: in_progress
  - Evidence: official RDTS2026-10-02-1872/RGP2.7.1 staged externally, no setup or
    service run. RGP bundled Qt has no offscreen plugin; system-Qt offscreen
    --help times out, not a demonstrated analysis API. Official RDP CLI is capture,
    not offline analysis. Latest user pins FireBurn/OpenRGP655a855433e33de5a846ed3f67be1bd3dadff2b3
    as primary headless donor. Headless build passes; bundled RDNA2/RDNA4 decode
    tests pass, full ctest2/3 because container_walk hardcodes absent author files.
    Bundled RDNA2 fixture55 traced waves/4016 instructions matches AMD0.1.6 via
    existing tools/rtd adapter exactly for wave fields/categories and every
    instruction time/duration/stall. Existing bindless GPU test passes and yields
    3 RADV traces:2 traced waves/34 instructions in submit0, zero traced in1/2.
    All native streams decode with no desync/unknown/incomplete waves. Cross-check
    against AMD matches all three, including zero-sample limits. JSON/CSV/ISA/SPM
    exports work; legacy CLI tokens uses a different tokenizer and is not the
     native quality gate. Read native SqttDecode quality via thin external API export.

- R23: Validate an isolated patched Mesa/RADV baseline on RX 6700 XT.
  - Source: latest user dedicated Mesa RECON; artifacts/builds in `.artifacts`,
    system Mesa unchanged; P0 AnyXboxX4309c955 memory-model image-intrinsics fix,
    P1 stock26.3.1 comparison, P2 separate lazy-L2 investigation, P3 future-backend
    comparison only. This explicitly supersedes the earlier new-driver deferral.
  - Acceptance: after the current R22 gameplay capture attempt, establish actual
    VKD3D descriptor backend; build matching stock/patched drivers, test existing
    GPU regressions and a cross-wave image/texel-buffer coherence reproduction
    with isolated `VK_DRIVER_FILES`/caches; retain RAW_TYPED_LOADS without contrary
    evidence. Adopt the validated patched driver as process-local working baseline,
    retain stock control and document correctness/hardware/performance limits.
    Investigate lazy-L2 independently (Navi22, barriers, indirect/queue/readback),
    not as part of the P0 correctness arm. Compare future DMA-BUF/placed/xmem
    semantics without importing that stack or Windows presets.
  - Primary evidence: pinned source/patch/build manifests under ignored
    `.artifacts`, stock/patched coherence results and existing GPU checks,
    bounded phase-gated game/RGP observations and documented adoption decision.
  - Status: in_progress
  - Evidence: matching26.3.1 stock/patched RADV-only Release builds/install-prefixes
    pass in `.artifacts/mesa`; archive SHA verified, P0 patch byte-identical to
    donor, separate source trees/builds. Both load via process-local VK_DRIVER_FILES
    on NAVI22 and advertise descriptor_heap. Final nonvacuous reproduction: stock
    typed68608/raw-setting67584 stale reads of163840 each, patched0 in all3 cases;
    image case0 on both. Every lane's8-round completion marker checked on each
    dispatch. Existing bindless1 + d16 typed/raw2 pass on both; native shader273/0/6
    ignored, Windows test build passes. Ignored default input profile now selects
    patched driver with fresh external caches; system binary/profile retained.
    No runtime executable rebuilt. Ordinary/RGP/repeat matching warm passes:
    2877 recipes/2842 supported/35 unsupported, repeat3096 DXIL hits/0 misses;
    backend2544 identifier successes/10 compile-required fallbacks. New-driver
    synthetic bindless/RGP/all-SE native quality and AMD0.1.6 agree (all3 tiny
    captures have0 instruction samples, not nonzero timing evidence).
    Patched-frame103301 completed300 s/124, helpers0/0 and binary/driver/HUD
    integrity passed. Movement tutorial6051 IoU1/error1.08 gates16 recorded L/S
    pulses and coherent camera/room response6088/6119. Trigger10:36:54 saves
    frame6124 RGP687084388 bytes. Native quality export times out180 s before
    JSON; official AMD0.1.6 decodes in9.60 s but reports3 info records whose
    codes must be checked before metrics. P2 guard is false on Navi22 (noncoherent=1),
    so exact lazy-L2 donor path is a no-op here and is not imported. P3 remains
    a comparison only, not an approved Wine/VKD3D/memory-backend replacement.

### Constraints
- One agent, no subagents. Latest user instruction authorizes further game
  launches without repeated prompts; preserve bounded diagnostic runs.
- Preserve commit 73365cc keyboard/mouse, record/replay, diagnostics, local
  Proton prefix, saves, settings, MangoHud configuration and persistent caches.
- Boxon stays the runtime; isolate graphics-stack changes, donor attribution,
  atomic subsystem commits and pushes. No game-file edits or tracked assets,
  private paths, dumps, screenshots or proprietary binaries.
- Priority: compatibility → correctness → startup latency → sustained performance.
- Latest RECON execution order: finish wineserver A/B, reassess graphics, then
  P1/P2 independently. Never combine all directions into one experimental run.
- Latest user instruction supersedes intermediate game experiments: implement
  all justified donor transfers and complete offline validation/preparation
  BEFORE ANY NEW GAME LAUNCH. The already-running P0 B run has now ended.
  Later WRITE_MARKS/budget variants remain separate controlled configurations.
- A5: COMPUTE_WAIT already exists; measure real waits and classify dropped work
  under R10, do not add a second wait switch. Correct image before overhead.
- Overnight: serialize builds and profiling; one game at a time, normally 300 s,
  at most 600 s for a stated falsifiable need. No new runs after 08:45 +03.
  Use immutable launch-script copies; never edit a shell script while it runs.
   Stop/report at 09:00 +03, or earlier if no approved falsifiable action remains.
   That overnight window has ended. Latest explicit R22 authorization permits the
   new isolated profiling stage after cutoff; do not recreate overnight schedules.

### Non-goals
- Whole xmem integration; unrelated architectural/performance R&D. Measured
  profiling of the observed scene is now explicitly authorized under R9.
- Fresh P3 original-RT/spilled-root/BVH readiness package is explicitly deferred
  until the non-RT baseline is stable; current 35 unsupported programs remain
  tracked, not silently reclassified or addressed by importing that package now.
- Inferring gameplay progress from Present/FPS/loading screens.
- Session-wide skipping of story movies; inventing game phase/address hooks.

## Change Envelope
- Loader import resolver/Bink adapters, formats BC decoder, GPU/shader cache and
  narrowly supported RDNA2/lighting fixes, runtime CLI/preparation scripts/docs.
- Donor sources and diagnostic/proprietary artifacts stay in external cache;
  personal game/profile/runtime paths stay in ignored configuration.
- Latest R23 exception: user explicitly requests Mesa sources/builds/artifacts in
  ignored `.artifacts/`. Use process-local driver selection and separate caches;
  no system installation. Analyzer/capture/proprietary assets remain external.
- Measured copy-back/descriptor-retirement/resource-reclamation paths and focused
  startup input via the existing helper are included by the latest R11/R20/R21
  instructions. Do not weaken fence/frame lifetime guards to lower a counter.
- Matching-commit wineserver-only A/B is explicitly authorized by latest P0;
  preserve stock binaries/backups and never replace the whole Wine/driver stack.
- Latest donor links: CaullenOmdahl/boxon-radv-runtime patches/wine-cachyos/
  wineserver-views-rbtree-r23.patch; BrayanOfficiel/VIctory-linux scripts/
  proton-viewtree.sh; weaselrock/Victory-RDNA3-LINUX docs/proton.md;
  EpicCrash05/victory-amd-6700xt crates/victory-gpu/src/{residency.rs,texture/ahead.rs};
  maakiopus/Legendary docs/20fps.md. Pin inspected revisions in evidence.

## Current Checkpoint
- Latest user decision: **R22 isolated RGP/RDTS E2E analysis is approved after
  the overnight stop**. No overnight schedule is resumed. First stage the official
  analyzer outside the repo with isolated tool configuration, inspect its CLI/
  headless/export support and validate one synthetic capture plus actual offline
  analysis. Do NOT run driver/setup/root/service scripts, replace drivers, change
  global GPU settings or unlock/capture the desktop. Only after that gate and
  matching target/config checks may one bounded game trace be collected. The
  previous tooling pause/report below is historical, not the current blocker.
  At09:27 ScreenSaver.GetActive returned false; no unlock/lock/focus/input was
  performed by this agent. Continue using only game-resource captures and KEYS_FILE.
- R22 current next action: synthetic/AMD0.1.6 gate above is passed. First300 s
  gameplay attempt093848 ended124, observer0/profiler1: no Resolve/tutorial, no
  input probe or RGP trigger/capture. Prompt Enter is recorded at33720 ms. Images
  remain loading art; hundreds of pending pipelines and20–34 s pipeline waits
  explain a failed scene gate, not a GPU-profile result. Config/full-target/SHA
  passed, but prior full warm did not use RGP flags. Pinned VKD3D
  device_workarounds.c:467–476 detects EXACT MESA_VK_TRACE="rgp" and forces
  DEBUG_UTILS plus APP_CACHE_ONLY/NO_SERIALIZE_SPIRV/IGNORE_SPIRV. Warm cannot
  persist that policy away: its verified timeout1114979 was stopped with targeted
  SIGINT (exit130), no broad kill. Equivalent Mesa list `MESA_VK_TRACE=rgp,`
  + explicit VKD3D_CONFIG=debug_utils passes the same synthetic test, enables RADV
  capture while VKD3D logs ordinary disk-cache load/merge and no forced override.
  Native/AMD0.1.6 comparison passes again (new tiny trace has0 instruction samples;
  earlier2-wave/34-instruction nonzero comparison remains the timing evidence).
   Matching full warm passed:2851/2851 matched,2816 loaded,35 unsupported,
   0 built/missing shaders/shader misses,3074 shader hits. Repeat in a new process
   passes2874 matched/2839 loaded/35 unsupported/3094 DXIL hits/0 misses. Existing
   VKD3D pipeline_library_log exposes identifier/creation feedback; backend reuse
   is NOT inferred from the Boxon loaded count. Mesa RGP capture_shader_stats also
   changes keep_statistic_info in the RADV key (latest user source confirmation).
   Game095051 ended300 s/124, helpers0/0, integrity passed; it reaches coherent
   room/tutorial but no trigger/.rgp. Recorded Enter17863 ms was NOT requested by
   observer (keys.txt empty); sent=false incorrectly suppressed tutorial checks.
   External observer now allows the existing fresh tutorial/control gate regardless
   of startup-input ownership (mock regression and real tutorial/loading scores pass).
   Fixed-gate100308 ended300 s/124, helpers0/0, integrity passed; observer Enter23856
   ms is recorded. All13 fresh tutorial probes refuse; no finite probe/trigger/.rgp.
   Captures show room progression and input record contains other keys not requested
   by observer; do not claim autonomous control or hardware metrics for this run.
   Latest user prioritizes R23: matching26.3.1 stock/patched builds now pass.
   New cross-wave tests reproduce stock failures and pass patched with per-lane
   execution sentinels; existing bindless/d16 and native checks pass (see R23).
   Patched driver selected by ignored default profile; fresh external Boxon PSO,
   VKD3D and Mesa caches, only declarative recipes copied, no opaque cache transfer.
   Ordinary/RGP/repeat offline warm is complete and new-driver synthetic RGP gate
   passes (0 instruction samples; prior nonzero AMD validation remains separate).
   One300 s patched-frame103301 game completed with unchanged79c35db executable,
   fresh config/full-target/binary+driver SHA checks and same128 MiB/SE timing-on
   capture mode; PER_SUBMIT unset. Two consecutive system attempts lacked
   capture: no blind third system rerun. The observed later cellmate tutorial is
   now an exact alternate template in the same helper (2 positives/5 negative
   loading/menu/cutscene frames pass, thresholds unchanged); it does not bypass
   fresh capture or finite KEYS_FILE control. It now passes the ORIGINAL movement
   tutorial and saves one687 MB RGP after finite recorded control. No new game is
   needed. Native quality export hits180 s timeout without JSON. Container-only
   info succeeds:2 SE/528895712 SQTT bytes/2005 CO+PSO+loader/394 queue events/
   14 derived-SPM counters. A25 s CPU diagnosis samples72.53% in native decode_sqtt,
   RSS6.84 GiB already; container loading is not the blocker. Official AMD0.1.6
   decodes in9.60 s/RSS1.34 GiB with112238 traced waves/124645705 instructions,
   but3 info codes require checking and PCs are unidentified. Next use the existing
   AMD adapter per SE to expose those codes; OpenRGP container/SPM + existing PAL
   reader can be used without the impractical full native walk. No custom decoder.
   Last10 interval frame160.15 ms/prepare61.3/copy22.55, PSS9082 MiB last;
   process swap405 MiB appeared, unlike older zero-swap controls. These are
   diagnostic/history-confounded figures, not patched-driver FPS improvement.
   R22 remains open; exact guest indexing/labels and hardware bottlenecks pending.
  Touch RADV trigger only after confirmed tutorial/control.
  PER_SUBMIT must be unset for gameplay (synthetic showed it captures EVERY submit).
  Export measured occupancy/stalls/derived-SPM/queues/ISA, preserve units/sampling
  limits and distinguish exact guest attribution from heuristic ISA matches.
  No runtime source/performance change is justified yet; analyzer/core stays external.
- Closes R11/R20/R21; R12 remains separate. Full transfer/offline gate was
  verified and pushed as 9c59768. Baseline review-baseline-20261130-015813 ended
  at 300 s (124), captures and both CPU profiles are usable; no correct world.
- Fix process-contained automated Enter and immutable run harness first. The marks-off
  020457 arm reached defective cutscene and saved OS/perf/video/input evidence,
  but its final shell reparse (script edited while running) truncated runtime.log
  and returned 127. This is harness failure, NOT a measured game crash/pass.
  Repeat only after the harness fix, with builds/profiling serialized.
- Night merge-before 021554 did not get startup input/capture: desktop is locked,
  Xwayland window unmapped; no desktop unlock or injection attempted. Master
  nightly driver now uses existing VICTORY_KEYS=20:Enter and input recording,
  plus internal game-resource captures requested with want files. Revised old
  binary run night-merge-before-internal-022110 completed at 300 s (124), both
  observer/profiler exit0. Fixed-delay Enter worked once but the following
  022642 new-runtime arm stayed at account selection (profiler correctly refused
  a scene sample); no runtime performance comparison is possible from it.
  Prompt-aware merge-after-prompt-023342 completed at300 s (124), observers0/0.
  Actual prompt matching gates one KEYS_FILE Enter; R20 verified. Both old/new
  scene samples are usable; see measured result below. No build/profile overlap.
- Copy-back prototype: merge_gpu_writes_mut_avx2 was 8.12% of all baseline late
  CPU samples (1096/13499, zero lost; partial ~28 s capture at run end).
  Changed blocks previously repeated scalar reads/writes of WC memory. SIMD
  blend preserves GPU-wins conflicts and exact dirty byte span; existing parity
  matrix passes natively/under Proton. Release/diagnostics builds/configs pass;
  both preserve exact prepared shader identities/targets (d31e24d39693c6e1 and
  261fa3ce7c86b0a8); external binary/PDB SHA manifests validate. Clean late
  profiles: merge self742/6725=11.03% →181/6648=2.72%, both zero lost.
  Last10 report medians: copy-back28.55→15.30 ms/f at35.9→36.35 MB/f;
  frame224.05→175.60 ms, NOT a controlled same-scene FPS ratio. PSS peaks
  9819.6→9923.3 MiB: no RAM-reduction claim. Geometry remains defective.
- Memory experiment after a clean comparison: existing SWEEP_TILES=2 only for
  old tiles backed by unmapped title memory, isolated from marks/card settings.
  If no eligible tiles, do not enable unsafe age-only mode 1 or lower lifetimes.
- Before attributing a budget effect, expose the existing CARD_BYTES pair in
  memstat and a memory-only one-shot of the existing texture census (avoid
  wantall's render-target dumps). First no-policy-change diagnostics builds pass
  (external boxon-night-memory-evidence), not yet used in a game. Fresh complete
  flow tracing finds an additional concrete RAM-accounting gap: pool_bytes()
  counts only free large POOL buffers, not live sparse snapshots or TILE_POOL.
  With WRITE_MARKS filtering, copy_back_done deliberately retains s.before.
  Nonblocking active/pooled tile snapshot bytes are included in1443e77;
  serialized release/diagnostics v2 builds/configs, exact
  baseline/marks-off target keys and binary/PDB SHA manifests pass in external
  boxon-night-memory-evidence-v2 (v1 retained). Marked memory-baseline-024511
  completed at300 s (124), observers0/0:55 resource samples,52 nonbusy snapshot
  samples, live sparse snapshots grow to891 MiB while both idle pools are0.
  Both memory-only census requests consumed:40 groups+summary each, no target
  dump files. Card/hash bytes are0 throughout; R14 current-baseline no-op.
  Diagnostic increment1443e77 is pushed. The already-requested isolated R12
  memory-marks-off-025627 arm completed at300 s (124), observers0/0, with this
  same binary/census and prepared261fa3ce7c86b0a8 namespace. Snapshots last:
  4 MiB active+269 pooled versus891 retained; PSS peak9334.2 versus9811.6 MiB.
  Cost:664079 MB new snapshots versus934.5 MB, copy-back interval median185.6
  versus17.9 ms/f; 69.22% late self CPU is memcpy+slice comparison. Keep marks1
  default for now; no shader-emission defect has been isolated.
  Phase600-030626 completed at600 s (124), observers0/0,109 resource/84
  nonbusy snapshot samples. Snapshots0 active+278 pooled MiB at last sample;
  PSS11241.0 peak→10164.3 last MiB, tileheaps4832 MiB with76868/77312
  assigned; local12018/system6371 MiB final. Small snapshot capacity does NOT
  prevent later physical pressure. Newly copied snapshots1293763.2 MB.
  VISUAL: both arms have coherent hands-up frames. Off5157 has a coherent car
  exterior,5512 is white,5677 is a clear office close-up. Marked5667 is an
  overexposed close-up, previously mislabelled car interior; exact camera/phase
  equivalence remains unproven. Marked office-031735 completed300 s (124), helpers
  0/0: dense captures5220–5842 show coherent jail-room gameplay, not the expected
  office phase. Move-around/camera tutorial appears at5404–5459. No control input
  beyond one prompt-matched Enter yet. Persistent title progression/cache history
  changes phases between launches; never equate frame numbers or elapsed seconds
  across these runs with identical scenes. This disproves a persistent marks-on
  rendering failure; it does not prove all earlier corruption is resolved.
  World-control-032404 closes R7's basic scene control gate: prompt5579 matched,
  sixteen finite pulses recorded as slot4 rx=1/ly=-1, captures show camera and
  locomotion response (see R7). No desktop input. Still only4.1–5.1 fps late.
  R11 sweep-unmapped033110 completed300 s (124), helpers0/0, same v2 baseline
  executable and matching startup/tutorial-gated control schedule; visual/control
  response remains coherent. Four fence/reinsert/occupancy tests and full prepared
  identity pass. Mode2 returns12461 tiles cumulatively (778.8125 MiB of slot
  capacity); assigned49603 peak→46834 last,2769 reusable. Heaps stay3104 MiB,
  final idle heaps0, active snapshots885 MiB unchanged. PSS9883.0→9854.7 MiB,
  local12023/system3653 MiB last; no isolated physical-memory/FPS win inferred
  from different live workloads. Leave mode2 an experiment, not a new default.
  Next scoped prototype: descriptor keep_owner_batch already collects outgoing
  COM/texture owners into vectors, then individually boxes/enqueues each owner.
  Backlog remains2.26 million retirement records even in this coherent scene.
  Retire those existing vectors as one owned tuple, with the same submission +
  32-presented-frame guard captured AFTER collection (never earlier). This only
  targets queue/Box metadata, not GPU resource lifetime/residency. Add a focused
  owner/dual-guard regression because current descriptor tests miss that case;
  existing descriptor checks, serialized builds/config/full identity validation
  then baseline300 s compare against032404, SWEEP back off and marks/card fixed.
  Judge actual PSS/allocation effects, not the smaller container count alone.
  Prototype source is in descriptor/host.rs + host.rs. Windows
  guard/ownership1 and existing descriptor30 tests pass; serialized release/diag
  builds, configs, full prepared target identity and binary/PDB SHA checks pass.
  Artifacts: boxon-night-retire-batch. Retire-batch034400 completed300 s (124),
  helpers0/0, with matching finite control/visual response. Records peak974701
  vs2223852 in032404; PSS peak9784.6 vs10161.5 MiB, but tileheaps3008 vs3264
  and uploads988 vs1092 MiB final differ. Do not attribute the entire377 MiB
  PSS change to this patch. An isolated native allocation check with the exact
  production Retired layout/guards and identical2M pointer-sized owners measures
  live requested bytes83108864→16000176 (about64 MiB metadata reduction),
  enqueue allocations2000020→2, every owner retained through both guards.
  Reverse old-v2 arm035154 completed300 s (124), helpers0/0, same control:
  records return to2218085 peak/2201898 last, versus974701/971214 new. PSS
  peak9930.2/last9827.4 versus9784.6/9784.6 MiB new; final anon6910.7 versus
  6880.8 MiB. First old arm's much larger PSS is partly workload/history drift.
  Reverse old frame201.05 vs new202.35 ms interval medians: NO FPS improvement
  claim. Component allocation reduction and owner lifetime are validated;
  commit this narrow metadata fix, not a broad leak/VRAM fix.
  Next closes remaining R12 phase uncertainty: new validated binary marks-off
  in its already-prepared261fa3ce7c86b0a8 namespace, after fresh config/full-key
  checks.600 s specifically to seek the same jail-room tutorial/control phase;
  extend tutorial gate/captures only within that fixed bound. Compare actual
  matched gameplay images/input and memory/copy cost with new marked034400.
  If no same phase within600 s, record the comparison limit; do not infer an
  emitter defect or extend again. All other settings fixed, SWEEP0/card unchanged.
  Metadata fix79c35db is pushed. Final marks-off-world600-035844 completed600 s
  (124), helpers0/0,111 resource/74 nonbusy snapshot samples. Same jail-room
  tutorial/control phase reached (5456 before,5471/5486 response,6201 coherent
  guard/room). Last snapshots265 active+14 pooled MiB, PSS9169.1 peak→9158.1
  last, swap0, tileheaps2912 MiB with46255/46592 assigned. Copy-back105.55 and
  prepare178.25 ms/f vs marked20.5/54.45; new snapshots1498165.6 MB over600 s.
  R12 verified as a negative emitter-defect hypothesis in this scene. Keep marks1,
  SWEEP0, card unchanged. Saved marked gameplay last10 medians are202.35 ms/f,
  including123.85 ms labelled on-GPU,54.45 preparing and20.5 copy-back. That
  on-GPU field measures host execute/wait elapsed time, NOT shader timestamps.
  R21 GPU-timing041259 completed300 s (124), helpers0/0, with coherent room and
  finite control; existing host clock test1 and config/full-key checks pass.
  50 timing reports, last10 median126.4 ms/f: indirect51.79, dispatch50.27,
  mesh12.50, draw8.85 ms/f; largest named pipeline5.62 ms/f. This is distributed
  GPU work, not one isolated shader or merely host waiting. Timing mode waits
  each list/adds queries; its250 ms frame median is NOT a normal-baseline ratio.
  Actual marked034400 sparse VRAM tiles are960 MiB, demoted4506/promoted954,
  local11909 of12272 MiB: placement is applicable, unlike zero-byte CardState.
  Next R11 isolated built-in VRAM_TILES_MB=0 comparison, same GPU_TIMING query
  mode/binary/namespace/control schedule as041259. This forces normal cached-L0
  tiles from the start, not eviction or shorter lifetime. Existing cfg(test)
  tests already use the L0 path; fresh config/full-key validation first. Expect
  zero L1 bytes and compare timestamp/VRAM/GTT/copy tradeoff. Keep default if no
  repeatable benefit; no DRED/STEP, sweep, mark, card or driver change.
  Tiles-l0-timing042018 completed300 s (124), helpers0/0, full identity/config
  matched and coherent tutorial/control preserved. In the matched query arms,
  L1 bytes832→0 MiB, GPU timestamps126.4→126.1 ms/f, PSS last9726.2→9722.1
  MiB; local11964→11444 MiB while system4398→5035 MiB. Dynamic local budgets
  also differ12272→11967 MiB. This is a placement tradeoff, not a memory/FPS
  improvement. Reject the override; normal tiering remains unchanged.
  No further narrow correction follows from these traces. Do not cycle through
   more presets/pass skips or weaken guards. R22 now authorizes isolated
  third-party AMD RGP analysis tooling; see current checkpoint above.
  Baseline sparse-write
  counters total1.78 TB declared ranges but only934.5 MB of new snapshots:
  retaining891 MiB is demonstrably reused, not automatically wasted/leaked RAM.
  Current complete baseline has no card-engine-ready/placement log; source
  routes default sparse buffers around CardState. A card-budget run without
  actual live card bytes would be a misleading no-op.
- Profile attribution uses GUID-matched external PDB local/global procedures;
  save Wine perf maps BEFORE process exit. Windows stack unwinding is incomplete.
  Keep atomic tested commits/pushes and update this checkpoint after each result.

## Current State
- Source79c35db includes tested, runtime-validated descriptor-vector retirement;
  no uncommitted source. Last reverse old run035154 confirms record-count return
  but no FPS improvement; physical-memory limits are stated above. Active next
  evidence marks-off-world600 is now complete and closes R12 without an emitter
  change. Remaining work is evidence-led sustained performance/physical pressure.
  GPU-timing041259 exposes distributed GPU work; isolated L0 placement042018
  is complete and rejected. No active game/build. Existing ordinary profiles
  remain marks1, sweep0, default tile placement; the diagnostic overrides were
  per-process only, not written into the ignored baseline configuration.
- Latest world-control032404 verifies basic camera and locomotion in a coherent
  jail room through the existing keyboard-to-pad/recording pipeline.55 resource /
  50 nonbusy snapshot samples: active886 MiB, free0; PSS10161.5 MiB last/peak,
  swap0; tileheaps3264 MiB,51790/52224 assigned; textures8883→7697 MiB,
  upload2738→1092 MiB; driver local11752/system4209 MiB last. Captures/prompts
  add overhead: no controlled FPS ratio. SWEEP2033110 now confirms eligible tile
  returns without proving a physical-memory win. Descriptor-vector retirement is
  now79c35db; sweep is back off for the current isolated marks comparison.
- Latest baseline: 55 resource/58 OS samples; final tile heaps 3840 MiB,
  assigned 60931/61440 slots, zero idle heaps. Host textures 9388 peak →6667 MiB
  final, upload 2352 peak →1622 MiB final; retirement backlog drains as well as
  grows. Outstanding submissions normally <=1; no growing GPU flight backlog.
  PSS peak 9929.9 MiB →9382.2 MiB last sampled; VmSwap peak0.621 MiB.
  VRAM pressure/GTT spill is real but low FPS also has CPU copying, streaming,
  shader worker and occasional 1.2 s/frame compute waits. No leak-only attribution.
- Clean unattended old-runtime baseline (022110): late 30 s/99 Hz profile
  6725 samples, zero lost, merge self742/6725=11.03%. PSS peak9819.6 MiB,
  final9499.3 MiB; texture9065→7424 MiB, upload1850→1675 MiB, tileheaps3936 MiB
  with60750/62976 assigned and1572 reusable slots. Retired2225637→1019974.
  Last10 interval median224.05 ms/f, copy-back28.55 ms/f; not frame-weighted,
  not an FPS ratio. Capture4968 still shows damaged car/geometry, not a pass.
- New vector runtime (023342): 6648 late samples, zero lost, merge181=2.72%;
  last10 interval copy-back15.30 ms/f at36.35 MB/f. PSS peak9923.3 MiB, final
  9241.9; texture9050→6827 MiB, upload1879→1501 MiB, tileheaps3840 MiB. This
  validates lower copy CPU cost, not reduced peak RAM or a correct world.
- Extended marked memory baseline024511: PSS9811.6→9003.4 MiB peak-to-last,
  process swap0; texture9366→6553 MiB, upload2268→1381 MiB, tileheaps3744 MiB,
  assigned58958/59904, no idle heap at end. Active sparse snapshots891 MiB,
  free tile/large pools0; this retained component is real, not the whole RAM.
  Census at160/260 s: target/write textures4178→4179 MiB stable; largest BC1
  2048²/mip10 group1075→542 MiB. Physical pressure mixes live targets, streamed
  resources and copies; no monotonic leak or policy fix is established.
- Earlier runs were not unattended: input records include manual Enter. User
  explicitly requests autonomous startup now. No source-level intro skip returns.
- Same-session overnight continuation aut_2299b3e500017uakLhp5Jdn7gr and morning
  stop/report aut_229a39ef6001PD1Qwy5UZNWOBc are both done (09:25 check).
  External nightly driver/helper are syntax-checked and use run-local immutable
  launch snapshots and a single-run flock. X11 helper now refuses input on a
  locked/unknown desktop or unmapped window; use existing runtime-only key and
  game-resource capture mechanisms for locked-desktop overnight work.
- Pinned vkd3d pair/Wine/RADV, prefix, saves, input/replay and MangoHud retained.
  Approved run timed out at 300 s, exit 124; game/recorder/debugger processes ended.
  Game-only video is intact. 3D characters/vehicle appear through extreme white
  and purple contamination; no valid/controllable world frame confirmed.
- Guarded run compat-guards-20261130-002954 ended at its 300 s limit (124).
  Resolve/Alpha/History/Miss/Radiance/Air all logged actual activity. Scene is
  recognizable (character/yard/fences), but still visually defective and
  unplayable: late frame times 3.5–7.6 s against GPU intervals about 115–203 ms.
  Camera input recorded, but captured frame was stale relative to injection;
  movement attempt correctly refused after focus loss. Control not verified.
  No process swap (VmSwap=0 at snapshot); game-only video intact, 270 frames.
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
- Baseline profile-scene-20261130-003642 ended at timeout (124), recorder and
  profiler completed. First profiler missed main maps due perf's default map
  timeout and missed wineserver because its environment omits WINEPREFIX;
  follow-up combined profile fixed both (30 s map timeout, small mmap ring,
  server matched by prefix device/inode directory). Use the combined data.
- Short memory series (36 s): RSS 10,219,948→10,257,472 KiB, peak 10,427,184;
  maps 36,987–37,796, nonmonotonic. Does not prove a leak or rule one out.
  Larger RSS/PSS/VRAM/GTT/resource lifecycle investigation belongs to P2.
- P0 B artifacts: profile-viewtree-20261130-004855. Exact loaded server path
  verified in /proc; reflink clone differs only server+marker before smokes.
  Server SHA 2212854d03a67768496bc03c5264c9c85e33e19256c580d2b4a58f2fec067043.
  Stock SHA ae2550cd7c6c675128cffe938764f2f797eb7163ca6ca9bddf0014d7fb984b4b.
  Stock Proton remains untouched. Ignored env now selects the validated clone
  and preserves BOXON_PROTON_STOCK for rollback; subsequent runtime results are
  recorded above, without further Wine/driver changes.
- R10 implementation checkpoint: e813381 adds opt-in RAW_TYPED_LOADS and cache
  identity. Native shader units pass; typed/raw UINT/SINT/FLOAT round trips pass
  under Proton, including a 64-thread cross-wave barrier exchange. A new D16
  metadata flag prevents confusing equal-sized R16G16 and R8G8B8A8 views.
  Existing table slot metadata is reused, not ported again. Local env sets
  RAW_TYPED_LOADS=1 for BOTH native translate and Wine (Windows default stays off).
- 3f8f7ec adds diagnostic drop classes (pending/unsupported/failed/intentional
  RT/hair/user/stuck/lost), actual format-variant diagnosis, class totals before
  log truncation, and separate graphics/screen/compute wait times. Does not alter
  the existing 10 s Wine compute budget. Diagnostics regression passes.
- R10 PUBLISH_SAFE closed by 6a9c514: tag all host texture births, delay shared
  SRV/UAV slot publication in existing staging until older submissions finish,
  retry for all bound heaps (table-only included). No waits under submit/heap
  locks, dynamic-slot delay, neutral fallback or donor pool subsystem. Tests
  check completion/retry, latest-write cancellation and immediate dynamic slots.
- R13 source evidence: >512 KiB scratch_one_off and >4 MiB readback_space allocate
  a new committed buffer every call; small SCRATCH_FREE/readback chunks already
  reuse. New allocator/list creation is eager, but reset already reuses allocators.
  23e884d adds only missing oversized-buffer reuse and create/release/backlog
  counters. Pool + fallback regressions pass; no runtime/FPS gain claimed.
- R15 applicability evidence: relay_mode defaults to 0; local launches never set
  VICTORY_RELAY and show no relay-frame counters. Do not import CARD_STEPS_LEARN
  into this non-relay baseline; outstanding async submissions still belong to P2.
- Final full GPU diagnostics: current 287/14 failed/5 ignored, clean pre-transfer
  414ef60 checkout 281/14 failed/5 ignored, exact same failure-name set. New
  regressions pass. Native shader 268/0/6 ignored; formats 40/0/5 ignored.
- Ignored baseline/marks-off/card1024 configs prepared. Baseline and marks-off
  have dedicated new cache roots, preserving all old caches from two-namespace
  pruning. Card1024 changes only memory budget and shares baseline identity.
  External offline-only preparation script checks native/Wine keys and seeds
  only declarative recipes, never old opaque pipeline/early blobs. Prior release
  builds succeeded, prior preparation superseded by fresh user R16. Profiles
  use the separately prepared review roots. Final offline gate passed in9c59768;
  subsequent marked/marks-off and overnight observations are recorded above.

## R&D Handoff
- Confirmed: basic jail-room control and coherent frames, prompt-contained input,
  lower copy-back CPU cost (deb2d95) and retirement metadata (79c35db); neither
  a playable FPS result nor universal rendering correctness.35 unsupported recipes
  remain. Driver/prefix/settings/input/replay and every lifetime guard are retained.
- Did not yield a free win: marks-off lowers snapshot RAM but greatly increases
  copying; card budget is inapplicable; unmapped sweep returns logical tiles but
  does not release whole heaps; L0-only moves local use to system without GPU gain.
- Run next: R22 official-tool/synthetic/structured-analysis gate at Current Checkpoint.
  No new RT/xmem/driver package or speculative emitter/preset work is authorized
  by this handoff. See current checkpoint and blocker below.
- Check result at: latest external night-* artifacts and docs/linux-rdna2.md;
  GPU-timing-summary/placement-comparison and retirement allocation-check JSON.

## Blocker / early overnight stop (R11, R21)
- Historical, superseded by R22 post-cutoff approval. The overnight stop itself was
  respected: no analyzer/capture had begun at09:25 and both timers were done.
  Current next action is at the top of Current Checkpoint; no driver package allowed.
- Existing command timestamps show distributed GPU work (~126 ms/f across over
  1400 command/pipeline kinds); no single semantic-preserving correction is yet
  demonstrated. Current safe placement/copy variants are measured and resolved.
- `command -v umr`, `rgp`, `radeon_gpu_profiler`, `rocprof` finds no analyzer.
  AMD's official RGP README confirms built-in RADV MESA_VK_TRACE capture can be
  analyzed without replacing the driver; local26.2.6 library strings confirm the
  trace/trigger support. RDP's normal proprietary-driver capture path is NOT used.
- Former missing decision (now approved): download/run AMD RDTS/RGP analyzer
  and establish an isolated headless/export analysis path. No package was installed,
  no new driver/service, root/global GPU setting, desktop unlock or trace launched.
  A trace without a usable analyzer is not another justified game experiment.
- Historical smallest unlock: approve that isolated external analysis-tool step (not a driver
  change), or provide an existing analyzer/export workflow. Then first validate
  one synthetic capture and offline analysis, recheck matching target/config, and
  only then one bounded prompt-gated gameplay trace. Keep captures/artifacts external.
- Overnight execution paused early at this tooling/approval boundary. Both
  aut_2299b3e500017uakLhp5Jdn7gr and the duplicate morning trigger
  aut_229a39ef6001PD1Qwy5UZNWOBc subsequently became done; no child needed stopping.
  The broader goal is active under R22, NOT complete.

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
- 2026-11-30: guarded run reaches recognizable but broken 3D; all helper roles
  confirmed, no playable/control claim. User prioritizes profiling the 0 fps
  bottleneck and grants perf capabilities; R9 active on a separate bounded run.
- 2026-11-30: P0 matching-commit server-only A/B removes the dominant mapped-view
  CPU hot spot; performance/correctness objective remains open. User adds
  P1/P2 then A1–A5 and explicitly requests full justified source transfer and
  offline validation before any additional game run; R10–R15 are the next batch.

## Completion
- Prelaunch increments committed/pushed; artifact paths and validation in
  docs/linux-rdna2.md. R1–R6 verified for preparation, not gameplay.
- R8 verified; first R7 run completed without satisfying world/control.
  Follow-up game experiments authorized; no full visual recovery or startup
  speedup claimed before direct evidence.
