# Retire descriptor staging after the direct handoff

## Contract

The host staging buffer has a nominal size of 192 MiB. `null_fill` uses it
for nonzero null-descriptor blobs and the initial sampler table. A staged
backend continues to use it for ordered descriptor writes; a live backend that
successfully switches to mapped BAR buffers does not. Before this change both
the original staging allocation and the three mapped replacements remained
live for the whole game.

Only the startup handoff can retire staging. Its one-shot copies wait for
completion. The source buffers declare transfer-source usage; a transfer
dependency makes bootstrap writes visible before copying, and another covers
the copied destinations' device reads and subsequent mapped host writes.
The zeroed bootstrap buffer declares its fill's required transfer-destination
usage. Pending flat-view bytes already live in `PendingWrite`, not in the
staging allocation. They are applied to the three mapped replacements before
the descriptor context is reset and staging is destroyed.

The staged reader/writer ordering is unchanged (`VKB_SYNC=global`, non-live
replay, unavailable direct handoff). A failed sentinel setup does not prove
completion of its last read, so it retains staging. A staged backend also
releases it in Drop only after successful device idle. The change does not
qualify errors in the older handoff's other one-shot destination lifetimes,
Wine/WSI teardown, or unrelated device-wide lifetimes. No new runtime flag,
thread or write to disk was added.

The direct descriptor use still follows the descriptor-lifetime contract in
[vkback-live-cpu](vkback-live-cpu.md); only the bootstrap transfer source's
ownership changes, with no D3D12 shadow mechanism carried over.

## Phoenix evidence, 2026-12-01

Two completed 300 s native game diagnostics use `UMEM_MEMREPORT=1`, no
capture or pressure stop, and the same world90–180 analysis window. The
`49da04f` control reported one 192 MiB staging allocation on heap 0 in all 30
window rows. The candidate reported no staging owner in all 31 rows and kept
all three BAR allocations (472 MiB aggregate, heap 1) in every row. The stage
still exists during startup. The Vulkan callback bytes are floored to MiB;
this is one nominal 201,326,592-byte buffer request removed from steady state.

| D6 diagnostic | Stage on heap 0 | BAR on heap 1 | Pinned client resident median VRAM / GTT / combined, MiB |
| --- | ---: | ---: | ---: |
| A `20261201-092705` | 192 MiB / 1 | 472 MiB / 3 | 10,289.31 / 12,663.98 / 22,953.29 |
| B `20261201-093306` | absent | 472 MiB / 3 | 10,282.60 / 12,478.49 / 22,761.09 |

The single pair observed **−192.20 MiB combined median**, mostly GTT
(−185.49 MiB), over 90 valid same-client samples per arm. Physical placement
and unrelated BOs can move; this is not a guarantee of a fixed domain or
delta across workloads. Allocation and DRM residency overlap; do not add
them. The callback was on, so D6 timings are not FPS evidence.

A separate candidate game run, D6V `20261201-093834`, verified the mapped
Unix module and produced a normal-looking room image (character, window,
lighting, geometry and textures). No new handoff/fallback/overflow or
device-loss message was found, and private mixer cleanup passed. It is an
unrated room smoke, not a byte-identical image or later gameplay proof.

The actual shared-device initialization probe confirms candidate stage
presence at bootstrap and absence after direct and successful sentinel
handoffs, with all three mapped allocations present. `VKB_SYNC=global`
retains the stage and does not create the BAR replacements. This is branch
and init coverage, not an injected allocation failure or a rendered global
fallback test. The probe never creates a title sparse window and exits after
checked idle, not after a full renderer teardown.

In each probe mode VVL still reports 14 existing diagnostics (storage-buffer
descriptor limits and null descriptor address/range). None is new in the
candidate. Three `00118` source-usage errors disappear in direct/sentinel;
`00029` fill-destination usage disappears in all modes. No validation
messages were suppressed; this is **not** a validation-clean startup claim.

Independent review found no introduced blocker; 146 vkback tests passed with
3 ignored and 6 policy tests passed. Private evidence: `E/bin-descstage-final`,
`E/reports/descstage-direct-owner.json`, `E/descstage-init-{03,04}`, and
`E/reports/descstage-final-review.md`. `E` is the goal's private evidence root.

## Promoted baseline and completed quiet series

`ca387be` was pushed to `main`; the promoted `bin/current` is byte-identical
to the checked `E/bin-descstage-final` bundle. C2 was the quiet callback-off
check against `49da04f`, without captures and with no fresh shader work in
any of the four world90–180 windows. `rcpu` is the renderer thread's own CPU
clock, not the elapsed `renderer busy` field.

| C2 arm | Frames | Mean ms / FPS | p95 / p99 / max ms | Renderer on-CPU ms/frame |
| --- | ---: | ---: | ---: | ---: |
| A1 `49da04f` | 1781 | 50.5 / 19.79 | 68.9 / 81.1 / 101.2 | 35.96 |
| B1 `ca387be` | 1771 | 50.8 / 19.68 | 66.6 / 80.0 / 96.7 | 37.25 |
| B2 `ca387be` | 1782 | 50.5 / 19.81 | 67.6 / 78.6 / 92.7 | 36.16 |
| A2 `49da04f` | 1807 | 49.8 / 20.08 | 66.0 / 78.2 / 91.2 | 35.27 |

Neither FPS nor tails show a compelling win. B's on-CPU average is higher in
both matched pairs (0.89–1.29 ms), but the memory-only port has no ongoing
staging work on this path and the runs vary in scene work and host gauges.
This is an observed difference, not a causal CPU cost or proof of neutrality.
Keep the demonstrated allocation retirement; use `ca387be` as the control
for CPU work. Per-arm samples and tails: `E/reports/quiet-descstage-abba.*`;
trace CPU: `E/reports/C2-{first,second}-pair-cpu.json`.
