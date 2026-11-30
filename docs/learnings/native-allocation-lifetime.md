# Native whole-chunk admission and retirement

## Current state — 2026-12-01

The reservation/raw-retirement change is implemented against sparse checkpoint `7d34f96`,
independently reviewed, CPU/GPU tested and built in production mode. A separate picture run reached
the rendered room. Quiet A–B–B–A plus B–A repeat completed; **no FPS gain or performance neutrality
is established**. Retain it for the reproduced hard-cap correctness defect, not as an FPS optimization.
See [execution state](../goals/2026-11-30-native-memory-residency.md).

This is umem's whole-BO application-cap lifetime, **not** a renderer-wide budget, live migration,
physical residency guarantee, or completed physical-owner/content-generation system.

## Defects and actual target reproduction

At `7d34f96`, pool-view callers discover missing chunks under `state`, allocate without that lock,
then publish under `state`. The old `can_grow` includes only booked `held` plus the current caller's
own raw allocations. It misses other callers' pending/raw chunks. Burial subtracts `held` before
the old Vulkan allocation is actually destroyed. Conversely, adding already allocated raw bytes
to a fresh driver-headroom check counts those bytes again: RADV already accounts for their allocation.

The archive's forced CPU schedule described this class. Phoenix now reproduces it through actual
umem/Vulkan, not a replacement model: eight threads each retain a distinct64MiB pool chunk against
a64MiB Vram-kind cap. Eight consecutive original rounds admitted512MiB Vram-kind allocations.
Eight fixed rounds admit64MiB Vram-kind plus448MiB WC-GTT fallback, with no cap overshoot.

Evidence: goal `E/admission-probe.rs`, `admission-original.jsonl`, `admission-fixed.jsonl`, empty
stderr in both final runs; explicit valid title VA and `VKB_STRICT=1`. The first high-VA attempt is
retained separately and rejected as a clean fixture because it emitted address-range errors.
These numbers concern allocation class and application charge. They do **not** prove per-page
physical placement, eightfold total memory savings, or occurrence of this forced peak in gameplay.
Total fixture backing remains512MiB; the existing fallback policy serves the excess elsewhere.

## Contract implemented

```text
reserved → successfully allocated raw → active/booked → retiring → completed destruction
                 ↘ failed setup / losing publication → completed destruction
```

- Reserve before Vulkan allocation. A unique, non-cloneable charge moves with `RawChunk`, `Chunk`
  and `Dead`; no naked-ticket Drop can refund live Vulkan memory.
- Raw setup owns cleanup, including partially created buffer/memory/FD state. Error or losing pool
  publication destroys owned objects before returning credit.
- Serialize this allocator's driver query and allocation/destruction. A new driver sample sees its
  prior successful raw allocations: charge only the new request against driver headroom.
- Keep driver budget and exact application charge separate. Renderer/driver-internal/other-process
  allocations are not serialized by this ledger; driver samples remain advisory, with headroom and
  existing allocation-failure handling. No cached-sample publication theorem is invented.
- Active-to-retiring does not refund cap credit. Normal reaping still requires **both** the bind
  and recorded-reader timeline cutoffs. `state` assigns a single destruction claimant; the charge
  returns only after close/destroy/free finishes. Device-idle teardown uses the same refund seam.
- Preserve expensive pool allocation outside `state`. Lock order is `state → lifecycle` only;
  release admission before retaking state for publication. No GPU wait is introduced under ledger.
  Completed retirement can be reaped before a new allocation, without allocating scratch to free.
- Preserve `Budget::held` as active booked bytes and `used` as handed-out bytes. Existing
  `Stats::chunks_freed` counts logical removal, not completed API frees. The cap uses total charge,
  not either legacy field.

`vkFreeMemory` returning is the application API lifetime boundary. It does not prove immediate
kernel physical-page return; outstanding VMAs, external references, driver retention and OS pressure
need independent observation. This change does not claim to close those broader ownership problems.

## Observation without a new renderer stall

`ChunkAccounting` reports per-kind reserved/raw/active/retiring/charged bytes under one ledger
snapshot. Renderer summaries use `try_chunk_accounting`: a busy ledger is explicitly **unavailable**,
not zero or a cached value. This avoids the first candidate's three potentially blocking snapshots
behind Vulkan allocation/free on the renderer. Poison remains an invariant failure, not "busy".
Different kinds and driver samples are not one global atomic snapshot; do not add application
charges to already-inclusive driver usage or count aliases as new allocations.

No new toggle, writer thread or per-access file I/O is added. The existing `vkback-log` writer
persists the periodic summary; allocation/free only update the in-memory ledger.

## Validation and remaining gates

- Independent lifecycle and merged-source reviews: no proven blocking defect; exact compatibility
  cases for missing budget extension / missing VRAM type retained.
- Umem CPU22/22. New actual concurrent-pool regression ensures production callers use the ledger,
  not only that the CPU helper works. Full GPU suite13/13; sparse suite14 passed/1 ignored.
- Vkback144 passed/3 ignored; policy6/6. Full production PE/native build passed in `E/bin-lifecycle`.
- Picture run `20261201-000759`,180 seconds, cutscene hold10 seconds; room image checked separately
  from quiet timing. Mixer cleanup and unchanged default sink verified. This is relative image
  continuity, not console-reference parity or a performance comparison.

Passing assertions do not make the old broad GPU suite validation-clean: both original and fixed
logs expose VUID-09491 for existing16KiB/4KiB sparse operations in `large_commit_extents_and_chunk_reuse`
and `span_of_follows_view_changes`, below this device's64KiB sparse requirement. The existing sender
test also exposes a device-idle host-synchronization warning. Neither is introduced by this ledger;
the sparse contract's dedicated64KiB fixture is clean. Both residual classes remain explicit work,
not ignored errors or proof of full native transport qualification.

## Quiet game result and deliberate keep decision

All arms are immutable binaries,300s, unskipped input, real world anchor, distribution90..180s;
no captures/traces/builds in that interval. A=sparse repair; B=the ledger. Standard reader results:

| Arm | Mean ms | p50 | p90 | p95 | p99 | Max | >33.3ms | Fresh frames excluded |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| A1 |51.3|50.4|68.4|74.6|88.4|104.1|90.2%|0|
| B1r |52.3|51.3|70.3|76.7|91.3|115.5|89.8%|1 (81ms,2 pipelines)|
| B2 |53.6|52.5|74.2|81.4|96.1|162.0|90.7%|0|
| A2 |51.4|51.0|66.4|72.4|84.1|103.9|93.5%|0|
| B3 |51.5|51.1|66.2|72.0|90.3|111.9|92.8%|0|
| A3 |52.5|52.1|69.8|76.7|89.1|114.0|90.4%|0|

The first block descriptively favored A. The repeat reverses mean/p95 direction, not p99. B's
p99 range90.3–96.1ms versus A84.1–89.1ms remains an **unresolved tail signal**. No inferiority or
neutrality theorem follows from this small, correlated sample. B1r is not a fully warm arm.

Each90s window has90 valid pinned telemetry observations. Host memory.full PSI varied, notably
B2=1.31% versus A2=0.089%; B2 VmSwap increased about0.5GiB. Lower B RSS/PSS is **not** memory saved:
PSS was only one point after world190, and process swap/host state differ. Do not attribute host
swap traffic solely to Boxon. GTT requested/resident was about12.36GiB/client in these windows;
global VRAM/GTT and these counters overlap and are not added.

Saved cumulative logs show123 created,0 retired,0 spills through the examined B1r/B2/A2 windows.
All123 `vk new_chunk` attempts are reported before/around world0, far from rating; backed pool
views and commits fitting a free range take no new blocking ledger lock. This argues against
ongoing raw-allocation contention as that window's direct cost, **not** against layout/cache,
initial-placement, summary, pressure or other patch effects. Serializing uncapped GTT allocation
under the shared ledger is a real convoy exposure during future allocation-heavy streaming.

**Keep:** a clean, directly reproduced correctness repair needed for meaningful admission and
retirement, with no claimed game speedup. Next profile attributes residency/owners before policy
changes; streaming/tail follow-up remains mandatory for the broader goal. No neutral-performance
or global-memory-reduction claim is substituted for that work.

Evidence: `E/reports/quiet-memory-comparison-repeat.{json,md}`, `lifecycle-perf-review.md`, exact
run paths/controller versions and unchanged standard reports under `E/quiet/`. Actual setup fault
injection, long-session pressure, suballocation/image/I/O retirement and shared renderer admission
remain separate gates. The goal records subsequent commits and production promotion.
