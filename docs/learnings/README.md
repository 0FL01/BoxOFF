# Boxon engineering learnings

## Phoenix: native Vulkan on Navi22

Phoenix is Boxon's RX 6700 XT / Navi22 (RDNA2, 12 GB) system on Linux/RADV.
Start with the [Phoenix checkpoint](../checkpoint.md) and [native launch instructions](../native-run.md).

| Topic | Evidence |
| --- | --- |
| Memory and residency | [Architecture and accounting](../memory-residency.md), [native memory checkpoint](../goals/2026-11-30-native-memory-residency.md), [quiet original vs. production game runs](native-production-comparison.md) |
| Memory correctness | [Sparse alias transport](native-memory-transport.md), [allocation lifetime](native-allocation-lifetime.md), [device-idle ordering](native-queue-idle.md), [synchronous-read invalidation](native-synchronous-reads.md), [fault-safe self-reads](fault-safe-self-reads.md) |
| Renderer CPU and descriptors | [Staging handoff](native-descriptor-staging.md), [renderer ports and matched Phoenix pair](native-renderer-donor-package.md), [native switch consolidation](cleanup.md#native-consolidation-2026-12-01) |
| Lighting and RT | [Paused lighting goal](../goals/2026-12-31-native-lighting-rt-free.md), [ordered RT bins](native-rt-bins.md), [first witnesses and donor hypotheses](native-lighting-first-witnesses.md) |

Use each note's scene, build and instrumentation when interpreting numbers.
Component timings, marked GPU spans, present attempts and rendered FPS measure
different things.

## Historical donor evidence

- [Donor history](donor-history.md) summarizes selected measurements, dead ends
  and upstream references. The VKtory game results there are from RX 9070 XT
  / GFX12 unless stated otherwise.
- The [original donor roadmap](https://github.com/vktory6/VKtory/blob/8a3cb80a510cbf5c05b75c741db83943dcff98b2/docs/ROADMAP.md), [mechanism inventory](parity.md) and
  [pinned learnings archive](https://github.com/0FL01/Boxon/tree/fbf8a5e5b1945827bada9e44a414fef985262c6f/docs/learnings)
  provide the longer record. Donor targets, procedures and old switches are
  historical context.
