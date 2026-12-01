# Phoenix performance vectors — 2026-12-01

Status: active — no runtime candidate from this Long Horizon round met the gameplay promotion gate. The first cycle's disposition and journal below are historical evidence, not the current plan.

## Current checkpoint: Long Horizon follow-up

Finish line: reproducible improvement in warm Phoenix gameplay FPS/frame time without changing the picture, original lighting or guest memory semantics. A runtime candidate requires targeted tests, one consistent five-file build, separate game-window visual verification, and repeated matched world90–180 arms with no fresh translations/pipelines/profilers and advancing native `shown`. Evaluate frame tails, renderer/helper CPU, GPU and memory in their own scopes. A failed gate keeps the patch out of main and production; keep its source-only evidence and move to the next discriminating hypothesis.

- Start state: local and remote `main` `c7eb135d` (committed input/launcher), clean checkout; `bin/current` is still the exact `633f8143` plus private-input bundle, not a build of HEAD. Neither is to be rolled back. L01 reruns the installed bytes: 52.8 ms / 18.92 renderer FPS, p95/p99 71.6/83.8 ms, zero fresh work, `shown` +1551/+1620. C15 was 46.8 ms on those same bytes. Placement/pressure and launcher provenance differ; this is a control-envelope observation, not an input-commit or code regression.
- **P2e closed without adoption:** the isolated direct-collector variant pairs two adjacent t255 metadata writes in one queue entry, keeping both stores and all Null jobs, masks, hooks, retries and publication order. The old ledger proves ~12,364 eligible pairs/present, not a time saving. 5 descriptor and 6 policy tests, two full five-file builds, independent review and the separate L02r visual passed. The first 52.0→48.2 ms pair had substantially higher swap/pressure in its control. L06 failed the strict warm gate (one PE translation). Fully warm L06r control beats both candidates; the second matched pair's overall renderer CPU is effectively equal. Keep the patch as private evidence, not runtime code.
- **GPU second:** independent local attribution selects direct DefragHeap/ProcessFreeRequests. L07/L08 show two `(1,1,1)` dispatches on the same pipeline with different physical descriptor selectors; their long serialized spans are 2.505/1.884 ms. The L08 native exporter verifies the bound wave64 executable. A separate compile A/B for 17 LDS masks fuses one non-loop store pair and reschedules an independent comparison; keep it out of runtime. Published buffer/view generations, dependencies and actual request counts are the next discriminator. Separate offline census finds 716/716 BVH sites are Memory (638 narrow, 78 wide), with word2 all ones. The isolated 72-byte pushed-ABI fixture passes 320/320 lanes on pinned Navi22 with a legal 256 KiB window. A mixed 4 KiB counterexample rules out rounding all maps to 64 KiB. The production mapping/visibility, growth/bounds, fingerprint and old-reader gates remain unresolved; no title hardware path was substituted.
- **P3:** one renderer-owned 2 MiB ExecuteIndirect scratch, ~5,009 clamp assignments/present in L01 and no CPU-game/image/file alias. Identical real clamp producer + indirect consumer measured paired medians −0.101 / −0.099 ms moving scratch from WC GTT to BAR VRAM (two independent series; BAR wins 8/8 blocks each). Legal poisoned triples, exact bytes and guards pass separately under validation. This is a locality/latency result only; no runtime move justified at this scale. Seek a hotter identified title owner; no cap or ring/barrier change.

Follow-up artifacts (private, outside Git) are under the existing evidence root's `followup/` directory. One GPU/game owner; general workers investigate and review without competing builds or launches during quiet measurement. Keep older results and policy check boundaries below.

| P2e quiet arm | Frame ms / renderer FPS | p95 / p99 ms | Renderer / helper CPU ms | GPU span ms | Native shown / presents |
|---|---:|---:|---:|---:|---:|
| L03 A (higher pressure) | 52.0 / 19.24 | 74.4 / 88.9 | 34.107 / 8.869 | 48.9 | 1596 / 1680 |
| L04 B | 48.2 / 20.75 | 65.9 / 73.4 | 32.516 / 8.833 | 46.1 | 1735 / 1800 |
| L05 B | 47.8 / 20.92 | 62.4 / 73.2 | 32.004 / 8.759 | 46.5 | 1810 / 1860 |
| L06r A | 47.3 / 21.14 | 61.7 / 72.7 | 32.005 / 8.682 | 46.0 | 1754 / 1800 |

All listed windows have zero fresh PE/native translation, pipeline creation or profiler frames. Slot reads are within ~0.4% per present. Between L05 and L06r, Execute-slot own elapsed is 10.565 versus 10.999 ms/present, but thread on-CPU and helper results do not corroborate a total reduction; scope differences and overlap matter. L03 had up to ~0.998 GiB process swap and 0.998% memory-full PSI, unlike L04 (~0.003 GiB / 0.042%); L05/L06r had at most ~0.006/0 GiB swap, 0.230/0.142% PSI and nearly equal sampled client residency. The data do not isolate pressure as the cause of the first pair, and do not establish either a repeatable speedup or a deterministic regression.

**Next qualification input:** a Defrag ownership/content witness that covers one real published CBV or UAV, then a proven producer/visibility/consumer edge and a request count tied to that edge. L09 shows the second dispatch changes physical CBV selector in all three same-process samples and ranges 3.48–2,508.12 µs at unchanged geometry. Do not arm the previous selector and assume reuse, or assume an empty list from the short time; use bounded pre-observation publication history. If a valid witness is unavailable or shows workload rather than excess backend work, change the target kernel; do not promote the LDS change. P1b needs a legal production mapping representation and an eligible cohort of meaningful size, not another same-size LOW smoke. P3 needs a hotter proven owner; the current result is component-only.

## First-cycle disposition (historical)

Accepted source: P1 lane-loop correctness `4e479460` and P2a allocation-free resource iterator `633f8143`. The exact installed five-file bundle and final warm run are in [checkpoint](../checkpoint.md). No causal game-FPS gain is claimed for these changes. P2b negative cache, P2c holds split and P1c whole-node load were rejected for runtime adoption. The private hardware bridge remains a bounded component result; P2d is a completed diagnostic, not a production switch.

Read [the consolidated result](../learnings/phoenix-performance-2026-12-01.md) and [next discriminators](../ROADMAP.md) before older journal entries. The journal preserves contemporaneous pending states and failures; they are not additional live work queues. The private context pack carries source patches, synthetic fixtures, raw counts, manifests, independent reviews and a local-agent prompt. SDK corpus, title data/captures and private input changes are excluded.

GitHub now serves the same repository ID 1476851173 as `0FL01/BoxOFF`; the original `0FL01/Boxon` URL redirects there. Phoenix's checkout path and remote configuration remain unchanged.

## First-cycle goal and baseline (historical)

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


### First iteration results

- C2 P2a quiet: 1,900 frames, mean 47.4 ms (21.11 FPS), p95 60.8 / p99 71.1 ms; renderer 31.344 ms on-CPU. The single C1/C2 difference (-0.190 ms CPU and -1.1 ms frame) is not a demonstrated repeatable FPS improvement. Component allocation elimination is deterministic; repeated game qualification remains required.
- C3 existing display override: `VICTORY_DISPLAY_MODE=1920x1080` was accepted by HLE, but the observed present source remained 3840x2160 (window 1920x1008). Quiet 1,851 frames, mean 48.6 ms (20.57 FPS), renderer 32.590 ms on-CPU, zero fresh work. No speed gain observed. Present dimensions alone do not prove every internal render target stayed identical.
- P1 native functional oracle on Navi22: four repetitions of five synthetic EXEC/pop-loop cases; old 512 wrong lane results, candidate zero, both zero modified guard words. The empty-EXEC case passed in both. Validation produced only a deprecated-setting warning on the first run; it was preserved in the raw log and caused the original JSON parser to fail after the GPU test had passed. The harness now separates raw output from parsed JSON and uses `VK_LAYER_VALIDATE_SYNC=1`.
- P3 locality fixture: 256 MiB identical inputs in strictly selected cached/coherent non-device-local GTT and device-local/non-host-visible VRAM. Eight measured ABBA blocks, 16 samples/arm: median 9.67704 ms GTT versus 1.05396 ms VRAM (25.83 versus 237.20 GiB/s input/kernel throughput). All checksums and guards pass; no validation errors/warnings. This establishes a component locality penalty on Phoenix, not title hotness, PCIe wire traffic or an FPS gain.
- D1 P1 diagnostic: game completes bounded run, two game-only views visually retain room lighting, window and geometry. One marked frame: 60.23 ms serialized versus D0 57.20; submitted work differs, including distant-shadow a1b having no substantial work in D1. Neither the frame total nor that dispatch difference is a controlled speed/regression result. Quiet P1 qualification remains pending.
- P2b negative cache rejected before game: recent16 positive path 1.997 -> 5.527 ns; outlining only the negative lookup still 1.996 -> 5.421 ns. Both also regress the conflict test. Explicit-presence and topology-safe prototype retained as evidence only; no runtime switch or negative cache remains in the active candidate.
- P2c pure Paged::holds split: same policy, ownership and invalidation; only recent-page pointer hit inline, cold unchanged fallback. 152 library tests, 6 policy tests and 3,249,655 differential comparisons pass. Actual production caller loses an unconditional function call on recent hits. Synthetic recent16 improves 2.021 -> 1.914 ns but conflict32 regresses 4.070 -> 4.931 ns. C4 quiet run is the decision gate; no speed claim yet.
- P1b next bounded discriminator: isolate the donor hardware BVH bridge (shader custom opcode -> dxil-spirv -> RADV.bvh64 -> AMD node instruction) in a private Mesa/ICD and probe. First run a known-node semantic oracle in a separate process. Do not import the broad donor residency/D3D changes or allocate the startup probe on the title device. The existing production driver/probe remain unchanged.


### Second iteration: controls, compiler provenance and stronger GPU gates

- Compiler correction: the initial P2b/P2c standalone microbenchmarks used Rust 1.97.1; native binaries use 1.98.1. Repeated ABBA on 1.98.1 confirms rejection of both negative-cache variants. Recent-hit inline: 2.024849 -> 1.913968 ns; conflict32: 4.209130 -> 5.006222 ns. This mixed component result requires a game CPU discriminator.
- C4 P2c: 1,899 frames, 47.4 ms (21.10 FPS), renderer 31.000 ms on-CPU. C5 repeated original: 1,922 frames, 46.8 ms (21.37 FPS), renderer 30.495 ms. Control drift exceeds the apparent C1/C4 FPS improvement. No causal FPS win is established for P2a or P2c.
- Built full five-file integration at local c9e3b4ba: P1 + P2a + P2c, plus separately hashed private input overlay 14a70ae38dd4a21c9fa901a4c44d60165ac3b5bb0cedc088dd88cf5503905ff0. Source edits are in an owned worktree. Production/current remains the old qualified bundle.
- C6 integration is warmup, not a performance result: 161 fresh PE translations and five new native pipelines inside world90–180. Its 19.14 FPS cannot be cited as a regression. C7 repeats the same exact bundle after warming.
- P1b ordinary-buffer hardware BVH oracle passes after correcting canonical-48-bit address packing: eight hit/miss cases, zero wrong words/guards. Full Vulkan BDA stays intact in root push; only the private descriptor base uses the architecture-specific shifted low48 address. Four CPU address tests cover rejection and reconstruction. Private ICD and probe remain isolated.
- P1b legal 256 KiB sparse fixture FAILS semantic equivalence deterministically. Four alternating unbound/bound-zero phases, four dispatches each: mapped positive and cross-page cases pass, guards and all backing bytes remain intact. An unmapped whole or partial node returns all NONE; its byte-identical mapped-zero reference does not. Binding the missing page to zero backing restores equality; unbinding reproduces the difference. The 72 aggregated failed checks are 24 pair-equality and 48 cross-phase stability checks, not 72 unique bad lanes. Exactly one unsupported-private-import validation diagnostic, no other error or hang. Standard sparse-load guarantees do not validate a private BVH instruction. Do not enable this path in the game without a proven residency/fallback contract.
- P1c whole triangle-node source: standalone patch on P1, translator version11 ->12. 19 portable tests pass; 1,102 native GPU cases cover kind/id selection, ray edge cases and both instruction forms with zero CPU mismatch, old/new mismatch or guard changes; no validation warnings/errors. Full corpus19110/19110 success,64 compute DXILs changed, no metadata/stage changes or new failure. Candidate bundle replaces only native translate-dir over the integration bundle; this mixed PE/native translator version is an experiment justified by metadata equality, not a promotion candidate. Full five-file rebuild is required if accepted.

Evidence: reports/compiler198, C4-C5-cpu.json, C5-C6-cpu.json, integration-build-manifest.json, fixtures/p1b-node-canonical.*, fixtures/p1b-sparse-legal.*, fixtures/p1c-triangle.*, and p1c-corpus-diff.json under the experiment root. Title bytes and private overlay are excluded from publication.


### Third iteration: sparse remedy and matched game candidates

- C7 nearly warmed integration still contains two PE translations in the rated interval (native xl/pipe0). Its standard filtered result is50.5ms /19.80FPS, renderer32.305ms, but the strict complete-warm gate remains false. No causal delta is accepted from C6 or C7.
- D2 P1c diagnostic: two game-only views inspected by root; room geometry, indirect light and window output remain present. One instrumented frame:53.01ms serialized, including33.14ms compute; workload/indirect counts differ from D0/D1. Screen-probe trace1.9776ms and VBuffer trace1.33496ms are attribution samples, not frame-time savings. No quiet claim from this run.
- P1c native ISA gate: six pipelines (three shaders per arm), subgroup32 throughout, VGPR96, no register spill or scratch in either arm. Static vmcnt(0) sites fall252->228,315->294,118->103; code size and total instructions rise slightly. This supports the dependency-change hypothesis, not a dynamic stall/FPS estimate. vk-xlcost legacy load_waits_0 is inapplicable to Navi22 and is explicitly excluded from that interpretation.
- P1b sparse remedy PASS: Mesa already owns a read-only LOW alias for sparse buffers affected by its SMEM NULL-PRT workaround. The same SPIR-V, bytes and binding sequence now use only that alias in the private BVH descriptor. Driver-allocated sparse BDA0xffffc00100020000 remains unchanged; descriptor base is0xffff800100020000; root UAV BDA is unchanged. Fresh libdrm query confirms the private control bit46. All16 dispatches /512 lane cases pass with zero pair, rebind, known-positive, guard or backing-byte errors. One expected unsupported-private-import validation message; no other error/hang. Eleven CPU tests and exact driver/device/hash/usage guards pass. The original HIGH failure is retained. This validates one finite256KiB private-driver seam, not production128GiB, full instruction semantics or FPS.
- HW semantic review is now the next gate. The donor also changes box sorting, inverted-box rejection, triangle barycentrics/miss values and loop widening. Its descriptor-size check may conflate absolute and relative node numbers; the native external translator fingerprint needs an explicit hardware-mode key. Prepare one four-way currentCPU/currentGPU/donorCPU/HW harness before any native game port. Keep flags and nonzero-base/out-of-declared-span controls explicit.
- P2c exact control built from4c97e786: integration-no-holds replaces only libvkback_unix.so; the other four binaries and all private input overlay bytes match integration-c9e3b4ba. Same compiler/flags, native symbols verify ordinary holds vs holds_slow. Performance acceptance remains HOLD pending repeated matched CPU measurements.
- C8 P1c quiet is fully warm:1916frames,47.0ms /21.28FPS, p9563.6 /p9974.4ms; renderer31.454ms,237259slot reads/frame,62.011ns/read. Zero PE/native translations/pipelines/profiler events. Single result, not yet a repeatable gain. C9 repeats integration control; C10 will bracket with the same P1c candidate.


### Fourth iteration: repeated controls reject attractive micro-results

- P1c C8/C9/C10: warm B/A/B means are 47.0 / 47.7 / 49.7 ms. No repeatable gain. Six pipeline ISA samples retain subgroup 32, VGPR 96 and no spills; fewer static waits do not qualify a game optimization. Version 12 stays outside production.
- P2c matched controls: C9 candidate 47.7 ms / 30.749 ms CPU; C11 control 51.1 / 33.424; C12 candidate 48.8 / 31.222; C13 control 48.3 / 30.783. All have zero fresh work. Control drift exceeds the apparent win, so runtime adoption is rejected. Source/differential success and a local slot-time reduction do not prove net benefit.
- Published P1/P2a as `4e479460` and `633f8143`; exact trees match the reviewed local objects. Fedora main fast-forwarded; the user's tracked WIP diff hash remained `1ded3ea679bc50d3f33ecc5a8a8543156fc5e3664382652612ac59a4a0f18459`. No rejected runtime switches were added.

### Fifth iteration: hardware semantics, locality scope and actual GPU footprint

- LOW nonzero remap: hole → A → hole → B passes 16 dispatches / 512 lane cases, with distinct immutable 64 KiB BOs, bounded fences and intact backing/input/guards. This is sequential visibility only; concurrent readers and the production window remain unqualified.
- Four-way hardware semantics: 1,146 rows / 294 dispatches; controls and current CPU/GPU checks pass. In 408 valid finite triangle cases, `t/det` bits agree; raw scale, facing and rounding differ. Finite boxes match the donor; NaN-min box cases differ from both CPU models. No epsilon or normalization replaced expected output.
- SDK hardware documentation gives relative descriptor size and watertightness. The approximate software sample supplies edge-ownership intent, not an exact Xbox oracle. Paired-edge corpus: 866 rows / 220 dispatches; 240 interior pairs have exactly one hardware hit, 96 outside pairs miss, and 96 outer vertices are labelled separately. There are no interior holes or NaN pairs in this bounded geometry. Remap-ID and winding checks pass; 144 hardware-hit distances are one ULP below 5.0, and 96 are exact.
- Exact decoder census: 19,110/19,110 containers, 64 BVH shaders, 716 static sites, zero extraction/decode errors. This is exactly P1c's changed set. D0/D2 execute 13 hashes / 34 associated operations with 5.59204 / 5.22096 ms whole-shader footprint. Remaining compute-associated work is 32.33728 / 28.25984 ms. The whole compute footprint is not intersection-instruction work. Hardware BVH remains a bounded option with explicit gates, not a promised route to 60 FPS.
- P3 retains the component result: 9.67704 ms cached GTT / 1.05396 ms local VRAM. No GPU-hot title owner or gameplay migration benefit was established; no blanket placement/residency policy was shipped.

### Sixth iteration: production qualification and descriptor causality

- Full five-file production build from `633f8143` plus exact private input overlay `14a70ae38dd4a21c9fa901a4c44d60165ac3b5bb0cedc088dd88cf5503905ff0`, Rust 1.98.1, translator version 11. All final Cargo artifacts report `fresh: false`; native policy is 6/6. Packaging initially failed because Git status preceded JSON. The raw output was preserved, strict prefix recovery and a packaging-only retry succeeded; no second compile was required.
- D3 with the existing Series S profile fails the useful-output gate: two all-zero RGB captures. Its 43.97 ms serialized GPU total is not a speedup. The default profile is unchanged.
- D4 with ordinary Series X continues renderer frames but shown stops at 623/6,097, with zero shown progress in world 90–180 and unconsumed capture requests. Cause unestablished. Source inspection confirms prefix cleanup inside the GPU lock. Unchanged D5 passes two game-only views and camera change. A planned continuous X observer lacked `xwininfo` and produced no records; a one-off `xprop` record is not map-state proof.
- D5 final-bundle profile: 53.00 ms serialized total; dispatch 34.22, draw 13.27 and sync 3.27 ms. A separate 20 s renderer sample has 2,180 points: slot reads 9.86%, holds 7.43%, run_job 5.17%, decode 4.67%, lookup 3.98% and resolve 3.44% flat self. 16.14% lies outside exact native ELF mappings and remains unresolved. No inclusive attribution or FPS delta is inferred.
- P2d count-only SO was independently reviewed; four integrity tests pass and the other four files exactly match production. An unnecessary full Cargo metadata query requested an unavailable optional offline package and was removed; no dependency was downloaded. All 95 D6 report windows reconcile against existing events. Whole world 90–180 has 1,911/1,911 frame records and zero PE/native translation, pipeline or profiler events.
- P2d's selected 31 complete windows / 1,860 presents record 82,288.57 index write calls per frame and 3.34 non-index calls. NotAView→Final contributes 20,932.99 calls, 19,029.78 accepted Null jobs and 24,728.66 accepted Bytes jobs per frame. About 90.91% have a nonzero dirty mask; even mask-zero calls can produce stride Bytes. This rejects the mostly-already-clean-null hypothesis. Counts do not prove helper completion, physical stores or necessity. The next gate is one fully identified dirty producer → clear → consumer/overwrite cohort. P2d is not promoted.
- C14 exact production before promotion: 1,982 frames, 45.4 ms / 22.02 renderer FPS; p95 57.0, p99 63.2 and max 81.5 ms. Renderer CPU is 31.018 ms/frame; helper 8.531 ms per matched frame. Zero fresh work. Native shown advances 1,889/1,920 (98.385%), with no stalled report interval. This qualifies the bundle; it does not establish source-change FPS improvement.
- Atomic promotion completed under the existing GPU/build lock with `RENAME_EXCHANGE` and fsync. `current` contains the exact five qualified files; the old fbf8 bundle is preserved at `/home/stfu/.local/share/boxon-native/bin/rollback-fbf8a5e5-20261201`.
- C15 launched installed `current`: 1,923 frames, 46.8 ms / 21.37 renderer FPS; p95 61.9, p99 72.2 and max 90.6 ms. Renderer CPU is 31.128 ms/frame; helper 8.442 ms per matched frame; trace GPU span 45.8 ms. Zero fresh work. Native shown advances 1,808/1,860 (97.20%), with no stalled report interval. Exact binary identity makes the C14/C15 difference repeat variability, not an optimization delta.
- Final memory observation C15: pinned DRM client about 10.06 GiB VRAM / 12.17 GiB GTT; process VmSwap 34.80–57.13 MiB; host memory-full PSI 0.2361% of observed 89 s. These do not establish swapping as the FPS limiter, and the memory domains overlap.
- Current qualification SHA256 is `f09ad54096571ef20f0732876482214cdc3992846c876d8e4dbdcf9085e87bd9`. Final limits and exact hashes are in the checkpoint and context pack. Private input/launcher WIP remains separate. The cycle closes with reproducible positive and negative results; further cohort or hardware integration work starts from these gates.
