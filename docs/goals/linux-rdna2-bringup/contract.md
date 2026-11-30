# Linux/RDNA2 bring-up: execution contract

[Goal index](../2026-11-29-linux-rdna2-bringup.md) · Updated: 2026-11-30

## Authority and finish line

Source: user P0–P5 compatibility/Quick Boot/donor work packages and subsequent
R7–R23 instructions. The [Performance R&D pivot](performance-rd.md) records
the closed P0–P3 round. The [GPU memory architecture goal](../2026-11-30-gpu-memory-architecture.md)
records the later user-directed resumption and expanded architecture envelope.
Later explicit user decisions
supersede earlier launch and driver restrictions; historical experiment notes
are not current instructions.

Finish line: a correctly rendered, controllable GTA VI world under Boxon on
Linux/RX 6700 XT, with evidence-led startup, memory and sustained-performance
work. Basic room control is verified; universal correctness and playable FPS are
not. Do not close the broader goal because one implementation stage passes.

## Execution directive

Complete the frozen Required Outcomes using the listed Change Envelope and
Primary Evidence. Work on the smallest unresolved outcome. Do not add requirements
from reviews, tests, tools, speculative risks, or optional source text. Finish when
every required outcome is resolved and affected constraints remain satisfied.
Stop substantive work at a proven external blocker, an approved budget boundary,
or when no remaining in-scope action has a falsifiable expected result; record the
exact evidence and smallest unlock.

## Required outcomes

Source, acceptance and primary evidence are in the linked sections. IDs and
statuses are retained from the original contract; splitting the document does not
waive, reopen or renumber requirements.

| ID | Outcome | Status |
|---|---|---|
| [R1](compatibility.md#r1) | Stack provenance and historical mesh fault | verified |
| [R2](compatibility.md#r2) | BC7 dictionary correction | verified |
| [R3](compatibility.md#r3) | Optional startup intro skip | superseded |
| [R4](compatibility.md#r4) | Persistent offline shader/pipeline preparation | verified |
| [R5](compatibility.md#r5) | Applicable RDNA2/lighting donor fixes | verified |
| [R6](compatibility.md#r6) | Prelaunch builds, checks, commits/pushes | verified |
| [R7](compatibility.md#r7) | Demonstrate basic world control | verified |
| [R8](compatibility.md#r8) | Remove nonworking intro skipping | verified |
| [R9](compatibility.md#r9) | Scene CPU profiling and scoped correction | verified |
| [R10](compatibility.md#r10) | Producer/consumer and Linux correctness transfer | verified |
| [R11](memory-performance.md#r11) | Physical memory/streaming investigation | in_progress |
| [R12](memory-performance.md#r12) | Matching WRITE_MARKS comparison | verified |
| [R13](memory-performance.md#r13) | Confirmed allocation churn/pooling gaps | verified |
| [R14](memory-performance.md#r14) | CARD_BUFFERS_MB=1024 applicability | not_applicable |
| [R15](memory-performance.md#r15) | Relay/card-steps applicability | verified |
| [R16](compatibility.md#r16) | Brayan translator batch 26 | verified |
| [R17](compatibility.md#r17) | ResourceDesc1 ABI | verified |
| [R18](compatibility.md#r18) | DirectStorage Close semantics | verified |
| [R19](compatibility.md#r19) | Nonvacuous GPU execution/tile accounting | verified |
| [R20](compatibility.md#r20) | Process-contained startup Enter | verified |
| [R21](memory-performance.md#r21) | Bounded overnight prototypes/report | verified |
| [R22](gpu-profiling.md#r22) | Machine-readable gameplay GPU analysis/attribution | in_progress |
| [R23](mesa-baseline.md#r23) | Isolated patched RADV baseline and hardware evidence | in_progress |

## Constraints

- The orchestrator may delegate independent Performance R&D work to `general`
  subagents. Boxon remains the primary runtime; isolated references are allowed.
  Preserve keyboard/mouse, GameInput transport, input/capture record/replay,
  prefix, saves and settings.
- Use existing process-contained `VICTORY_KEYS_FILE` and game-resource
  `VICTORY_CAPTURE` only. No XTest, desktop capture/unlock/focus manipulation or
  stale active-window targeting. Fresh title prompt/tutorial evidence gates input.
- Preserve MangoHud configuration and persistent caches. No opaque cache deletion,
  movement or renaming between namespaces; declarative recipes may seed a new
  preparation. Match actual target/config/binary identity before game checks.
- Serialize builds and profiling; one game at a time. Normally 300 s; at most
  600 s for a stated, falsifiable need. Use immutable launch-script/helper copies.
- The user granted standing authorization to launch, profile and prototype
  during Performance R&D without asking again. It does not replace scene,
  lifetime or coherence gates, or override the subsequent user-directed pause.
  The overnight window ended at 09:00 +03; its automations must not be recreated.
- Do not weaken submission fences or 32-frame retirement guards, enable unsafe
  age-only eviction, skip passes to manufacture FPS, or resurrect intro skipping.
- Keep implementation increments minimal, independently validated, committed and
  pushed. A source/performance change needs a concrete, testable hypothesis.
- Separate exact metadata/content links, heuristic ISA matching and unidentified
  shaders. Wave-cycle sums are not frame time; differing scenes/instrumentation
  are not controlled FPS ratios. Missing samples are not zero GPU work.

## Change envelope and non-goals

Allowed: scoped loader/formats/GPU/shader-cache/translator/storage corrections,
measured resource/copy/retirement paths, existing input/capture helpers, preparation
and documentation. Reuse existing mechanisms; test any changed lifetime path.

Matching-commit wineserver-only correction was approved; stock remains retained.
R23 explicitly adds process-local Mesa stock/patched builds and selection, **not**
system installation, a whole Wine/Mesa/VKD3D replacement, root/service setup or
global GPU tuning. Preserve required VKD3D_CONFIG tokens.

Mesa sources/builds/dependencies belong in ignored `.artifacts/` by user request.
Analyzers, proprietary data, game-derived caches, captures, profiles and dumps
remain outside the repository; personal paths stay in ignored configuration.

Deferred: original-RT/spilled-root/BVH package, whole xmem integration, custom
aliasing/memory backend, Windows presets and speculative shader-loop tuning.
The 35 unsupported SGPR/root-address recipes are unresolved, not warmable work.
Use official AMD tools and existing RGP/RDF parsers; do not implement another
SQTT decoder or profiler. Desktop appearance and loading-screen FPS are not
world/control/performance acceptance evidence.
