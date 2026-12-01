# Boxon engineering learnings

## Current Phoenix evidence

Phoenix is the RX 6700 XT / Navi22 (RDNA2, 12 GB) system on Linux/RADV. Start with the [current checkpoint](../checkpoint.md), [native launch procedure](../native-run.md) and [2026-12-01 performance cycle](phoenix-performance-2026-12-01.md).

- **GPU, descriptor CPU and locality:** [accepted changes, rejected experiments, hardware BVH gates and measured limits](phoenix-performance-2026-12-01.md); [mutable goal and experiment journal](../goals/2026-12-01-performance-vectors.md).
- **Memory architecture:** [identity, visibility, lifetime, pressure and locality](../memory-residency.md); [earlier native memory checkpoint](../goals/2026-11-30-native-memory-residency.md); [earlier production comparison](native-production-comparison.md).
- **Memory correctness:** [sparse alias transport](native-memory-transport.md), [allocation lifetime](native-allocation-lifetime.md), [device-idle ordering](native-queue-idle.md), [synchronous-read invalidation](native-synchronous-reads.md), [fault-safe self-reads](fault-safe-self-reads.md).
- **Earlier renderer work:** [staging handoff](native-descriptor-staging.md), [renderer ports and matched pair](native-renderer-donor-package.md), [switch consolidation](cleanup.md#native-consolidation-2026-12-01).
- **Archived lighting experiments:** [paused replacement goal](../goals/2026-12-31-native-lighting-rt-free.md), [ordered RT bins](native-rt-bins.md), [first witnesses](native-lighting-first-witnesses.md). Original lighting/RT remains the shipped path.

Each note has its own source, scene and instrumentation. Component timings, serialized GPU spans, renderer cadence, native shown counters and physical display output are different evidence. Old experiment proposals are historical unless repeated in the current checkpoint/roadmap.

## Historical donor evidence

[Donor history](donor-history.md) summarizes selected measurements, failures and upstream references. Its VKtory game results are from RX 9070 XT / GFX12 unless explicitly stated otherwise. The [original donor roadmap](https://github.com/vktory6/VKtory/blob/8a3cb80a510cbf5c05b75c741db83943dcff98b2/docs/ROADMAP.md), [mechanism inventory](parity.md) and [pinned archive](https://github.com/0FL01/BoxOFF/tree/fbf8a5e5b1945827bada9e44a414fef985262c6f/docs/learnings) preserve the longer record. Donor targets, old procedures and retired switches are not the active Phoenix plan.
