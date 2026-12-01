# Goal: native memory residency on Phoenix

Status: **active**. Last updated: 2026-12-01.
Authority: the user request reproduced below; root AGENTS.md; [memory problem](../memory-residency.md).
This is the execution contract for memory R&D, not a claim that migration or 30 FPS is already qualified.

**2026-12-01 priority update:** finish and promote the measured descriptor staging release,
then prioritize CPU renderer and descriptor throughput. Batch the donor ports in order
#13 → #14 → #15 → #34 and qualify the combined runtime against the staging baseline.
Keep the memory correctness and transport findings below; they are deferred, not closed.

**Next priority after the VKtory checkpoint:** [Lighting / RT-free rendering](2026-12-31-native-lighting-rt-free.md).
Finish, measure, push and promote the current renderer package first. Defer the single-array/
mutable/descriptor-heap redesign and follow-on CPU tuning; do not discard their evidence.

## Objective and execution directive

Make native Vulkan memory ownership, lifetime, transport and placement correct and efficient on RX 6700 XT / 12 GiB, with measured real-workload results. Follow evidence rather than the archive's proposed implementation order. Profile → hypothesis → independent `general` → prototype → implement → build → game/picture/measure → review → commit/push → reprofile. Continue while promising falsifiable in-scope hypotheses remain; do not mark this complete on component tests or recommendations.

## Required outcomes

- R1 — Reconcile the CPU-only archive with current main, qualify an actual Phoenix native baseline.
  - Source: RECON and initial qualification instructions below.
  - Acceptance/evidence: source/binary/config provenance, actual Vulkan device/capabilities, game picture/progression and reproducible telemetry.
  - Status: verified. Starting HEAD/origin exactly research base `27e21deaadb024d2c6acad54c67f806f22f4b60e`;
    preserved dirty input/launcher source additionally identified. Archive integrity/apply checks,
    actual native capabilities, room progression/pictures and warm quiet A1 retained below.
- R2 — Implement evidence-backed fundamental memory fixes; inspect reservation/raw-retirement and transport first.
  - Acceptance/evidence: relevant crate tests, hardware byte/lifetime checks and independent review; no new placement/migration claim without nonzero representative admission and complete consumer closure.
  - Status: in_progress. Sparse-alias, raw-retirement cap, capacity-safe self reads, queue idle,
    mesh-feature dependency and synchronous file-read invalidation have bounded fixes.
    The real concurrent-allocation discriminator and room checks passed; broader
    transport/owner/coherence closure remains open.
- R3 — Measure real gameplay correctness and performance against the initial native control, including streaming, tails and pressure; build, commit and push each qualified improvement to main.
  - Acceptance/evidence: production binary hashes, actual game checks, frame distributions, RAM/VRAM/GTT/PSS/swap/PSI, coverage and qualified comparison; commit/remote IDs.
  - Status: in_progress. Original versus `9e729d0` production quiet ABBA is measured; both mean and
    tails reverse paired direction. Continued production and representative streaming qualification
    remain open. See [production comparison](../learnings/native-production-comparison.md).
- R4 — Preserve architectural evolution, useful failures, limitations and an actionable continuation checkpoint.
  - Acceptance/evidence: this goal, referenced learnings and reproducible commands/metadata (no proprietary content).
  - Status: in_progress.
- R5 — Reduce native renderer CPU and descriptor work; bring warm renderer on-CPU time
  substantially below 33 ms per frame, then pursue the 20–25 ms range and below.
  - Source: the CPU renderer priority update below. These are CPU cost goals, not FPS promises.
  - Evidence: an equivalent warm game workload with renderer thread CPU clocks, work counts,
    slot and draw/dispatch timing, helper CPU, heap synchronization, memory gauges and a picture.
  - Status: in_progress, deferred after the [donor package](../learnings/native-renderer-donor-package.md).
    Matched pair renderer CPU 36.67 → 33.01 ms/frame, descriptor helper 11.65 → 8.65 ms/frame.
    Exact final executable observed 30.49 ms/frame CPU in a separate warm window;
    broader scenes and the 20–25 ms goal remain open. No reproducible FPS gain established.

## Constraints and change envelope

- Native Vulkan only: `greenfield/umem`, `greenfield/vkback`, Wine bridge and directly affected HLE/loader consumers. Linux/RADV/kernel and victory-shader/dxil-spirv are available surfaces when evidence warrants them; no kernel parameter tuning.
- Preserve original tracked/untracked/ignored WIP, caches, saves and title dump. Do not include unrelated WIP in memory commits. Six low-priority build jobs maximum; no competing builds/translations/captures in timing runs.
- Shared BO transport remains a candidate baseline, not an unconditional final policy. Stable guest addresses, partial/same-value stores, aliases, I/O completion and old readers must remain correct.
- Own code/tools/docs/technical metadata may be committed. No game/SDK assets, shaders, screenshots, captures, tables or saves in Git. Title dump read-only; screenshots game window only; private mixer-muted route preserved.
- User authorizes autonomous bounded experiments, launches, code changes, commits and push to main. No extra approval gate is invented. No universal FPS or memory-reduction promise.
- Updated user instruction (2026-12-01): **at most two active `@general` subagents concurrently**, replacing the previous three-agent limit. Subsequent calls stay **fresh sessions** (no reused session ID); hand off via saved reports and patches. Delegate where it saves implementation or review time.

## Starting state and evidence

- Archive: `/home/stfu/Downloads/boxon-memory-rnd-27e21de-2026-11-30.tar.gz`, SHA-256 `28a342532544732bf89d59029b86090bad28f6493b30013dc7fa43c247f34be8`.
- Extracted research: `/home/stfu/.cache/opencode-tmp/opencode/boxon-memory-rnd-20261130/boxon-memory-lab`; internal SHA256SUMS verified. No nc-lab access is needed or assumed.
- Local private evidence root (`E` below): `/home/stfu/.cache/opencode-tmp/opencode/boxon-memory-rnd-20261130/phoenix`.
- `E/original/`: initial HEAD/status, staged/unstaged binary diffs, untracked paths and private backup, config/lockfile and binary hashes, current host observations. Original dirty source is retained in place.
- Immutable diagnostic control binaries copied from native `bin/current` to `E/bin-control`. Their `commit.txt` does not describe dirty source; original snapshot does.
- Current native paths come from local `vktory.conf`, existing native prefix/store/cache and external BCPack. Do not source legacy `.env.boxon-input` profiles for native runs.

## Previous R&D: facts versus hypotheses

The archive's README, START-HERE, ACCEPTANCE and ARCHITECTURE-CONTRACT are read. The 24 reports are independent CPU/source evidence, not Phoenix game measurements.

- Existing umem already has exportable BOs, DMA-BUF CPU mappings, sparse address windows, aliases and two-timeline deferred BO destruction. GPU-only **view** is not proof of non-host-visible backing or physical VRAM residency.
- Proposed identity separates owner/allocation generation, mapping generation, backing generation and content epoch. The CPU oracle does not discover native CPU/I/O accesses or execute Vulkan synchronization.
- The forced concurrency budget model demonstrates a class of check-then-allocate oversubscription, not an observed title peak. Existing `held` may drop before actual free. Reserve before allocation and release only after destruction; preserve one destruction claimant and reaper serialization.
- Sparse external-handle/alias and direct linear-image external-memory contracts require actual device qualification. Candidate patches are not a serial queue: 0003 combines 0001+0002.
- Arena free ranges remain allocated to the driver; trimming is justified only by measured empty, retired blocks. Stable piece IDs and pending/descriptor/fresh references matter.
- Demand fault cost can dominate dense/scattered workloads. RAM/memfd UFFD results do not prove AMDGPU DMA-BUF support. A stale CPU-master replica plus value comparison cannot preserve a same-value partial store after GPU writes.
- Migration needs alias/image/I/O closure, latest bytes, explicit successful-bind publication, old-range retirement, and progress under pressure. Whole-BO retirement alone does not protect recycled subranges.
- Donor and legacy D3D12 FPS are not native Navi22 controls. Nonzero admission, actual placement and equal visibility are required for a placement experiment.

## Hypothesis decomposition / wave 1

Independent `general` workstreams, detailed reports at `E/reports/`:

1. Reservation/raw-retirement lifecycle and concurrent cap admission.
2. Sparse DMA-BUF flags/capabilities and asserted alias fixture.
3. Linear/in-place image external-memory compatibility and layout.
4. Queue/bind/readers, failed publication and subrange reuse.
5. Image arena active/free/empty retention and safe reclamation.
6. CPU/I/O producer-consumer lifetime and DirectStorage completion.
7. GDK PFN/reservation/alias identity and generation reconciliation.
8. Repeatable A/A, ABBA, world anchors and frame/pressure telemetry.
9. AMDGPU/TTM physical residency, pinning, fdinfo and eviction evidence.
10. RADV memory types, domains, export and driver budget semantics.
11. Actual Phoenix UFFD capability/event-delivery CPU probe.
12. Initial-placement discriminator, admission denominator and alternatives.

Further waves deepen measured leads and independently review implementations, concurrency and methodology rather than re-auditing everything without a decision.

## Current checkpoint

1. Staging release `ca387be` pushed and `bin/current` promoted with five matching prebuilt artifacts.
   Completed quiet C2: no fresh shader work, 49.8–50.8 ms means across both builds, no FPS win.
   [Full readout](../learnings/native-descriptor-staging.md#promoted-baseline-and-completed-quiet-series).
2. VKtory renderer package qualified against `ca387be` with one warm game pair, pooled slot
   and per-op costs, independent scheduler CPU readings, memory gauges and a final exact picture
   run after the review fixes. Direct/staged initialization and the staging release are preserved.
   #13–#15 and logical #34 ship; physical shrink would break the current shader index ABI.
   See [donor package](../learnings/native-renderer-donor-package.md) for timings and limitations.
3. Deferred by the latest request: single-array/mutable and descriptor heap research.
   Preserve `E/reports/renderer-one-heap-next.md`; no mapped-heap runtime experiment in this cycle.
   Hand the verified package baseline to the lighting goal before resuming further CPU tuning.
4. Deferred: D4 coarse RGP overflowed SQTT. Seek a bounded counter path independent of SQTT, or a verified
   locality/traffic A/B, before changing headroom or placement. D1 found no unadopted arena blocks;
   gpuprof alone cannot rank memory latency, and p99/convoy exposure remains open.
5. Deferred: keep the private buffer-backed prototype and production Vulkan limit separate. A blind 128 GiB
   RADV advertisement and a flat-only segmented application change both have concrete correctness gaps.
6. Deferred: the standalone reader receipt now passes on card. Close failed sparse publication and its
   renderer error handling before integrating the receipt into native shutdown. Pending I/O,
   subrange lifetime and content generations remain open.

Replan on validation/byte/lifetime failure, device loss, lost progression, mixer failure, or unsafe pressure. Stop own run and preserve evidence, never replace missing counters with zero. Current spare memory and pre-existing swap are host state, not attributed to Boxon without deltas.

## R&D handoff

- Confirmed: source/archive identity above, native run `20261130-233715` reached the rendered room, standard mixer cleanup passed. Diagnostic world90..180: 55.5 ms mean, p99 95.2 ms (not a warm/quiet control). See [transport learning](../learnings/native-memory-transport.md) for full interpretation.
- Did not work: default perf map timeout yielded unusable symbol attribution; archive sampler median277.7 ms/collection is too invasive for an assumed-cheap1Hz observer. One-second wrapper attempt discarded and its orphaned native prefix stopped. No memory FPS gain claimed.
- Run next: current checkpoint above; exact completed/pending labels below. The controller is
  `python3 -I -B E/quiet-run.py LABEL IMMUTABLE_BIN`, default300s, native LOCK/MEASURE/AUTOPRESS1,
  SKIP_HOLD0; output `E/quiet/LABEL`. Do not launch a competing game/build/capture during its locks.
- Check results: `E/original`, `E/reports`, native run logs/latency/telemetry; scene-keyed pictures remain outside Git.

## Current state

- Game-qualified renderer baseline: the VKtory CPU package and its `renderer-B-final` evidence.
  Previous pushed runtime: `ca387be` (descriptor staging), after `49da04f` (sync I/O),
  `d09fb63` (mesh dependency), `9e729d0` (queue idle), `d51ac71` (self reads),
  `a924493` (lifecycle), `823650f` (tools) and `7d34f96` (sparse repair).
  Immutable A=`E/bin-sparse`, B=`E/bin-lifecycle`; tools have16 passing fixtures/review.
- Lifecycle/RAII and nonblocking summary are committed. CPU22/22, GPU13/13,
  sparse14/1 ignored, vkback144/3 ignored, policy6/6; old broad-suite alignment/idle diagnostics remain explicit.
- The production `~/.local/share/boxon-native/bin/current` qualification manifest names the
  promoted hash and five verified binary hashes. `E/bin-descstage-final` remains the `ca387be`
  control; `E/bin-syncmesh` the `49da04f` control (including C1). Original input WIP remains separate.
- C1 `20261201-022857`, 360 s / exit124, quiet world90–180: 1,825 frames, 49.3 ms mean (20.28 fps),
  p50/p90/p95/p99/max 49.1/60.8/64.4/75.7/183.0 ms; 95.6% over33.3 ms, no fresh shader work.
  1,767 presentation attempts; 90 valid telemetry samples, no stop; sampled device VRAM/GTT maxima
  10.866/13.419 GiB, pinned client 9.816/12.361 GiB. Process swap zero in the window, host
  memory.full 0.053%, late PSS 3.213 GiB (not peak). Remap reached→released p99 129.57 ms,
  taken→done p99 25.75 ms; those spans overlap and do not by themselves identify a memory bottleneck.
  `E/reports/C1-49da-reprofile.{md,json}`.
- D1 had both the 192 MiB host staging owner and all three mapped BAR destinations in 94/94 reports.
  D6A/B confirms the candidate removes that owner in the game and retains all three BAR destinations;
  same-client combined median is 192.20 MiB lower in one diagnostic pair. Staged init keeps the
  stage; successful sentinel init releases it. No startup peak or FPS saving claim. Differential VVL
  removes four usage diagnostics on the direct path; fourteen unrelated descriptor diagnostics
  remain. See [staging evidence](../learnings/native-descriptor-staging.md). Exact backing lacks a
  retirement high-water; fill ring already waits at its current capacity.
- Actual cap discriminator: original512MiB versus fixed64MiB VRAM-kind for a64MiB cap,8/8 rounds each;
  fixed remainder448MiB follows existing WC-GTT fallback. Room picture run `20261201-000759` passed.
- Quiet A1: `E/quiet/A1-sparse`,300s, zero fresh work in world90..180;51.3ms mean, p95/99=74.6/88.4ms.
  It is a native control observation, not a residency speedup or calibrated whole-frame memory attribution.
- First B1 discarded: controller failure because this Python omits the os/signal pidfd APIs; orphan
  stopped with exact native prefix. Named libc pidfd APIs are now preflighted before launch, with
  prefix-specific exceptional cleanup. B1r completed:52.3ms, p95/99=76.7/91.3ms;1 fresh81ms frame
  excluded (2 pipelines, no PE/native translation), so not a fully warm arm. B2/A2 completed53.6/51.4ms;
  extra B3/A3 repeat51.5/52.5ms, all four with zero fresh frames. Mean/p95 direction did not repeat;
  B p99 remained90.3–96.1ms versus A84.1–89.1ms: unresolved tail signal, no neutrality/gain claim.
- Guard stops only the owned PID on8s below2GiB MemAvailable or above95% stock GTT use. PSS sampled
  after world190, outside rated90..180. No capture/trace/build in quiet windows. The active limit is two subagents.
- Original-versus-production ABBA (`C0A1`, `C0B1`, `C0B2`, `C0A2`) mean 55.5/50.6/51.2/48.4 ms,
  p99 95.1/83.2/86.2/71.8 ms. B1 excludes one 51 ms fresh-pipeline frame; process swap/host PSI vary
  substantially. No repeatable performance or memory saving claim. Full tails/pressure/provenance:
  [production comparison](../learnings/native-production-comparison.md).
- Ready separately: minimized per-type arena census 146 passed/3 ignored CPU + 6 policy;
  synchronous-I/O final invalidation candidate passed the Windows build and 8 private Proton host
  file tests (including its new regression). No native-bridge/busy-rearm or pending-I/O proof.
- D1 owner diagnostic completed: `20261201-010213`, exit124, no captures, explicitly unrated.
  World90–180 has30 owner rows: callback arena31=adopted31 throughout (zero unadopted), umem11954 MiB,
  arena7936 MiB, other callback allocations2091–<2093 MiB. Same-client resident minus callback total
  leaves nominal711–714 MiB unclassified, plus rounding/asynchronous alignment; not proven RT scratch.
  Extra owners include twins611, BAR descriptors472, exact256, fill ring256, staging192, detile138,
  run-table ring64 MiB. Exact live-home bytes exclude retirement; no constant-only shrinking justified.
- Pushed source `d51ac71` fixes small-pipe self reads: 146 passed/3 ignored library, 6 policy;
  forced 4/8 KiB pipes independently proved the old valid 32 KiB false read. The specific cause of
  an earlier line287 integration failure remains unknown.
- D2 `20261201-014120` used `E/bin-idle` (loaded Unix module verified), drew intro and room frames,
  had no pressure stop and cleaned up the private mixer. Child-only resize changed geometry but
  did not demonstrate parent-driven swapchain recreation; manual child restoration was attempted.
  One rescued gpuprof frame: 63.99 ms serialized marks, of which 41.57 ms dispatch, across 799 compute
  hashes (largest 5.93% of that dispatch sum). Its two drains total 64.155 ms and change overlap;
  no PCIe/cache counters or conclusion about RT, GTT latency, or whole-frame impact. See
  `E/reports/native-gpuprof-result.md`. D2 is not a quiet comparison or teardown test.
- D4r (`20261201-015438`) coarse RGP, instruction timing off, aborted on first SQTT overflow
  32→64 MiB/SE at 766 MiB pre-trigger VRAM headroom. The pidfd watchdog sent TERM within 0.202 s of
  arming; driver had already started reallocation. No usable capture or SPM counters, mixer restored.
  Recomputed pre-trigger 20 s offline from nanosecond stamps: no recorded fresh shader work. Original
  online 20 ms unit slip and initial Bash-vs-Zsh preflight rejection are preserved. No blind buffer
  increase and no PCIe-saturation conclusion. `E/native-rgp/coarse1-bash/verified-pretrigger-20s.json`.
- Stock counter audit: no AMDGPU PMU or Navi22 `pcie_bw`; that ABI elsewhere is only message-count
  based. Public Navi22 RADV performance queries lack the GCEA I/O route in the stock list, and
  query boundaries drain the GPU. A private fixed-size SPM-only prototype would measure GCEA
  local/I/O request routes (not total wire bytes) without SQTT. See `E/reports/native-counter-alternative.md`.
- The external SPM-only source patch now has an 8 MiB + 8 MiB fixed-ring component/export seam,
  not a working present trigger. Navi22's existing stop workaround leaves counting enabled and
  removing SQTT also removes a wait; a single-submit GCEA-only drain/retirement must pass on card
  before any game capture. Static patch checks passed; no new counter samples yet. See
  `E/reports/spm-only-candidate.md`.
- Existing mapping spans expose a startup cost, not yet a steady-frame cause: D1/D2/D3 logged about
  13.4–13.6 million earlier-run rewrites per run; reported `set_runs_before` spans sum to roughly
  1.0 seconds of elapsed spans across threads, with 461–491 ms in one early reporting bucket.
  The original lock-free reader fast path remains important; an update optimization needs a
  paired cold-load comparison and must not regress hot lookup or hide sparse holes.
- D3 `20261201-014825` verified **two** WSI recreations (1833×1002 then 1920×1008) and correct-looking
  room output before/after. KWin did not grant the exact requested target size, so the helper's
  exact-geometry assertion failed independently of the observed recreation. Repeated targeted
  VVL sender checks and merged review qualify the narrow lock fix. See [native queue idle](../learnings/native-queue-idle.md).
- Private RADV buffer-image component: six formats/pitches cases,108 fenced submissions,270 assertion
  groups,42 rejection checks; filtering error0 over4910 boundary footprints, no VkImages/pixel replicas.
  Clean rerun uses an explicitly modified external64 MiB-window umem clone; three further private
  image cases cross adjacent-BDA windows. Original128 GiB/two-VUID witness retained. Native default
  still has128 GiB window versus maxBufferSize0xFFFFFFFC and feature dependency gates; standard raw-BDA
  cross-window loads, flat descriptor ranges2 GiB+64 KiB and `title_window()` are not qualified by it.
- Native limit analysis (`E/reports/sparse-window-limit.md`, `sparse-alias-window-alternative.md`):
  Vulkan 1.3 size VUID persists without maintenance4. Raising the RADV property alone exposes
  32-bit transfer, descriptor range and index-count truncation. Separate-VA flat aliases preserve
  the sparse SSBO overlap without extra shader lookup instructions, but do not cover seam-crossing
  physical root vectors or ordinary vertex/index/view ranges. Neither shortcut is a production fix.
- The isolated C0 worktree also leaves activation off: RADV reports 64 KiB sparse-buffer alignment
  while umem accepts independent 4 KiB binds, offsets and unbinds. Rounding can replace or unbind
  live neighbors. This affects the legacy oversized resource too. The prepared patch improves
  projection/rollback/run bounds but creates no flat buffers; qualify a restricted component separately
  from any truthful 4 KiB driver/caller contract. Vulkan's 64 KiB standard image shapes do not fix
  the sparse-buffer block size; it comes from the actual per-buffer requirements. See
  `E/reports/segmented-window-candidate.md` and `E/reports/sparse-granule-vulkan-contract.md`.
- Independently, the narrowly fixed device-create candidate clears the unused mesh primitive shading
  rate bit; both actual constructors pass with VVL loaded and no diagnostics, with no sparse windows
  created by the probe. Production 128 GiB buffer valid-usage failure is unchanged.
- Root synchronous I/O v3 emits a post-read request-wide notification (including untouched tails),
  without reading the guest's output count. The real Windows-host test and full 8-test file module
  passed in a private Proton prefix, umem CPU22/22, vkback146 passed/3 ignored, policy6/6. Combined
  immutable `E/bin-syncmesh` passed D5 game smoke (`20261201-022129`, exit124): verified loaded
  module, three visually checked room frames, scripted keys sent, no logged device loss or failed
  sparse flush, mixer restored. It does not show that movement completed, compare FPS, or prove
  native concurrent guard rearming. Mesh fix `d09fb63`; see [sync read](../learnings/native-synchronous-reads.md).
- Reader-detach prototype is isolated at `E/reader-detach-candidate`; successful sparse-frontier
  completion gates its destruction receipt. A follow-up owns and joins the Wine fence watcher and
  closes native ingress, but **quarantines** the backend on exit: submitted-vs-reserved completion
  and destructor failure handling are not yet proved. Do not merge unconditional retention as
  graceful shutdown. The combined watcher is not built/run or wired into production. See
  `E/reports/reader-detach-implementation.md` and `E/reports/reader-watcher-owner.md`. Independent
  review also found premature fence EOF and remap-gate release on watcher failure. The separate
  narrow `E/reader-core-run-01` passed 25 CPU tests and the on-card 128 MiB-window case with VVL
  loaded and no reported diagnostics: actual A=100, reservation 101 discarded, old capture timeout
  with charge retained/reattach refused, retry and receipt, separately numbered final unbind, fresh
  B=1 on the same device. No production watcher/WSI teardown or full-size window proof.
- The first same-device LINEAR attempt fails on dual-export binding: LINEAR `R32_UINT` accepts
  `OPAQUE_FD`, but the allocation also requests `DMA_BUF`; VVL reports `09860` plus RADV's
  unsupported-format warning before content assertions. The spec review argues the non-dedicated
  bind's handle intersection is sufficient; that does not make the observed diagnostic a pass.
  Independently, the sparse chapter withholds a general mixed sparse-buffer/image byte guarantee.
  An OPAQUE-only control would not qualify production DMA-BUF transport, and would need the fixture's
  device-to-host setup dependency corrected. `E/reports/linear-same-device-review.md`,
  `E/linear-same-device-gtt-02.txt`.
- Sparse send currently signals a failed batch's serial without executing its binds. This can
  expose invalid bytes or falsely retire whole chunks and is independent of window geometry.
  A checked failure-frontier candidate is isolated; successful publication must never mean
  “submitted a replacement signal”. The prototype is held: the renderer can still wait an
  unsubmitted serial and treat sparse OOM as device loss while earlier work may still run.
  The separate process fail-stop candidate avoids that path but its review found a blocking stderr
  write before termination and an unrelated watcher-error path with no guest fence outcome. Do not
  merge it as written. See `E/reports/sparse-failure-candidate.md` and `E/reports/sparse-live-final-review.md`.
  Subrange reuse and post-error shutdown remain separate.

## Decisions and checkpoint history

- 2026-11-30: preserve original WIP; memory patches must be separately staged. Initial `27e21de + input/launcher WIP` run is bring-up evidence, not a transport-qualified performance baseline.
- 2026-11-30: user reduced concurrency to three active subagents. Initial fan-out was cancelled; completed placement and CPU/I/O reports retained, cancelled work is not claimed complete. Resume lifecycle, transport and profiling first, then queued narrow vectors.
- 2026-11-30: first300s native diagnostic completed with world picture evidence, frame trace and measured pressure. Only0.5GiB whole-empty arena capacity observed; no evidence justifies arena trimming ahead of lifecycle/transport. Sparse-only candidate implemented; linear external-image PREINITIALIZED incompatibility remains a separate open gate. Detailed CPU/I/O, arena, RADV and linear reports survived cancellation and are retained in `E/reports`.
- 2026-11-30: sparse candidate production build passed; umem GPU12/12, sparse14 passed/1 ignored (pre-existing idle warning), vkback144 passed/3 ignored, policy6/6. Final standalone sparse minimal/full-core runs both passed32 total full-range byte assertions with zero validation/sync-validation warnings/errors. Image capability-only run passed with3 explicitly expected unsupported-DMA_BUF query diagnostics, not image transport execution. Independent sparse review found no blocker.
- 2026-11-30: sparse candidate run `20261130-234615` completed300s/exit124 with verified room image and successful mixer cleanup. World90..180 diagnostic:49.3 ms mean, p50/95/99=49.2/70.0/81.8 ms, max107.8;1 fresh-pipeline frame excluded by reader. This is **not** a demonstrated gain over55.5 ms original: cache warmth, instrumentation and input differ; ABBA remains pending. Native `.so` SHA-256 `e9f6cae81a2d124d795a12378db8aaade9b3d4528a4480798bff643ff085726f` in `E/bin-sparse`.
- 2026-11-30: staged asset policy passed7 owned files. Full working-tree policy separately fails only on6 original untracked `.env.boxon-*` local profiles; preserved, not staged or silently deleted/ignored. Original input/launcher WIP remains outside this commit.
- 2026-11-30: first bounded repair committed and pushed to main as `7d34f96` (sparse external/alias contract). This is the next source checkpoint, **not** full memory-goal closure. Immutable binary `E/bin-sparse` is the A arm; its build predates the commit ID but contains the qualified runtime diff plus preserved input WIP.
- 2026-12-01: real concurrent-admission probe (`E/admission-probe.rs`, valid title VA, `VKB_STRICT=1`, no stderr) reproduced8/8 rounds:64MiB VRAM-kind application cap admits512MiB active allocations. This confirms the archive's race class in actual umem/Vulkan, not just its CPU model. It does not mean512MiB physical-residency attribution or8× total game-memory savings.
- 2026-12-01: independently reviewed lifecycle candidate integrated locally, uncommitted. Existing-phase accounting now charges reservation→raw→active→retiring→completed API destruction; immutable cleanup ownership and both timeline guards preserved. Renderer summary uses nonblocking ledger snapshots, unavailable while allocation/free owns the ledger. Actual GPU before/after, production build and ABBA are pending; quiet A1 runs the unchanged sparse binary.
- 2026-12-01: actual exported AMDGPU DMA-BUF VMA probe on system Mesa26.2.6 and isolated stock26.3.1 rejected all24 UFFD MISSING/WP registrations with EINVAL despite successful API negotiation (features0x1ffff). VMAs are PFNMAP|IO. All24 CPU DMA_BUF START/END READ/WRITE/RW operations passed sampled alias-byte checks; no GPU content submissions. No aggregate READ-triggered VRAM→GTT movement observed; kernel demotion guard depends on display GTT/gpu_vm_support. See `E/reports/amdgpu.md`. Stock UFFD cannot simply demand-page existing native BO mappings; do not turn RAM/memfd success into that claim.
- 2026-12-01: revised external-image hypothesis: UNDEFINED creation then acquisition of the actual
  external GENERAL layout preserves native payload without a prior VkImage. Dedicated DMA_BUF import
  is not inherently new physical backing; OPAQUE_FD exporter restrictions are not universal. Synthetic
  CPU-native DRM-linear fixture on Navi22 passed12 cases/72 assertions with zero validation diagnostics;
  allocation/import shared payload ID and FD identity. Import raised RADV counters without another1MiB
  kernel-residency increment: imported-handle accounting is not unique physical residency. Live buffer
  aliases remain a distinct blocker: release/acquire poisons other resource interpretations; unmodified
  is not a preservation exception. No production replacement or live alias/migration qualification.
  See `E/reports/linear-initialization-challenge.md`, `E/linear-contract-probe/`.
- 2026-12-01: telemetry port committed/pushed `823650f`,16 fixture tests and independent review.
  Lifecycle6-arm game comparison completed; full table/pressure/caveats in
  [allocation lifetime](../learnings/native-allocation-lifetime.md). Repeated mean/p95 direction
  reverses; p99 signal unresolved. Retain for reproduced cap correctness, not performance neutrality.
  Lower RSS/PSS not savings (different swap); all-kind allocation convoy remains a streaming exposure.
- 2026-12-01: lifecycle committed/pushed `a924493`; final independent qualification review accepts a
  bounded correctness checkpoint, not neutrality/gain. Production current rebuilt with5/5 binary
  hashes identical to qualified B; original15 tracked WIP diffs and8 untracked file contents exactly
  preserved. Owner-attribution diagnostic now follows, not another speculative placement change.
- 2026-12-01: production current rebuilt5/5 identical to qualified B; D1 attribution falsifies the
  unadopted-spare explanation in world90–180. See `E/reports/native-owner-result.{md,json}`. Private
  buffer-backed texture data path passed; clean component scope and unresolved native API limits are
  explicit in `E/reports/buffer-image-clean-baseline.md`. Capacity-sensitive self reads independently
  reproduced/fixed (see [learning](../learnings/fault-safe-self-reads.md)); not attributed to measured
  quota exhaustion or called an FPS improvement. Pushed as `d51ac71`.
- 2026-12-01: independent idle review and targeted VVL 3/3 after merge; actual game-window parent
  resize and restore drove both swapchain recreations. Retain the queue-idle fix without claiming
  reader detach or complete shutdown safety. Pushed `9e729d0`; rebuilt current with five matching
  artifacts. Qualified `.so` SHA-256
  `549243388d3a27b48b9d7b5dbf84c6667a8dadf503cbbdaf66d729875b6b3516` (`E/bin-idle`).
- 2026-12-01: D5-scoped `d09fb63` and `49da04f` pushed. The former qualifies the device-create bit
  only; the latter qualifies synchronous host-read invalidation and error preservation, not pending
  I/O. Original input WIP checked byte-for-byte before staging. Standard build produced five matching
  `bin/current` artifacts; quiet C1 reprofile completed on that exact bundle.

## Completion

Not complete. Bounded correctness fixes and qualified production checkpoints do not establish
an FPS gain, a physical memory reduction, or full residency/ownership closure.

## Original user request (verbatim)

```text
# Цель: фундаментально решить проблему memory residency в Boxon

Изучи AGENTS.md, актуальное состояние репозитория, последние коммиты, архитектуру native backend и `docs/memory-residency.md`.

Мы уже провели масштабный предварительный R&D с помощью 24 сабагентов на отдельном CPU-only сервере. Результаты исследования, гипотезы, архитектурные контракты, прототипы, бенчмарки, сырые измерения, ревью и патчи находятся в архиве:

`/home/stfu/Downloads/boxon-memory-rnd-27e21de-2026-11-30.tar.gz`

Распакуй архив, изучи его содержимое, начни с README.md и `handoff/START-HERE.md`. Изучи остальные материалы, массово вызывая @general по каждому исследовательскому вектору.

Исследование проводилось относительно commit `27e21deaadb024d2c6acad54c67f806f22f4b60e`. Сопоставь результаты с актуальным состоянием main.

## Окружение

Ты работаешь непосредственно на Phoenix:

- Репозиторий: `/home/stfu/ai/trash-can/Boxon`
- Fedora Linux 45, KDE Plasma, Wayland
- Kernel 7.2.15-300.fc45.x86_64
- AMD Ryzen 7 5700X
- AMD Radeon RX 6700 XT, 12 GiB VRAM
- Mesa 26.2.6
- 32 GiB RAM, 32 GiB Swap

У тебя есть реальный GPU, игровой workload и возможность проверять всё end-to-end. Доступа к nc-lab у тебя нет, все необходимые результаты предыдущего исследования переданы в архиве.

**YOLO ACCESS GRANTED.** Работай полностью автономно. Можешь в любой момент запускать, останавливать и перезапускать игру, собирать бинарники, проводить эксперименты, профилировать, взаимодействовать с игровым окном, делать скриншоты, изменять код, коммитить и пушить в main. Не спрашивай у меня разрешения на выполнение очередного этапа, самостоятельно принимай инженерные решения.

## Методология

Твоя задача не просто реализовать предложенные в исследовании патчи, а фундаментально решить проблему памяти, опираясь на реальные измерения, архитектуру Xbox GDK и возможности Linux/Vulkan/RADV.

Предварительное исследование используй как карту гипотез, а не как абсолютную истину. Там много полезной работы, но теперь у тебя есть возможность проверять её на настоящем железе.

Во время RECON и планирования активно проводи низкоуровневое профилирование, пиши временные прототипы, микробенчмарки, диагностические скрипты и инструменты сбора телеметрии. Чтение исходников составляет только часть исследования. Основной профит должен прийти от эмпирической проверки гипотез.

Декомпозируй исследование на десятки узких векторов и массово вызывай @general. Используй сабагентов для анализа кода, исследования Linux kernel, Mesa/RADV, Vulkan, GDK-контрактов, поиска альтернативных архитектур, написания прототипов, анализа результатов и независимого ревью. Организуй несколько волн исследований с углублением по результатам предыдущих.

Особенно интересуют:

- RAM/VRAM/GTT residency и фактическое физическое размещение памяти.
- Allocation lifetime, retirement, fragmentation, arena retention и accounting.
- DMA-BUF, sparse mappings, aliases и стабильность guest addresses.
- CPU/GPU/I/O ownership, content generations, cache coherency и visibility.
- Стоимость page faults, readbacks, transfers, synchronization и migration.
- Возможности актуального Linux kernel, AMDGPU, TTM, RADV и Vulkan.
- Влияние всех этих механизмов на frame time, stuttering, FPS и корректность изображения.

Не ограничивайся этими направлениями. Если профилирование обнаруживает более перспективный вектор, переключайся на него. Исследуй первопричины, а не только видимые симптомы.

## Цель как живой документ

Создай в репозитории документ с целью, перенеси туда этот промпт, ключевые выводы предыдущего R&D, актуальный план работ и декомпозицию гипотез.

Помни: план работ — это GPS-навигатор, а не рельсы. Документ с целью — глина, которую можно мять как угодно по ходу исследования. Ты глиномес.

Постоянно актуализируй этот документ:

- Что измерили и обнаружили.
- Какие гипотезы появились.
- Какие эксперименты проведены.
- Что подтвердилось, а что оказалось тупиком.
- Почему были изменены архитектурные решения и приоритеты.
- Какие оптимизации интегрированы, соответствующие commit hashes и измеренный профит.
- Каков текущий production baseline и куда двигаться дальше.

Документ должен позволять следующему агенту продолжить работу с текущего состояния без необходимости заново проводить весь RECON.

## Переход от исследования к реализации

Не останавливайся после написания плана. Переходи от RECON непосредственно к реализации цели.

Начни с квалификации текущего native baseline, изучения результатов предварительного R&D и проверки наиболее перспективных гипотез на Phoenix. В частности, исследуй предложенный reservation/raw-retirement lifecycle и корректность существующего memory transport. Дальнейшие приоритеты определяй по результатам профилирования.

Работай автономно длинными итеративными циклами:

**Профилирование → гипотеза → @general → временный прототип/бенчмарк → реализация → сборка → запуск игры → визуальная проверка и измерение → анализ → независимое ревью → commit/push → новый production baseline → повторное профилирование.**

Реальный запуск игры является частью исследовательского процесса, а не исключительно финальной проверкой. Запускай её столько раз, сколько потребуется. Самостоятельно исследуй игровые сцены, переходы, загрузки, длительные сессии и другие репрезентативные workload'ы.

Используй скриншоты и визуальное наблюдение для проверки корректности рендера, а телеметрию и повторяемые измерения — для оценки производительности.

Сравнивай не только средний FPS, но и frame-time distribution, p95/p99, stuttering, потребление RAM/VRAM/GTT, PSS, swap activity, memory pressure, allocation churn, объёмы копирования и synchronization stalls.

Синтетические бенчмарки используй для понимания отдельных механизмов, реальные игровые workload'ы — для оценки итогового эффекта.

При неудачах выясняй, почему ожидания не подтвердились, пересматривай гипотезы, проводи дополнительные эксперименты и пробуй другие подходы. Не зацикливайся на одном направлении. Свободно меняй приоритеты, декомпозицию и саму архитектуру по мере появления новых доказательств.

## Непрерывное улучшение production baseline

Каждую подтверждённую оптимизацию интегрируй в main и проверяй на production-бинарнике end-to-end.

Используй @general для независимого ревью реализации, корректности memory contracts, конкурентности, методологии измерений и поиска регрессий.

Когда получен воспроизводимый профит или доказано исправление фундаментального дефекта, документируй результаты, делай commit и push в main.

Этот commit становится новым production baseline, относительно которого проводятся следующие эксперименты.

После каждого существенного изменения заново профилируй собранный бинарник. Bottleneck может переместиться, ранее незначительные расходы могут стать доминирующими, а новые данные могут полностью изменить приоритеты.

Не накапливай весь R&D в одном гигантском незавершённом изменении. Закрепляй успешные результаты по мере их получения и двигайся дальше.

## Конечный результат

Продолжай исследование и реализацию, пока остаются перспективные проверяемые гипотезы и возможности фундаментального улучшения подсистемы памяти.

Цель — не минимизировать RAM любой ценой, а добиться архитектурно корректного и эффективного использования RAM и VRAM на дискретном GPU, максимально приблизив поведение Boxon к контрактам памяти Xbox.

В финале должны быть:

- Реализованные, проверенные и запушенные изменения в main.
- Собранный актуальный production-бинарник.
- Проверка реального игрового workload и корректности изображения.
- Измеренные результаты относительно первоначального baseline.
- Документированная эволюция архитектуры и экспериментов.
- Неудачные подходы, причины их неэффективности и оставшиеся ограничения.
- Актуальное состояние цели, пригодное для продолжения R&D следующим агентом.

Не заканчивай работу на рекомендациях, планировании или синтетических тестах. У тебя есть реальное железо, исследовательские материалы, сабагенты и полномочия для полноценной реализации.

Приступай к RECON, профилированию и реализации цели.
```

## Latest user request: CPU renderer and descriptors (verbatim)

```text
Заканчивай текущую итерацию с освобождением 192 MiB descriptor staging, commit/push в main, закрепляй результат как новый baseline и смещай вектор R&D в сторону агрессивной оптимизации CPU renderer и descriptor subsystem.

Изучи свежие изменения апстрима VKtory:

https://github.com/vktory6/VKtory/compare/8a3cb80a510cbf5c05b75c741db83943dcff98b2...73ee0ab03fb2

Особенно интересует следующий пакет изменений:

- PR #13 — https://github.com/vktory6/VKtory/pull/13 — `bddf0c5a344d55a814a3acfccee95d41138d6930` — оптимизация slot reads, 16-entry page cache, packed SlotFlags, устранение лишних lookup/clone/write операций. У донора index slots −17.3%.
- PR #14 — https://github.com/vktory6/VKtory/pull/14 — `e08a4818c600cc6d65f41d819e6c82f10d46f92c` — оптимизация ListRec, root state, draw/dispatch recording, устранение аллокаций и переиспользование буферов. У донора стоимость записи одной операции −19.5%.
- PR #15 — https://github.com/vktory6/VKtory/pull/15 — `feb6d045cb0dcfa32d452eafbbd47c5cbc28f353` — dirty descriptor binding masks, устранение избыточных записей null descriptors в BAR. У донора descriptor helper −27% времени.
- PR #34 — https://github.com/vktory6/VKtory/pull/34 — `5f394a08d50568fc80906c1781585a2bbd69fa19` — sizing descriptor layout по фактическим heap slots, устранение части превышений Vulkan descriptor limits, уменьшение избыточного descriptor footprint. Общий per-stage resource limit этим ещё не закрыт.

**Меняем темп и методологию работы. Действуем дерзче.**

Не нужно проводить полноценный отдельный R&D, четыре ABBA, десятки тестовых прогонов и несколько волн ревью на каждый из этих PR. Доноры уже проделали значительную часть этой работы.

Переноси изменения скопом, в порядке #13 → #14 → #15 → #34, разрешай конфликты, адаптируй их к нашей архитектуре, учитывай промежуточные зависимости апстрима. Не ограничивайся механическим cherry-pick, если можно более эффективно интегрировать изменения.

Особое внимание на пересечение dirty descriptor bindings с нашим новым descriptor staging lifecycle. Сохрани уже достигнутые результаты Boxon, но свободно перерабатывай реализацию.

Сначала интегрируем весь пакет, собираем, запускаем игру, профилируем, смотрим на результат и уже по факту разбираемся с обнаруженными проблемами. Не пытайся заранее исследовать каждую теоретическую возможность регрессии.

Сократи количество промежуточных проверок, убери дублирующие проверки и избыточные исследовательские циклы. Основной фидбек получай от реального игрового workload. Оставь необходимые проверки сборки, изображения, ключевых memory contracts и измерение результата.

Нам нужно быстрее двигать production baseline, а не бесконечно квалифицировать каждый маленький чих в аллокаторе.

Используй максимум **2 одновременно активных сабагента @general**. Это новый лимит, зафиксируй его в цели. Используй их там, где они действительно ускоряют реализацию и ревью, а не создают дополнительную бюрократию.

После интеграции перепрофилируй CPU renderer, особенно:

- Slot reads at Execute (~13.6 мс/кадр на Phoenix).
- Slot reads in lists (~4.1 мс).
- Draw/dispatch recording (~7.8 мс).
- Run list и descriptor helper.
- Heap synchronization, BAR writes, memory footprint.

Смотри не только на FPS, поскольку GPU сейчас маскирует часть CPU-оптимизаций. Нас интересует сокращение чистого on-CPU времени renderer, стоимость обработки одного слота и одной draw/dispatch операции, а также потенциал FPS без GPU bottleneck.

Текущий CPU renderer требует около 35–37 мс чистого процессорного времени на кадр. Нужно пробивать этот потолок, сначала выйти существенно ниже 33 мс, далее стремиться к 20–25 мс и ниже.

Если после переноса апстрима увидишь дополнительные перспективные оптимизации этих горячих путей, сразу исследуй и реализуй их. Не останавливайся на механическом портировании донорских изменений.

Также изучи направление самого апстрима: Descriptor heap as one array, VK_EXT_mutable_descriptor_type и VK_EXT_descriptor_heap. Возможно, именно здесь находится следующий архитектурный скачок в сокращении descriptor overhead, BAR traffic и потребления памяти. Рассматривай Mesa/RADV и dxil-spirv как доступные поверхности для оптимизации.

Продолжаем работать длинными автономными циклами:

Пакет изменений → сборка → игра → профилирование → анализ → исправления → ревью → commit/push → новый baseline → следующий пакет.

Если эксперимент провалился, разбирайся по факту, локализуй причину и двигайся дальше. Не превращай каждую неудачу в отдельный многочасовой исследовательский проект.

YOLO ACCESS GRANTED, запускай игру и проводи эксперименты в любой момент, не спрашивай разрешений.

Перенеси этот промпт в живую цель, актуализируй приоритеты, предыдущие исследовательские векторы не выбрасывай, а отложи или продолжай по мере их актуальности.

План — GPS, а не рельсы. Цель — глина. Мни её по результатам реальных измерений.

Заканчивай текущий commit/push и приступай к массовому переносу изменений апстрима.
```
