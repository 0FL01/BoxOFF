# RGP workflow, capture quality and attribution

[Goal index](../2026-11-29-linux-rdna2-bringup.md) · [Contract](contract.md)

## R22

**Status: in_progress.**
- Source: user “RGP isolated — approved … Продолжай E2E”, pinned OpenRGP donor,
  subsequent A1 cache reuse/A2 attribution/A3 overhead/A4 donor instructions.
- Acceptance: official AMD interface reconnaissance; synthetic capture and
  structured offline validation before bounded tutorial-gated gameplay capture.
  Investigate VGPR/SGPR/occupancy, instruction stalls, memory/cache/SPM, barriers,
  queues/idle gaps and ISA; link hardware work to guest hashes/recipes, explicitly
  separating exact, heuristic and unavailable evidence. Reuse existing parsers.
- Primary evidence: pinned tool identities, external synthetic/game captures,
  JSON/CSV, per-SE decoder diagnostics and metadata/attribution outputs.
- Unresolved: clean full-scope gameplay SQTT, exact hot-pipeline→guest attribution,
  and evidence sufficient to choose a semantic-preserving performance correction.

## Tools and synthetic gate

- Official RDTS2026-10-02-1872/RGP2.7.1 staged externally; no setup/root/service
  script ran. RGP is GUI-oriented: bundled Qt lacks offscreen support, system-Qt
  `--help` timed out. RDP CLI is capture, not a demonstrated offline-analysis API.
- Primary donor [FireBurn/OpenRGP](https://github.com/FireBurn/OpenRGP) pinned at
  `655a855433e33de5a846ed3f67be1bd3dadff2b3`. Release/headless build passes.
  Ctest2/3: RDNA2/RDNA4 decode tests pass; container_walk hardcodes two absent
  author-local files. Upstream was not edited to manufacture a green suite.
- Existing `tools/rtd/rtd_summary.cpp` plus official AMD decoder0.1.6 is the oracle.
  Bundled RDNA2 fixture:55 traced waves/4016 instructions, exact multiset equality
  of wave fields/categories and every instruction time/duration/stall.
- Existing bindless synthetic:2 traced waves/34 instructions in submit0; other
  tiny submits miss the selected CU/SIMD. Native/AMD agree, all SE streams decode
  without desync/unknown/incomplete waves. New patched-Mesa synthetic103241 has
  zero instruction samples in all3 captures; it proves backend compatibility,
  not new nonzero timing evidence or zero GPU work.
- OpenRGP's legacy CLI `tokens` uses a different tokenizer; native SqttDecode
  fields are the small-capture quality gate. No custom SQTT decoder was written.

## Cache policy and repeat-process reuse

Pinned VKD3D `71cae091` device_workarounds.c:467–476 recognizes **exact**
`MESA_VK_TRACE="rgp"` and forces DEBUG_UTILS plus APP_CACHE_ONLY,
NO_SERIALIZE_SPIRV and IGNORE_SPIRV. The tested process-local workaround is
`MESA_VK_TRACE='rgp,'` plus an **appended** `debug_utils` token; preserve other
required VKD3D_CONFIG tokens. Do not enable VKD3D_SHADER_DUMP_PATH in the main
arm: lines422–427 also force IGNORE_SPIRV.

Mesa26.2.6 enables capture_shader_stats in RGP; keep_statistic_info participates
in the RADV key. An ordinary warm does not prove the RGP backend is warm.
On [patched26.3.1](mesa-baseline.md#preparation), ordinary/RGP/repeat warms pass:
2877 matched,2842 supported,35 unsupported; RGP/repeat3096 DXIL hits/0 misses.
Repeat feedback has4193 cached SPIR-V stage loads,2544 successful module-identifier
creations and10 compile-required fallbacks. Application-cache-hit bits are absent;
that does not rule out RADV internal/disk reuse. ID3D12PipelineLibrary loading
alone is not proof of no backend compilation. Parallel duration sums are not
wall time; Proton-launcher `time -v` is not reparented Wine-child CPU/RSS.

## Gameplay capture

All artifact names below are external, not files to add to git.

| Run (2026-11-30) | Completed result / lesson |
|---|---|
| rgp-frame-093848 | 300 s/124, loading art, no tutorial/trigger/capture; hundreds of pending PSOs. Exact-string VKD3D override explains this preparation failure |
| rgp-list-frame-095051 | Room/tutorial reached, but observer's own Enter flag incorrectly suppressed control checks; another source's Enter was recorded, not an observer request |
| rgp-fixed-gate-100308 | Ownership dependency removed; observer Enter recorded, all13 fresh tutorial probes refuse; no trigger. Other input/progression is not claimed autonomous |
| **rgp-patched-frame-103301** | **300 s/124, helpers0/0, binary/driver/HUD/template SHA pass; first successful gameplay capture** |

Successful run: observer Enter23.706 s; movement tutorial6051 IoU1/error1.08 gates
eight L + eight S pulses at~219–229 s. Recording and6088/6119 show camera/room
response. Trigger10:36:54 saves `diag.exe_2026.11.30_10.36.58_frame6124.rgp`,
**687,084,388 bytes**. A separately validated cellmate template was available but
not needed. Capture remains outside the repo; no new game/analysis job is active.

Instruction timing was on; **128 MiB/SE was only the initial budget**. RADV logged
two too-small retries, growing to256 then512 MiB/SE before saving. PER_SUBMIT was
unset. No shader dump, GPU_TIMING, DRED or STEP was enabled.

## Quality verdict

**Gameplay SQTT is partial, not a passed full-profile gate.** Per-SE AMD diagnostics
are now checked, superseding the earlier “three INFO records need inspection”.

| Scope | Decoder result | Consequence |
|---|---|---|
| SE0 | 56,504 traced waves/62,881,257 instructions; INFO3 WAVE_INCOMPLETE + INFO1 DATA_LOST | No complete SE0 instruction/occupancy claim |
| SE1 | 55,734 traced waves/61,764,448 instructions; same INFO3 + INFO1 | No complete SE1 instruction/occupancy claim |
| Combined | AMD0.1.6 returns SUCCESS,112,238 waves/124,645,705 instructions; PCs unidentified | SUCCESS does **not** override data-loss flags; no exact hot-shader ranking |

OpenRGP native quality export timed out180 s without JSON (16 GiB virtual-memory
bound). A25 s diagnosis sampled72.53% self in decode_sqtt, already6.84 GiB RSS;
container-only info succeeds. AMD adapter decodes in9.60 s/1.34 GiB RSS. Use
OpenRGP container/SPM and the existing AMD streaming adapter where appropriate;
do not repeatedly run the impractical full native multi-export on this capture.

## Hardware observations

Container/metadata extraction succeeds:2 SE,528,895,712 SQTT bytes,2005 CO/PSO/
loader records,394 queue events,14 derived-SPM counters. All2005 CO→PSO→loader
joins are exact metadata-hash joins; **none is an exact guest-shader join**.

- SPM:208,591 samples. Sum of exported PCIe-byte samples is about0.98 GB in the
  capture window, not per normal frame and not proof of PCIe saturation.
- Exported arithmetic means: Memory unit stalled20.51%, L2 hit23.47%, LDS bank
  conflict0.043%. Many samples are zero/inactive: these are not whole-frame stall
  fractions, traffic-weighted global hit rates or a definitive bottleneck verdict.
- PAL metadata includes76 wave64 pixel shaders with256 VGPR. This is a register-
  pressure/occupancy lead, not measured occupancy or proof those pipelines are hot.
  Registered code-object inventories are not execution-weighted shader rankings.
- CPU preparation/copying costs remain independently measured; see
  [memory/performance](memory-performance.md#current-performance-boundary).
- No validated full occupancy, exact dispatch/barrier attribution, dominant guest
  program or patched-driver FPS improvement follows from this damaged trace.

## External interface and artifact map

Ignored `.env.boxon-rgp` locates the external `boxon-rgp` tool root and tested flags;
it sources the currently selected baseline, now patched Mesa. The runtime/caches
are identified in [R23](mesa-baseline.md), not by guessing from tool build dates.

| Artifact relative to external tool/run root | Role / limit |
|---|---|
| `boxon-rgp/OpenRGP`, `amd016`, RDTS directory | Pinned analyzers; no Qt/ROCm service installation |
| `decoder-cross-validation.json`, synthetic `validation.json` | Small sampled/unsampled validation, not gameplay quality |
| `analyze-capture.sh CAP OUT` | Full native workflow validated on small captures; not a successful large-game decode |
| `rgp/analysis/amd-se{0,1}.stderr` | Authoritative checked gameplay INFO codes |
| `rgp/analysis/{info.txt,spm.txt,export.spm}` | Existing OpenRGP container/SPM outputs |
| `rgp/analysis/codeobjects/{codeobjects,queues}.json` | PAL resources, exact metadata links, raw queue/clock records |
| `rgp/analysis/quality.json` | Empty timeout output; **not** a quality report |

Small-capture workflow also emits waves/insts/occupancy/dispatches CSV, export and
kernels JSON, cycles-status, SHA/revisions and `completed.txt`. Missing footer
means partial analysis. `cycles.available=false` means no sampled/identified
kernel, not zero GPU cost. Use bundled LLVM readelf/objdump: GNU readelf silently
yielded null register metadata in the earlier parser. Container/PAL glue reuses
`taowen/rgp-analyzer-cli` at `be7a9ba941ea242a373deb0cd1e57d8edd0a4289`, not its
RDNA3/4 SQTT implementation.

OpenRGP's wave-to-ISA walk accepts80% category agreement and first-best candidate
without uniqueness proof. Generic matmul/norm labels are not GTA pass names.
Wave cycles/lifetimes overlap and are not frame time; inferred dispatch gaps are
not exact API boundaries. A single-SE instruction sample is not whole-GPU scope.

## Next checkpoint and attribution work

1. A3 candidate, **not yet prepared or run**: matching warm and synthetic gate,
   then one bounded coarse gameplay capture with instruction timing0, both SE,
   SPM/queues/labels retained and explicit buffer budget. Check loss/incomplete
   diagnostics before metrics. Prior A3 also permits timing on one SE via
   RADV_THREAD_TRACE_INSTRUCTION_TIMING_SE_MASK=0x1 when a specific shader needs it;
   do not treat that sample as complete GPU occupancy.
2. A2 pending: external guest-hash→cached DXIL→VKD3D FNV-1 index; use exact DXIL
   bytes and existing shader labels/UserEventTrigger, bind/PSO/CO metadata. Prove
   joins on synthetic first. Staged helper source is not a tested attribution
   result. No forced-recompile shader dump in the main arm.
3. A4 donor leads remain conditional: EpicCrash05 `2d7cac5dbf90` only after confirmed
   evicted-texture churn; xmem `cd811c1b5ce8` loop_probe only after identifying a
   concrete expensive guest shader. No whole xmem, Windows preset or speculative
   runtime performance patch follows from the present trace.

Stop/replan if a matching gate fails or loss remains. Do not blind-repeat the same
timing-heavy capture, relax tutorial/quality guards or invent missing metrics.
