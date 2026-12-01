# Phoenix performance cycle — 2026-12-01

This cycle tested GPU translation, descriptor CPU work and memory locality on Ryzen 5700X / RX 6700 XT. The final source/runtime and warm game numbers are in the [checkpoint](../checkpoint.md); the mutable plan, maintainer instruction and chronological experiments are in the [goal](../goals/2026-12-01-performance-vectors.md).

## Accepted source

`4e4794604cf99f1d00951dad332fd319c4ccb9e4` fixes inactive-lane behavior in widened loop exits, derived from [VKtory dd70858](https://github.com/vktory6/VKtory/commit/dd70858fd5b767581aa301f32e8b22f0c8e4d26b). The native GPU oracle reports 512 wrong lane results in the old implementation and zero in the new across four repetitions of five synthetic cases, with intact guards. The 240 CPU shader tests pass, two are ignored. All 19,110 corpus containers translate; 12 compute outputs change, metadata does not, and no new failures appear. Translator version is 11. This is a correctness fix, not a demonstrated FPS gain.

`633f8143d9e9ed0e8c63f9788fc1e1482c96d098` replaces the heap-allocated `View::resources` iterator with an owning 0/1/2-ID iterator. Order, duplicates and lifetime semantics are preserved. Eleven tests pass. In the component ABBA, 65,536 mixed calls allocate 40,960 times / 524,288 bytes before and zero times/bytes after; median call cost is 5.688 versus 0.917 ns. Game results do not establish a separate repeatable FPS gain.

The final five-file build uses Rust 1.98.1, offline/locked builds, `-j6`, low priority and the existing lock. All five top-level Cargo artifacts were freshly emitted from one source state. Six native policy tests pass. The exact separately preserved nine-file private input overlay is identified by SHA256 `14a70ae38dd4a21c9fa901a4c44d60165ac3b5bb0cedc088dd88cf5503905ff0`; it is not committed or included in the shared source pack.

## Rejected runtime candidates

- **NotAView negative caching:** both inline and outlined variants regress the positive recent-hit path from about 2.025 to 5.43–5.58 ns on the runtime's Rust 1.98.1. The conflict workload also regresses. The prototype had an explicit sole-heap/epoch contract and did not cache transient error classes. It was rejected before a game run.
- **Inline `Paged::holds` recent hit:** 152 library tests, six policy checks and 3,249,655 differential comparisons pass. The microbenchmark improves recent hits but worsens conflicts. Matched warm game sequence: candidate C9 47.7 ms / 30.749 ms renderer CPU; control C11 51.1 / 33.424; candidate C12 48.8 / 31.222; repeated control C13 48.3 / 30.783. All four have zero fresh translation/pipeline/profiler work. Control drift exceeds the putative gain. The last candidate improves pooled slot elapsed cost but worsens net renderer CPU and cadence relative to its control. This is insufficient evidence for adoption, not proof of a universal regression.
- **Whole triangle-node load:** 1,102 native cases, the full corpus and static ISA checks pass. Exactly 64 compute shaders change, metadata is stable; three inspected pipelines keep VGPR=96 with no spill/scratch, while static `vmcnt(0)` sites decrease. Warm B/A/B game means are 47.0 / 47.7 / 49.7 ms, so no repeatable gain is established. Translator version 12 is not shipped.
- **Display override:** HLE accepts 1920×1080, but actual present source remains 3840×2160; C3 is 48.6 ms / 20.57 FPS. It is not a proven workload reduction.
- **Existing Series S console profile:** D3 produces two completely zero RGB captures. Its 43.97 ms serialized GPU total is not useful-output performance. The same binary later renders the ordinary Series X scene correctly. Production's console profile is unchanged.

No permanent opt-in for these rejected candidates was added. Their patches, component programs and negative results are retained in the private research pack.

## Refreshed bottleneck evidence

The correctly rendered D5 diagnostic on the final bundle totals 53.00 ms in serialized marks: dispatch 34.22, draw 13.27, barriers/descriptor copies 3.27, clear 0.95, indirect 0.44, copy 0.43 and other 0.43 ms. This is attribution in one instrumented frame, not removable frame time or a comparable FPS sample.

The separate D5 renderer sample has 2,180 samples. Flat self attribution includes `slot_reads` 9.86%, `Paged::holds` 7.43%, `run_job` 5.17%, `decode_call` 4.67%, `Lookup::get_or_gap` 3.98% and `ViewTable::resolve` 3.44%. Exact saved ELF mappings resolve the native library; 16.14% remains outside those mappings. These are sampled self percentages, not inclusive call stacks or time sums.

C13's warm renderer CPU is 30.783 ms/frame; the independently sampled descriptor helper is about 9.066 ms per matched frame. They overlap. It records about 237,227 slot reads/frame with a 65.14% cache-hit fraction, about 82,690 `write_view` path invocations and 9,582 timed draw/dispatch recording calls. Counts do not establish BAR-store bytes, physical descriptor writes or Vulkan draw count.

The aggregate `misses_not_view` includes `NotAView`, `Stale`, `BeyondTable` and `BadShape`. Repeated null jobs are already suppressed by a dirty mask, and latest-by-handle coalescing plus list dedupe already exist. A separate P2d count-only diagnostic records actual resolution/exit/job routes without changing cache semantics. In 31 complete warm report windows / 1,860 presents, index NotAView→Final accounts for 20,932.99 calls/frame: 19,029.78 accepted Null jobs and only 1,903.21 zero-dirty-mask skips. Thus about 90.9% have a nonzero renderer dirty mask and an accepted Null job; completion and the necessity of each store were not measured. The hypothesis that these are mostly already-clean null-mask calls is rejected. It also counts 24,728.66 associated queued Bytes jobs, which must not be conflated with physical memory stores or added as distinct semantic null operations. A zero null mask does not make the entire scope a no-op: associated stride clearing can still enqueue Bytes. The ledger does not yet identify which dirty transitions are avoidable. Its final report and independent route/event reconciliations are in the pack. Do not introduce another cache on the assumption that every old write-path count is a redundant physical write.

## Exact BVH footprint

An isolated counter uses `victory_shader::native_programs` and the real `gfx10::decode` control-flow model. All 19,110 containers/programs decode with no extraction errors or unknown opcodes. It finds 64 BVH shaders containing 638 narrow and 78 wide static sites. This is exactly the 64-shader P1c changed set; no additional unchanged BVH shader was missed by a name-based guess.

D0 and D2 each execute 13 of these shader hashes / 34 associated operations. Their whole-dispatch footprint is 5.59204 / 5.22096 ms; the remaining compute-associated work is 32.33728 / 28.25984 ms. These maps include associated indirect-clamp work, so their totals are slightly larger than the pure dispatch class. The entire 33–38 ms compute footprint is not software intersection work.

The BVH-associated spans include non-intersection instructions and memory traffic. They are neither a predicted saving nor a direct subtraction from quiet frame time. Significant other kernels include DefragHeap/ProcessFreeRequests, FinalGather, temporal resolve and TAA. A broad hardware-RT port needs evidence proportionate to this bounded footprint.

## Hardware BVH and sparse memory

A minimal private bridge from [lobomfz/VIctory-xmem 90338ca](https://github.com/lobomfz/VIctory-xmem/commit/90338ca28ed1c6b932c54c2130f5164d80c61fba) modifies only three Mesa and four dxil-spirv files. The private DXIL opcode reaches `RADV.bvh64` and the existing AMD instruction. Probes run in a separate process, avoiding the donor's later-reported title-device startup allocation hazard. Production ICD/probe are unchanged.

- An ordinary-buffer hit/miss probe passes after canonical-48 descriptor packing is corrected. Full root-UAV BDA is preserved.
- A legal 256 KiB sparse HIGH window fails hole-versus-mapped-zero equivalence reproducibly. Binding zero memory restores equality; unbinding reintroduces the mismatch. Positive controls, input bytes, backing and guards remain intact.
- The pinned driver's existing read-only LOW alias passes the same 16 dispatches / 512 lane cases. The queried control bit is 46. The driver mirrors real binds and substitutes its zero BO for holes. This is a private driver contract, not a portable Vulkan BDA transform.
- Nonzero sequential remap `hole → A → hole → B` passes 16 dispatches / 512 lane cases, with completed bounded bind/read fences and intact backing bytes. Concurrent mutation against in-flight readers is not qualified.
- The four-way current CPU/current GPU/donor CPU/hardware corpus completes 1,146 rows / 294 dispatches with valid controls. Hardware is not raw-bit equal to either CPU model for every domain. In 408 valid-ID finite triangle cases the `t/det` bits agree, but raw scale, facing and rounding differ. Four NaN-min box cases differ from both software models.
- The adjoining-edge corpus completes 866 rows / 220 dispatches. All 240 interior pairs have exactly one hardware owner, all 96 outside pairs miss; 96 exterior vertices are a separate boundary domain. No interior holes or NaN pairs appear. Valid remap-ID invariance and reversed winding pass. Of 240 finite hardware hits, 144 distance ratios are one ULP below 5.0 and 96 are exactly 5.0. No tolerance or normalization was hidden in the oracle.

Standard validation does not know the private import; VUID08737 is preserved as an explicit validation limitation. Component controls passing does not mean standard validation or Xbox-wide semantic parity passed.

The SDK hardware page establishes relative descriptor size and watertightness. Shared-edge ownership intent comes from its official software sample, which is approximate, not an exact Xbox oracle. Its inactive-ray NaN rule does not define NaN node bounds. Only paraphrased contracts, symbols, source locators and hashes are shared; no SDK corpus or sample code is copied.

Before a live native port: qualify the actual Memory-mode host ABI/uniform BDA, separate guest-relative and full host-node bounds, include the mode directly in `translation_fingerprint`, address growth/return-mode/NaN/rounding domains, and retain producer visibility plus sparse-bind/reader retirement. The production 128 GiB window and 4 KiB/64 KiB granule mismatch remain separate from the legal finite-window fixture.

## Locality result

The 256 MiB checksum fixture uses identical inputs in strictly selected cached/coherent non-device-local GTT and device-local/non-host-visible VRAM. Eight measured ABBA blocks provide 16 samples per arm. Median GPU durations are 9.67704 ms versus 1.05396 ms, corresponding to 25.83 versus 237.20 GiB/s input/kernel throughput. Checksums, guards and validation pass.

This establishes a roughly 9.18× component locality difference on Phoenix. It does not identify the game's hot backing, measure physical PCIe traffic, or prove a frame-rate benefit from migration. A production change still needs one owner cohort with closed CPU/GPU/image/buffer/I/O aliases and lifetime coverage.

## Presentation and measurement limits

D4 on the final bundle continued renderer work but stopped the native shown counter at 623 of 6,097 presents. World90–180 has zero shown progress; requested captures were not consumed. Its cause is unestablished. Cleanup is inside the GPU lock, so overlapping title rendering was not demonstrated. The unchanged D5 bundle subsequently passes two game-only view checks.

A new offline shown-counter audit confirms nonzero progress in every complete report interval of C9/C11/C12/C13, with shown fractions about 93–96%. It also identifies D4's zero progress. A native shown counter is still submission-side evidence, not measured physical scanout. Quiet cadence, shown progress and separate image correctness remain distinct release gates.

## Evidence and donor boundaries

Experiment root: `/home/stfu/.cache/opencode-tmp/opencode/boxon-long-horizon-20261201`. The private handoff includes per-run reports, telemetry, source-only patches, synthetic input/output tuples, build and source manifests, exact driver pins, analysis scripts and independent reviews. Full title traces, captures, shader/ISA bytes and private input/config remain on Phoenix and are excluded from Git/shared archive.

Caullen's fork was inspected, including `7c2d6b18` and README-only `55afec6b`. Its reported peak on different hardware, scene and configuration is not a Phoenix baseline. Its broader stale-result cache and sparse clipping need their own contracts; no donor tree was imported wholesale.
