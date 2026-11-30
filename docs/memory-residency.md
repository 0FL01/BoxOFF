# Fundamental architecture problem: RAM/VRAM residency and coherence

**Architecture cutover (2026-11-30):** Boxon adopts VKtory native Vulkan; the old D3D12 measurements below are historical. The locality, coherence and budget problem remains open. No Navi22 game FPS has been qualified for the new backend.


Status: **open — architectural priority for sustained 30+ rendered FPS**.
Evidence checkpoint: 2026-11-30, Boxon [1c5f394](https://github.com/0FL01/Boxon/commit/1c5f39447c3f3ee41f09a1b56fc671916b9d98ec).
This is the durable problem statement, not a run authorization, implementation
specification, or claim that one memory change guarantees 30 FPS. The
[native memory residency goal](goals/2026-11-30-native-memory-residency.md)
owns current execution, experiments and checkpoints; the [cutover goal](goals/2026-11-30-native-vulkan.md)
retains bring-up history. Revise the solution as evidence
changes; keep the problem open until its performance and correctness are measured.

## The root problem

Xbox Series title code assumes a shared physical memory architecture: CPU and
GPU addresses can alias the same physical bytes, and GPU producers and consumers
can reuse them without an obligatory trip through a separate CPU mirror.
On a discrete PC GPU, CPU-cached system RAM (GPU-accessible through GTT), CPU-visible
VRAM through the BAR, and device-local GPU memory have very different access
costs, capacities and coherence requirements. PCIe and GPU cache visibility
are not substitutes for the console's memory topology.

The fundamental problem is emulating that memory model on a heterogeneous
machine without repeatedly moving or remotely accessing hot data. Three
coupled costs must be addressed:

- Redundant CPU/GPU copies, refreshes, write detection, reconciliation and
  synchronization, including internal HLE consumers of GPU-produced data.
- Poor locality: GPU-hot buffers in system memory cause PCIe traffic and
  latency; CPU reads of BAR VRAM or write-combined memory can be very slow.
  Zero-copy, host-visible VRAM, or Vulkan alone does not solve locality.
- Capacity and lifetime: duplicate representations, fragmentation, retained
  versions, scratch and streaming contend with the working set. Moving everything
  to VRAM is not a solution on a 12 GB card, and replacing GPU stalls with swap,
  residency churn, excessive faults or CPU stalls is not a win.

Placement, coherence, aliasing and scheduling must therefore be designed
together. Optimize actual access cost and critical-path time, not just allocated
bytes, number of copies, API choice, or the location reported by a memory type.

## Historical Boxon D3D12 evidence

Target: RX 6700 XT (Navi22), 12 GB VRAM, Ryzen 7 5700X, 32 GiB RAM, Linux.
The README's historical peak results on a different RX 6800 setup are not
this target's sustained reference.

- [Current quiet release control](goals/2026-11-30-gpu-memory-architecture.md#control-protocol):
  jail-room reference 144.45 ms/frame (6.92 rendered FPS), prep 49.30 ms,
  host execute/wait 78.95 ms (not GPU execution), copy-back 15.65 ms / 42.55 MB
  dirty spans (not total DMA traffic); median resident VRAM/GTT 9.85/4.81 GiB,
  process PSS 6.33 GiB and swap 1.97 GiB. This control has known dropped draws.
  Removing the copy-back label alone with all else fixed leaves 128.8 ms;
  this is accounting, not a prediction.
- [Current sparse allocation](https://github.com/0FL01/Boxon/blob/1c5f39447c3f3ee41f09a1b56fc671916b9d98ec/crates/victory-gpu/src/shadow.rs#L4410-L4468)
  couples backing to a CPU mapping; [sparse_writing](https://github.com/0FL01/Boxon/blob/1c5f39447c3f3ee41f09a1b56fc671916b9d98ec/crates/victory-gpu/src/shadow.rs#L5807-L5861)
  demotes writable ranges before the covered-range early return and uses CPU
  snapshots. Repeated L0 pin visits do not establish repeated migrations.
- [Physical census Q2](goals/2026-11-30-gpu-memory-architecture.md#qualification-iteration-2-no-representative-alias-free-route):
  387.94 MiB unique indexed bytes per window, 213.94 MiB ordinary (all observed
  multi-alias), 40.91 MiB ordinary associated with fresh non-forced bits.
  These are coverage observations, not actual consumption or traffic.
  No representative alias-free placement arm was established. Whole mapping
  and unknown CPU/bindless/I/O footprints remain open.
- [Hardware component gates](goals/2026-11-30-gpu-memory-architecture.md#qualification-iteration-1-ownership-denominator-and-early-transport):
  Navi22 staged L0 type 5/flags 0xe/heap 0 and unmapped DEFAULT type 0/flags
  0x1/heap 1 passed partial-write, shifted-alias and two-queue retirement tests.
  These establish allocation type and fixture correctness, not live title
  residency or FPS. No title cohort was migrated.
- [Saved RGP/SPM](goals/linux-rdna2-bringup/gpu-profiling.md#p2-streaming-aggregation):
  VMEM 46.77% of surviving instruction-stall cycles; memory-unit stall
  56.41% of recorded GPU-busy cycles; 977,828,576 PCIe bytes over a 426.47 ms
  capture window. Both SQTT engines are lossy. These are memory-latency and
  traffic leads, not a whole-frame attribution or proof of PCIe saturation.
- [Rejected/tradeoff experiments](goals/linux-rdna2-bringup/memory-performance.md):
  L0-only did not establish a gain; marks-off worsened copying; sweeping logical
  tile slots did not free physical heaps. [Placed and cold-skip](goals/linux-rdna2-bringup/performance-rd.md#p1-what-ran-and-what-did-not)
  did not establish accepted gameplay improvements. The
  [CPU demand package](goals/2026-11-30-gpu-memory-architecture.md#package-and-first-local-evidence)
  shows persistent visibility can win for sparse demand but lose badly for
  dense/scattered demand or full re-arm. Synthetic ratios are not title FPS.

## Latest old-backend evidence

At [22aceb1](https://github.com/0FL01/Boxon/commit/22aceb1683504e8025146736b169a24731b4653b) the round closed without an accepted FPS improvement: 146.85 ms / 6.81 FPS versus 142.40 ms / 7.02 FPS, with different draw/drop workload and pressure. No DEFAULT owner was admitted in the title. The real Navi22 CPU-read discriminator measured 0.011 versus 4.04 GiB/s plain memcpy (visible VRAM type 3 versus cached GTT type 5) and 0.093 versus 11.40 GiB/s streaming loads; these are CPU-read component measurements, not GPU DMA throughput. See [final legacy closeout](goals/2026-11-30-gpu-memory-architecture.md).

## Independent architecture evidence: VKtory

Pinned donor: [vktory6/VKtory @ 7403bee](https://github.com/vktory6/VKtory/tree/7403bee78ad6d35b3a903735bbd7f35cce427fdb).
Its native Vulkan backend uses exportable Vulkan BOs, DMA-BUF CPU mappings
and a flat sparse GPU address window, removing obligatory shadow copies for
its main buffer path. GPU-only view mappings need no CPU mapping. Textures
can still have separate representations. This is a working alternative
architecture, not evidence that a full renderer rewrite is mandatory for Boxon.

On the donor's RX 9070 XT (16 GB), the
[interleaved prison-cell experiment](https://github.com/vktory6/VKtory/blob/7403bee78ad6d35b3a903735bbd7f35cce427fdb/docs/learnings/prison30.md#current-state)
reports:

- Raising the title VRAM cap from 1 to 3 GiB moved the WC heaps out of GTT:
  GPU busy 43.5–44.8 to 38.0–38.3 ms/present, frame means 52.6–54.3 to
  49.0–50.7 ms. Subsequent heap-sync work yielded 42.7–42.9 ms means.
  This isolates a useful placement lead within the donor, not a Boxon speedup.
- Placing every pool chunk in VRAM gave 0.6 FPS at boot and did not reach the
  world within seven minutes. Its
  [CPU read measurements](https://github.com/vktory6/VKtory/blob/7403bee78ad6d35b3a903735bbd7f35cce427fdb/docs/learnings/memory-placement.md#bandwidth-2026-11-26-solid)
  were 25–28 GB/s cached GTT, 0.16 GB/s WC GTT and 0.02 GB/s BAR VRAM.
  These are measurements on that machine, not constants for Navi22.
- [Open placement work](https://github.com/vktory6/VKtory/blob/7403bee78ad6d35b3a903735bbd7f35cce427fdb/docs/ROADMAP.md#memory-placement-vram-vs-gtt):
  approximately 8.9 GB cached title memory remains in GTT, with about
  1.8 GB duplicated texture bytes and 1.7–2.2 GB free inside image arena
  blocks. Its proposed GTT master/VRAM replica and first-touch migration
  are not completed solutions. A CPU-master replica scheme must also handle
  GPU-written versions and partial CPU writes; a write watch alone cannot.
- [RDNA2 PR #4](https://github.com/vktory6/VKtory/pull/4) reports boot/render
  on RX 6800 after descriptor-size fixes. It does not qualify RX 6700 XT
  performance, memory budget or all features.

The donor demonstrates that removing copies and choosing locality are
distinct problems, and that improved placement can help after a renderer
rewrite. Its remaining GPU, descriptor and streaming costs are independent
reasons not to promise 30 FPS. Donor GPU time, resolution, rendering quality,
hardware, scene and budget differ; do not compare FPS directly.

## Target architecture (revisable)

One physical identity and coherent ownership contract, independent of guest VA,
renderer API, and backing transport. Track versions and actual consumers, not
just writable declarations. Keep GPU-produced data local across submissions
until a CPU consumer, eviction or another real dependency requires movement.
CPU-readable and frequently shared/control/I/O bytes need a suitable shared
or eager policy. Guest mapping rights are not evidence of actual CPU demand.

- Use stable physical owners, independent mapping/backing generations,
  complete alias classes and per-queue dependencies; preserve partial writes,
  same-value stores, old-version consumers, remaps and I/O lifetime.
- Prefer a single backing where both processors can access it efficiently;
  allow selective migration, replicas or staged materialization where measured
  access patterns justify their cost. Maintain authoritative versions through
  transitions, including GPU-to-CPU and buffer/image conversion.
- Treat CPU visibility separately from GPU binding: logical GPU-only aliases
  need not create real CPU mappings. CPU-hot/control pages should not fault
  for every epoch; close only genuinely reopened ranges when appropriate.
- Budget title allocations, representations, device-local/host-visible memory,
  pinned GTT, textures, staging, in-flight versions, allocator slack and metadata
  together. Observe actual driver residency/eviction and OS pressure rather
  than infer them from requested flags or double-count aliased allocations.

The backend is a means, not the goal. Boxon has chosen native Vulkan as its forward source baseline; apply the physical-owner VPM contract within umem rather than reintroducing a second renderer. Shared BO transport, migration and selective versioned replicas remain candidate policies. Compare real workloads before choosing among them. Wine, vkd3d-proton, dxil-spirv, Mesa/RADV, AMDGPU and the Linux
kernel are available design surfaces where they eliminate an established cost;
do not confuse hardware page-fault/coherence limits with software policy.

## How to determine whether the problem is solved

The objective is sustained 30+ rendered FPS (frame budget 33.3 ms at 30 FPS)
in demanding scenes at comparable workload and correct output, not a peak
during an easy view or a generated-frame rate. The actual critical path matters:
CPU/GPU stages overlap, so adding unrelated diagnostic sums is not a model.

Establish a same-scene placement discriminator with representative live
physical bytes and actual backing types/residency, then compare visibility
policies on the same backing. Use a genuine existing-runtime control, not
only a deliberately expensive staged control. If a different backend is
tested, report shader/draw coverage and image differences as well as timing.

Record actual CPU and GPU read/write footprints and reuse, CPU demand before
overwrite, mapped versus accessed aliases, unique live/retained bytes,
host-device traffic (including snapshots, textures and staging), sparse
bind costs, faults, queue dependencies, GPU busy/idle and stalls, and
VRAM/GTT/OS pressure. Measure startup/streaming and sustained heavy scenes,
including tails and long-session behavior. Report repeatable release
comparisons and independent CPU/GPU profile evidence.

**Closure:** representative GPU-hot working sets are efficiently resident,
required CPU visibility remains correct and affordable, memory pressure and
traffic are bounded through streaming, and the critical-path improvement
is demonstrated on the target hardware. Reprofile after adoption. If the
remaining workload still exceeds 33.3 ms, identify the remaining bottleneck
(such as shader lowering or command processing) rather than claim that
placement is the only cause. Conversely, if measurements disprove residency
as a major limiter, revise this problem's priority and record the evidence.

No universal 30-FPS hardware ceiling, sufficient VRAM capacity for all title
resources, or complete gameplay improvement has been established yet.
