# Open directions after the Phoenix performance cycle

Start from the [qualified checkpoint](checkpoint.md), [measured results](learnings/phoenix-performance-2026-12-01.md) and [goal/journal](goals/2026-12-01-performance-vectors.md). The order below follows the latest evidence; it is a hypothesis map, not a promise of improvement. Do not restart rejected runtime branches without a new discriminator.

## 1. Descriptor production and consumption

The renderer still spends about 31 ms on-CPU per frame, with roughly 237k slot reads and a separate descriptor helper. P2d distinguishes actual accepted jobs from write-path calls. Most index NotAView→Final calls have a nonzero dirty mask and enqueue a Null job; even zero-mask scopes can enqueue stride Bytes. Latest-by-handle coalescing, list dedupe and dirty-null suppression already exist.

**Next bounded test:** choose one producer→NotAView clear→next-consumer/overwrite cohort. Record the full guest-slot/heap identity, mapping and view generation, dirty transition reason, queue/publication boundary and actual next consumer. First establish whether any clear is superseded before a possible observer. Only then test removing work for that cohort, including staged/direct publication, retries, aliases and old-reader lifetime. A backend index or unchanged record alone is not a sufficient cache key.

Do not resurrect the rejected NotAView cache or inline `Paged::holds` on a single fast pair. A different descriptor ABI/mapped heap is a larger option: first prove one legal native shader/descriptor fixture and retain the null/twin ABI before a live port. Reducing physical arrays and reducing per-frame processing are different changes.

## 2. GPU work beyond the intersection instruction

The final correctly rendered diagnostic has about 34.22 ms dispatch and 13.27 ms draw in serialized marks. Exact decoding finds 64 BVH shaders in the corpus; 13 execute in the measured D0/D2 frames, occupying about 5.2–5.6 ms as complete shaders. The whole compute footprint is not software BVH time.

**Next bounded test:** select one substantial non-BVH kernel from the current profile, identify its real input/output owner and submitted dimensions, inspect the exact emitted ISA/dependencies, then formulate one semantic-preserving experiment. DefragHeap/ProcessFreeRequests, FinalGather and temporal resolve are observed leads, not diagnosed causes. Static waits, shader names and GPU busy percentage alone do not establish stall attribution or savings.

The whole-triangle-node load was rejected after repeated game measurements despite fewer static waits. Writable lighting `+176` and selected node-miss paths remain retired because they degraded output. Original RT/lighting remains production; the [old replacement goal](goals/2026-12-31-native-lighting-rt-free.md) is historical.

### Hardware BVH: bounded capability, incomplete native integration

The private Mesa/dxil-spirv bridge works on Navi22. Legal sparse LOW-alias, sequential nonzero remap and adjoining-edge coverage fixtures pass within their domains. HIGH holes, raw arithmetic differences and NaN node bounds are preserved negative/unknown cases.

Before any game port, prove the real Memory-mode uniform host BDA/host-word ABI; separate guest-relative and complete host-node bounds; explicitly key `translation_fingerprint`; qualify the production window/granule contract; resolve only the required growth/return/NaN/rounding domains; retain builder-write visibility and both sparse-bind/reader retirement. `USER_MEMORY_BASE` is a heap index, not a BDA. The pinned driver's read-only LOW alias is not a universal bit-clearing rule.

The context pack's `reports/p1b-next-gates.md` orders these cheap discriminators. The finite 256 KiB fixtures do not qualify the production 128 GiB window or concurrent remaps. No FPS gain has been established for this path, and its measured shader footprint limits the justification for a broad port.

## 3. A demonstrably hot memory owner

The same 256 MiB checksum workload takes 9.67704 ms in cached GTT versus 1.05396 ms in local VRAM, with correct bytes/guards. This demonstrates component locality cost. Current game observations do not identify which hot bytes traverse that route or establish PCIe as the sole frame limiter.

**Next bounded test:** identify one eligible GPU-hot allocation/range or image class with complete CPU/GPU, image/buffer alias and I/O coverage. Compare actual local versus GTT placement while preserving current contents, old consumers, sparse lifetime and progress under pressure. Measure useful output, CPU tails, GPU work and physical pressure independently.

Do not move every shared chunk to BAR, expand caps, or treat allocated arena slack as reclaimable memory. The donor per-domain pressure policy is not an observed remedy for this scene. See [memory architecture](memory-residency.md) and [transport evidence](learnings/native-memory-transport.md).

## Correctness boundaries that still constrain these experiments

- Production requests a 128 GiB sparse buffer despite an advertised roughly 4 GiB `maxBufferSize`; independent 4 KiB maps can violate the observed 64 KiB bind granule. Blanket rounding or changing only a reported limit is not a proof of correct ranges.
- Prepared old reader borrows, subrange reuse, watcher lifecycle, failed publication and pending host I/O remain distinct from shipped queue-idle and synchronous-read fixes. See [queue idle](learnings/native-queue-idle.md), [host reads](learnings/native-synchronous-reads.md) and [archived candidates](research/README.md).
- D4 stopped showing frames while renderer work continued; unchanged D5 and the qualified quiet run recover. The cause is unestablished. Require advancing native shown counters plus separate real pictures; renderer cadence alone does not qualify output.
- Room/intro and two camera views are bounded smoke coverage. Outdoors, night, water, long streaming and graceful teardown are not comprehensively qualified. Donor numbers from another GPU/scene are hypotheses, not current Phoenix measurements.
