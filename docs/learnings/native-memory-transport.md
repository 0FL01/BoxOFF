# Native memory transport and Phoenix qualification

## Current state (2026-11-30)

Active work: [native residency goal](../goals/2026-11-30-native-memory-residency.md).
This note separates source/API defects, component evidence and actual game observations.
The sparse buffer repair passed source review, final hardware byte checks and a production room run;
promotion is recorded in the goal. Linear-image external-memory and lifetime gates remain open.
No new memory FPS gain is claimed.

### Device initialization is not sparse-window qualification (2026-12-01)

The full-feature shared and standalone renderer device constructors query mesh
capabilities but do not enable primitive fragment shading rate. Enabling all
queried mesh bits together violated
`VUID-VkPhysicalDeviceMeshShaderFeaturesEXT-primitiveFragmentShadingRateMeshShader-07033`.
They now clear only that unused dependent bit. Mesh/task and the other queried
features are unchanged. Any future primitive-shading-rate path must enable and
check the actual dependency, not just detect hardware support.

Both actual root constructors passed on Navi22 with VVL loaded and no reported
validation warnings or errors (`E/mesh-device-fixed-vvl.txt`). The probe creates
no sparse windows. The separate 128 GiB buffer valid-usage failure against the
driver's 4 GiB−4 `maxBufferSize` and the 64 KiB sparse granule versus umem's 4 KiB
mapping contract remain open; see the active goal. The historical threading
diagnostic below has its own [device-idle fix](native-queue-idle.md).

## Exported backing must be declared on sparse aliases

Reference: Vulkan `VkSparseMemoryBind`, VUID-memory-02730; sparse resource aliasing rules and
`sparseResidencyAliased`. umem allocates DMA_BUF-exportable memory and binds it into both an ordinary
chunk buffer and sparse address windows. At `27e21de` only the chunk buffer declared the external
handle; the windows did not. Default-feature devices also left sparse aliased residency disabled.

The repaired path queries external buffer properties for the actual flags/usage, rejects unsupported
export or dedicated-only pooled backing, declares DMA_BUF on the sparse windows, and requests/checks
aliased residency explicitly. This preserves the existing shared BO, fixed GPU address, CPU mapping,
bind-order and two-timeline retirement mechanisms. The query does not establish CPU ownership,
physical residency or image compatibility.

Provenance: independently prepared CPU-only archive candidate `0001-sparse-contract-candidate.patch`,
rebased manually onto unchanged native memory code; original research at Boxon `27e21de`.
Current counterpart is umem `make_chunk`'s external-buffer declaration, not an inherited D3D12 shadow.
The old D3D12 placed/sparse resource transport is historical, not a second backend to extend.

Independent review: `E/reports/transport-review.md`, no blocker in the bounded repair. Hardware fixture
`E/transport-fixture` exercises the same external/alias resource contract on patched RADV with Khronos
validation and synchronization validation. Minimal/full-core feature modes and both cached GTT
(type5/heap0) and visible VRAM (type3/heap1) passed32 full-range byte assertions, including simultaneous
and shifted aliases, ordered rebinding, padding/guards. Actual sparse alignment64KiB, intersected
typeBits0x2d, no dedicated requirement. These are component results, not a migration/FPS result or
proof of every production consumer. Original umem GPU suite12/12 and sparse-mode suite14 passed/1
ignored; the latter exposed a pre-existing device-idle/sender threading warning despite passing bytes.

## Linear images are a separate unresolved contract

`vkback::make_linear_in_place` binds an ordinary LINEAR image over exported title BO memory, using
PREINITIALIZED to preserve existing title contents. The export handle is not declared on the image
(`vkBindImageMemory`, VUID-memory-02728). Merely adding DMA_BUF is not sufficient: inspected RADV
26.3.1 supports DMA_BUF images with modifier tiling, not this LINEAR combination. OPAQUE_FD can support
LINEAR, but adding compatible export handles still does not solve initialization:
`VkImageCreateInfo`, VUID-pNext-01443 requires UNDEFINED for external images. That transition cannot
be assumed to preserve already meaningful title bytes.

Do not relabel this path conformant after fixing sparse flags. A legal replacement must preserve
existing bytes and GPU/image/CPU/I/O consumers through an explicit initialization/publication and
lifetime protocol. Snapshot/restore, early image initialization, and alternate representations are
research candidates; no candidate is accepted by this note. Direct image binding is immutable:
remapping a sparse buffer does not retarget an already-bound ordinary image.

## First current-source diagnostic game run

Local evidence: native run `20261130-233715`; source `27e21de` plus preserved input/launcher WIP;
immutable original binaries and private provenance under the goal's `E/bin-control` and `E/original`.
300-second bounded `tools/play.sh` run, patched isolated RADV 26.3.1, standard private mixer route;
exit 124 is the requested timeout, not a crash. Mixer verified owned streams muted, module unloaded,
default sink unchanged. World heuristic anchor 23:39:07 +03. Separate game-window shots confirmed
loading then the rendered room, character, lighting and UI. Subsequent scripted movement was sent;
input progression/picture matching requires further qualification.

Diagnostic `frames.py` window world 90..180 seconds (not a quiet performance control):

- 1,602 frames after the reader excludes fresh-work frames; mean 55.5 ms / 18.03 FPS;
  p50 55.0, p90 73.4, p95 79.7, p99 95.2, max 158.0 ms; 94.7% over 33.3 ms.
- Seven additional frames / 1,146 ms contained fresh shader work; window is not fully warm.
- Reader GPU-busy estimate 52.3 ms/frame, renderer-busy 41.7 ms/frame overlap. These are not additive;
  calibrated GPU-clock interpretation is not independently established by this run.
- Display `qpresent`: 1,389 presentation attempts; p50 57.3, p90 108.8, p95 121.4,
  p99 149.2, max 247.6 ms. This event also fires on submission/present failure, so its count alone
  does not prove frames were shown. The standard reader now labels it accordingly and reports p95.
- Existing lane-branch lowering warnings remain; this is not console-reference rendering parity.

180 sampler observations cover startup and world, not exactly the frame window. Whole-device sysfs
VRAM peaked at 11.08 GiB, GTT at 13.27 GiB; process PSS at 4.39 GiB, process swap at 256 KiB.
Do not add these overlapping counters or attribute pre-existing host swap to the title.
Arena sampled 32 blocks, only two fully empty 256 MiB blocks; fragmented slack is not driver-free.

## Observer overhead / failed evidence

The original 1-Hz archive sampler cost median 277.7 ms, p95 550.5 ms, maximum 804.8 ms **per collection**
in this run. Smaps/FD enumeration over many mappings is not free. Use sparse PSS sampling and cheap
fdinfo/sysfs telemetry for quiet comparisons, after separately measuring collection cost.

An independent read without PSS still took60.68 ms wall/59.72 ms observer CPU:58.00 ms scanned2,087
fdinfo files. Pin verified DRM-client FDs after a single discovery instead of rescanning all FDs every
second. The external `E/tools/sample_light.py` and `E/reports/methodology.md` preserve this protocol;
its initial report required a pinned-mode measurement before calling it cheap. Do not carry stale
PSS forward as a fresh sample.

Follow-up in candidate picture run `20261130-234615`: ten pinned-mode samples without PSS took
median2.15 ms, maximum2.59 ms per1Hz collection. This qualifies a much lighter diagnostic observer,
not zero overhead or a measured game-FPS improvement. FD identities and process start ticks are
rechecked; new DRM clients are deliberately not discovered in pinned mode.

`perf record -F 99 --call-graph dwarf,8192 -p <pid> -- sleep 20` captured ~250 MB but timed out while
reading pre-existing process maps at the default limit; its report has no usable symbol attribution.
This is failed profiling evidence, not proof of any CPU bottleneck. Increase map timeout/use a
properly timed process-start capture or targeted thread sampling before drawing a conclusion.

An earlier one-second launcher attempt (`20261130-233657`) was terminated by an incorrectly short
tool timeout and left Wine alive after mixer cleanup. The exact native prefix's wineserver was
stopped immediately on discovery; this attempt is discarded, not counted as a game regression.
Long-running background commands need a real execution timeout, not a short foreground-return timeout.

## External-native image discriminator — 2026-12-01

The broad claim that every late external image needs a preservation snapshot is too strong.
Khronos [issue2652 clarification](https://github.com/KhronosGroup/Vulkan-Docs/issues/2652#issuecomment-3757693540)
and modern wlroots show the legal native-producer route: create with UNDEFINED, then acquire the
**actual external GENERAL layout**, rather than transitioning away from UNDEFINED and assuming
preservation. Self-import of DMA_BUF is allowed. An image-dedicated imported memory object need not
mean newly allocated physical backing; OPAQUE_FD's dedicated-exporter restrictions are not universal.

`E/linear-contract-probe` exercised12 tuples (3 formats, offsets0/64KiB, cached GTT/type5 and visible
VRAM/type3):36 submissions,72 exact assertions, zero unsupported tuples or validation diagnostics.
CPU initialized a1MiB payload **before image creation**, using DMA_BUF START/END. An explicit
DRM-linear image-dedicated import acquired from FOREIGN with GENERAL→GENERAL; image readback,
CPU updates, partial GPU image writes, full-BO padding/neighbor checks and genuine unmodified-image
reacquisition passed. Original ordinary buffer remained **bound but unused by Vulkan**.

ALLOCATE/IMPORT shared payload ID and FD identity; no additional payload-sized kernel residency
increment was observed. RADV's allocation counters nevertheless increased, even across both heaps
for VRAM imports. Neither imported-handle count nor that driver counter is unique physical usage.

This does **not** repair current live buffer/image aliases. Release/acquire makes other overlapping
resource interpretations poison; acquiring the old buffer again does not establish simultaneous
image validity. `acquire_unmodified` is an assertion/optimization, not an alias-preservation exemption.
The fixture contains no live sparse alias, GPU buffer producer, generation pin or migration.
Current source still needs an explicit legal alias/initialization protocol and complete lifetime;
do not transplant FOREIGN→GENERAL into `make_linear_in_place` as a one-line fix.
Report: `E/reports/linear-initialization-challenge.md` (spec/source references and reproduction).

## CPU fault-service capability (not a placement result)

Owned Phoenix fixture `E/uffd-events.c` delivered and resolved real userfaultfd MISSING and WP events
for anonymous and memfd VMAs at stock `vm.unprivileged_userfaultfd=0`, using USER_MODE_ONLY. Returned
feature mask0x1ffff; all four byte assertions passed. Thread-create/fault/resolve/join costs in this
single smoke were51–98 microseconds and are **not** fault-only latency, benchmark medians, a production
Wine service design, or DMA-BUF capability evidence. Actual AMDGPU VMA registration remains untested.

*Update2026-12-01:* the actual DMA-BUF discriminator is now run, not inferred from RAM. On system
Mesa26.2.6 and isolated stock26.3.1 all24 MISSING/WP registrations of original umem mappings and
fresh exported-FD aliases failed EINVAL; both have PFNMAP|IO VMAs. API negotiation still returned
0x1ffff and sysctl stayed0. Existing AMDGPU mappings are therefore not a stock-UFFD materialization
surface on this host. An alternate CPU VMA/replica, explicit fault service, or kernel work would need
its own coherence and lifetime proof; none is implemented by the sparse flag fix.

The same owned16MiB-BO fixture passed24 CPU DMA_BUF START/END READ/WRITE/RW operations and sampled
alias updates. It submitted **no GPU content work**, so these are not producer/consumer visibility
or external queue-family ownership tests. READ START did not show aggregate VRAM→GTT movement.
Source follow-up corrected the unconditional-demotion hypothesis: AMDGPU's path depends on display
GTT support (`gpu_vm_support`), normally off for this Navi22 dGPU. `amd-evicted-vram` is an
off-preferred-domain gauge, not cumulative migration traffic; preferred VRAM|GTT spill can leave it0.
Evidence, exact commands and boundaries: `E/reports/amdgpu.md`, `E/dmabuf-probe/README.md`.
