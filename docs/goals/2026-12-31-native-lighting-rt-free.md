# Goal: native Lighting / RT-free rendering on Phoenix

Status: **active**. Historical evidence, the initial request, and the P0–P4 donor context: [first Vulkan witnesses](../learnings/native-lighting-first-witnesses.md). Memory and descriptor-heap architecture stay in the [separate memory goal](2026-11-30-native-memory-residency.md).

## Finish line

On RX 6700 XT, deliver one native Vulkan raster-lighting mode that preserves defined inputs to remaining passes, direct lighting, HDR and exposure, and avoids a material fraction of the original software RT work. Keep original RT as a comparison mode. Qualify against actual gameplay, including camera changes and differing illumination as available, plus real GPU work, frame-time tails and renderer CPU time. The 1–3 ms replacement target is guidance, not a result.

## Execution directive (latest user decision)

- Commit and push useful verified infrastructure and research checkpoints before the entire goal is complete. A merge to `main` is **not** a promotion of experimental lighting to default. Keep the original baseline until the replacement earns promotion.
- After a checkpoint, delete defeated or incorrect branches and their switches together with registry entries, code, cache keys and relevant launch configuration. Use Git history for deferred or completed experiments; no toggle framework or parallel zoo of ambient estimators. Preserve necessary diagnostics and local user configuration not owned by the change.
- Focus on **whole RT producer/consumer chains**, not tuning the approximately 0.1 ms witness. Keep at most **two fresh `@general`** sessions. Batch build/game/profile/visual checks; no per-switch or per-line ABBA. Native only, normal muted/locked launcher, game-window captures and private artifacts outside Git. Keep original input/launcher WIP.

## Current checkpoint

1. **Source checkpoint on main; original RT remains default.** L4's ordered witnesses are game-verified as diagnostics. `VKB_STATS=p1` is implemented and builds; the first diagnostic launch accidentally inherited the launcher's `VKB_STATS=1` override. Use `EXTRA_ENV=VKB_STATS=p1` for the corrected pair; no invocation result from the unarmed launch. No lighting mode has been promoted to default.
2. **Consolidate old A/B paths.** Review [cleanup](../learnings/cleanup.md) and actual current settings. Preserve working clear conversion, XOR addressing, write-driven texture refresh, precise synchronization and sparse batching. Keep an escape hatch only where it still gives distinct useful evidence or covers an unresolved contract. Archive failed paths rather than retaining them in the hot path.
3. **Close the first RT chain.** Measure selected `f22a76fc…` invocations and its `b48d48f8…` consumer. If invocation or payload is stale, fix that before claiming speed. Then bypass a closed producer cohort with the minimal output initialization and keep untouched shadow, water and builder/query consumers until proved independent. Remove temporary hash-specific translations once the replacement owns that chain.
4. **Use only the lighting inputs needed for the first mode.** Keep sky history in raw map units. Verify the actual Resolve branch and local receiving unit before changing packed light. No blind write to an adjacent output, global exposure adjustment, or stand-alone search for a perfect GI estimator.

## Decision evidence

- L4 `20261201-115046`: **32×32 RGBA16F array, seven layers**, first view slice; 3,275 samples recorded / 3,274 completed with matching GPU token. All 453 retained Resolve records reference same-frame input. In one marked frame: 0.01 ms sky reduction, 0.10 ms diffuse witness; no FPS gain claimed. Raw map barely changes across a reproducible **16→256** jump in RayMiss word 0. Original Resolve uses a different view, `(0,+184)` word 1 in the packed output path, and the main packed store `(1,+184)` depends on a CBV selector. The temporary `(1,+176)` post-write is **not** a verified replacement. Stop treating its image as proof of the live consumer edge.
- L1/L2 selected trace: 1,947.16→0.04 µs at approximately 7.1k **post-frame scratch** groups; downstream matched screen-probe Miss 15.00→209.84 µs. ACO compiles 13,327→9,646 static instructions; the lowering did not eliminate all code. The user's 16.44 ms of RT/GI activity is serialized attribution, not an FPS estimate.
- Private `E=/home/stfu/.cache/opencode-tmp/opencode/boxon-memory-rnd-20261130/phoenix/`: `quiet/L4-sky-ordered`, `reports/lighting-resolve-units.md`, `reports/lighting-p1-closure.md`, `reports/lighting-rt-activity.md`. No title data, shaders from the store, or screenshots in Git.
