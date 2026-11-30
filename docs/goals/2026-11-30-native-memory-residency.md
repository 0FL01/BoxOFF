# Goal: native memory residency on Phoenix

Status: **active**. Last updated: 2026-11-30.
Authority: the user request reproduced below; root AGENTS.md; [memory problem](../memory-residency.md).
This is the execution contract for memory R&D, not a claim that migration or 30 FPS is already qualified.

## Objective and execution directive

Make native Vulkan memory ownership, lifetime, transport and placement correct and efficient on RX 6700 XT / 12 GiB, with measured real-workload results. Follow evidence rather than the archive's proposed implementation order. Profile → hypothesis → independent `general` → prototype → implement → build → game/picture/measure → review → commit/push → reprofile. Continue while promising falsifiable in-scope hypotheses remain; do not mark this complete on component tests or recommendations.

## Required outcomes

- R1 — Reconcile the CPU-only archive with current main, qualify an actual Phoenix native baseline.
  - Source: RECON and initial qualification instructions below.
  - Acceptance/evidence: source/binary/config provenance, actual Vulkan device/capabilities, game picture/progression and reproducible telemetry.
  - Status: in_progress. HEAD is exactly research base `27e21deaadb024d2c6acad54c67f806f22f4b60e`; dirty input/launcher work is additional source, not committed baseline.
- R2 — Implement evidence-backed fundamental memory fixes; inspect reservation/raw-retirement and transport first.
  - Acceptance/evidence: relevant crate tests, hardware byte/lifetime checks and independent review; no new placement/migration claim without nonzero representative admission and complete consumer closure.
  - Status: in_progress. Sparse external/alias repair passed independent review, hardware component gates and production room run; reservation/raw-retirement remains next.
- R3 — Measure real gameplay correctness and performance against the initial native control, including streaming, tails and pressure; build, commit and push each qualified improvement to main.
  - Acceptance/evidence: production binary hashes, actual game checks, frame distributions, RAM/VRAM/GTT/PSS/swap/PSI, coverage and qualified comparison; commit/remote IDs.
  - Status: in_progress. First original and sparse-candidate game/picture traces retained; they are diagnostic observations, not an ABBA speedup result.
- R4 — Preserve architectural evolution, useful failures, limitations and an actionable continuation checkpoint.
  - Acceptance/evidence: this goal, referenced learnings and reproducible commands/metadata (no proprietary content).
  - Status: in_progress.

## Constraints and change envelope

- Native Vulkan only: `greenfield/umem`, `greenfield/vkback`, Wine bridge and directly affected HLE/loader consumers. Linux/RADV/kernel are available surfaces when evidence warrants them; no kernel parameter tuning.
- Preserve original tracked/untracked/ignored WIP, caches, saves and title dump. Do not include unrelated WIP in memory commits. Six low-priority build jobs maximum; no competing builds/translations/captures in timing runs.
- Shared BO transport remains a candidate baseline, not an unconditional final policy. Stable guest addresses, partial/same-value stores, aliases, I/O completion and old readers must remain correct.
- Own code/tools/docs/technical metadata may be committed. No game/SDK assets, shaders, screenshots, captures, tables or saves in Git. Title dump read-only; screenshots game window only; private mixer-muted route preserved.
- User authorizes autonomous bounded experiments, launches, code changes, commits and push to main. No extra approval gate is invented. No universal FPS or memory-reduction promise.
- Updated user instruction (2026-11-30): **at most three active subagents concurrently** ("Снизить до трёх саб агентов активных, фиксируй это и продолжай"). Research vectors remain queued; launch further waves only when a slot is free.

## Starting state and evidence

- Archive: `/home/stfu/Downloads/boxon-memory-rnd-27e21de-2026-11-30.tar.gz`, SHA-256 `28a342532544732bf89d59029b86090bad28f6493b30013dc7fa43c247f34be8`.
- Extracted research: `/home/stfu/.cache/opencode-tmp/opencode/boxon-memory-rnd-20261130/boxon-memory-lab`; internal SHA256SUMS verified. No nc-lab access is needed or assumed.
- Local private evidence root (`E` below): `/home/stfu/.cache/opencode-tmp/opencode/boxon-memory-rnd-20261130/phoenix`.
- `E/original/`: initial HEAD/status, staged/unstaged binary diffs, untracked paths and private backup, config/lockfile and binary hashes, current host observations. Original dirty source is retained in place.
- Immutable diagnostic control binaries copied from native `bin/current` to `E/bin-control`. Their `commit.txt` does not describe dirty source; original snapshot does.
- Current native paths come from local `vktory.conf`, existing native prefix/store/cache and external BCPack. Do not source legacy `.env.boxon-input` profiles for native runs.

## Previous R&D: facts versus hypotheses

The archive's README, START-HERE, ACCEPTANCE and ARCHITECTURE-CONTRACT are read. The 24 reports are independent CPU/source evidence, not Phoenix game measurements.

- Existing umem already has exportable BOs, DMA-BUF CPU mappings, sparse address windows, aliases and two-timeline deferred BO destruction. GPU-only **view** is not proof of non-host-visible backing or physical VRAM residency.
- Proposed identity separates owner/allocation generation, mapping generation, backing generation and content epoch. The CPU oracle does not discover native CPU/I/O accesses or execute Vulkan synchronization.
- The forced concurrency budget model demonstrates a class of check-then-allocate oversubscription, not an observed title peak. Existing `held` may drop before actual free. Reserve before allocation and release only after destruction; preserve one destruction claimant and reaper serialization.
- Sparse external-handle/alias and direct linear-image external-memory contracts require actual device qualification. Candidate patches are not a serial queue: 0003 combines 0001+0002.
- Arena free ranges remain allocated to the driver; trimming is justified only by measured empty, retired blocks. Stable piece IDs and pending/descriptor/fresh references matter.
- Demand fault cost can dominate dense/scattered workloads. RAM/memfd UFFD results do not prove AMDGPU DMA-BUF support. A stale CPU-master replica plus value comparison cannot preserve a same-value partial store after GPU writes.
- Migration needs alias/image/I/O closure, latest bytes, explicit successful-bind publication, old-range retirement, and progress under pressure. Whole-BO retirement alone does not protect recycled subranges.
- Donor and legacy D3D12 FPS are not native Navi22 controls. Nonzero admission, actual placement and equal visibility are required for a placement experiment.

## Hypothesis decomposition / wave 1

Independent `general` workstreams, detailed reports at `E/reports/`:

1. Reservation/raw-retirement lifecycle and concurrent cap admission.
2. Sparse DMA-BUF flags/capabilities and asserted alias fixture.
3. Linear/in-place image external-memory compatibility and layout.
4. Queue/bind/readers, failed publication and subrange reuse.
5. Image arena active/free/empty retention and safe reclamation.
6. CPU/I/O producer-consumer lifetime and DirectStorage completion.
7. GDK PFN/reservation/alias identity and generation reconciliation.
8. Repeatable A/A, ABBA, world anchors and frame/pressure telemetry.
9. AMDGPU/TTM physical residency, pinning, fdinfo and eviction evidence.
10. RADV memory types, domains, export and driver budget semantics.
11. Actual Phoenix UFFD capability/event-delivery CPU probe.
12. Initial-placement discriminator, admission denominator and alternatives.

Further waves deepen measured leads and independently review implementations, concurrency and methodology rather than re-auditing everything without a decision.

## Current checkpoint

Closes R1 and selects the first R2 implementation.

1. Preserve source/binaries and verify archive provenance (done).
2. Diagnostic current-binary run using `tools/play.sh`, bounded duration, standard private mixer route; establish actual scene/input/render behavior, capture separately from quiet measurements.
3. Hardware sparse fixtures and actual memory types/bytes/validation (passed). The LINEAR external-image gate remains open; no full transport qualification claim.
4. Promote the bounded sparse correctness repair separately, then integrate reviewed reservation/raw-retirement candidate; reproduce concurrent admission on real umem before/after. Do not bundle the separately reproduced device-idle/sender race into either change.

Replan on validation/byte/lifetime failure, device loss, lost progression, mixer failure, or unsafe pressure. Stop own run and preserve evidence, never replace missing counters with zero. Current spare memory and pre-existing swap are host state, not attributed to Boxon without deltas.

## R&D handoff

- Confirmed: source/archive identity above, native run `20261130-233715` reached the rendered room, standard mixer cleanup passed. Diagnostic world90..180: 55.5 ms mean, p99 95.2 ms (not a warm/quiet control). See [transport learning](../learnings/native-memory-transport.md) for full interpretation.
- Did not work: default perf map timeout yielded unusable symbol attribution; archive sampler median277.7 ms/collection is too invasive for an assumed-cheap1Hz observer. One-second wrapper attempt discarded and its orphaned native prefix stopped. No memory FPS gain claimed.
- Run next: record the sparse checkpoint commit/push, integrate the independently reviewed lifecycle implementation, run the concurrent real-allocation discriminator, relevant CPU/GPU tests and a fresh production game measurement. Device-idle race fix and DMA-BUF CPU-ownership probe run as separate narrow workstreams, at most three active agents.
- Check results: `E/original`, `E/reports`, native run logs/latency/telemetry; scene-keyed pictures remain outside Git.

## Decisions and checkpoint history

- 2026-11-30: preserve original WIP; memory patches must be separately staged. Initial `27e21de + input/launcher WIP` run is bring-up evidence, not a transport-qualified performance baseline.
- 2026-11-30: user reduced concurrency to three active subagents. Initial fan-out was cancelled; completed placement and CPU/I/O reports retained, cancelled work is not claimed complete. Resume lifecycle, transport and profiling first, then queued narrow vectors.
- 2026-11-30: first300s native diagnostic completed with world picture evidence, frame trace and measured pressure. Only0.5GiB whole-empty arena capacity observed; no evidence justifies arena trimming ahead of lifecycle/transport. Sparse-only candidate implemented; linear external-image PREINITIALIZED incompatibility remains a separate open gate. Detailed CPU/I/O, arena, RADV and linear reports survived cancellation and are retained in `E/reports`.
- 2026-11-30: sparse candidate production build passed; umem GPU12/12, sparse14 passed/1 ignored (pre-existing idle warning), vkback144 passed/3 ignored, policy6/6. Final standalone sparse minimal/full-core runs both passed32 total full-range byte assertions with zero validation/sync-validation warnings/errors. Image capability-only run passed with3 explicitly expected unsupported-DMA_BUF query diagnostics, not image transport execution. Independent sparse review found no blocker.
- 2026-11-30: sparse candidate run `20261130-234615` completed300s/exit124 with verified room image and successful mixer cleanup. World90..180 diagnostic:49.3 ms mean, p50/95/99=49.2/70.0/81.8 ms, max107.8;1 fresh-pipeline frame excluded by reader. This is **not** a demonstrated gain over55.5 ms original: cache warmth, instrumentation and input differ; ABBA remains pending. Native `.so` SHA-256 `e9f6cae81a2d124d795a12378db8aaade9b3d4528a4480798bff643ff085726f` in `E/bin-sparse`.
- 2026-11-30: staged asset policy passed7 owned files. Full working-tree policy separately fails only on6 original untracked `.env.boxon-*` local profiles; preserved, not staged or silently deleted/ignored. Original input/launcher WIP remains outside this commit.

## Completion

Not complete. No new memory optimization, game FPS improvement or production promotion is claimed yet.

## Original user request (verbatim)

```text
# Цель: фундаментально решить проблему memory residency в Boxon

Изучи AGENTS.md, актуальное состояние репозитория, последние коммиты, архитектуру native backend и `docs/memory-residency.md`.

Мы уже провели масштабный предварительный R&D с помощью 24 сабагентов на отдельном CPU-only сервере. Результаты исследования, гипотезы, архитектурные контракты, прототипы, бенчмарки, сырые измерения, ревью и патчи находятся в архиве:

`/home/stfu/Downloads/boxon-memory-rnd-27e21de-2026-11-30.tar.gz`

Распакуй архив, изучи его содержимое, начни с README.md и `handoff/START-HERE.md`. Изучи остальные материалы, массово вызывая @general по каждому исследовательскому вектору.

Исследование проводилось относительно commit `27e21deaadb024d2c6acad54c67f806f22f4b60e`. Сопоставь результаты с актуальным состоянием main.

## Окружение

Ты работаешь непосредственно на Phoenix:

- Репозиторий: `/home/stfu/ai/trash-can/Boxon`
- Fedora Linux 45, KDE Plasma, Wayland
- Kernel 7.2.15-300.fc45.x86_64
- AMD Ryzen 7 5700X
- AMD Radeon RX 6700 XT, 12 GiB VRAM
- Mesa 26.2.6
- 32 GiB RAM, 32 GiB Swap

У тебя есть реальный GPU, игровой workload и возможность проверять всё end-to-end. Доступа к nc-lab у тебя нет, все необходимые результаты предыдущего исследования переданы в архиве.

**YOLO ACCESS GRANTED.** Работай полностью автономно. Можешь в любой момент запускать, останавливать и перезапускать игру, собирать бинарники, проводить эксперименты, профилировать, взаимодействовать с игровым окном, делать скриншоты, изменять код, коммитить и пушить в main. Не спрашивай у меня разрешения на выполнение очередного этапа, самостоятельно принимай инженерные решения.

## Методология

Твоя задача не просто реализовать предложенные в исследовании патчи, а фундаментально решить проблему памяти, опираясь на реальные измерения, архитектуру Xbox GDK и возможности Linux/Vulkan/RADV.

Предварительное исследование используй как карту гипотез, а не как абсолютную истину. Там много полезной работы, но теперь у тебя есть возможность проверять её на настоящем железе.

Во время RECON и планирования активно проводи низкоуровневое профилирование, пиши временные прототипы, микробенчмарки, диагностические скрипты и инструменты сбора телеметрии. Чтение исходников составляет только часть исследования. Основной профит должен прийти от эмпирической проверки гипотез.

Декомпозируй исследование на десятки узких векторов и массово вызывай @general. Используй сабагентов для анализа кода, исследования Linux kernel, Mesa/RADV, Vulkan, GDK-контрактов, поиска альтернативных архитектур, написания прототипов, анализа результатов и независимого ревью. Организуй несколько волн исследований с углублением по результатам предыдущих.

Особенно интересуют:

- RAM/VRAM/GTT residency и фактическое физическое размещение памяти.
- Allocation lifetime, retirement, fragmentation, arena retention и accounting.
- DMA-BUF, sparse mappings, aliases и стабильность guest addresses.
- CPU/GPU/I/O ownership, content generations, cache coherency и visibility.
- Стоимость page faults, readbacks, transfers, synchronization и migration.
- Возможности актуального Linux kernel, AMDGPU, TTM, RADV и Vulkan.
- Влияние всех этих механизмов на frame time, stuttering, FPS и корректность изображения.

Не ограничивайся этими направлениями. Если профилирование обнаруживает более перспективный вектор, переключайся на него. Исследуй первопричины, а не только видимые симптомы.

## Цель как живой документ

Создай в репозитории документ с целью, перенеси туда этот промпт, ключевые выводы предыдущего R&D, актуальный план работ и декомпозицию гипотез.

Помни: план работ — это GPS-навигатор, а не рельсы. Документ с целью — глина, которую можно мять как угодно по ходу исследования. Ты глиномес.

Постоянно актуализируй этот документ:

- Что измерили и обнаружили.
- Какие гипотезы появились.
- Какие эксперименты проведены.
- Что подтвердилось, а что оказалось тупиком.
- Почему были изменены архитектурные решения и приоритеты.
- Какие оптимизации интегрированы, соответствующие commit hashes и измеренный профит.
- Каков текущий production baseline и куда двигаться дальше.

Документ должен позволять следующему агенту продолжить работу с текущего состояния без необходимости заново проводить весь RECON.

## Переход от исследования к реализации

Не останавливайся после написания плана. Переходи от RECON непосредственно к реализации цели.

Начни с квалификации текущего native baseline, изучения результатов предварительного R&D и проверки наиболее перспективных гипотез на Phoenix. В частности, исследуй предложенный reservation/raw-retirement lifecycle и корректность существующего memory transport. Дальнейшие приоритеты определяй по результатам профилирования.

Работай автономно длинными итеративными циклами:

**Профилирование → гипотеза → @general → временный прототип/бенчмарк → реализация → сборка → запуск игры → визуальная проверка и измерение → анализ → независимое ревью → commit/push → новый production baseline → повторное профилирование.**

Реальный запуск игры является частью исследовательского процесса, а не исключительно финальной проверкой. Запускай её столько раз, сколько потребуется. Самостоятельно исследуй игровые сцены, переходы, загрузки, длительные сессии и другие репрезентативные workload'ы.

Используй скриншоты и визуальное наблюдение для проверки корректности рендера, а телеметрию и повторяемые измерения — для оценки производительности.

Сравнивай не только средний FPS, но и frame-time distribution, p95/p99, stuttering, потребление RAM/VRAM/GTT, PSS, swap activity, memory pressure, allocation churn, объёмы копирования и synchronization stalls.

Синтетические бенчмарки используй для понимания отдельных механизмов, реальные игровые workload'ы — для оценки итогового эффекта.

При неудачах выясняй, почему ожидания не подтвердились, пересматривай гипотезы, проводи дополнительные эксперименты и пробуй другие подходы. Не зацикливайся на одном направлении. Свободно меняй приоритеты, декомпозицию и саму архитектуру по мере появления новых доказательств.

## Непрерывное улучшение production baseline

Каждую подтверждённую оптимизацию интегрируй в main и проверяй на production-бинарнике end-to-end.

Используй @general для независимого ревью реализации, корректности memory contracts, конкурентности, методологии измерений и поиска регрессий.

Когда получен воспроизводимый профит или доказано исправление фундаментального дефекта, документируй результаты, делай commit и push в main.

Этот commit становится новым production baseline, относительно которого проводятся следующие эксперименты.

После каждого существенного изменения заново профилируй собранный бинарник. Bottleneck может переместиться, ранее незначительные расходы могут стать доминирующими, а новые данные могут полностью изменить приоритеты.

Не накапливай весь R&D в одном гигантском незавершённом изменении. Закрепляй успешные результаты по мере их получения и двигайся дальше.

## Конечный результат

Продолжай исследование и реализацию, пока остаются перспективные проверяемые гипотезы и возможности фундаментального улучшения подсистемы памяти.

Цель — не минимизировать RAM любой ценой, а добиться архитектурно корректного и эффективного использования RAM и VRAM на дискретном GPU, максимально приблизив поведение Boxon к контрактам памяти Xbox.

В финале должны быть:

- Реализованные, проверенные и запушенные изменения в main.
- Собранный актуальный production-бинарник.
- Проверка реального игрового workload и корректности изображения.
- Измеренные результаты относительно первоначального baseline.
- Документированная эволюция архитектуры и экспериментов.
- Неудачные подходы, причины их неэффективности и оставшиеся ограничения.
- Актуальное состояние цели, пригодное для продолжения R&D следующим агентом.

Не заканчивай работу на рекомендациях, планировании или синтетических тестах. У тебя есть реальное железо, исследовательские материалы, сабагенты и полномочия для полноценной реализации.

Приступай к RECON, профилированию и реализации цели.
```
