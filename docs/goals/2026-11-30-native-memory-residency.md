# Goal: native memory residency on Phoenix

Status: **paused / checkpointed; objective not met.** [Current runtime and measurements](../checkpoint.md) · [Open directions](../ROADMAP.md). The [pre-closeout goal and original requests](https://github.com/0FL01/Boxon/blob/fbf8a5e5/docs/goals/2026-11-30-native-memory-residency.md) remain in Git.

**Finish line:** coherent physical owners and content generations across CPU/GPU/I/O aliases, bounded admission/retirement and better locality on Navi22, qualified in real workload. Preserve guest VA and defined bytes. Lower a measured cost without substituting stalls, pressure or broken images. A component result does not qualify whole-game migration or 30 FPS.

| Outcome | Checkpoint |
|---|---|
| R1: reconcile archive/base and qualify on hardware | Verified: archive base `27e21dea` matched committed main at start, all three trial patches applied cleanly to that base, original input WIP preserved. Native warm game, hardware and byte transport checks ran on Phoenix. Archive SHA-256 `28a342532544732bf89d59029b86090bad28f6493b30013dc7fa43c247f34be8`. |
| R2/R3: fix, ship, measure native memory | Partial: [alias contracts](../learnings/native-memory-transport.md), [hard cap](../learnings/native-allocation-lifetime.md), [idle ordering](../learnings/native-queue-idle.md), [sync reads](../learnings/native-synchronous-reads.md) and [192 MiB staging](../learnings/native-descriptor-staging.md) shipped. No broad migration, sparse-granule or image-mixed alias solution. |
| R4: durable R&D state | Checkpointed: [architecture problem](../memory-residency.md), [archived candidates](../research/README.md), [baseline comparisons](../learnings/native-production-comparison.md) and private evidence. |
| R5: combined VKtory CPU package and bottleneck | Package shipped `f11f2f2a` with measured CPU improvement. Physical descriptor layout shrink was not safe with current ABI, and stable <33 ms CPU was not proven. [Package and metrics](../learnings/native-renderer-donor-package.md). One-array/mutable/descriptor_heap deferred. |

**Owner census (D1, world 90–180):** 31 adopted arena blocks exactly matched 31 driver callbacks in all 30 rows, so no successful-but-unadopted arena spare was observed. umem 11,954 MiB, arena 7,936 MiB, other explicit callback allocations 2,091–<2,093 MiB. Nominal same-client resident minus callback ~711–714 MiB unclassified, not RT scratch. Largest extras: twins/aux 611 MiB, BAR 472, exact backing 256, fill ring 256, staging 192, detile tables 138. Exact-view live bytes omit retirements, and fill ring already showed waits; no constant-only shrink justified. The staging owner was subsequently removed on the successful direct path.

**Rejected or open:** stock UFFD cannot register actual DMA-BUF `PFNMAP|IO` mappings; CPU-native image self-import works in a different ownership contract and does not qualify live sparse aliases. Mixed range generation, reader/watch teardown, pending host completions and shared budget remain open. Reclaimable arena blocks and a GPU-hot placement cohort have not been established. [Possible next tests](../ROADMAP.md#memory-placement-and-coherence) are not scheduled.
