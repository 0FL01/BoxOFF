# Goal: GPU-authoritative memory and sustained GTA VI performance

Status: active
Source: user architecture/R&D directive, 2026-11-30; supersedes the previous research pause
Last updated: 2026-11-30

**Execution paused by user at round closeout.** The latest instruction is
“завершай раунд и делай cleanup и коммит пуш”. No game, benchmark, prototype,
driver build or automation is queued. The FPS objective remains unfinished;
standing earlier launch permission does not override this pause.

## Objective and required outcomes

- R1 — Reach stable **10–15 rendered FPS first**, then pursue **20–30 FPS and
  above**, by addressing architectural causes rather than skipping work.
  Acceptance: equivalent own-save scene/input, release A/B/A, correct image and
  comparable draw/drop workload; report frame medians/tails and RAM/VRAM/GTT.
  Status: in_progress. Historical reference is 140.5 ms/f (~7.1 FPS), not a new
  measurement or an assertion that the complete title workload renders.
- R2 — Reconcile donor research with current main, investigate independently via
  `general`, and run real profiling/prototypes/low-level benchmarks.
  Status: verified for this research round. Independent RECON, actual CPU/GPU/
  Win32/native transport gates and archive reconciliation are recorded below.
- R3 — Implement and review confirmed improvements, commit/push accepted changes
  to main, build the current production executable, and preserve measured gains,
  failures, bottlenecks and reproducible next actions across sessions.
  Status: in_progress for the FPS objective. Physical-owner correctness foundation
  and mixer launcher are committed/pushed; no FPS optimization was adopted.
- R4 — All subsequent game launches must be silent **through the mixer**, with
  volume0 for both the loading audio process and its replacement on transition
  to the3D world (user follow-up,2026-11-30). Preserve audio of other applications;
  do not disable/emulate away game audio to manufacture performance.
  Status: verified (launcher and first complete quiet world run). Primary evidence: prelaunch mixer0 gate, event-driven
  observation of both owned streams/processes and their zero-volume/mute state.
  Two-stage silent dummy playback validates the launcher, not the game transition.

## Execution directive and change envelope

Work autonomously in evidence-led cycles: profile → hypothesis → independent
`general` analysis → prototype → implementation → build → game → measurement →
analysis/review → commit/push for deterministic improvements → profile again.
Continue while promising falsifiable hypotheses remain. The plan is a GPS, not
rails: revise it after evidence, including failed architectural assumptions.
Do not mark this objective complete after one success or a synthetic-only gain.

The user's explicit new scope includes redesign of physical backing, sparse
residency, coherence, demand materialization, GPU-local metadata and submission
dependencies; these are no longer excluded by the previous bring-up envelope.
Preserve that contract's other constraints: no proprietary artifacts in git,
no system driver installation or global tuning, preserve own saves/input/cache
namespaces, process-contained KEYS_FILE/capture only, no desktop manipulation,
no weakened fences/retirement or fake gains from omitted rendering. Use isolated
own-save copies, bounded runs (normally 300 s; up to 600 s for a stated need),
one GPU workload and one build at a time. Do not change unsupported RT behavior
merely to improve FPS. Retain useful benchmarks/results; clean only this task's
disposable outputs, not historical evidence or user data.

**Mandatory launch rule:** use the mixer-muted launcher for every future game
run, including qualification/startup smokes. It must establish a private zero-volume
mixer route before starting the command and keep both loading and world streams
at0; failure to establish silence blocks launch. Do not mute the global output,
change the user's default device or silence unrelated applications. Record this
protocol change when comparing to earlier sound-enabled runs; obtain a matching
quiet control rather than attributing an audio-routing difference to rendering.

```sh
sh tools/perf/mixer-muted-run.sh --log "$run_audio_log" -- \
  bash "$architecture_root/launch.sh" "$unique_run_label" probe
```

It creates a private low-priority mixer sink, sets volume0% **and** mute before
exec, routes inherited Pulse clients there and monitors both new/replacement
streams via `pactl subscribe`, setting their own mixer volumes to0 too. It does
not alter the default device or other applications. Mixer/setup failure blocks
launch; cleanup touches only its own module. The shell entry embeds standard-
library Python to follow the repo's text-tool asset policy; POSIX stdin is EOF,
which does not affect game RawInput/KEYS_FILE. The active external launcher also
rejects execution without the matching zero/muted mixer identity.

Six final-shell tests passed, including sequential loading/world silent playback
with different PIDs, reset attempts, exit/signal propagation and fail-closed.
Default Bluetooth73% and unrelated Brave65%/unmuted were preserved. Evidence:
external `audio-sequential-evidence-t6xbm2pk/summary-shell.json`. Actual Wine game
streams are now verified in the complete300s quiet world run `arch-pin-quiet-A`:
audio streams #1 and #2 both routed to private sink28810,0%/0% and muted; no mixer
errors, default Bluetooth device unchanged, private module unloaded. Both happened
to use one Unix Wine PID in this run; coverage is by owned stream/marker, not an
assumption that one process or one initial stream is sufficient. Evidence:
external `arch-pin-quiet-A-mixer.jsonl` plus accepted world/image report. Keep the
same monitoring on every subsequent launch.

## Source and user guidance

Archive: `boxon-architecture-donors-2026-11-30.zip`, SHA-256
`a21bbb7645a85ff70d4218a8f301a8db18584e0eab726d3a638034a623566e08`.
11 files / 99,376 bytes, including HANDOFF, pinned sources, CPU physical-backing
probe/results and historical Leonida dependency module/tests. External extraction:
`$HOME/.cache/opencode-tmp/opencode/boxon-architecture-20261130/boxon-architecture-donors`.

User's starting leads (not an exhaustive or predetermined solution): physical
backing identity; GPU-authoritative contents; forced L0 demotion; materialization
on demand; avoiding CPU/GPU copies; GPU-local write metadata; dependencies between
submissions. Empirical applicability on this implementation/hardware is primary;
donor source reading alone is insufficient. Delegate throughout implementation,
cross-review conclusions, open new vectors, periodically reconsider bottlenecks.

## Current state / archive reconciliation

- Start: clean main `65dc1eb581d1c7d210eb32d1d33ede876dc6e2de`, tracking origin/main.
  Archive inspected `694fbc3` / source `c98feb5`; latest commit removes cold-skip
  trial logging and closes the old round, not the structural memory mechanisms.
- Hardware: Ryzen 7 5700X, 32 GiB RAM, RX 6700 XT/Navi22 12 GB, Fedora Linux.
  Do not use the README's different RX6800 rig numbers as local evidence.
- Stack retained: Wine/view-tree e60892c, VKD3D71cae091, process-local patched
  Mesa26.3.1; RAW_TYPED_LOADS1, PUBLISH_SAFE1, WRITE_MARKS1, sweep0, default placement.
- Historical controls: cold-skip ~0.52% within noise (keep off); marks-off greatly
  increases copies; CardState bytes zero; L0-only has no established gain; placed
  gameplay B failed brightness gate. Do not repeat these as fresh discoveries.
- Saved RGP is lossy on both SE: VMEM stall fraction is a lead, not a complete
  shader ranking or whole-frame attribution. No new decoder/mandatory recapture.

## Architecture hypotheses and order (revisable)

1. **Separate metadata locality from deferred ownership.** Move only the 2 MiB
   marks bitmap to device-local memory with clear and readback in the existing
   submission, no new CPU wait; verify actual placement, parity, scene and FPS.
2. **Separate writable placement from eager landing.** Account declared vs actual
   writes and permanently L0-pinned tiles. Establish allocation identity, mapping
   generations and leases before allowing a bounded writable device-local cohort.
   Compare same-cohort L0/local with eager landing, then eager/demand on same backing.
3. **Versioned ownership, not lazy copyback over mutable backing.** CPU read and
   partial write materialize the right version; same-value stores require CPU
   epoch proof; aliases, kernel I/O, remap and slot reuse require closed contracts.
   GPU completion, CPU landing and guest-visible completion are distinct.
4. **Submission pipeline.** Use immutable per-flight data and explicit CPU-read
   footprints; Leonida's ordered-list planner informs correctness, not automatic
   async speedup. No PHYSICAL/submission locks in fault handlers.
5. **Backing transports.** AnyPS5 pooled stable physical chunks/DMA-BUF and RADV
   xmem are alternative deeper arms, not simultaneous prerequisites. Count total
   live/retained/in-flight/staging/metadata bytes; leases do not freeze contents.

Donor references: Flamingo #802 final corrective chain through `1a7aa79`;
AnyXboxX #574 bounded retention (not its global lock across fetch); VIctory #3312
through `576188a` (same-submit transfers, not obsolete separate-wait version);
Leonida historical `e8210783` (current renderer differs); AnyPS5 #1152 plus
partial-side-effect/shared-run/RAII corrections; xmem `cd811c1`. Foreign FPS and
synthetic transfer reductions are not Boxon predictions. Whole-reservation remap
warning/early-return debt needs a safe transition, not unmapping live readers.

## Current checkpoint

- **Round closed; do not resume automatically.** Stop instruction supersedes the
  autonomous loop. All research agents were told to stop. Active B was interrupted
  through its owned timeout (exit130), so no A/B/A or pin FPS claim is accepted.
- Retained in main: `eb26ac9` research contract, `aba8584` tested stable physical
  backing identity/alias invalidation foundation, `1ed5f8f` tested mixer launcher.
  Foundation registration alone does not change GPU residency or payload copying.
- All unaccepted runtime prototypes were removed from the worktree: trial census,
  local marks/GPU clear, pin-word toggle and opt-in readback-order implementation.
  They remain reproducible in external `round-closeout/unaccepted-prototypes.patch`
  against `1ed5f8f`, SHA256
  `2e171b156701b10212d318dae83a249a982895ccd50ab062458fbf2d47981229`;
  `git apply --check` passed after cleanup. Separate donor/prototype packages below
  are retained. No default-off experimental feature is being called a shipped gain.
- Clean-source production build and final10 Win32 checks have passed. The round
  closeout is finished; no further profiling, game run or experiment is queued.

## Round closeout and performance verdict

- Initial accepted reference: **156.35ms /6.40FPS**. Later quiet control A:
  **145.50ms /6.87FPS**, prepare49.90, execute/wait79.00, copy15.65ms/41.25MB,
  draws4,982/drops360.5; six clean intervals then a separate successful25s profile.
  Room MAE1.431, no compiler/pipeline wait. The changed quiet protocol, pressure/
  run history and drop workload mean **this is not an architectural speedup**.
- B(PIN_WORDS1) was stopped at the user's closeout instruction before the full
  accepted comparison. Its report is explicitly rejected (130), A′ was not run.
  The large pin microbenchmark benefit therefore was **not promoted** to main.
- **Measured cumulative architectural FPS gain: not established.** No accepted
  game optimization, no stable10–15FPS milestone and no20–30FPS claim this round.
  The retained code is correctness infrastructure and the requested mixer behavior.
- CPU/GPU copying and~80–89ms host execute/wait remain major measured costs;
  actual physical-buffer identity is now retained safely, but the new GPU-local/
  shared backends are not integrated.35 unsupported recipes/dropped work remain.
- Cleanup stopped the owned game and isolated-prefix Wine services; quiet modules
  were unloaded. Disposable standalone Cargo build output, superseded silent-audio
  fixtures and independent unbuilt Wine/VKD3D source copies were removed. Useful
  source patches, benchmarks, pinned binaries, profiles, manifests, captures and
  final audio evidence remain external. Original saves, caches, runtimes and system
  drivers were preserved. Detailed manifests: `round-closeout/cleanup.json` and
  `round-closeout/process-audio-cleanup.json`.
- Removed581,505,542 logical bytes of disposable files (not a claim of identical
  physical disk savings for reflink copies). Useful authored sources/results are
  also bundled durably outside temporary storage:
  `$HOME/.local/share/boxon/research/architecture-20261130/research-sources-and-results.tar.gz`
  (1,217,633bytes/196files), SHA256
  `42522820a992f43627e9da3203f05749d72cb7644449d5504de7572c61a24944`.
  It excludes proprietary title assets, saves, captures and perf dumps; raw
  external evidence remains at the recorded paths.

## Final production artifact and checks

- Binary: `target/x86_64-pc-windows-msvc/release/victory.exe`,17,989,632bytes.
- SHA256: `ec4a198c4081c3e524472325bc445160393e096cad9a572b82f656c802c59982`.
- Source: retained main code through `1ed5f8f`, **without** unaccepted prototypes;
  the closeout commit changes documentation only.
- `cargo xwin build --release --target x86_64-pc-windows-msvc -p victory`: PASS.
- Final GPU+HLE Windows release test targets build: PASS. Clean-source rerun:
  physical owners6/6 and physical-key invalidation4/4; mixer shell syntax: PASS.
- Earlier full prototype gates are evidence for archived prototypes, not extra
  features in this executable. Final binary was not used for another game run
  after the user ordered the round stopped.
- Build/binary/check manifests: external `round-closeout/production-binary.json`,
  `production-build.log`, `final-tests-build.*`, `final-physical-*-tests.log`,
  `final-validation.txt`. Owned isolated-prefix Wine services stopped after checks.

## Resume handoff (only after a new user instruction)

1. Read this closed-round verdict and the exact artifacts before repeating a
   rejected/incomplete experiment. Re-establish a matched quiet release control.
2. Physical-owner foundation is verified; prototype writable-local eligibility
   first. `eager-local/candidate.patch` is substantial **unbuilt/unreviewed** code,
   not an accepted backend. WHOLE exclusion, alias publication and the candidate's
   unresolved permanent alias-seal policy remain review gates.
3. Existing Win32 section imports are proven broken; the isolated
   `transport-probe-20261130-recon-a/section-bridge-20261130-a/` patches are source-only.
   Reconstruct deleted independent source copies per `SOURCE_READY.md`/`CLEANUP.md`.
   T0 exact-section byte gate precedes T1 external-compatible sparse bindings;
   neither was built/run. See also `shared-backing-sparse.md`.
4. Tested readback-order prototype and its real legacy counterexample are archived;
   same-list/FIRST/alias qualification restrictions remain. Sparse metadata demand
   design in `metadata-bench/sparse-followup/` must retain unconsumed bits and
   confirmed retirement; naive subset-copy plus full reset is unsafe.
5. CPU alternatives: per-word pin helpers have strong component evidence but
   incomplete game A/B/A; descriptor scratch fixture355cases preserves owners and
   removes5allocs/call for tested small batches, not proven frame latency. Do not
   retune the common pool from the negative cap4 result.

## Measurements — current round

| Equivalent-scene release | Initial A (`65dc1eb`) |
|---|---:|
| Frame / rendered FPS | 156.35 ms / 6.40 |
| Median interval p90 / p99 | 168.80 / 227.55 ms |
| Preparation | 51.90 ms |
| Host execute/wait (not a GPU timestamp) | 88.55 ms |
| Payload copy-back / dirty-span MB | 15.65 ms / 39.85 MB |
| Draws / dropped per frame | 4,935 / 337 |
| Compiler activity / pipeline wait | 0 / 0 |
| CPU use, game process only | 309.84% (100%=one core), weighted over30.00s |
| PSS median, 3 samples | 7.67 GiB |
| Process swap median, 6 samples | 749.0 MiB |
| Process DRM resident VRAM / GTT medians | 9.66 / 5.46 GiB |

Evidence: external `arch-initial-A-analysis.json` accepted all mandatory gates;
raw run `boxon-performance-pivot/arch-initial-A`. Six complete uncaptured
intervals, Series X/1080p/0.667, immutable own-save seed, neutral gated replay.
Fresh tutorial and fixed room capture `frame-6010.png`, room MAE1.519 (limit3.5),
also visually inspected. CPU profile starts **after** the sixth interval.
Per-client DRM GFX accounting advances13.575s over25.621s of the clean window
(52.98% engine-active fraction); this is not shader occupancy or a pipeline
breakdown. Instantaneous global `gpu_busy_percent` is not an adequate average.
Memory is sampled/non-atomic; resident-vs-requested accounting differs, and
global sysfs totals include desktop workloads. Current pressure includes swap;
interleave controls rather than attributing drift to an architecture change.

## R&D handoff / checkpoint history

- 2026-11-30 initialization: archive verified/extracted externally, prior negative
  results retained, current baseline rebuilding. Raw evidence root for this round:
  `$HOME/.cache/opencode-tmp/opencode/boxon-architecture-20261130`.
- Independent RECON agreement: recording-time `defer_gpu_write{,_unmarked}` pins
  sparse L0 as well as submit-time demotion; pins survive remap/recycling within
  the root. Retained marks-on snapshots are reused, not recreated wholesale per
  frame. Reported copy-back MB are merged dirty spans, **not total D2H traffic**.
- Concrete dependency witness: joined list A texture readback → list B rectangle
  expansion reads old guest vertices before A lands. `Step::Host` hides the CPU
  read and all joined lists prepare before GPU execution. Source-derived CPU
  orchestration oracle uses actual `primitive::expand_rects`, exact extracted
  Boxon read-check functions and unchanged historical Leonida planner: legacy
  first X=1 instead of10; annotations **and** segmentation yield10. 17 oracle
  checks, 6 primitive checks and 12 Leonida checks pass; explicit legacy witness
  fails as expected. This initial model was **not a production/GPU regression**
  or a demonstrated cause of current scene corruption. A later archived real-D3D
  regression also reproduced the legacy order and passed the proposed split;
  it is not enabled in retained main. Evidence: `dependency-oracle/`
  under the round root. Same-list dependencies require a separate recording-time
  solution; list-boundary segmentation alone does not fix them.
- Additional CPU leads: `FILL_WORKERS` currently gates entry to `in_parallel` but
  does not cap its pool fanout; the standalone production-derived benchmark was
  subsequently completed below. Historical `comm=title-main` combines30 TIDs: do not mistake it for a
  single-thread66% bottleneck. Topology parser reads Relationship as Size, but its
  logical/2 fallback happens to equal8 on this host; not a current FPS hypothesis.
- Initial `65dc1eb` release SHA-256:
  `4f37f9079cdddcb98e744f2dacfa817346e1c59dde8e29d141fe4eccf806daeb`.
  Translator source unchanged since `2d4de1c`; actual empty-path probe confirms
  key `eb959ad9b1480a43`, lanes32–64/full views/native16. Isolated exact-namespace
  cache snapshot and prefix copy preserve original caches/profile. First new run:
  `boxon-performance-pivot/arch-initial-A`, neutral input, same seed/scene gates.
  First six uncaptured intervals are reserved for timing; only afterwards may a
  25s per-TID CPU profile run. Initial helper-PID telemetry was rejected and the
  sampler corrected to match executable argv+owned environment, not process comm.
- Fresh post-window CPU profile: 7,908samples/lost0, exact EXE/PDB GUID+age and
  runtime base checked. Native title31.37%, runtime30.05%, kernel15.14% of running
  samples; `tables_cached`4.38%, safe AVX2 copy3.68%, AVX2 merge3.10%. The biggest
  TID is9.07%; `title-main` includes29TIDs. These are not wall-frame fractions.
  Evidence: `fill-bench/fresh-profile/`, `fill-bench/REPORT.md`.
- **CPU fanout hypothesis not promoted.** Actual pool-cap bug reproduced, but
  production-derived standalone byte-parity/cap tests and234 interleaved timing
  blocks show no universal cap4 win. Historical28,279×448B/runs512 is0.397ms
  current vs0.423ms cap4; synthetic runs4096 reduces context switches91→21 but
  wall0.202→0.215ms. Keep pool defaults. Current-game fill histogram is unknown.
  Next CPU candidate is descriptor scratch allocation reuse, justified by the
  fresh recording-thread samples; no speedup claimed or production patch applied.
- Local-marks prototype source implemented/reviewed: DEFAULT2MiB, full zero copy
  and readback around workload under existing fence; OR into stable CPU mirror,
  no new wait; unsupported async/relay modes fallback before address publication.
  Separate merged/split state handling and explicit GPU tests. Reviewer caught
  invalid duplicate-list test, foreign-WARP controls, and late failure guard;
  corrected before runtime qualification. Additional cost6MiB allocation and
  2MiB upload+2MiB readback **per nonempty submission**, plus full CPU bitmap scan.
  Compilation first exposed test-only Windows CreateQueryHeap output-argument
  mismatch; corrected, build rerun. Prototype is not yet accepted or committed.
- Low-level locality benchmark now has two distinct interpretations: unconditional
  atomic stress is an upper bound; subgroup-coalesced **load→skip→atomic** models
  actual emitter fast path with600/1,000 page bits and repeated dispatches. CPU
  reference448/448; subsequent GPU runs pass528samples/40cases, including zero
  repeated atomics. Local loses10/12 reset-outside cases; see `metadata-bench/RESULT.*`.
  These sub-ms mechanism results are not a game prediction. Do not infer atomics from
  broad declarations or predict FPS from the stress result. Sources and commands:
  `metadata-bench/{README.md,PRELOAD.md}`.
- Physical-backing refinement: a retained Section+slice owner can
  allow refresh and eager landing against stable physical identity rather than
  blocking guest VA remap across DMA. Page-number reuse allocates a new Section;
  keeping an old Arc must not be confused with keeping a GPU tile slot/version.
  All refresh reads and landing writes would have to use the captured physical
  owner, never re-resolve numeric VA; short own-view locks, no lock across waits.
  The owner foundation is implemented/tested below; a complete GPU-local adapter
  remains an unbuilt candidate, not a substitute for alias/CPU epoch proof needed
  by demand materialization.
- **Metadata hardware gate:**10 explicit Windows D3D12/bitmap invocations pass
  (merged/split, repeats, CPU-forced bits, query writes, empty lifecycle and
  async/relay fallback). First prototype EXE SHA
  `1a191806a74cc4892ad54f7c03428a44d3fd7839a9f055ad248be88eb3f66eb8`.
  Evidence: `marks-gpu-tests/`. These tests used raw atomics; root strengthened
  their HLSL to load-before-OR after qualification; that revision subsequently
  passed the foundation/combined GPU gates. No claim that cfg(test) tests exercise production
  copy-back filtering.
- **Metadata game qualification Q:**300s/124, image/input/disarm gates pass,
  room MAE1.611; frame159.50ms, prepare49.35, execute/wait87.85, back21.85ms/
  42.4MB, draws4,997.5/drops363.5. **Not an accepted performance comparison:**
  census is on and drop workload differs from initial A. Approximately30 nonempty
  submissions/frame cause~60MiB zero upload **plus**~60MiB bitmap readback/frame.
  Replan: eliminate zero uploads with local GPU clear, then investigate selective
  metadata materialization without losing unconsumed bits. No new FPS claim.
  Evidence: `arch-marks-census-Q-analysis.json`; late profiler attach missed the
  already-ended run and produced no new CPU profile (not counted as zero cost).
- **Census changes the next action:** stationary5s intervals show78–89million
  recording pin visits, **zero new pins**, 267–311ms summed pin-loop CPU time.
  Demotion has~0.55–0.61million visits, all allocator-L0, zero L1/moves/drains,
  16–19ms; snapshots are all retained, no new copies. Timers overlap and are
  instrumented/aggregate, not frame-wall buckets. Root cause here is repeated
  policy publication, not repeated VRAM→RAM moves. A per-word load/OR prototype
  can preserve monotonic policy while removing redundant atomic traffic; no
  speculative pin removal or locality claim follows from these counters.
- **Native transport correctness gate passed on actual Navi22:** sealed memfd→
  udmabuf→RADV import/re-export retains identity; type5/flags0xe/heap0. Driver-owned
  GTT is also type5; driver-owned visible VRAM is type3/flags0x7/heap1. Each2MiB
  pool has two original CPU aliases/two64KiB GPU views, verifies nonzero CPU→GPU,
  partial4KiB GPU→both aliases and all untouched neighbors after one fenced submit.
  These are native byte gates, not Wine integration, races, throughput or FPS.
  Evidence: `transport-probe-20261130-recon-a/{RESULT.md,hardware/}`.
- Targeted transport audit found two practical gaps absent from the initial
  archive summary: ordinary Wine section memfds lack MFD_ALLOW_SEALING, and current
  Wine MapMemory2 returns an existing vm_map before dispatching xmem's alias request.
  Thus neither a DMA-BUF patch pasted without new-section/seal/type validation nor
  Mesa-only xmem transplant is sufficient. Native memfd transport remains GTT,
  not automatic local VRAM. A standalone Windows private/section byte gate is
  prepared externally, not built/run yet. No system stack changes were made.
- Stable-owner foundation: narrow GPU
  provider/token API, Section monotonic IDs, precommitted owned side-view,
  owner-based access/generation publication and exhaustive physical-key alias
  invalidation; registration alone does not change placement. Six Win32/xmem
  and four watch regressions cover the concrete remap/ABA/alias risks, with
  independent review and execution below. No CPU-clean/demand or GPU-slot lease claim.
- **Foundation verified:** Windows release test targets for GPU+HLE compile with
  unchanged input hashes. Six real Win32 physical-owner tests, four physical-key
  invalidation tests, four pin-word tests and ten GPU-clear/load-before-OR/bitmap
  checks pass (24checks across13 processes). Evidence: `foundation-tests/` and
  `foundation-tests-build.*`. Independent review found no xmem-provider runtime
  defect; the public provider contract is now an unsafe trait with explicit
  validity/lifetime/once-callback obligations, including tested unwind publication.
  This is correctness infrastructure for the backend, **not an FPS optimization
  or proof that demand materialization is ready**. Placement still unchanged.
- **Actual game metadata allocation placement qualified:**120s bounded run,
  exact BDA bases and unique lifetime joins: local bitmap type0/flags0x1/heap1;
  shared mirror/zero upload/readback type5/flags0xe/heap0. All are separate2MiB
  buffers, no trace overflow or ambiguous joins. Evidence:
  `placement-layer/PLACEMENT-{RESULT.md,QUERY.json}`. Physical residency under
  gameplay pressure is not established by allocation memoryType.
- **Existing Windows transport failure reproduced on current stack:** private
  address import passes actual bytes, type5. Both ordinary section-address and
  section-file imports return successful HRESULT but type2 and zero GPU bytes
  instead of expected0xa5004000. Evidence: `transport-probe-20261130-recon-a/`
  `section-probe/hardware/`. Keep MEM_MAPPED guard; no success-by-HRESULT.
  Next transport ticket is an isolated validated section/DMA-BUF bridge with
  new sealable sections, fd/type/bounds validation and no silent fallback,
  before any AnyPS5-style pool cache or game adoption. Native byte PASS alone
  did not establish this Wine contract.
- **Archived ordering GPU gate:** Windows release typecheck,12 pure planner checks,
  real-D3D separate control/legacy-negative/joined/owned regression, same-list
  refusal and4 combined ordering+GPU-clear/preload checks pass. It deliberately
  rejects unsupported same-list/FIRST/bindless cases and is not a complete enabled
  scheduler. Evidence: `ordering-tests/` and `dependency-oracle/integration/`.
- **Pin component evidence, not shipped:**89million logical visits/5threads,
  old per-tile atomic90.048ms wall/440.486ms CPU-sum, per-word atomic4.944/22.591,
  production load-skip0.823/3.541; identical bitsets/new-pin counts,4 native and4
  Windows tests. Old benchmark consumes a return count ignored by census-off
  production, so codegen/timing are not an exact game forecast. Cold includes
  repeats, not pure first-touch. Evidence: sibling `boxon-pin-words-20261130/RESULT.md`.
- **Descriptor fixture, not shipped:**355 parity configurations pass; tested
  sizes1–256 remove5allocations/call after warm-up with equal clone/drop counts;
  sizes257/1024 still allocate5times and request8.99% more bytes. Counting fixture
  elapsed0.264s is not latency. No actual game histogram/FPS comparison. Evidence:
  `allocation-reuse/RESULT.md` and its pinned run outputs.

## Completion

Not complete: **paused at the user's request**, not externally blocked or declared
successful. No current-round FPS improvement claimed. The round closeout records
accepted correctness/tooling changes, measured failures, remaining bottlenecks,
preserved candidates and final build evidence; resumption requires a new instruction.
