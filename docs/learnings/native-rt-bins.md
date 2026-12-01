# Ordered screen-probe RT bins — Phoenix

**One stock producer/bound-consumer range verified; no traversal or binning bypass qualified.** `P1-ordered-bins`, 2026-12-01, RX 6700 XT / patched RADV 26.3.1, original RT. Runtime `fbf8a5e5` plus the [isolated diagnostic patch](../research/lighting-rt-bins.patch.txt) in the Unix library only. Run `20261201-124708`, present 2037; expected timeout 124, no pressure stop, mixer default unchanged. This marked frame is not an FPS comparison.

| Role | Actual near-dispatch groups and Vulkan compute invocations | Verified sampled bindings |
|---|---|---|
| Trace `f22a76fcb967ee59913034a650e8e904`, list 121/op 24708 | 7,158×1×1; 229,056 | Root 1 `+64` dwords: raw counter, binding 5. `+80`: R16_UINT per-ray key, binding 3. |
| Screen-probe Miss `b48d48f8304e5bd3a984a95e9eef364c`, list 127/op 27030 | 2,101×1×1; 67,232 | Root 1 `+48`: R32_UINT count, binding 2; `+64`: distinct R16_UINT selector; `+80`: different R32_UINT range. |

Both triples match post-frame scratch and 32 invocations per workgroup. Seven sampled descriptor byte comparisons matched. Trace `+64` and Miss `+48` cover the **same backing and range** (0x10004 bytes), despite different descriptor interpretations. The first 32 counters were zero before Trace; **19 were nonzero afterwards, sum 13,880**. All 32 values matched before Miss. All 32 Trace `+80` keys changed from `0xffff`; Miss `+80` is **not** that range. The counter join proves current data reaches a bound input, not which indices Miss actually loads or that no intermediate writer wrote the same value. A bounded sample can miss all active bins.

`ffdb4344…` (`CS_ScreenProbes_GenerateShaderBins`) appears between them (list 127/op 25660, marked 46.16 µs), but neither its key-input nor selector-output identity is proven. The other payloads, final Inject/Resolve receiver and compositor subresource remain unknown. A duplicate VBuffer hash in multiple contexts and any builder, shadow or water consumers cannot be skipped based on this evidence.

## Why selected-miss stays retired

Earlier nearly zero Trace marks (0.04–0.08 µs) did not establish work elimination. A subsequent query-instrumented archived miss actually launched **229,600** Trace and **227,840** Miss invocations, vs **228,768** and **66,240** in a stock marked frame. The first span was 2,561.68→116.72 µs; the later was 87.64→260.16 µs. Total serialized marked time was 62.96→62.97 ms on **different frames and builds**; no chain savings can be inferred. No explanation of the earlier anomalous timestamp was proven. Images showed damaged indirect wall illumination, so `fbf8a5e5` restored the original outputs; `f54f8e26` keeps the experimental code in history.

## Reproduce if this direction is resumed

Use the [normal locked native configuration](../native-run.md). In a detached checkout of `fbf8a5e5`, apply `docs/research/lighting-rt-bins.patch.txt` from this checkpoint (copy it or use its absolute path). Build `vkback-unix` under the build lock: `(cd greenfield/wine && /absolute/path/to/Boxon/tools/lock.sh build p1-bins cargo build --offline --locked --release -p vkback-unix -j 6)`. In a **separate** bundle of compatible `fbf8a5e5` artifacts replace only `libvkback_unix.so`; do not overwrite `bin/current`.

Launch that bundle with `EXTRA_ENV=VKB_STATS=p1-bins`, default batched/direct descriptors and no lighting or miss override. At the same room/camera point write `1` to `<run>/shot.gpuprof`. Check `gpuprof activity` and `gpuprof rt-bins` in `vk.log`, including first matching dispatches, near-dispatch scratch, opaque bytes, and exact backing joins. `p1-bins:4096` starts a different 32-element window; use a multiple of four. A frame window alone does not arm it. This is diagnostic work with explicit barriers/readback, not a quiet benchmark. Private source evidence: `E/quiet/{D8-lighting-recovery,P1-archived-miss,P1-ordered-bins}` and the respective run folders. No raw game output is archived in Git.
