# Phoenix performance vectors — 2026-12-01

Status: active, explicitly resumed by the maintainer after the e9ddffb0 closeout.

## Goal and baseline

Improve actual warm game frame time on Phoenix (Ryzen 5700X, RX 6700 XT 12 GB, Fedora/RADV), while keeping defined rendering, memory visibility and lifetime contracts. Start at source e9ddffb0119ceea81a027794d7d3dee0f28b4c28 and the qualified fbf8a5e5 runtime bundle. The bundle includes separately preserved input/launcher WIP; Unix-only experiments keep its other four binaries byte-identical.

Evidence root: /home/stfu/.cache/opencode-tmp/opencode/boxon-long-horizon-20261201. The initial private WIP patch and file status are saved there; unrelated input changes must not enter research commits.

## GPS plan

1. P1 — GPU execution cost. Refresh a quiet original-output baseline, then profile a separate diagnostic frame. Test semantic-preserving shader/runtime donor ideas first. Hardware attribution or a full RT/GI replacement is worthwhile only with a bounded discriminator and verified output. The retired selected-miss and +176 writable witness are not an acceptable default.
2. P2 — Renderer/descriptor CPU service. Determine which reads, cache probes, locks or publications dominate. Prototype one narrowly owned improvement; preserve invalidation, pointer safety and staged/direct publication semantics. Compare CPU frame tails as well as game frame time.
3. P3 — Placement and locality. Distinguish allocation accounting from hot access location. A bounded checksum workload or one proven GPU-hot owner can test local VRAM vs cached GTT. A GPU busy percentage, a resident byte count and a serialized timestamp alone cannot establish PCIe as the fundamental limiter.
4. Review each useful patch with an independent general agent. Discard failed runtime experiments, keep compact source-only evidence. Integrate a proven improvement, build and qualify its exact production bundle, commit/push main, then refresh the profile.
5. Deliver a self-contained context pack, source patches, commands, manifests, successful/failed experiments and remaining limits; upload a private archive to Google Drive. No corpus, game assets, shader dumps, captures or private configuration in Git or the shared archive.

At most two general agents active concurrently. Root exclusively owns GPU launches and promotion. Builds and translation use the existing build lock, -j6 and low priority. Quiet game arms hold both build/GPU locks. Preserve system limits, desktop audio and unrelated processes.

## Measurement contract

Use the unchanged save, input protocol, driver, title settings and warmed caches. Quiet window: 90–180 seconds after the genuine world marker; no captures/profilers/builds inside it. Repeat interleaved arms if variability can explain the difference. Record exact binary hashes, source base and patch, renderer cadence, p50/p95/p99/max, on-CPU and separate GPU spans, shader/pipeline novelty, process/DRM/device memory with their scopes, and failures. Capture the game window in a separate diagnostic run.

Do not add overlapping CPU/helper/GPU times. Timestamp serialization is attribution, not removable frame time. GPU activity does not identify useful ALU work or PCIe stalls. Do not add overlapping memory domains as unique physical residency. A negative result must explain what it falsifies and what it leaves unknown.

## Maintainer instruction (verbatim)

> Берём топ три вектора и итеративно их проверяем на жизнеспособность, так же можем искать других доноров на гитхабе, например https://github.com/CaullenOmdahl/Boxon и другие
>
> Окей, теперь твоя задача провести профилирование, прототипирование и подготовка всей документации (запуск игры на федора хосте разрешён в это время, так же гпу можно использовать и процессор), артефактов и так далее для работы агента. Ты можешь вызывать бесконечное количество саб-агентов итеративно, прототипировать, профилировать прямо на хосте с RX 6700 XT и с Ryzen на Fedora. Также смотреть на документацию Xbox SDK на другом сервере через другого агента. Всё это синтезировать, прототипировать, профилировать и снова искать bottleneckи и так далее, и так далее, и так далее. И там архив залить на Google Drive и после уже это всё мы будем собирать другими агентами в опенкоде локально
>
> Переходи от RECON к реализации цели, план работ это GPS навигатор, а не рельсы
>
> Используй текущий план как карту гипотез, а не жёсткий маршрут, начинай с P1
>
> Работай автономно длинными циклами: профилирование -> гипотеза -> временный прототип/бенчмарк -> измерение -> анализ -> следующий эксперимент (если профит детерминирование получен - коммит и пуш в main, далее это будет как baseline для последующих правок (т.е закрепляем результат и идём дальше)
>
> При неудачах выясняй почему ожидания не подтвердились, пересматривай гипотезы и пробуй другие подходы, не Зацикливайся на одном направлении и свободно меняй приоритеты по результатам экспериментов
>
> Успешные оптимизации интегрируй в main (прод бинарник), проверяй end to end прирост
>
> После существенных изменений, перепрофилируй бинарник, утечка может переместиться
>
> Продолжай исследование и реализацию, пока останется перспективное проверяемые гипотезы, в финале покажи измеренные результаты, неудачные подходы и оставшиеся ограничения, и сборка бинарника
>
> ---
>
> Делай копию плана и моей подсказки в цель, помни что документ с целью это глина, её можно мять как угодно по ходу работ, в эту глину пиши удачи/неудачи
>
> Используй саб агента general для ревью

## Experiment journal

- Recon: e9ddffb0 is local and origin main. Runtime fbf8a5e5; no active game/build detected. Existing input/launcher changes preserved. New detached worktree and immutable five-file baseline created.
- C0 baseline: queued; no new performance result yet.

- C0 failed before first present: SSH had no DISPLAY; exit 3. Not a performance sample. Self-contained telemetry imports fixed; XWayland :0 connection verified before retry.

- C1 original bundle: 1,855 frames, mean 48.5 ms (20.61 FPS), p95 63.3 / p99 74.4 ms; GPU span 47.5 ms, renderer 31.534 ms on-CPU, zero fresh translations/pipelines. This is a new control, not a speedup. 90 pinned memory samples; host pressure differs from earlier sessions.
- D0 original diagnostic: actual room shown in two views; one marked frame totals 57.20 ms serialized. Actual distant-shadow a1b20bc4 dispatch observed at 439.24 us; not a removable-frame-time bound. Perf collected 2,191 samples; original map scan timed out, so exact saved ELF mappings recover flat native self attribution (85.31% cycles; other libraries unresolved).
- P1: independent general review found no source blocker. 240 shader CPU tests pass, 2 ignored. All 19,110 source containers translate in each arm; 12 compute DXILs change, no interface metadata changes, no new failure. Synthetic native Vulkan value oracle prepared; hardware and game qualification pending.
- P2a: View::resources owns an allocation-free 0/1/2-ID iterator. All 11 frame tests and Unix build pass; independent general review approves. Component ABBA: 40,960 allocations to zero per 65,536 mixed calls, equal checksums; median 5.688 to 0.917 ns/call. No game gain inferred. C2 game measurement started.
- P2b: NotAView-only caching under review. Multiple visible heaps share backend indices; guard by a real heap topology contract or reject the optimization. Stale/BeyondTable/BadShape remain retries.
- P3: default control has VRAM pressure but GTT headroom in driver budget accounting. Per-domain rejection fix is not yet an active-scene performance explanation. Preparing a strict 256 MiB GTT/VRAM checksum throughput fixture; its results cannot establish title hot-resource placement.
- P1 follow-up discriminator: test existing VICTORY_DISPLAY_MODE=1920x1080 against actual title present-source dimensions. Treat any workload/quality difference explicitly, never as a same-quality code speedup.
