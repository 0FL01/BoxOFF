# Phoenix checkpoint — 2026-12-01

**Production still runs the exact qualified `633f8143` bundle; its post-promotion warm window was 46.8 ms / 21.37 renderer FPS. The Long Horizon follow-up is active; no new runtime has been promoted.** At follow-up start, local/remote `main` was already `c7eb135d47787c11e88bad98ab1f7a01af2d6799` (committed input and launcher), not the source of the installed binaries. Read the [consolidated findings](learnings/phoenix-performance-2026-12-01.md), [experiment journal](goals/2026-12-01-performance-vectors.md) and [next discriminators](ROADMAP.md).

## Installed runtime

- Source commit: `633f8143d9e9ed0e8c63f9788fc1e1482c96d098`, tree `51d4d86f9450abcd071dc1e1481d3a8ed6a6b4ef`. This includes P1 lane-loop correctness (`4e479460`) and P2a allocation-free resource iteration. A later documentation commit does not change the source of the installed binaries.
- Current bundle: `/home/stfu/.local/share/boxon-native/bin/current`, an ordinary directory with five verified files, `commit.txt` and `qualification.json`. Full PE/native build from one source state, Rust 1.98.1, translator version 11, six native policy checks passed. All five top-level Cargo outputs were rebuilt (`fresh: false`).
- Private nine-file input overlay SHA256: `14a70ae38dd4a21c9fa901a4c44d60165ac3b5bb0cedc088dd88cf5503905ff0`. Its bytes remain on Phoenix and are absent from Git and the shared pack. The user's unrelated input/launcher work remains separate.
- Build-phase manifest SHA256: `0f7a57b3f5acfc73953e30f6274069fe487348cc6d7d4220d2e4b2cc2856fd45`. Final installed qualification SHA256: `f09ad54096571ef20f0732876482214cdc3992846c876d8e4dbdcf9085e87bd9`.
- Root visually checked two D5 game-window views on this exact bundle: room/window geometry, character and indirect lighting are present, with camera/position change. C14 qualified it before promotion; C15 launched the installed `current` afterward.
- Atomic promotion used the existing GPU/build lock, verified staging contents, fsync and `RENAME_EXCHANGE`. The previous `fbf8a5e5` bundle is preserved at `/home/stfu/.local/share/boxon-native/bin/rollback-fbf8a5e5-20261201`.

Exact binary SHA256:

```text
81174ba59fc8c2f1a4fb01da830a6963edb8c5ba1ae0f6d02477117b110f7794  victory.exe
6a077364f88ce0838926f6345780b32f816f79bde755624a130bb94fc938b7e2  libvkback_unix.so
3114930c7bec10960b83de08d72fb0c730f8d1225a56b9eb28a62203fe8b0b7f  vk-store
58798d1bd38c57afbcec783b466ef6597e21cd3888fd5d3cac995ce73f84e630  translate-dir
4a0bb6d14d54f2a6746f197f8b91814ead1ff55e6f41e31b539fece5c164a954  rect-gs
```

Original title RT/exposure and the ordinary Series X profile remain the qualified rendering path. P2b negative caching, P2c `Paged::holds`, P1c whole-node loads, P2d counters and the private hardware-BVH bridge are not in this production bundle.

## Latest warm measurements

Phoenix: Fedora, Ryzen 5700X, RX 6700 XT 12 GB, existing isolated RADV/Proton environment. Original cutscene/input protocol; world 90–180 s after the real launcher marker; no capture, profiler or build inside the window. The installed-bundle runs below have zero fresh PE/native translations, pipelines and profiler events.

- **C14, exact bundle before promotion**, run `20261201-164837`: 1,982 frames, **45.4 ms / 22.02 renderer FPS**. p50 45.5, p90 54.7, p95 57.0, p99 63.2, max 81.5 ms; 94.0% over 33.3 ms. Renderer on-CPU 31.018 ms/frame; descriptor helper 8.531 ms per matched frame. Native shown advances 1,889 / 1,920 renderer presents in complete report intervals, with no stalled interval.
- **C15, installed production**, run `20261201-170122`: 1,923 frames, **46.8 ms / 21.37 renderer FPS**. p50 46.5, p90 57.8, p95 61.9, p99 72.2, max 90.6 ms; 94.1% over 33.3 ms. Renderer on-CPU 31.128 ms/frame; helper 8.442 ms per matched frame. Native shown advances 1,808 / 1,860 presents (97.20%), with no stalled interval. Mean trace GPU span is 45.8 ms; 90 device samples average 97.97% GPU activity.
- **L01, follow-up control on the same installed bytes**, run `20261201-225701`: 1,703 frames, **52.8 ms / 18.92 renderer FPS**. p95 71.6 / p99 83.8 ms. Renderer on-CPU 33.691 ms/frame; helper 9.037 ms per matched frame; GPU span 50.1 ms. `shown` advances 1,551 / 1,620 (95.74%) with no stalled interval; no fresh work. `VmSwap` was ~0.86 GiB vs ~0.03–0.06 GiB in C15, and memory-full PSI 0.682% vs 0.236%; the launcher is now the committed revision. These runs are not a controlled comparison of runtime changes and do not establish the cause of the slowdown.

**P2e was not promoted.** Its two warm experimental runs were 48.2 and 47.8 ms; a fully warm repeat on the matching `c7eb135d` control was **47.3 ms / 21.14 renderer FPS**, p95/p99 61.7/72.7 ms, `shown` +1,754/+1,800. Those are fresh experimental controls, not measurements of the installed bundle. See the [goal journal](goals/2026-12-01-performance-vectors.md) for the comparison and pressure caveat.

The scratch placement, Defrag diagnostic and finite pushed-BVH ABI results are component/profile evidence only; none changed production. At this checkpoint the installed `qualification.json` and all five binaries re-match their recorded hashes. The runtime sources on `main` are unchanged from `c7eb135d`; this documentation-only checkpoint does not qualify or install a binary.

The binaries are identical in C14, C15 and L01. Use current matched controls for any claim. Native shown is a software counter, not measured physical scanout; it complements the separate images. CPU renderer, helper and GPU intervals overlap and must not be added as wall time.

## Current limits

### GPU work is the immediate frame constraint

The C15 GPU span nearly fills the frame, while the correctly rendered D5 diagnostic records 53.00 ms of serialized marks: compute 34.22, draw 13.27 and barriers/descriptor copies 3.27 ms, plus smaller classes. Serialization changes scheduling; these are attribution spans, not directly subtractable quiet-frame costs.

The exact decoder census finds 64 BVH shaders in 19,110 captured containers, with 716 static sites and no decode errors. D0/D2 execute 13 hashes / 34 associated operations totaling 5.592 / 5.221 ms **for the whole shaders**. Much of the remaining compute work is elsewhere. Hardware BVH is a bounded option; replacing it is not established as a route from 21 to 60 FPS.

### Descriptor CPU cost is still substantial

C15 records about 235,344 slot reads/frame with a 65.19% cache-hit fraction. The D5 flat self sample still exposes slot reads, page ownership checks, descriptor jobs and command decoding. The renderer's 31.1 ms CPU service already leaves little 30-FPS headroom if the GPU gets faster. The helper's CPU is separate and overlapping.

P2d explains one major route: in 31 complete warm report windows / 1,860 presents, NotAView→Final contributes 20,933 calls, 19,030 accepted Null jobs and 24,729 accepted Bytes jobs per present. About 90.9% of those calls have a nonzero renderer dirty mask. They are not mostly already-clean null-mask repeats; even mask-zero calls can enqueue stride Bytes. P2e paired the settled stride writes without removing stores; the repeat did not show a gain. Any future physical-store elimination needs a proven **dirty producer → clear → next consumer/overwrite** cohort and observer coverage; see the [roadmap](ROADMAP.md).

### Memory architecture remains open; swap is not an established explanation for the FPS

In C15 the pinned DRM client reports approximately 10.06 GiB resident VRAM and 12.17 GiB resident GTT. Mean process RSS is 3.187 GiB; a single PSS point after world 190 s is 3.169 GiB, not the window maximum. Process `VmSwap` ranges 34.80–57.13 MiB. Host memory-full PSI covers 0.2361% of the observed 89 s; whole-host swap logs cover only about 87.05 of the requested 90 s. None of these overlapping scopes may be added as unique physical bytes or attributed exclusively to the title.

The identical 256 MiB component workload is 9.18× slower in cached GTT than local VRAM. That establishes a locality cost, not a hot title owner, physical PCIe traffic or game uplift. Correct ownership still needs CPU/GPU/image/buffer/I/O coverage. Sparse range/granule validity and old-reader retirement are separate contracts; the legal 256 KiB hardware fixture does not qualify production's 128 GiB window or independent 4 KiB maps against the observed 64 KiB granule. See [memory residency](memory-residency.md).

## Failures and coverage boundaries

- D4 used the same final bundle but stopped native shown progress at 623 of 6,097 presents while renderer work continued; world 90–180 had zero shown progress and requested captures were not consumed. The cause is unestablished. Unchanged D5 rendered correctly, and C14/C15 advanced shown counters. Keep this failure in future qualification gates.
- Existing Series S profile D3 produced two black images. Its lower serialized GPU time is not useful-output performance. The display 1080p override also failed to establish lower workload.
- P2c and P1c passed component correctness checks but failed repeated game benefit gates. Their negative results and exact patches are retained in the pack; no permanent runtime opt-in was added.
- Room/intro, two camera views and one warm window per run do not establish correctness across outdoors, night, water, prolonged streaming or graceful teardown.

## Evidence and handoff

Research root: `/home/stfu/.cache/opencode-tmp/opencode/boxon-long-horizon-20261201`. Main evidence: `reports/production-final-qualification.json`, `production-promotion.json`, `C14-C15-cpu.json`, `C14-C15-memory.json`, `C15-memory-summary.json`, `C15-shown.json`, `D5-visual-review.json`, `D5-gpu.json`, `D5-perf-native.json`, `p2d-warm-review.md` and `p1b-next-gates.md`. Raw title traces/captures stay on Phoenix; the shared pack contains source fixtures, synthetic results, count streams, telemetry, hashes, analysis and reviews.

The pack starts with `FINAL-STATE.json`, `CONTEXT-RU.md`, `PROMPT-RU.md` and `READ-ME-FIRST.md`; its manifest verifies included files. Older shipped memory fixes and renderer ports are indexed in [learnings](learnings/README.md), with their original measurement scopes. The previous checkpoint remains in Git history.

Follow-up artifacts live separately under `followup/`: P2e's strict-repeat summary and independent review, scratch placement ABBA tables, bound Defrag identity and workload notes, pushed BVH ABI results and mapping representability counterexample. These did not replace the original pack or the installed qualification.

The same repository ID is now canonically [0FL01/BoxOFF](https://github.com/0FL01/BoxOFF); the original Boxon URL redirects. Local path `/home/stfu/ai/trash-can/Boxon` is unchanged. No agent should infer the installed binary's source from a later documentation-only HEAD.
