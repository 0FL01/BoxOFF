# Goal: GPU-authoritative memory and sustained GTA VI performance

**Historical: D3D12 round closed.** Native Vulkan replaces this implementation; see [current goal](2026-11-30-native-vulkan.md). The results, commands and gates below describe the archived backend, not the current run/build procedure.


Status: unmet
Source: user physical-residency directive and verified external package, 2026-11-30
Last updated: 2026-11-30

## Latest round closeout

The user instructed us to capture progress, close the goals, and commit/push
after rebasing on the updated remote. Execution for this round is closed; no
game run or qualification is queued. The **10–15 rendered FPS** milestone and
the **20–30+ FPS** objective remain unmet, not verified. The durable problem
statement is [RAM/VRAM residency and coherence](../memory-residency.md).

- Retained: indexed ordinary Section aliases with incarnations, ordered sparse
  mapping transactions, exact synchronous completion, the opt-in diagnostics
  and ByteOffset experiment, and bit-equivalent batched L0 pinning. The latter
  removes redundant CPU metadata atomics; it is not a placement or FPS win.
- Latest qualified gameplay artifact: `physical-residency-production`, frozen
  EXE `fb22214dbe8feb469dd9f2971af0907ac023b996cf550800ef5fd08b30913dde`.
  **146.85 ms / 6.81 FPS** versus **142.40 ms / 7.02 FPS** on the starting `main`.
  Draw/drop workload and pressure differed; no cumulative FPS improvement was
  established. No DEFAULT owner was admitted by the title.
- DIRECT clock build (`41f3a7ca…`) observed 867 valid samples at 100 MHz; the
  user-directed stop returned 130, with the mixer unloaded and no owned
  streams. This exercises the default-off sampler but does not qualify a
  stationary-room decomposition or a new gameplay baseline. Source builds
  and raw evidence are separate from the last accepted game measurement.
- Final rebased release source `2230513`, on top of upstream `5db82c3` and
  `6307b37`: `cargo xwin build --release --target x86_64-pc-windows-msvc -p
  victory` passed. `target/x86_64-pc-windows-msvc/release/victory.exe` SHA-256
  `d59ad6fd04dc78d719816ce45df01601cf5042743164936d43874a7720d791ea`;
  frozen EXE/PDB and build log in `$w/final-rebased.GWUN5A/`. Six final
  sparse/D3D12 regression gates passed (`$w/closure-gates.5drDYL/`). No new
  gameplay run was made after closeout; the accepted FPS above belongs to a
  different, separately frozen EXE.
- The detached scoped owner and one-tile legacy mirror bridge, the checked
  vkd3d source patch and DLL manifest, and the unexecuted Host/driver gates are
  preserved in `$HOME/.local/share/boxon/research/physical-residency-closeout.LAMmnK/`
  (`SHA256SUMS` verified). They are not merged into the title backend. The
  separately named late-root GPU component gate passed before closeout;
  the new three-arm full-Host gate was cancelled before launch. The rebuilt
  vkd3d fork has not run its failure-injection GPU gates; no driver was deployed.

## Historical checkpoint for this round: ordinary-owner routes before placement

`git fetch origin main` confirmed clean `1c5f39447c3f3ee41f09a1b56fc671916b9d98ec`.
Commit and push at the end, not between experimental arms. The finish line is
the measured R1/R3 target below, not a passing component, a new control, or a
win over an artificial comparator. Retain the prior accepted baseline until
matched game evidence qualifies a replacement.

- Source: `~/Downloads/boxon-physical-residency-verified-2026-11-30.zip`, SHA-256
  `7a511c14c555db8e0af471e9528a212e85f49f5129f03631efe6f83efba261c2`.
  All 230 manifest entries verified; extraction under
  `$HOME/.cache/opencode-tmp/opencode/boxon-archive.n2QSCw/`. `DECISION.txt`,
  `review/REPORT.txt`, `physical/`, `descriptors/`, `cross-stack/`, `root/`, and
  the prior ZIP are source evidence and reproducible components, not a GPU or
  gameplay measurement. Ordinary `Section.id + index`, no-op skip, and run
  coalescing are already in main; don't rewrite them. Whole reassignment is a
  separate identity defect, not a demonstrated frame bottleneck.
- Native BAR-read discriminator (`$w/visible-vram-{read,stream}.log`,
  `visible-vram-summary.json`): paired AB/BA on CPU 0, RX 6700 XT and the
  patched process-local RADV. GPU filled both 64 MiB allocations and fenced;
  every copy verified every byte. Driver-owned visible VRAM type 3/`0x7`
  versus cached GTT type 5/`0xe`: six-trial median plain `memcpy` **0.011 vs
  4.04 GiB/s**, the SSE4.1 streaming-load copy **0.093 vs 11.40 GiB/s**;
  a dependent 4 KiB-stride randomized walk over 16 MiB took **1.48 µs vs
  16.84 ns per load**. These are single-threaded CPU-read figures, not PCIe
  capacity, GPU DMA, title demand or Wine import timing. The GTT walk can cache
  its repeatedly visited lines; this is not uncached DRAM latency. They argue
  against putting CPU-hot/read-heavy classes directly in WC visible VRAM;
  leave that policy for separately qualified ranges. Source and commands
  stay outside git with the run evidence.
- R2/R3 gate: enumerate actual `(VA, incarnation)` memberships for the same
  physical key, find all bound roots and shifted views (not just the marked
  VA), account other representations and hold/revalidate late publications.
  Old readers retire per queue. A descriptor copy cannot freeze PTEs. Snapshot
  or CPU exclusion, not merely an `Arc<Section>`, owns a content version.
  Initial capture pins the **Section**, so keep the retention interval and
  possible promotion interference visible. Don't hold Wine/PHYSICAL mapping
  locks through GPU waits.
- First runtime comparison: untouched mapped L0, same-cohort staged L0, and
  same-cohort staged unmapped DEFAULT, both eager to the captured owner before
  CPU consumers and guest signals. Verify real bound routes, transfers and
  correct bytes under partial writes, shifted/late routes, A→B→A, and an
  independently gated old reader. Unresolved FIRST/bindless/I/O isn't empty;
  40.91 MiB of marked ordinary exposure is not admitted coverage. Use actual
  game bytes/workload and comparable quiet profiles; a vacuous cohort or a
  staged-only win cannot replace the production baseline.
- Keep the pager out of the placement discriminator. The prior stateful
  MINOR|WP mechanism and Wine observer are inputs for demand, not permission to
  close live aliases or raw I/O. Pinned vkd3d already has standard ByteOffset
  views (OPTIONS22, stride 12/offset 4 GPU donor test); windows 0.62.2 requires
  an exact 48-byte UAV shim, not a private shader ABI. Verify the actual model
  before relying on that simplification. Donor AnyPS5 `2af8e79` (shared GTT
  chunk cache) and VIctory-xmem `cd811c1` (physical BO pools) are alternatives
  for the same manager, not prerequisites for DEFAULT or transferable FPS.
- Current evidence root: `$HOME/.cache/opencode-tmp/opencode/boxon-physical-residency.rbsocX`.
  Current-main release was rebuilt and pinned before changes (EXE SHA-256
  `870e3c30f688ec1499e7b4d8b089ecd71c8370a36d23c5e9a4026fab2557fba8`).
  `physical-residency-main-A` passed six clean fixed-room intervals: **142.40
  ms/frame / 7.02 rendered FPS**, p90/p99 149.00/216.35 ms, prepare 49.75,
  host execute/wait 77.70, landing 14.10 ms / 40.50 MB dirty spans, draws/drops
  4,894/339.5. Game PSS 6.73 GiB, SwapPss 1.77 GiB, client resident VRAM/GTT
  9.46/5.28 GiB. Tutorial and room captures inspected, room MAE 1.627; the
  measurement window ended before the 8,069-sample CPU profile began. This run
  is the current-main control, not an FPS gain over historical controls.
- Portable local replay passed (`archive-replay.log`): 14 native physical
  cases including 3,000 remaps, 345 schedules of the ordering model, 4,835,260
  descriptor-oracle assertions, and the exact ABI layout fixture. On this
  machine `/dev/udmabuf` was accessible and the 25 native ioctl/CPU checks
  passed at the actual 64 MiB limit. No Vulkan/Wine import is proved by that
  replay. PCIe link reports x16 at 16 GT/s, not achieved transfer throughput.
- `physical-residency-routes-Q` (EXE `e5ae259f…3af25`) reached the same room
  (MAE 1.407); instrumentation makes it **not a timing arm**. Six contained
  windows had 38.41 MiB median unique ordinary fresh-mark exposure with full
  indexed-alias snapshots, approximately 3,381 guest aliases, 1,233 tiled
  canonical coordinates, 6,165 shifted coordinates and 2,148 not-yet-tiled
  aliases. Across 41 windows: no sampled owner had *every* CPU alias already
  tiled, and no sampled owner had populated tiles in more than one canonical
  root. In the six windows, resolved Section virtual sizes totalled 710 MiB
  per window, not retained or resident bytes. This rejects an all-already-tiled
  admission rule. It supports a same-root pilot with multiple coordinates per
  slot and **lazy late tile binding** (leave holes null until legacy would
  allocate). Untiled aliases can still reach another root later. Counts are
  software publications, not completed PTE observations, actual GPU accesses,
  CPU demand, or exclusive route proof. The early log label `sparse_only` was
  removed: it did not check alternate image/texture representations. Evidence:
  `$w/physical-residency-routes-Q-{analysis,exact-intervals}.json` and `-routes.log`
  (`$w/summarize-routes.py` pairs each row with its real coverage-window bounds),
  where `$w` here is the current evidence root.
- Independent source witness: an SRV/UAV uses the resource width to select its
  shadow; a 2 GiB-crossing resource can use a separate mapped buffer even if
  the declared write span fits inside one root. A placed texture can use an
  independently versioned image with the same title bytes. No existing buffer
  overlap in the Q snapshot does not prove absence of either route in a flight.
  Next discriminator: track actual descriptor/resource identity (not only the
  declared range), qualify a nonempty scope with no unresolved overlaps, and
  use one checked suffix completion before landing or reusing staging. The old
  warning-only wait is not sufficient for a GPU-authoritative version.
- Exact-stack CPU profile (`main-A-offline/REPORT.md`): 8,069 samples, none lost;
  `tables_cached` 4.67%, AVX2 copy and merge 7.58% of on-CPU samples. These
  fractions do not divide frame latency or the blocked fence wait. The cinematic
  reached 8.17 GiB client-resident GTT and 3.05 GiB available host RAM. Room
  tile migrations were flat; reported local-budget headroom was 806 MiB.
- Hardware gates (`gates/`) passed on RX 6700 XT: cached L0 type 5/`0xe`/heap 0,
  DEFAULT type 0/`0x1`/heap 1. Both arms use the permanent sparse copy view,
  two roots with shifted views, a UAV write, an independently gated old queue,
  an A→B→A Win32 remap, partial and neighbor checks, and a late view. A separate
  test using **Boxon's real sparse mapping entry points** resolves two aliases
  of one root to the same DEFAULT slot, leaves the second coordinate null
  until tile materialization, and verifies all six root/shifted coordinates
  after late publication. These are byte gates, not a title owner enrollment.
  Also passed 43 xmem, 24 DirectStorage, and the concurrent alias-publication
  gate. Indexed snapshots validate (Section ID, index, VA incarnation), require
  no capture or promotion pin, and refuse contention/overflow/whole/placed.
- Matching-device descriptor probe passed after cloning an initialized isolated
  prefix (first, clean-template attempt timed out before creating a device).
  `71cae091` on patched RADV chose **VK_EXT_descriptor_heap** and returned
  OPTIONS22 `CreateByteOffsetViewsSupported=1`. Logs:
  `descriptor-probe/run.gnZHeE/`. This confirms a capability, not view-byte
  correctness or an FPS effect. Keep existing shader semantics and fall back
  on unsupported/untested view classes.
- Matched narrow-candidate matrix: `$w/run-lighter-arms.sh` freezes one release
  and compares both controls-off, pin-words only, structured ByteOffset only,
  and controls-off again. Each arm uses the same own-save, warmed cache seed,
  quiet mixer procedure and six uncaptured room windows. This is not the
  staged-placement discriminator; don't promote either flag on image changes,
  omitted work, or a difference within control drift. The independently parked
  prior pin trial was never an accepted game B.
- This matrix completed on EXE `bc5a80a330fcc6cf8086b1f73ec223ce0ca7afc0f8786b653da612a1bd30d7ff`.
  All four room/image/neutral-input windows passed. The relevant medians:

  | Arm | ms/frame | Rendered FPS | p50/p90/p99 ms | Prep / host wait-execute / copy-back ms | Draws / drops | Shifted resources created |
  |---|---:|---:|---|---|---|---:|
  | Foundation A1 | 153.90 | 6.50 | 144.40/154.70/193.30 | 57.75/80.70/14.85 | 4,910.5/338.5 | 647 |
  | Pin words only | 140.60 | 7.11 | 141.95/147.95/198.80 | 47.30/78.90/14.15 | 4,881.5/341.5 | 645 |
  | Structured ByteOffset only | 144.95 | 6.90 | 143.85/150.95/188.80 | 50.35/77.15/15.70 | 5,016/367 | 2 |
  | Foundation A2 | 146.00 | 6.85 | 144.30/152.90/222.90 | 51.75/78.20/15.40 | 4,990.5/355.5 | 647 |

  The six pin-batching preparation samples (45.80–48.10 ms) all beat both
  same-EXE controls. Adopt this as a narrow metadata optimization on verified
  bit parity and final release qualification (`VICTORY_PIN_WORDS=0` is the
  legacy control), not as an FPS baseline claim: off-to-off drift was 7.90 ms,
  and the improvement over initial main-A was just 1.80 ms with slightly less
  work. ByteOffset issued real SRVs/UAVs and eliminated 645 of 647
  artificial buffer-view creations in this scene/run without losing the room
  image. The 1.05 ms difference against A2 is inside drift, with different
  draw/drop and pressure histories. Keep it as a topology option, not an FPS
  or physical-residency optimization. Bytes at different guest VAs still need
  physical closure. Raw logs and images under `boxon-performance-pivot/`,
  analyzer output at `$w/lighter-arms-analysis.json`.
- Current qualification follow-up: `$w/run-final-gates.sh` rechecks the
  hardware transport, same-root late publication and sparse ByteOffset bytes,
  including wrong/absent suffix and inactive staging slots. The fence check
  proves the queue reached a point; it is not proof by itself that a void
  command-list submission ran. The test transport records a literal suffix
  epoch and checks it separately before exposing payload. FIRST diagnostics
  now inventory the actual texture refresh *candidates* drained by both
  `Early::take` passes with the heap worker off. Their VAs are resolved at a
  later pre-submit endpoint and could have changed since refresh; zero overlap
  is not an exclusion proof. These are not demand faults or alias leases.
- `$w/run-source-census.sh` is the next targeted title qualification, not a
  performance arm. It distinguishes populated vs. potential multi-root
  memberships, cached L0 vs. WC L1 routes, actual FIRST refresh candidates,
  and a bounded comparison of the proposed eager upload to live legacy L0
  bytes after preparation and before execution. Compare ordinary owners
  across aliases *and* against the guarded CPU sample of an indexed alias;
  sample between two membership checks without capture or a promotion pin.
  This observation is not atomic with ordinary stores or I/O. Bindless can
  leave data in a legacy GPU copy, and a partial refresh can leave untouched
  bytes different. Whole-page differences are a warning (may lie outside the
  active view), not a proof of game corruption. If live routes conflict inside
  used spans, either seed from the correct old GPU version or narrow/decline the
  cohort instead of overwriting it from CPU. Equal bytes alone do not establish
  a lease, future stability, or native-I/O ordering.
- **Source census completed** (`physical-residency-sources-Q`, EXE
  `8877d6dd…c71cd`). In six contained room windows the median **617.5** sampled
  ordinary owners (38.59 MiB) all had aliases in **multiple potential 2 GiB
  roots**: zero had populated tiles in multiple roots, but a registry keyed to
  just the currently populated root is insufficient. There were 1,257.5
  populated tile coordinates (median 6.5 WC L1) and 2,080 untiled aliases.
  FIRST consulted a median 1,085.5 refresh candidates per window, with no
  observed overlap at the later pre-submit endpoint; this excludes neither
  earlier remaps nor actual CPU/texture conflicts.
- **CPU upload is not universally byte-equivalent.** Of 118 guarded samples
  (97 distinct physical owners), two disagreed with mapped L0 and the legacy
  aliases themselves disagreed in both cases. One had a fresh ordinary shader
  mark (32,989 differing bytes in the full-page comparisons); one was in the
  fixed-room window (11,493 bytes, no fresh mark). In the fixed room the three
  fresh sampled pages also had at least one WC alias not included in the byte
  comparison. This rules out blindly uploading whole CPU pages for all owners;
  it does not prove the differing bytes are in live view ranges or that a
  conservative nonempty cohort is impossible. Evidence: `$w/physical-residency-
  sources-Q-{exact-intervals,byte-summary}.json` and `-bytes.log`.
- Final component rerun `$w/closure-gates.p0Qcal/`: staged L0/DEFAULT type and
  byte gates, late publication/hole semantics, ordinary and *sparse* ByteOffset
  shader bytes and bounds, alias publication all passed. The sparse descriptor
  gate compares the legacy view at shift 64 KiB/first 1 with root offset 65,548
  (stride 12), and reads back through the opposite alias. The staging gate
  rejects a completed fence with the suffix omitted, a replayed old suffix,
  and a slot past the short suffix's active extent. `UpdateTileMappings` still
  reports only issuance, not driver acceptance of every individual bind.
- The next live-placement trial is under development in the detached research
  worktree `$w/stage-worktree`, separate from the release checkout. It targets
  a bounded, synchronous DIRECT flight with strict pre-submit byte equality,
  complete current physical membership, lazy late routes across chunks, and
  guarded restoration/landing. This scoped comparison can establish a first
  locality signal, not persistent PTE/content ownership by itself. It is not
  part of the qualified release until a nonempty title gate passes. A timed
  staging comparison must report all extra restore/transfers/waits, and still
  compare to untouched mapped L0. Do not relax the invariant on an empty
  cohort or claim improvement from the component-only bytes.
  The isolated `ScopedRoutes` hardware fixture (`$w/stage-route-gate.cA0i6g`)
  passed: an untiled alias in a previously uncreated root joined when
  materialized; after restoring it, overwriting the staged slot no longer
  changed either legacy route. That does not exercise CPU/raw-I/O exclusion
  or driver bind rejection. The scoped Host implementation builds, but no
  title CPU/raw-I/O lease is registered; `unproved_cpu_io_scope` is an
  intentional refusal, not a qualified in-game placement arm. The current
  source census also identifies a ~710 MiB Section, so a 256 MiB retained
  Section cap would veto it even with a lease. The research cap is 768 MiB
  charged once per Section; it is not 768 MiB of new GPU allocation.
  `physical-residency-stage-refusals-Q`, EXE `6fff140f…`, tried DEFAULT with
  ByteOffset enabled: 17,008 logged attempts across 19 windows, zero staged
  owners/binds/transfer bytes; the three sparse-writing candidates all hit
  `unproved_cpu_io_scope`. It then hit a RADV SQC read GPUVM permission fault
  at `0x8001072000` in the cutscene and exited 5 (`bounded_completion`). This
  is a real execution failure, not a DEFAULT placement measurement. No staged
  operation was issued; do not attribute the fault to placement. ByteOffset
  remains opt-in and is not part of the qualified release.
  That same-binary ByteOffset-off control (`physical-residency-stage-no-byteoffset-Q`)
  passed the cutscene with the exact same 12 pipeline labels in the nearby
  eight-list batch and reached the fixed room (MAE 1.684). It logged 16,510
  lease refusals across 58 reporting windows, zero staged binds or bytes;
  its **157.70 ms / 6.34 FPS** is a refusal diagnostic, not a treatment
  effect. ByteOffset or its interaction with this build is the leading
  discriminator; the passing earlier ByteOffset arm and absence of a
  resource attribution mean this one pair is not a confirmed regression.
  There is a separate smaller discriminator: stage only a private legacy L0
  sparse tile and its covering shifted GPU resources, then restore **all**
  GPU bytes to the original mirror before the unmodified marks, snapshots,
  and current-VA copy-back. That does not dereference or seal guest memory,
  change kernel I/O, or unify distinct VAs; it cannot qualify persistent
  physical ownership. It can isolate placement cost before the title lease
  exists. Unchecked driver binds can silently misroute and lose writes even
  after a successful suffix fence, so require a checked vkd3d path or a
  distinct-byte witness over every affected route including restore. The
  exact-owner path still needs a CPU/alternate-route lease; a PTE guard
  alone can deadlock (`XMemFreePhysicalPages` reads the caller's page list
  with `PHYSICAL.write()` held) and raw kernel I/O can bypass the fault path.
- Native staged DMA gate (`$w/transport-bench/run.dzFdkK/`): twelve timed
  AB/BA pairs per size, all full-byte checks passed on the same RADV graphics
  queue. Cached type-5 upload → working → cached type-5 readback; only the
  working allocation differs (type 5/`0xe` vs type 0/`0x1`). GPU timestamp
  medians at 1/4/16 MiB per leg were **0.127/0.469/1.858 ms** (GTT working)
  versus **0.062/0.299/1.164 ms** (DEFAULT working). CPU submit-through-fence
  medians were **0.256/0.636/2.058** vs **0.183/0.448/1.355 ms**. This
  isolates placement-dependent transfer cost, not sparse mapping, shader
  locality, copy-back, budget behavior, or the unchanged mapped-L0 baseline.
- **Qualified release checkout:** `physical-residency-production` with default
  pin batching, ByteOffset and all census flags unset. Bit-parity test passed;
  the game completed six clean fixed-room intervals, image MAE 1.313, then a
  separate 25 s CPU profile. **146.85 ms / 6.81 rendered FPS**, p50/p90/p99
  147.05/156.80/204.15 ms, prepare 49.35, host execute/wait 81.70, copy-back
  14.80 ms / 42.45 MB dirty spans. Draws/drops 5,001/361.5, no compile/pipeline
  wait. Process PSS 8.87 GiB, no sampled SwapPss; resident VRAM/GTT 9.80/5.06
  GiB. Against original main-A this was **4.45 ms slower / −0.21 FPS** with
  more renderer work and different pressure; no cumulative FPS gain or gain
  from placement is established. The bit-equivalent batching reduces duplicate
  CPU metadata work, not PCIe traffic or landing. `victory.exe` SHA-256
  `fb22214dbe8feb469dd9f2971af0907ac023b996cf550800ef5fd08b30913dde` at
  `target/x86_64-pc-windows-msvc/release/victory.exe`, frozen copy and PDB under
  `$w/physical-residency-production-inputs/prepared/`. This is the verified
  executable with the foundation, not an achieved 10–15 FPS baseline.
  Independent exact-EXE/PDB post-window profiling found **80 → 2** samples
  on the targeted pin loop/helper in two 25 s profiles (both zero lost), not
  a change in the pinned tile set. AVX2 copy/merge remained 7.84% of on-CPU
  samples and descriptor tables 4.27%. Host execute/wait is still the largest
  unresolved frame-time bucket, not a GPU timestamp. See `$w/production-offline/`.

## VPM design and gate history

**Durable architectural problem:** [RAM/VRAM residency and coherence](../memory-residency.md).
The sustained 30+ rendered FPS objective requires addressing both redundant
synchronization and actual locality/capacity costs. VPM and native Vulkan are
candidate implementation paths, not predetermined solutions. The linked problem
statement preserves the evidence and completion criteria across R&D rounds;
the latest round closeout above owns execution and experiment status.

Use one persistent physical-owner manager. A stable physical allocation and
range, not guest VA, identifies bytes; aliases and GPU bindings have independent
generations. GPU-written buffer versions remain GPU-authoritative across submits;
CPU materializes for a real consumer, then only the CPU-opened aliases are
reclosed. Polling, signaling, I/O and CPU-hot ranges use a shared/eager policy
within the same manager. An allocation reference does not freeze contents:
hold required versions and backing slots through last use, with wait/COW/snapshot
and bounded pending/retirement charged to a total backing/staging/metadata budget.
Separate GPU completion, CPU landing and guest-visible completion. Never hold
PHYSICAL/submitted/Wine mapping locks during a GPU wait. HLE reads need explicit
footprints; same-list/FIRST/bindless and unknown footprints are not empty.
Textures retain independent versioned representations with explicit conversions.

### Required gates for resumption

| Outcome | Acceptance evidence | State |
|---|---|---|
| R2a CPU mechanism and logical contract | Re-run package gates and compare with retained Win32 owner/key invalidation checks | Package gates passed locally; Win32 reference 6+4 from closeout |
| R2b Matched quiet control and coverage | Current clean release, fixed own-save/neutral input/Series X/1080p/0.667; valid world images, draws/drops, frametimes and process memory. Separately count unique physical bytes, declared eligibility, actual marks, CPU consumption before overwrite, opened aliases, mapping/I/O fallbacks and all movement/retention costs | Control `vpm-physical-control-A` qualified; coverage open |
| R3a Placement discriminator | Non-vacuous same-cohort L0 vs unmapped DEFAULT/reserved GPU-local, physical-owned eager landing, actual placement, byte parity (including neighbors, aliases, remap, queue/retirement) | Prototype and component gates; no title cohort bound |
| R3b Persistent visibility and dependencies | Same backing eager vs demand, one Wine MINOR\|WP mapping/pager owner, new-alias handshake, nonexpiring pre-syscall/completion I/O leases, CPU-hot controls, versioned consumers and bounded memory under pressure | Open |

R1 and R3 still require matched release A/B/A with correct image and comparable
draw/drop workload before adoption on `main`, commit/push and production build.
Reprofile the accepted baseline; record the next falsifiable bottleneck if the
FPS target is still unmet. Do not use an empty cohort, omitted draws, a synthetic
ratio, or an unqualified timing run as evidence for R1.

### Package and first local evidence

- `~/Downloads/boxon-vpm-cpu-validated-2026-11-30.zip`, SHA-256
  `8d94265a73c4657b374e54a8693e7f0bd25dded7159e74677615d8b18baff005`.
  Read `README.txt`, `DECISION.txt`, `review/REPORT.txt`; package roots for source
  and raw results: `engine/`, `linux-faults/`, `fullstack/`, `review/`.
  `fullstack/vpm_contract.h` is a design sketch, not a deployed ABI.
- Extracted into `$HOME/.cache/opencode-tmp/opencode/boxon-vpm.sLcSfq` (called
  `$w` below). From `$w/boxon-vpm-cpu-validated-2026-11-30`, `sha256sum -c
  SHA256SUMS` and `sh REPRODUCE.sh` passed on local Linux 7.2.15; raw output
  `$w/reproduce-local.log`. 20 direct cases, four negative controls, 67,742
  byte-oracle comparisons; native 10 + 11 + 9 checks, retry survives
  `BudgetBlocked`, dependency negative 8 checks. UFFD features 131071,
  MINOR/WP supported, resident read not observed by WP, unregistered alias
  bypasses WP, raw kernel I/O fails with EFAULT (14); no sysctl/kernel change.
- Native retained memfd + MINOR/WP + guest PTE removal + CONTINUE_MODE_WP proves
  write-first, partial and same-value stores and repeated epochs for one guest
  accessor. It does not prove concurrent Wine/async-I/O/DMA behavior. Don't
  replace guest PTE removal with hole punching, introduce a second VMA owner, or
  assume user-mode UFFD catches kernel I/O. Revalidate content and map epochs
  before reopening just the consumer alias. Dependency, fault, GPU bind and
  transfer granules are independent; if CPU flag and GPU payload share a PTE,
  byte-range exclusion alone cannot avoid the false dependency cycle.
- Package paired CPU-only evidence (32 MiB, four aliases, 20 epochs, initial
  arm amortized in totals): demand vs eager 0.903 vs 2.961 ms for sparse
  scattered batch1, 0.676 vs 2.631 ms for sparse clustered batch8; scattered
  10% loses 4.452 vs 3.155 ms; scattered 1%/batch64 overfetch loses 14.073 vs
  2.600 ms. Full-window rearm loses even with zero demand. CPU-hot and pressure
  return traffic; no synthetic thresholds translate directly to the title.
  The model's pending FIFO retry bug was fixed; its residency scan and loose
  aggregate RAM bound are not production mechanisms.
- Same package source, local `python3 -B "$pkg/linux-faults/run_steady.py"
  --out "$w/steady-local"`: 156 timed rows plus correctness and separate
  strace, no game/build in parallel. Local all-in medians (eager → demand,
  ms/epoch): zero 1.697→0.144; scattered 1% batch1 1.636→0.424; clustered 1%
  batch8 1.745→0.374; clustered 10% batch64 1.754→1.738 (lost one of three
  pairs); scattered 10% batch1 1.722→2.327; scattered 1% batch64 1.607→10.527;
  clustered 100% batch64 3.054→15.729. These are CPU component timings only.
- The prior `eager-local/candidate.patch` is an unbuilt, WIP-relative L1/WC
  design with a permanent alias seal, not the requested unmapped backing. Use
  its correspondence and negative cases, not its enrollment policy wholesale.
  Preserve the Mesa NIR fix and Navi22 coherence/fault capability guards; use
  a separate reproducible Wine/vkd3d/RADV/kernel profile only where needed.

### Control protocol

Historical reference `arch-pin-quiet-A` used an unaccepted prototype build in
its control setting; do not substitute it for current clean release. Fresh A
used the verified clean `ec4a198c4081c3e524472325bc445160393e096cad9a572b82f656c802c59982`
EXE, cloned cache/prefix namespaces and the immutable own-save seed. Accepted
six-interval medians: **144.45 ms/frame (6.92 rendered FPS)**, present p90/p99
157.25/205.80 ms, prep 49.30 ms, host execute/wait 78.95 ms (not GPU
execution), copy-back 15.65 ms / 42.55 MB of dirty spans, draws/drops
4968/364.5, zero compiler/pipeline-wait. Median process PSS 6.33 GiB, swap
1.97 GiB, resident VRAM/GTT 9.85/4.81 GiB; CPU weighted 339.8% of one core.
Cutscene, movement tutorial and room images inspected (`frame-5512.png`,
`frame-5774.png`, `frame-5870.png`),
room MAE 1.573. Two owned playback streams verified muted at zero, private
module removed, default sink unchanged. The run ended as bounded (124); no
RGP, `GPU_TIMING`, or post-window profiler was enabled. This is a control,
not an optimization. Existing lossy RGP indicates a memory-stall lead but is
not repeated or reinterpreted as whole-frame attribution.
The DRM client GFX counter advanced 12.98s over 25.63s sampled, not a GPU
frame-time split. The saved RGP has missing SQTT on both engines: VMEM was
46.77% of surviving instruction-stall cycles and measured PCIe traffic was
977.83 MB over 426.47 ms, useful leads, not occupancy or saturation claims.
Reaching 10 FPS would require 44.45 ms off the measured frame: even removing
the entire observed 15.65 ms copy-back label in isolation would not reach it.

All game runs, including smoke, must use the mixer wrapper. Heavy builds, other GPU
workloads and profiles are serialized with performance arms. See the old
launcher/analyzer under `$a`, the previous architecture evidence root:

```sh
a=$HOME/.cache/opencode-tmp/opencode/boxon-architecture-20261130
w=$HOME/.cache/opencode-tmp/opencode/boxon-vpm.sLcSfq
r=$HOME/.cache/opencode-tmp/opencode/boxon-performance-pivot
label=vpm-physical-control-A
export BOXON_MATCHED_PREP=$w/prepared BOXON_MATCHED_PREFIX=$w/prefix
export BOXON_PERF_PROBE_ROOT=$w/prepared BOXON_PERF_ISOLATE_INPUT=1 BOXON_ARCH_PROFILE_AFTER_WINDOW=0
export VICTORY_ASYNC_SUBMIT=0 VICTORY_MULTI_FLIGHT=1 VICTORY_LOCAL_MARKS=0 VICTORY_MEMORY_CENSUS=0 VICTORY_PIN_WORDS=0
python3 -B "$a/sample-run.py" "$r/$label" > "$w/$label-telemetry.log" 2>&1 &
sh tools/perf/mixer-muted-run.sh --log "$w/$label-mixer.jsonl" -- bash "$a/launch.sh" "$label" probe
wait
python3 -B "$a/analyze-architecture.py" "$label" --require-telemetry --output "$a/$label-analysis.json"
```

### Qualification iteration 1: ownership denominator and early transport

- `vpm-physical-census-Q`: experimental release `2b106a2f…c06221`, same launch
  as A except `BOXON_PERF_PROBE_ROOT=$w/census-release VICTORY_OWNER_CENSUS=1`.
  Same world gate passed (room MAE 1.572). **Not a performance arm**: 181.75
  ms/frame with instrumentation, 5042/372.5 draws/drops. Five fully contained
  census windows (25.055s) had medians **387.75 MiB indexed physical pages**,
  **213.75 MiB ordinary backing, all observed ordinary views multi-alias**;
  the other ~174 MiB is whole, not the sole hot-write candidate. These are
  unique physical-key page footprints per window, not repeated VA declarations.
  Of 2,663 observed sparse-write submissions, 2,386 had bindless heaps and
  all had uninspected FIRST; actual runtime eligibility is not yet proved.
  `marked_ordinary_unique_bytes` was ~40.19 MiB of post-fence bitmap exposure:
  review established it can include old unconsumed marks, so this is **not**
  a confirmed current-write metric. Explicit CPU read hints overlapped a
  median 9.44 MiB, with no overlap with observed marked bytes; neither count
  measures actual guest CPU consumption or I/O. Raw coverage and filtered
  windows: `$w/vpm-physical-census-Q-{coverage.log,stationary.json}`.
- Review found two biases: unconsumed bindless bits can survive bitmap
  retirement, and a page without a pre-submit physical ID could change mapping
  before the OS classification. The revised probe counts only `0→1` after a
  confirmed fence as a fresh non-forced mark, reports ambiguous bits separately,
  classifies xmem endpoint changes before physical joins and labels OS fallback
  as a post query. No production mark retirement changes. Endpoint equality
  in Q missed A→B→A. Q2 carries a separate view incarnation, assigned at
  successful section-backed view installation, preserved on identical-slice
  no-op, and not assigned to unindexed placed/private regions. This is still
  an observation, not a pager lease. A `0→1` transition proves new exposure
  in the 40-bit bitmap, not exact bytes or provenance if a high-address GPU
  write aliases the same bit.
- Working-tree prototype: capture ordinary multi-alias section owners, block
  initial whole promotion while retained; snapshots and landing address the
  captured owner. Added a bounded, unmapped DEFAULT / CUSTOM WB L0 sparse
  transport with identical staged copies, plus a real D3D fixture to compare
  actual VkDeviceMemory flags, partial writes, alias barriers and rebind after
  both queue users retire. The fixture's synthetic owner routing and the HLE's
  real Win32 remap tests remain separate gates. No title binds redirected.
- Actual RX 6700 XT component gates passed on the pinned Proton/vkd3d and
  process-local patched RADV: L0 **type 5/flags 0xe/heap 0**, DEFAULT
  **type 0/flags 0x1/heap 1** (non-host-visible device-local). Both arms staged
  the same three raw tiles with 4 KiB partial writes, shifted GPU alias in
  both directions, blocked rebind pending an independently gated second queue,
  byte-exact neighbor and subsequent-slot checks, and retained-owner landing
  after a synthetic A→B route switch. This proves allocation type and fixture
  byte behavior, not title residency or performance. First attempt failed
  before binding because the probe expected `vulkan-1.dll`; retry matched the
  pinned loader's `winevulkan.dll` path. Review also added fail-closed fixture
  teardown if retirement cannot be confirmed and excluded test-only transport
  from the production library build. Run `cargo xwin test --release --target
  x86_64-pc-windows-msvc -p victory-gpu --lib --no-run`; isolated Proton
  `runinprefix ... backing::transport::tests::sparse_transport_{l0,default}_two_queues
  --exact --ignored --nocapture --test-threads=1`, outer 45s deadline per arm.
  Artifacts: `$w/physical-gates-r2/`; old-attempt logs retained in
  `$w/physical-gates/`. Separate Win32 gates there passed 8 physical-owner and
  4 physical-key invalidation checks, including current alias publication and
  whole-promotion interlock. The added mapping-incarnation ABA regression is
  a separate follow-up gate.
- `$w/wine-bridge`: native CPU fixture passes late alias joins-closed,
  pre-`pread` lease and short/EOF/error, write-first and no re-revoke for
  already-closed aliases. Built a matched x64 Unix/PE NTDLL pair from pinned
  `e60892c` with its view-tree sources preserved; existing export names and
  ordinals unchanged. Private stock prefix correctly refuses missing ABI
  (77); independently staged patched prefix passes version/size refusal and
  final writable MAP_SHARED observation for duplicate handles and late remap
  (0). Both private servers were stopped. This checks the actual mapping
  hook, not paging: the observer does not arm a VMA and the live pager/I/O
  capability bits remain clear. Build and evidence at
  `$w/wine-bridge/observer-run.BijSGMpP`; source recipe `build-run-observer.sh`.
  A concurrent edit interrupted the first wrapper after both DLLs built;
  resumed staging with frozen `resume-observer-B.sh` after reverse-applicability
  verified the patch against the retained compiled source. No installed stack
  or existing prefix replaced.

### Qualification iteration 2: no representative alias-free route

`vpm-physical-census-Q2` used `BOXON_PERF_PROBE_ROOT=$w/census-release-r2`
(EXE `a1d5f424…250c43`), otherwise the Q protocol. Room/neutral-input and
capture disarm passed (MAE 1.418), but **two shader translations** entered the
six-interval timing window; scene analyzer rejected the performance gate.
Do not use 182.50 ms/frame as an A/B value. Diagnostic extraction only:
`python3 -B "$w/summarize-coverage.py" vpm-physical-census-Q2 --diagnostic`
→ `$w/vpm-physical-census-Q2-summary.json`. Six whole census windows within
that room interval (30.075s): 387.94 MiB indexed, 213.94 MiB ordinary (again
all multi-alias), 40.91 MiB ordinary associated with fresh non-forced bits,
87.03 MiB of fresh-mark GPU route slots. **Zero fresh marks on tile zero or
routes without a covering shifted view across all 41 diagnostic windows.**
No cap/truncation or observed indexed mapping changes. 2,729 of 3,234 observed
submissions had write-capable bindless heaps; none establishes complete CPU,
I/O or FIRST footprints. This rules out the alias-free transient pilot as a
representative discriminator for this sample. It does not rule out moving an
entire GPU route equivalence class under one version/binding transaction.
Bytes use 64 KiB pages; distinct GPU routes and repeated submission visits
are not additional unique physical RAM. The fixture's existing staging cap
is 16 MiB per slab/heap, not a production aggregate-budget check. Budget
both slabs, physical snapshots, retained sections/versions, heap slack and
queue metadata in the adapter, then verify pressure with client counters and
swap rather than inferring residency from the VkMemoryType.

The following read-side/integration gate is not solved by the 40.91 MiB
exposure: it is unknown which GPU writer set a colliding bit, which CPU
mapping consumes the produced bytes before overwrite, whether the aliased
resource has a live older GPU reader, and whether a consumer bypasses HLE
through native I/O. Sample/qualify those boundaries rather than treating
unobserved reads as zero.

DirectStorage `PAGE_DESTINATION` prototype: for ordinary sections resolve the
page list once before source I/O, retain Section/slices through direct fill or
scatter retry, and publish to current aliases by physical key before request
status. The old scatter retry could re-resolve a recycled page number. Review
found a distinct negative: an **already whole** reservation can move an
unbound page to a different slice even with the allocation pinned, and a
placed pointer's native view is not retained by a Section reference. The
corrected version routes the **entire** affected request through legacy late
resolution and tests the unbound swap, instead of silently broadening the
retained claim. Ordinary retention is still **not** mutual exclusion against
CPU/GPU consumers, a raw-VA kernel-I/O lease, or coverage of HLE `OVERLAPPED`.
The prior prototype passed 41 xmem and 24 DirectStorage tests at
`$w/hle-gates-r3/`; the first review fix passed 42 xmem and 24 DirectStorage
checks at `$w/component-gates-r4/`. A further review exposed a stale
`whole_owners` entry after the old unbound page number is recycled into a
different ordinary Section; validate section and slice before displacing the
cached owner. Final Windows build at `$w/hle-gates-r6/`: 43 xmem and 24
DirectStorage checks passed, including stale whole-key reuse, whole-path
legacy fallback, publication and ABA. The stale-key regression passed in
isolation first; its fixture now selects its fresh reservation explicitly in
the shared test process. `cargo xwin check --release --target
x86_64-pc-windows-msvc -p victory` passed on the final working tree. No title
paging was armed.

The map-before-publish increment queues initial sparse alias mappings before
inserting the alias in the registry visible to another descriptor builder.
It rechecks after off-lock resource allocation and does not hold the alias
list lock during enqueue. The deterministic publication/duplicate race test
passes. It does not fix submitted-work visibility of mutating a shared
descriptor slot, make old tile snapshots immutable, or qualify relay+sweep.
The r4 hardware gates also passed again with actual committed Win32 section
views: keep the exact VA, remap A→B while the second queue is gated, add a
late alias of A, land only to retained A, then remap B→A and re-read. The
component test uses Win32 sections directly; xmem publication is tested
separately. Both arms keep the same observed type-5/type-0 placement, data and
queue/neighbor checks. Evidence: `$w/component-gates-r4/` (1+1 hardware, 1
publication and 4 watch tests), including the exact filter logs.

Next falsifiable placement gate: switch **all** resolved shifted GPU views of
the same slot in one binding transaction, not only the canonical root and not
only tile zero. Serialize new view/descriptor publication against that
transaction, retain old bindings and content through every queue last-use
point, and verify partial write plus a real Win32 A→B→A remap during an owned
flight before using the new route in the title. Compare same-cohort staged L0
and DEFAULT with the same visibility schedule; untouched mapped L0 is a
separate overhead control. Restoring the full prepared tile before legacy
landing would isolate placement but is **not** the physical-owner or persistent
visibility solution. No FPS optimization has been adopted or pushed.

Production remains `a41451295733404b621a27109647fef686237984` and
`target/x86_64-pc-windows-msvc/release/victory.exe` SHA-256
`ec4a198c4081c3e524472325bc445160393e096cad9a572b82f656c802c59982`.
Q/Q2 were diagnostic executables; the later correctness changes have component
and app checks, not a new game A/B/A. Research diff, source recipes and compact
evidence are archived outside git under
`$HOME/.local/share/boxon/research/vpm-20261130/`; raw logs/captures remain in
the run directories. `cargo xtask policy` reports four unchanged baseline
violations (`emit/lower.rs` size and three Mesa/placement tool extensions);
none is from this diff. Ordinary production saves, caches, installed stack and
the default audio route were preserved; the private launch/test services were
stopped.

## Objective and required outcomes

- R1 — Reach stable **10–15 rendered FPS first**, then pursue **20–30 FPS and
  above**, by addressing architectural causes rather than skipping work.
  Acceptance: equivalent own-save scene/input, release A/B/A, correct image and
  comparable draw/drop workload; report frame medians/tails and RAM/VRAM/GTT.
  Status: closed unmet. Current qualified foundation run is 146.85 ms/f
  (6.81 FPS); neither it nor prior references imply that the complete title
  workload renders or that the regression/improvement is attributable.
- R2 — Reconcile donor research with current main, investigate independently via
  `general`, and run real profiling/prototypes/low-level benchmarks.
  Status: verified for this round. Independent source recon, local archive
  reproduction, profiling and component evidence are recorded. CPU demand and
  qualified title cohort coverage remain unmeasured; no active work remains.
- R3 — Implement and review confirmed improvements, commit/push accepted changes
  to main, build the current production executable, and preserve measured gains,
  failures, bottlenecks and reproducible next actions across sessions.
  Status: verified for the retained foundation and rebased release build only.
  No validated title placement or FPS optimization was adopted. Production
  and opt-in experimental evidence are separated above.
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
analysis/review → reprofile the qualified local baseline. Commit/push confirmed
changes at the end of the work, per the latest user instruction.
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

## Previous round checkpoint (closed)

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

## Measurements — previous round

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

## Previous round closeout status

Both recorded rounds are closed without a confirmed FPS improvement. The
latest closeout at the top of this document owns the disposition. Resume
only on a new directive; the design problem and unmet outcomes remain evidence
for future work, not a queued experiment.
