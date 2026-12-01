# Native lighting: first Vulkan witnesses and donor evidence

Historical checkpoint, covering the f11f2f2 control and the L0–L4 implementation and evidence. The [active goal](../goals/2026-12-31-native-lighting-rt-free.md) supersedes next actions here. The original lighting request and P0–P4 source notes are retained below.

The writable `witness`/`sky` modes and `VICTORY_BVH_MISS` below are historical experiments retained in `f54f8e26`. The current `VKB_LIGHTING=probe` is read-only with respect to the title. It does not substitute indirect light or remove any RT work.

## Objective and execution

Keep correct, stable and convincing raster lighting on Navi22 without paying for the title's expensive software RT by default once the replacement is qualified. Preserve original RT as a comparison mode. Finish the current VKtory package and publish its verified binary first; [memory/CPU renderer evidence](../goals/2026-11-30-native-memory-residency.md) stays available. Descriptor heap redesign is deferred.

- **L1 — Handoff and RECON.** Freeze the qualified VKtory package baseline; reconcile Foxhound and fork algorithms, the four actual Boxon roles, and the known exposure and shader failure modes. Evidence: commit and executable hashes, game/profile check, a compact role/resource map. **Verified at the first-workload boundary.** `f11f2f2` is pushed and promoted; all five `bin/current` files match `E/bin-renderer-pack-final`. See [baseline evidence](../learnings/native-renderer-donor-package.md#promoted-final-package). Guest-root metadata covers five local container variants across four roles; L0/L1 confirmed their live format/size in the opening workload. Other variants/scenes remain L2/L3 work.
- **L2 — Working RT-free Vulkan mode.** Replace only closed producer/consumer chains. Preserve direct lighting, HDR, exposure and rasterization; every bypassed pass either has no remaining consumer or gets an explicit valid output. Original mode stays available unchanged. Evidence: real game progression, images and checked output/sync contracts. **In progress.** `VKB_LIGHTING=probe|witness|sky` and the separate exact-hash node-miss diagnostic are uncommitted. No RT/GI stage removal is qualified. Production remains `f11f2f2`.
- **L3 — Improve quality and GPU cost.** Inspect indoor/outdoor/night/water and camera/transitions as available. Check feedback stability and diagnose shader/synchronization defects rather than grading exposure globally. Measure GPU timestamps, frame distributions and renderer CPU next to image evidence. Aim at 1–3 ms of replacement GPU work; not an acceptance claim before measurement. Commit and push qualified implementation and build current production. **Pending.**

**Envelope:** native vkback and its shader/helpers, directly affected translator/dxil-spirv or RADV surfaces as evidence warrants; no D3D12 backend restoration, no title asset changes. At most **two active fresh `@general`** sessions. Keep private captures, shader blobs and title content outside Git. Existing input/launcher WIP and qualified production baseline must be preserved. Use current muted locked launch, `-j6` low-priority builds and game-window-only screenshots. Batch changes, real game feedback first, no ABBA per tweak.

## Active checkpoint: ordered sky input + RT output closure

**P0 — Sky before screen-cache feedback.** [NVIDIA #4347](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/4347), tree `e5571b229258a3c9a5d9813155142f8dca40264e`, `ambient.rs::{sky_light, MISS_SKY, MISS_UNEXPOSE, sky}` and `draw.rs::miss_unexpose`. In `06bb6e728c7c99bf4c9fc1630e9b902b`, `(0,+536)` is a sampled float 2D array, view-relative slice 0, mip 0; `(0,+176)` is a 16-byte structured SRV (lower 90); reflection output `(1,+104)` and depth `(0,+1000)` remain unchanged. The actual RayMiss code blends `+536` with `+560` in affine UVs and multiplies by factor word 2, then scales the final RGB by word 1. The donor averages `+536` and **divides by word 0**. Treat this as a testable model, not an established unit conversion to diffuse Resolve or a proof of no auto-exposure feedback. Preserve title metering. `E/reports/lighting-sky-units.md` records exact native dataflow. L3-sky uses immutable views, a GPU reduction, and completed-only diagnostics for raw texel mean and all four factor words. Admit exact typed inputs and a recent opaque Miss binding; invalid reduction or stale/missing sample leaves title output. Start isotropic until angular projection is established; then combine with depth continuity, local lighting and visibility rather than reuse the replacement's screen cache.

**P1 — Close outputs before bypassing RT.** `L2-selected-miss` (`20261201-104803`) specialized only `f22a76fcb967ee59913034a650e8e904`; all title dispatches, builders and direct shadows still run. L1/L2 serialized marks for the selected pass were **1947.16 / 0.04 µs**, logged indirect counts **7127 / 7108** groups. This near-zero time is an unresolved execution/timestamp discriminator, not measured savings: verify actual consumed dispatch arguments, observed output writes and their consumers. Diagnostic frame mean **48.2 → 47.5 ms** is not a controlled FPS gain. Use [NVIDIA #2872](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2872) for current reflection output/explicit initialization (stale output produced colored blocks), [AnyXboxX #472](https://github.com/LooperSalty/AnyXboxX/pull/472) for ordered activation/resolve, and [#539](https://github.com/LooperSalty/AnyXboxX/pull/539) for execution/output provenance ideas. Remove whole preparation, binning, resolve and BVH chains only when remaining readers have a verified replacement or no dependency. Synthetic RT fixtures do not establish game cost.

**P2 — Keep the bounded estimator.** Continue external `directional_grid.comp` and `directional_apply.comp` with 12 local taps, not Foxhound's full 33M gather. Borrow cooperative LDS tiles, coarse-depth caching and resource-scoped dependencies from [AnyXboxX #475](https://github.com/LooperSalty/AnyXboxX/pull/475), parallel mean and locality from [#486](https://github.com/LooperSalty/AnyXboxX/pull/486), and tiled gather/rsqrt from [Hydra a7bfab0](https://github.com/ToLIManl/VIctory-Hydra/commit/a7bfab09ce9d7d8eac855f08c1867467c96fd809) if Navi22 evidence warrants. The 0.4717→0.3375 ms RTX 5070 Ti synthetic 1080p and 2.872→1.895 ms synthetic 4K ray–AABB numbers are not game measurements; Hydra mixes VRS and RT skips. Check RDNA2 workgroup size, occupancy, VGPR/LDS, resulting precision and actual timestamps. Neither a 32×32 group nor a different FP32 reduction tree is automatically superior or bit-exact.

**P3 — Diagnose image defects locally.** [NVIDIA #2138](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2138) has a measured depth-continuity probe-grid seam; [#1995](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/1995) suppresses anomalous bright probes on dark surfaces; [#1930](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/1930) bounds air by local light; [#4535](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/4535) includes neutral/failed ambient changes; [#3044](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3044) links depth/output mismatched extents and out-of-range writes. Inspect intermediate producer, view and content identity across indoor/outdoor/night/water, camera cuts and resolution changes. No global gain workaround for stale data or translation issues.

**P4 — Algorithm reference shelf, not dependencies.** [CACAO](https://github.com/GPUOpen-Effects/FidelityFX-CACAO), [SSSR](https://github.com/GPUOpen-Effects/FidelityFX-SSSR), [XeGTAO](https://github.com/GameTechDev/XeGTAO) and [Godot SSIL](https://github.com/godotengine/godot/blob/master/servers/rendering/renderer_rd/shaders/effects/ssil.glsl) for AO, SSGI, SSR, depth hierarchy and contact shadows. Filter placebo: NVIDIA #3501's 105→2.12 ms removed SAMPLED_MARKS telemetry atomics (not found in the native translator); #3148's −7.54% DXIL instruction count has no demonstrated GPU gain; #3967's −34% compile time and 30.25→30.09 ms GPU do not establish a gameplay gain. #3871/#3896 are potential real shader defects, but NVIDIA wave64-folding workarounds are not presumed to apply to RDNA2. Favor ACO machine ISA, coherent GPU timestamps, output provenance, frame distributions and actual images on Phoenix.

Original RT is the control. Run sky first with original RT to isolate its visible effect; P1 analysis proceeds independently. The next package combines only confirmed input, output and lifetime contracts. Keep the two-agent cap and no per-tweak ABBA.

### Checkpoint evidence

- `L3-sky` (`20261201-114323`), exact native candidate, original RT: 260 s / expected 124, no pressure stop, game-window shot manually inspected (window, character silhouette, geometry and direct sunlight present; shadow detail not yet qualified). Actual Miss view is **32×32 RGBA16F, 2D array, seven layers**, first view slice. Of 3,156 reported completions in the last stats row, 440 distinct frame examples are retained by the existing issue sampler. Each had 1,024 finite texels; raw mean R 34.90–129.51, G 27.43–57.53, B 25.56–56.37. Factor 0 ranges 16–256; factor 1 is its reciprocal within 1.6e−7 in these examples; words 2/3 are 8/0.125. Consecutive samples 1326/1327 changed factor 0 from 16 to 256 with nearly unchanged sky. The source is usable, but directly injecting this model is not a temporal stability result. One marked frame (2376) reports **0.01 ms reduction**, **0.11 ms Resolve witness**, **0.01 ms following visibility**, with the other sky spans rounded to 0.00 ms and the pre-Resolve barrier not separately classified. No GPU/FPS savings: original RT is on, total 67.15 ms serialized, game diagnostic 49.5 ms mean / 75.1 ms p99 and nine fresh frames excluded.
- Source review found the first Resolve barrier did not grant storage-buffer read visibility for the sky value. `L4-sky-ordered` (`20261201-115046`) adds that dependency, explicit producer tokens in GPU scratch and readback, stricter structured SRV and single-mapping admission, explicit first-root-word presence, and completion-checked retirement. The exact candidate passed 151 library / 6 policy tests, built and ran 260 s / expected 124; source hashes and mapped module verified, mixer default unchanged, no pressure stop or device loss. Last stats report 3,275 samples recorded / 3,274 completed with matching GPU token; all **453 sampled Resolve recordings** name a producer in the same frame, 396 intersect retained completed examples. This verifies recorded pairing and sample production, not a readback of every Resolve output. The factor jump **16→256** with nearly invariant map replicated, now frames 1555/1556. Inspected room screenshot still preserves geometry, material and direct sunlight. One marked frame (2625) reports **0.01 ms** sky reduction and **0.10 ms** witness compute, plus **0.02 ms** of classified adjacent dependencies; pre-Resolve barrier not isolated. Unrated 1,743 frames: 51.6 ms mean, 71.2/82.9 ms p95/p99, zero fresh. Do not compare L3/L4 performance as a controlled change. The next radiometric experiment targets the actual diffuse consumer's unit and exposure epoch, not averaging `1/word0` in a history buffer.
- P1: `E/reports/lighting-p1-closure.md` confirms exact changed local SPIR-V still has the guarded counter and payload writes; later `b48d48f8…` screen-probe Miss is distinct from the reflection hook `06bb6e72…`. It reads five matching table coordinates and its observed span changes **15.00→209.84 µs** (reported scratch groups 2,089→7,051). This is a plausible handoff; offsets and late scratch alone do not prove actual resource identity or fresh payload. Pipeline-only `vk-xlcost` on Navi22 for the selected diagnostic DXIL reports wave32, **13,327→9,646 static ACO instructions**, **96→64 VGPRs**, 2,048 B LDS unchanged, no spills, reported subgroups/SIMD 10→16. This proves nontrivial compiled work remains and does not resolve executed work. Next get a scoped invocation query at the real indirect dispatch and follow the counter/payload `(1,+64/+80)` to its bound reader before expanding or bypassing.
- `E/reports/lighting-resolve-units.md`: exact stock `34fb…` Resolve uses local `(0,+184)` word 0 on inputs and word 1 before packing. Its main **packed** RGB9E5 write goes to `(1,+184)` when `CBV(1,+224)` byte 44 is nonzero; the alternate float write or clear can use `(1,+176)`. Separate packed branches at `+152/+160` also exist. L3/L4 prove a valid Vulkan view and our own write route at `+176`, **not** replacement of the actual live packed output. The first candidate material consumer `1cd9bc63…` uses its own `(0,+168)` words 0/1 and sampled inputs `+456/+1008`; pass order does not prove a subresource join or equivalent factors. Stop visual substitution on this evidence path until the active branch and view identity are proven. Keep reusable incident history in raw map units; measure Resolve's own receiving factor at the pack boundary before converting. No global exposure changes.
- The P1 activity source adds a scoped query to the same renderer binary with `VKB_STATS=p1` and one `shot.gpuprof` request, diffuse witness off. Each Vulkan compute invocation query brackets only the selected real indirect dispatch; the reported scratch triple is still post-frame. The first launch only set the inherited variable, and `tools/play.sh` overwrote it with `VKB_STATS=1`; retain its normal profile but not an invocation result. Use `EXTRA_ENV=VKB_STATS=p1` for the corrected run. Query-instrumented timing is not equivalent to ordinary gpuprof and a nonzero invocation count is not evidence that the title's bin was valid.

## Starting evidence

- User RECON, one serialized saved GPU capture, shader-store-matched: traversal/resolve/binning **9.63 ms**, GI/screen probes **4.71 ms**, BVH build/refit **2.10 ms**. Sum **16.44 ms of marked work**, not a frame-time savings estimate. Archive/source-match the original capture when located.
- Four confirmed workload names: Resolve `CS_ScreenProbes_TemporalResolve_ReflectiveCaustics`, Radiance `CS_CacheScreenSpaceRadiance`, Air `CS_AccumulateLocalLightInscatteringVolume`, Miss `CS_RayMiss`. Name presence does not establish exact current descriptor slots or every variant's active dispatch signature.
- Foxhound [297f58a](https://github.com/readmet3xt-lab/foxhound/tree/297f58aee64f5141e6601909702ffeaf264565fc) and [PR #16](https://github.com/readmet3xt-lab/foxhound/pull/16), [#139](https://github.com/readmet3xt-lab/foxhound/pull/139), [#233](https://github.com/readmet3xt-lab/foxhound/pull/233) fetched as read-only donor refs. The former Boxon fallback and guard experiments are recorded in [Linux/RDNA2 history at `fbf8a5e5`](https://github.com/0FL01/Boxon/blob/fbf8a5e5/docs/linux-rdna2.md); they are evidence, not native runtime code. Donor current gather estimates visibility/radiance over 64×36 cells onto 160×90 probe points; 33M iterations is not a target for Navi22.
- [Exposure-pair failure](../learnings/exposure-pair.md): a full-screen **raster draw** failed to update the 1×1 exposure ping-pong due to stale dynamic vertex stride. Preserve that invalidation; wrong metering or one stale side is not fixed by a gain knob.
- The saved **Boxon D2** frame joined to the current read-only shader store: 19,110
  named/unmatched containers (3 unmatched), 14.89 ms broad RT/GI class plus 1.16/0.94 ms
  BVH build/refit classes. In this frame the confirmed Resolve dispatch costs 0.96 ms;
  the two screen-probe trace/RT binning dispatches cost 2.46 ms together. The regex classes
  mix required and removable work. D2 has not been identified as the user's 16.44 ms capture.
  Private name/attribution artifacts: `E/lighting-prototype/`.
- First component: use the actual native compute dispatch/resource metadata to validate the four roles, preserving direct/indirect/tape order. Add one bounded diffuse replacement and feedback ownership before disabling its producer chain. Start with a local, fixed-cost gather on the valid radiance/depth producer outputs, measure its GPU pass, and preserve the original path on unmatched variants. Confirm fresh, typed output before considering removal of remaining traversal/build phases. Reject blind shader-name skips of live output, CPU reads of in-flight buffers, and reinjecting the previous replacement into its own input indefinitely.

### Native constraints learned from the donor

- All four donor helpers follow the original producer dispatch. Resolve writes packed RGB9E5 bits
  via `R32_UINT` (UAV root 1, +176 dwords); its nominal depth (SRV root 0, +464) was stencil in a
  known `_ReflectiveCaustics` capture. Validate actual views and choose a proven depth alternative
  or leave original output. Radiance keeps stats from the `B10G11R11` 2D UAV (1,+16); Air is a
  volume UAV (1,+32), not a 2D view. Miss (1,+104, depth candidate 0,+1000) precedes later
  screen-space overwrite; restrict early experiments to known opaque variants. At those stages
  table coordinates are bytes `root_table + 4*dwords`; they are not descriptor bindings.
- #233 samples last whole reverse-Z depth to address the early reflection pass missing late
  characters. Require a compatible, ordered snapshot (not record-time atomics). #16's wave32
  underwater transmission issue is not evidence that native wave64 needs that patch; preserve
  the transmission producers. #139's lane and heap-address changes need translation evidence
  before any port; it does not establish a safe skip for shadow outputs.
- Foxhound does not remove all traversal. Skipping `CS_ScreenProbes_ActivateRays` previously left
  corrupt probe outputs (colored paper/eyes); do not copy this shortcut. Initial deterministic
  RT-off candidate can retain title dispatch stores and specialize BVH node tests to correct miss
  results. Keep builder size/copy/publication and other consumers until the actual chain closes.
  Miss mode must have separate shader/cache identity and preserve EXEC semantics.
- L0 (`20261201-103025`) found 2560×1440 `R32_UINT` Resolve, 1280×720 `B10G11R11`
  Radiance, `B10G11R11` 3D Air at 160×90 XY, and 1280×720 `B10G11R11` indirect Miss.
  Review found that a later title heap write could redirect the witness's slot index before GPU
  execution. Stopped the verified test PID and discarded its timing/image qualification. This
  was a proven source lifetime hole, not an observed device loss. Mixer cleanup passed.
- Reworked the first typed output witness (`greenfield/vkback/src/lighting.rs`,
  `lighting_resolve.comp`) with two immutable sampled/storage bindings per recorded dispatch.
  A bounded pool reuses sets only after their actual list submission timeline completes;
  the same pending/submitted lease gates image/view retirement. No title descriptor heap change.
  Reject linear aliases and incompatible red swizzles, check logical counted extent, and leave
  staged/per-op/indirect witnesses off. `L1-immutable` (`20261201-103726`) passed 151 vkback tests
  (3 ignored), policy 6/6, production-style build and 260 s game run (expected 124). The intended
  module was mapped, mixer default unchanged, no pressure stop/device loss. Published logs contain
  **4,000** recorded witnesses and depth `D32_SFLOAT_S8_UINT` at **root 0, +688 dwords**. The saved
  Resolve SPIR-V independently fetches this slot at pixel coordinates and branches on red==0;
  the +464 branch consumes **green**. The window scene visibly responds to the diffuse write;
  geometry, textures and direct sunlight remain. The constant changes the room tint and is not a
  quality/RT-free replacement. Profile at present 2085: **0.09 ms compute + 0.01 ms following
  visibility span**, one sampled frame; the preceding barrier is not separately timed. Unrated
  48.2 ms mean / 78.1 ms p99 (world90–180), not a gain/loss comparison.
- Independent review confirmed the immutable binding fix on the normal submit path but found
  that a non-device-lost idle error could bypass view pins during Drop. The next candidate retains
  Vulkan objects and umem ownership on that diagnostic failure rather than assuming idle. This
  is not general shutdown recovery or reader-timeline closure.
- `E/lighting-miss-candidate` compiled four shaders both ways: distinct cache fingerprints,
  two traced DXIL programs changed/shrank, Resolve and Radiance byte-identical. The comparator's
  first path assumed `compute/`; corrected offline to the actual `CS/` output, no retranslation
  needed. Next `L2-selected-miss` scopes lowering to the exact full screen-probe trace hash, keeps
  direct-shadow shaders and every builder/producer path, and warms a **private** store first.
  This is one isolated traversal family, not a claim that the rest of software RT is gone.
- The saved current Radiance SPIR-V actually fetches **two** image inputs: `(0,+784)` at `(0,0)`
  supplies a scalar used in luminance weights; `(1,+8)` supplies the 2×2 RGB taps downsampled to
  `(1,+16)`. Neither is established as a clean source; trace the producer of **`(1,+8)`** first.
  A bounded 64×36 directional field with 12 taps/cell is the next estimator candidate. Start
  from an injection-free, ordered radiance/depth pair and do not refresh it from a cache that may
  already include stand-in light. Foxhound's ONCE ratio is not exact across this radiometric and
  spatial transform; use a clean feed or a verified frame-matched contribution bound for refresh.
  External `directional_grid.comp` compiles (27,648 candidate taps, 144 KiB including geometry);
  not yet executed or tied to a clean title source.

Private evidence root `E` remains the one in the memory goal. The bounded donor and native port
reports are `E/reports/lighting-foxhound-port.md` and `E/reports/lighting-native-integration.md`.

## Latest user request (verbatim)

```text
Заканчивай текущую итерацию с массовым портированием изменений VKtory, доводи текущий пакет до рабочего состояния, профилируй, фиксируй результаты, commit/push в main, сборка production бинарника.

Не углубляйся пока в дальнейшую архитектурную переработку descriptor heap, отложи этот вектор в цели, мы к нему вернёмся.

**Смещаем вектор R&D в сторону освещения, GPU performance и устранения дорогого RT.**

Изучи внимательно:

https://github.com/readmet3xt-lab/foxhound

https://github.com/readmet3xt-lab/foxhound/blob/297f58aee64f5141e6601909702ffeaf264565fc/crates/victory-gpu/src/ambient.rs

https://github.com/readmet3xt-lab/foxhound/blob/main/docs/fork-ray-tracing.md

Изучи его форки, особенно изменения, связанные с освещением, экспозицией, GI, reflections, shadows и shader translation.

У нас часть сцен слишком тёмные, часть пересвеченные, освещение местами некорректное. Нужно разобраться с первопричинами и одновременно избавиться от дорогого программного RT, который на RX 6700 XT съедает слишком много GPU time.

Не нужно сохранять RT любой ценой ради parity. Наша цель — красивое, корректное, стабильное и производительное изображение на Navi22. Оригинальный RT оставь как опциональный режим для сравнения и дальнейшего R&D.

Foxhound уже реализовал замену RT через приближённое непрямое освещение на основе radiance cache, depth, directional lighting estimate, локального затенения и screen-space reflections.

Переносим эту архитектуру в наш native Vulkan backend, не возвращаем D3D12.

Подсказка: я уже провёл RECON и перепрофилировал сохранённый GPU capture на Phoenix, сопоставив shader hashes с локальным shader-store.

В одном сериализованном кадре:

- RT traversal / resolve / binning — 9.63 мс.
- GI / screen probes — 4.71 мс.
- BVH build / refit — 2.10 мс.

Это примерно 16.44 мс связанных с RT/GI операций, но не гарантированная экономия frame time. Нужно на практике выяснить, какие из них можно убрать, какие заменить и какие оставить.

Все четыре точки интеграции Foxhound уже найдены в реальном workload Boxon:

- Resolve — `CS_ScreenProbes_TemporalResolve_ReflectiveCaustics`
- Radiance — `CS_CacheScreenSpaceRadiance`
- Air — `CS_AccumulateLocalLightInscatteringVolume`
- Miss — `CS_RayMiss`

Изучи `dispatch_call_inner`, `PipelineBuilder`, существующие GLSL compute helpers, shader metadata и механизмы записи Vulkan-команд. Используй существующую архитектуру, адаптируй алгоритмы доноров непосредственно под vkback.

Сначала получи рабочий RT-free режим. Отключай дорогие этапы, заменяй необходимые выходные данные, сохраняй работающий rasterization pipeline, direct lighting, HDR и exposure. Не оставляй последующим стадиям мусор вместо результатов отключённых вычислений.

Изучи отдельно:

https://github.com/readmet3xt-lab/foxhound/pull/233 — пересвеченные глаза и лица перед окнами, неполный depth buffer во время reflection pass.

https://github.com/readmet3xt-lab/foxhound/pull/16 — исправление transmission shaders и освещения под водой.

https://github.com/readmet3xt-lab/foxhound/pull/139 — проблемы shader translation, descriptor addresses и lane masks.

У Foxhound также есть проблема накопления собственного ambient light через radiance cache предыдущего кадра, изучи `VICTORY_AMBIENT_ONCE` и сделай нормальный temporal feedback, что бы не было бесконечного усиления яркости, пересветов и скачков экспозиции.

Изучи наш `docs/learnings/exposure-pair.md`. Не маскируй дефекты shader translation, synchronization и устаревших intermediate resources простой коррекцией яркости. Если обнаружишь фундаментальный дефект, исправляй его.

**Действуем дерзко, переносим решения пакетами, потом разбираемся по факту.**

Не надо устраивать многочасовое планирование каждого compute shader. Быстро реализуй первый рабочий прототип, запускай игру, смотри глазами, профилируй, меняй параметры и архитектуру, снова запускай игру.

Foxhound использует достаточно дорогой gather: 2304 ячейки на 14400 probe points, примерно 33 млн итераций на один проход. Не воспринимай его реализацию как конечную. Это отправная точка. Исследуй, как сделать аналогичное освещение значительно дешевле специально для RDNA2, используя shared memory, пространственную иерархию, temporal reuse, адаптивную плотность probes, существующие depth pyramids и промежуточные ресурсы игры.

Цель — постараться уложить замену освещения в 1–3 мс GPU time, но ориентируйся на реальные измерения и качество изображения, а не на придуманную заранее цифру.

Далее можешь исследовать SSGI, SSR, GTAO, contact shadows, другие приближённые методы освещения. Свободно меняй подходы. Не обязательно повторять Foxhound, если можем сделать лучше.

Проверяй разные сцены, не зацикливайся на комнате: интерьер, улица, ночное освещение, вода, смена камеры, переходы между светлыми и тёмными помещениями.

Используй максимум 2 одновременно активных сабагента @general. Один может заниматься донорскими решениями и шейдерами, второй архитектурой интеграции и ревью, сам занимайся реализацией и экспериментами.

Минимизируй промежуточные проверки и дублирующие R&D циклы. Основной фидбек — реальная игра, скриншоты, GPU timestamps, CPU profile и frame time. Не требую отдельный ABBA на каждый параметр.

Работай автономно длинными циклами:

RECON → пакет изменений → сборка → игра → визуальная проверка → профилирование → рефлексия → исправления → commit/push → новый production baseline → следующий эксперимент.

Если достигаем прироста производительности при приемлемом качестве картинки, закрепляем результат в main и идём дальше.

Не останавливайся на плане, нам нужна реализация.

YOLO ACCESS GRANTED. Запускай игру в любой момент, не спрашивай у меня разрешений.

Создай живую цель для Lighting / RT-free rendering, перенеси туда этот промпт и результаты предыдущего RECON. Старые исследовательские векторы сохрани, но смени приоритеты.

План — GPS, а не рельсы. Цель — глина, ты глиномес. Мни её по результатам экспериментов, записывай удачи и неудачи.

Заканчивай текущее, фиксируй baseline и приступай.
```
