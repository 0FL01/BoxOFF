# Boxon performance R&D pivot

Status: active · Source: user “Boxon — Performance R&D pivot”, P0–P3

[Bring-up index](../2026-11-29-linux-rdna2-bringup.md) · [Execution constraints](contract.md#constraints)

## Objective and acceptance

Keep the validated compatibility baseline. Establish what performance is actually
attainable on RX 6700 XT/Linux and test structural limits before further memory
micro-optimizations. A repeatable measurement or a documented, falsifiable
negative result counts; a preset, loading-screen FPS or a cross-scene ratio does not.

| Outcome | Acceptance and primary evidence | Status |
|---|---|---|
| P0 (user §P0) | Pin upstream ancestry, effective flags and build profile; clean release and isolated upstream/Legendary reference measurements, same own save/scene, console, output/render scale, interleaved A/B/A; record unavailable comparisons separately | in_progress |
| P1 (user §P1) | Establish eligibility and real path use for relay/submit/thread/thin, placed, cold skip, WC no-back and heap worker; one change per arm, with bytes/submissions/fences/correctness/pressure. Series S and resolution arms are workload scaling, not runtime wins | in_progress; eligibility audited, A/B/A pending |
| P2 (user §P2) | Existing gameplay RGP: per-SE INFO classification and bounded AMD 0.1.6 streaming aggregates, queue/SPM observations and attribution/quality limits. Stop at actionable coarse evidence; no new decoder/full instruction export | verified; [streaming evidence](gpu-profiling.md#p2-streaming-aggregation) |
| P3 (user §P3) | Compare native placed-memory companions and lazy-readback donor; measure CPU demand for GPU-written pages before overwrite/remap and prototype an evidence-backed copy-elimination path without weakening correctness guards | in_progress |

## Change envelope

The user grants standing authorization to launch, profile and prototype without
asking again. The orchestrator delegates independent audits/analysis to `general`
subagents and serializes game runs and full builds. Use the [existing constraints](contract.md#constraints):
process-contained input, game-resource-only captures, finite game runs, unchanged
coherence and retirement guards, no opaque cache transfer. Preserve the original
runtime/prefix/save; use isolated reference workspaces, cloned prefix and own save
seed with per-arm working copies and persistent matching caches. Keep proprietary
artifacts external. Record evidence and commit/push atomic, validated increments.

Use release without diagnostics/RGP/GPU timing/DRED/heavy captures for the primary
comparison. A separate diagnostic witness can establish scene/control, not FPS.
After P0–P3, continue with the next falsifiable hypothesis supported by evidence;
do not turn an unmeasured lead or incomplete RGP attribution into a prerequisite.

## Current checkpoint

- **Target: P1 COLD_SKIP single-switch comparison.** Plain release now verifies
  actual skipped-page work. Compare `0/1/0` with scene, workload and repeatability
  guards before deciding whether the switch matters. Placed-memory stays off;
  P0 still needs a matched room window for each reference runtime.
- **Gate:** identical scene/control state, console, effective scale and output, no
  profiling instrumentation in measurement windows, stable controls and matching
  warm per runtime. If the scene cannot be demonstrated, retain startup evidence
  only and resolve the smallest missing scene gate first.

## P0: reference identities and measurement protocol

- At fork `2d4de1c`, `git rev-list --left-right --count HEAD...885ca1a` gives
  **55 ahead / 0 behind**. The extra commit since the reported 54/0 is the docs
  split; the upstream head is `885ca1aa153ba80210462015e77d9d0eb964ff04`.
- Clean upstream is staged in a detached worktree, and [Legendary](https://github.com/maakiopus/Legendary/tree/778f49bef2905dc8f9175b7dcc8148f7b2044dfe)
  in a separate clone. Its [9.2 fps result](https://github.com/maakiopus/Legendary/blob/778f49bef290/docs/20fps.md)
  uses a different save, Proton and settings. Upstream's report is also not a
  result on this host. Treat reference runtimes as distinct arms, not presets.
- All three Cargo manifests use thin LTO/1 CGU in `release`, vs no LTO/16 CGU
  in `diag`. Diagnostic features are an additional independent difference.
  Plain release has the built-in presentation meter and per-interval counters;
  the `on the GPU` field is host execute/wait elapsed time, not a timestamp.
- Target comparison: Series X, 1920×1080, title upscaler scale 0.667; confirm
  the byte-checked title edits and actual presenter dimensions for each arm.
  Use our own immutable save seed, separate disposable working data, warmed
  namespace per binary/flags, and identical phase/camera. Compare medians and
  tails only when A and A′ agree and the same work executed. Do not use an
  elapsed-time offset, draw-count threshold alone or a replay file alone to
  match phases. Stock release at `2d4de1c` does not handle `VICTORY_CAPTURE`;
  automatic input still needs fresh in-game confirmation of the prompt.

First local checkpoint (`boxon-performance-pivot`, external):

| Evidence | Result |
|---|---|
| `2d4de1c` clean release build | `cargo xwin build --release --locked --target x86_64-pc-windows-msvc -p victory` passed; archived executable/PDB SHA manifest |
| Prep with new isolated caches | Target `eb959ad9b1480a43`, lanes 32–64, 2,294,784 views, 2,048 samplers, native16; 2,885 recipes matched, 2,557 built / 293 loaded, 35 unsupported, 0 missing; only declarative recipes copied |
| `clean-release-startup` | Isolated prefix and data copied from one immutable, hashed private save seed. 55 s bound/124, no prompt injection, no captures, RGP, GPU timing or DRED; no game-world result. Three resolution sites applied, actual presenter 1920×1080, Series X. Do not count the 13-draw account/menu-rate intervals as gameplay |
| Guard baseline | Patched Mesa 26.3.1; raw typed loads, publish-safe and write marks retained; relay, submit thread, thin lists, placed, cold skip, WC no-back, heap worker and sweeping explicitly 0 |
| `release-want-scene-series-x` | Opt-in release `want`/`stop` prototype built, diagnostics configuration checked, same full cache target and repeat warm: 2,850 loaded, 0 built, 3,099 DXIL hits/0 misses. 300 s/124. Verified boot, cutscene and room tutorial from copied save data after one visually gated process-contained Enter. `stop` was consumed; a later `want` remained unconsumed with no extra PNG. No FPS accepted: late Enter and not a matched scene window |

At native 1080p, the old 4K-relative template did not cover the same title UI
pixels. The capture-only observer now uses the actual 1080p regions. Tested
against five real account-prompt positives and logo/loading negatives; the
movement-prompt crop recognizes the tutorial in the room (IoU 0.999, error 3.27)
without relaxing thresholds. Use a fresh account match before one `KEYS_FILE`
Enter, then confirm the movement tutorial and the same room/camera after the
prompt fades before disarming `VICTORY_CAPTURE`. The prompt is transient and
its absence alone does not indicate the room changed. Exclude the first report
interval crossing disarm. No diagnostics build, RGP, timing or capture in the
measurement window.

`fork-release-A-series-x`: 300 s/124, private save seed unchanged, verified
account prompt at frame 1940, then movement tutorial at 5832 and the same
stationary camera at 5940/6155. A fresh in-game witness gated capture disarm;
five subsequent whole meter intervals (after excluding the overlapping one)
give **140.5 ms/frame (~7.1 fps)**. Median interval p50/p90/p99 was
140.7/145.1/147.8 ms; 46.4 ms preparing, 13.8 ms copy-back at 38.9 MB/frame,
80.2 ms host execute/wait. About 4,760 draws and 339 dropped/frame, with no
pipeline building or wait time in these windows; rendered workload is not
complete. This is a clean reference for this local room/camera, not the ceiling,
a playable-FPS claim, an isolated GPU-time measurement or a comparison to the
older 4K diagnostic/RGP runs. Software title commit was 6,196 MiB last, not PSS
or measured driver residency. `scene-window.json` is the external evidence.

Why prioritize structure: even treating the measured copy-back bucket as
entirely removable and holding all other work fixed gives about 126.7 ms, or
7.9 FPS, not 20 FPS. That is an accounting scenario, not a runtime forecast:
placement may also change uploads and scheduling, and the host wait bucket
cannot identify how GPU execution and submission starvation divide it.

The external `boxon-performance-pivot` workspace contains the immutable launch
copies, executable/PDB SHA files, warm logs, per-arm working data, input record,
phase witnesses, and aggregate. Preserve this separation for repeats: verify the
seed hash, run `config` and the full target probe, warm declarative recipes, then
launch one bounded process. The default local release and PDB were restored
from the verified pre-pivot archive; the benchmark executes its pinned external
copy. Do not transplant opaque PSO or driver blobs between caches.

### Independent reference smokes

Both pristine source trees build with the pinned MSVC release toolchain. Both
reject our `[controls]` TOML section (`unknown field`, expected `paths`). Their
isolated configs now supply only paths; fork configuration was not changed.

| Unmodified release | Local evidence | Limit |
|---|---|---|
| Upstream `885ca1a` | Full target `b0054b4bd16f92bf`; isolated warm: 2,887 recipes, 2,846 matched, 2,552 built / 294 loaded, 41 missing. Same Series X/1080p/0.667 requested and 1920×1080 presenter observed. Bounded 55 s startup/124, 13-draw menu, no input or capture | Different preparation coverage and no verified world window. Do not compare menu FPS. Stock release lacks the opt-in capture gate. |
| Legendary `778f49b` | Release builds; title and all linked DLLs map/bind, zero missing imports. `warm --used` finds **0** recipes: its own `known-pipelines.bin` book is not Boxon's VPR1 recipe format. Bind-only, no `--execute` | No matching warm and no unattended fresh-prompt route in its stock release. First collect that reference's own book and a controlled startup/scene witness; do not copy foreign opaque cache state or call this a performance sample. |

These are preparation/compatibility results, **not** an A/B/A or a ceiling on
this machine. Ancestor containment does not make feature sets, emitted shaders
or workload coverage identical. The reference recipe or input gates are not
reasons to stop useful independent work on the fork.

**Reference preparation and scene unlocks:**

- Original upstream found 3,098/3,136 recipe-referenced containers. Its offline
  raw DXBC scanner hashes the file suffix instead of the declared extent.
  Applying just CLI-only `2ccdaa4` to a disposable **prep-only** export of
  `885ca1a` preserved the full upstream target (`b0054b4bd16f92bf`) and now
  matches **2,887/2,887 recipes, zero missing**, 5 built / 2,847 loaded, 35
  unsupported. `upstream-scanner-prep/warm.log` is the external evidence.
  The pristine launch executable, PDB and worktree passed integrity again.
  This repairs offline coverage, not shader support or scene equivalence.
- Legendary's native progress: immutable `778f49b` `legendary-book-bootstrap`
  ran 55 s/124 with `VICTORY_PIPELINE_BOOK=1`, no input/captures, real Series X
  1920×1080 with scale patch 0.667. The book contains **60,680 known** pipeline
  descriptions; `warm --used` selected and built **one** early-used pipeline,
  with zero refusals/process exits. Legendary reported 2,097,152 host views,
  not Boxon's 2,294,784. This proves native recording and warming work, not
  room coverage or an organized cold/warm performance comparison. Retain
  the book externally and leave recording off in measured arms. Do not warm
  60,680 descriptions just to inflate a coverage number.
- Upstream diagnostics have a `want` handler and the key-file transport
  exists in release as well. Legendary diagnostics capture frames but lack
  both that handler and a prompt-gated input file; timed `VICTORY_KEYS` is not
  a readiness gate. A separate diagnostic witness cannot certify a later
  stock process. If an opt-in same-process observer is needed, keep that
  executable distinct from each pristine arm and explicitly label its results.

## P1: eligibility before toggling

The isolated baseline explicitly leaves these paths off. Enable one mechanism per
arm; relay-dependent switches need an already separately measured relay control.

| Path | Eligibility and evidence required |
|---|---|
| `RELAY` | `1` is conservative whole-line waiting; `2` adds range-specific waits/merge. Owned lists, successful signal and timing off are required for async landing. Check actual relay worker/merge/wait activity; late-present behavior is a confound. `RELAY_COPY` needs card-piece fetches, so zero `CardState` bytes rules out attributing a win to it. |
| `SUBMIT_THREAD` / `THIN` | Windows/Proton, relay active and worker spawned; submit worker defaults on **only with relay**, so compare explicit `0`/`1` after measuring relay. Thin needs the live worker; prove nonzero replayed calls/chunks, not a startup string alone. |
| `PORT_PLACED` | Qualifying whole 4 MiB–1 GiB title reservation, interop v3, exact-address offset-zero L0 map and working Vulkan/Wine companion. Count actual active placed heaps/bytes and GPU shadow use, plus fallbacks. Separate write-coherence validation from FPS. |
| `COLD_SKIP` | Journal-backed `copy_stale` slices previously walked and unchanged since verification; bypasses are possible. Release `pages passed over` proves work, not the rate switch alone. `alt` keeps journal accounting in off epochs and is not a clean A arm. |
| `WC_NO_BACK` | Deferred shader write, WC range endpoints, default ≥64 KiB and known guarded/watched card **or sparse** shadow. Sparse eligibility means zero card bytes alone does not disprove it. Require exact skips/exclusions plus correctness evidence, not just lower copy-back totals. |
| `HEAP_WORKER` | Eligible staged bindless texture, actual worker/queue creation, dirty refresh and texture in `COMMON` for COPY. DIRECT is fence-gated on COPY work; distinguish actual COPY batches from pre-detile and inline fallback using diagnostic counters. |

The first structural candidate, [placed-memory](#p3-copy-elimination-not-a-faster-copy-primitive),
is exercised but not accepted for performance or enabled by default. The next
independent candidate is `COLD_SKIP=0/1/0`, relay off. First require nonzero
skipped pages, then test whether lower preparing and frame time exceed control spread
with comparable work and no scene/control or tail regression. Neither arm is a
measured win yet.
Series S and lower output are distinct workload-scaling arms; do not force
FidelityFX scale 0.5 (previous title divide by zero). Scale below 2/3 need not
shrink the largest title-upscaler target.

**Cold-skip gameplay qualification:** exposed the existing walked/skipped counters
in the ordinary release meter when `VICTORY_COLD_SKIP` is active. No new work in
the copy loop, no change to freshness rules and no default change. The existing
cold-skip module's nine standalone tests pass; whole-crate Linux libtest still
fails before filtering on unrelated Windows-only command-list tests. Windows
release builds and the exact same shader target warms (2,887/2,887 matched,
2,852 loaded, 3,101 DXIL hits / 0 misses). `cold-release-qualification` completes
300 s/124, passes stationary-room and capture-disarm gates; the final five meter
intervals report **521–528 64 KiB page walks skipped per frame**, or **11.1–11.4%**
of this counter's covered walks. These are page visits avoided, not equivalent
bytes of data copied or an FPS win. A fresh clean A/B/A on the same binary is
the performance test.

The first `cold-aba-A` had **124 nonneutral live GameInput pad samples** and
zero requests from our observer. It did not preserve the stationary camera and
was rejected before B, not a cold-skip failure. The replacement comparison
uses the existing neutral slot-4 replay with a gate that stays closed to omit
the live GameInput source, without changing desktop input or runtime code.
Only the fresh prompt may enqueue `Enter` through `VICTORY_KEYS_FILE`; require
the zero-event gated-replay log, the one consumed request, no gate opening or
host fallback, and the same post-tutorial room. Existing replay selects instead
of the recording wrapper, so these runs use replay/request logs, not an absent
input recording, as their startup evidence.

## P2: decision from the existing capture

Coarse aggregation is done. Both SE are partial; the third combined decoder
message is a second `DATA_LOST`, not `STITCH_INCOMPLETE`. The surviving SQTT and
time-aligned SPM support vector-memory latency/traffic as a lead ahead of LDS
bank conflicts. Command-buffer marker gaps alone cannot prove hardware idle;
neither trace nor donor FPS proves whether our clean reference is GPU- or
submission-bound. Do not start another capture or guess a shader fix for P0/P1.

## P3: copy elimination, not a faster copy primitive

- Boxon's `xmem::map_whole` → `port_placed` path maps an eligible whole L0
  allocation at the **exact** reserved title address; direct shadows already
  bypass GPU-write copy-back registration. No resource `Map`, write guards or
  `GetWriteWatch` on that backing. Whole-reservation release/remap coverage is
  not established; do not generalize this path to arbitrary aliases.
- [boxon-radv-runtime `96eb4b0`](https://github.com/CaullenOmdahl/boxon-radv-runtime/tree/96eb4b02266ce65e892bf76c59e98e317c54a087)
  pairs VKD3D R14 extension/feature negotiation with Wine R15 visibility and R18
  placed-map dispatch. The repo's [host layer](../../../tools/vk-layer-placed/README.md)
  can handle host-side negotiation, not missing PE exports or a thunk that
  drops the request. Local `winevulkan.dll` exports `vkMapMemory2` and
  `vkUnmapMemory2`; that does not validate the placed thunk. No layer manifest
  was found in standard loader paths. An isolated companion is now validated
  for the existing synthetic test; actual direct-shadow/byte counters are still
  needed for gameplay.
- Lazy-readback donor is [LooperSalty/AnyXboxX PR 574](https://github.com/LooperSalty/AnyXboxX/pull/574),
  merge `66b92fbe48c82ecbb334eba19c872f0c538ff1fb`, with upstream credit to
  [project-flamingo PR 802](https://github.com/JMAN730/project-flamingo/pull/802).
  Its guarded pager preserves completed GPU sources across reuse and handles
  reads, writes, I/O, aliases and remaps; donor in-game A/B is unchecked. Its
  materialization count is not a measurement of Boxon title read demand.

**Local synthetic pass:** built the existing host layer and pointed only the
test process at its manifest (`VK_ADD_IMPLICIT_LAYER_PATH`,
`ENABLE_VICTORY_PLACED=1`). The cloned pinned Wine/VKD3D/RADV stack negotiated
both map extensions and resolved core and KHR map/unmap entry points. With
`VICTORY_PORT_PLACED=1`, the existing Windows HLE test
`placed_whole_reservation_places_and_routes_writes_when_enabled` passed 1/1
under Proton; the assertion checks the reservation is genuinely placed and
reads back the 4 KiB write through its title VA. The flag was explicitly on,
so this was not the test's disabled early return. Logs are in external
`boxon-performance-pivot/placed-check`. No system layer install or Vulkan/Proton
replacement. This is host-write routing, not a GPU-write→CPU coherence or
remap/reuse proof.

**Local gameplay eligibility pass:** after isolated warm (2,887 matched,
2,558 built / 294 loaded, 35 unsupported, zero missing),
`placed-eligibility-series-x` ran 300 s/124. One reservation and one direct GPU
shadow covered **193,986,560 bytes (185 MiB)**, zero placement fallbacks; card
bytes remained zero. Fresh tutorial 4787 gated eight L plus eight S pulses;
input recording and frames 4831/4869 show camera and locomotion response in a
coherently rendered room. Binary/HUD and save-seed integrity passed. This was a
moving-camera eligibility check, not an FPS result or proof of remap/reuse safety.
The A/B/A launched after this pass is `PORT_PLACED=0/1/0` with the layer held
constant across arms. The layer can raise Vulkan API to 1.4, so comparing
no-layer A with layer+placed B would confound the mechanism.

**First controlled pair:** `placed-aba-A` passed with 0 placed bytes and six
clean intervals (143.15 ms/frame, 49.7 preparing, 15.05 copy-back). `placed-aba-B`
again placed 185 MiB and used a direct shadow with no fallback. It passed the
fresh movement tutorial and showed the same room geometry, but the stationary
room looked brighter/cooler; for example the fixed bunk-side crop differs by
about 18 RGB levels from A, whereas the earlier **placed-on** eligibility shot
differs by about 1.2 in the same crop. The full room anchor remained above 7
against the preregistered 3.5 limit. The observer therefore did not admit a
measurement window. Fallback disarm happened late and no B median is accepted.
The sequence stopped before A′; the unchanged reverse control is a separate
repeatability check. The brightness difference is observed, but neither a
placed-induced rendering defect nor ordinary exposure drift is established.

`placed-aba-A2` passes the unchanged gate with zero placed bytes and six clean
intervals: **146.75 ms/frame**, 50.0 preparing, 14.6 copy-back at 42.15 MB,
4,976 draws / 354.5 drops, no compile or pipeline wait. A and A′ differ by
3.60 ms (2.5% of their midpoint); the stationary image differs by 0.86 RGB
levels on the room anchor and 0.76 on the fixed bunk-side crop. B versus A′
differs by 8.41 and 19.02 on those crops. Both controls record only startup A,
no movement. This narrows the repeatability envelope but does not establish
the cause of the rejected B or admit a placed-memory performance ratio. Keep
the default unchanged; do not erase the visual mismatch to award a speedup.

**Measurement before switching to lazy copy-back:** keep eager `Shadow::sparse_back`
and sample successful changed-data landings, not submitted marks or runtime merge
reads. Track a bounded cohort by section/page, mapping generation and completed
submission. Start with singly mapped ordinary pages with proved GPU-written
coverage and exclude placed/direct, WC bypass, I/O and ambiguous owners. A fault
observation must distinguish title load, title store/RMW, internal runtime access
and unknown; only a confirmed load of changed bytes counts as demand. An
ambiguous opened page is censored. Close a version only on proved full overwrite
or mapping invalidation; separately report live and censored versions plus
eligible/total landed bytes. Keep completion publication after landing and
preserve three-way merge, fences, alias and retirement guards. First prove the
classifications and byte parity synthetically. No demand fraction is available yet.

The external synthetic fixture passes **1/1 under Proton on RX 6700 XT**
(`demand-synthetic/run.log`, 0.57 s). The D3D12 copy/fence and eager private
section landing preserve full-page bytes in six scripted versions: two
attributed title read-first, one runtime-read-censored, one store-censored,
one unread full overwrite and one unread remap with identical numeric VA and
new backing. The side-alias comparison yields no title-demand event. This
validates the measurement primitive, **not** the game's read-demand fraction.
No live title page is instrumented. First require an exclusive
section/page-generation lease spanning landing, alias publication, kernel I/O
and remap. A callback after `write_beside` alone cannot pin the title VA or
establish the access denominator.

The production audit narrows the first cohort to ordinary, non-whole,
non-placed section pages with one indexed title view and a stable side alias.
Current mapping notification arrives **after** the new view is accessible;
cancel by source section/page before alias publication and by VA/generation
before unmap or remap. `write_beside` releases the physical-map read lock before
the copy. Physical writers and live kernel I/O also need a pre-operation
exclusion through actual completion; the current timed writable pin and host
passthrough cannot establish it. Safe-copy VEH and sparse read helpers may
consume or skip a protected read, so their accesses must use the alias or
disarm before even querying the title view. Do not add a second independent
VEH or acquire `PHYSICAL` or submission locks from a fault handler. The next
safe measurement is a passive census of confirmed eligible eager landings,
with no protection changes; actual armed versions and attributed reads remain
a separate denominator after the lease and closed I/O boundary are proven.
