# Goal: native Lighting / RT-free rendering on Phoenix

Status: **active**. Source: latest user request below.

## Objective and execution

Keep correct, stable and convincing raster lighting on Navi22 without paying for the title's expensive software RT by default once the replacement is qualified. Preserve original RT as a comparison mode. Finish the current VKtory package and publish its verified binary first; [memory/CPU renderer evidence](2026-11-30-native-memory-residency.md) stays available. Descriptor heap redesign is deferred.

- **L1 — Handoff and RECON.** Freeze the qualified VKtory package baseline; reconcile Foxhound and fork algorithms, the four actual Boxon roles, and the known exposure and shader failure modes. Evidence: commit and executable hashes, game/profile check, a compact role/resource map. **In progress.** Final VKtory bundle game/profile passed; see the [baseline evidence](../learnings/native-renderer-donor-package.md#promoted-final-package). Confirmed guest-root metadata for five local container variants covering the four roles; live Vulkan view admission is next.
- **L2 — Working RT-free Vulkan mode.** Replace only closed producer/consumer chains. Preserve direct lighting, HDR, exposure and rasterization; every bypassed pass either has no remaining consumer or gets an explicit valid output. Original mode stays available unchanged. Evidence: real game progression, images and checked output/sync contracts. **Pending.**
- **L3 — Improve quality and GPU cost.** Inspect indoor/outdoor/night/water and camera/transitions as available. Check feedback stability and diagnose shader/synchronization defects rather than grading exposure globally. Measure GPU timestamps, frame distributions and renderer CPU next to image evidence. Aim at 1–3 ms of replacement GPU work; not an acceptance claim before measurement. Commit and push qualified implementation and build current production. **Pending.**

**Envelope:** native vkback and its shader/helpers, directly affected translator/dxil-spirv or RADV surfaces as evidence warrants; no D3D12 backend restoration, no title asset changes. At most **two active fresh `@general`** sessions. Keep private captures, shader blobs and title content outside Git. Existing input/launcher WIP and qualified production baseline must be preserved. Use current muted locked launch, `-j6` low-priority builds and game-window-only screenshots. Batch changes, real game feedback first, no ABBA per tweak.

## Starting evidence and next experiment

- User RECON, one serialized saved GPU capture, shader-store-matched: traversal/resolve/binning **9.63 ms**, GI/screen probes **4.71 ms**, BVH build/refit **2.10 ms**. Sum **16.44 ms of marked work**, not a frame-time savings estimate. Archive/source-match the original capture when located.
- Four confirmed workload names: Resolve `CS_ScreenProbes_TemporalResolve_ReflectiveCaustics`, Radiance `CS_CacheScreenSpaceRadiance`, Air `CS_AccumulateLocalLightInscatteringVolume`, Miss `CS_RayMiss`. Name presence does not establish exact current descriptor slots or every variant's active dispatch signature.
- Foxhound [297f58a](https://github.com/readmet3xt-lab/foxhound/tree/297f58aee64f5141e6601909702ffeaf264565fc) and [PR #16](https://github.com/readmet3xt-lab/foxhound/pull/16), [#139](https://github.com/readmet3xt-lab/foxhound/pull/139), [#233](https://github.com/readmet3xt-lab/foxhound/pull/233) fetched as read-only donor refs. The former Boxon fallback and guard experiments are recorded in [Linux/RDNA2 history](../linux-rdna2.md); they are evidence, not native runtime code. Donor current gather estimates visibility/radiance over 64×36 cells onto 160×90 probe points; 33M iterations is not a target for Navi22.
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
- First typed output witness in `E/lighting-prototype/resolve_witness.comp` is isolated GLSL,
  not a production feature: depth-aware in-place packed output, no exposure changes. Native
  integration must use live view publication, queue/tape barriers, and a nonempty dispatch.
  A later compact radiance grid must not use a self-amplifying cache: find direct/pre-injection
  input or use frame-matched contribution subtraction/damping, and invalidate on cuts/resizes.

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
