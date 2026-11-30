# Phoenix memory telemetry

Read-only, standard-library Python 3 tools for an **explicit Linux DRM-owner
PID**, independent of the launcher and renderer. Use `sample_light.py`, not the
historical scan-all sampler's CLI. No service, threads, GPU ioctls, kernel writes,
process memory, command-line or environment capture. Output files refuse overwrite.
The collector reads proc/sysfs metadata; it does not require game/SDK assets.

## Discovery, then pinned-client collection

From the repository root, replace PID with the verified native renderer process
(not Wine launcher, wineserver or a shell). Discover outside a timing window.
All outputs below are absolute paths outside Git:

```bash
T="$PWD/tools/research/phoenix-memory"
export TMPDIR="$HOME/.cache/opencode-tmp/opencode"
OUT="$TMPDIR/phoenix-memory-$(date +%Y%m%d-%H%M%S)"
mkdir "$OUT"
PID=12345 # replace with the verified Linux DRM-owner PID
python3 -I -B "$T/sample_light.py" --pid "$PID" --pss-interval 0 \
  --samples 1 --out "$OUT/discovery.jsonl"
python3 -I -B "$T/sample_light.py" --pid "$PID" --interval 1 --pss-interval 0 \
  --drm-manifest "$OUT/discovery.jsonl" --duration 300 --out "$OUT/telemetry.jsonl"
```

The first command scans FD metadata once. The second reads only one pinned FD
per discovered client, plus status/stat, meminfo/PSI and AMD sysfs at 1 Hz. It
checks PID start ticks and each `(device, client-id, driver)` before retaining
process/client data. Missing/reused FDs become unavailable, not another client.
**Use a fresh discovery for every process and boot**; a manifest is not a durable
PID identity. The current manifest loader does not enforce boot identity itself.
It consumes the first sample, which must be `ok` with identified clients.

Pinned collection intentionally does **not discover newly opened clients**.
Check client-set stability with separate full discovery before/after the rated
window; device recreation or incomplete discovery limits coverage. Client identity
via a sysfs fallback may not be recoverable in pinned reads; a mismatch is an
explicit failure, not a silently reidentified client. Read `errors`, nulls,
`process_state`, `component_costs`, collection brackets and missed intervals.
Collection is sequential, not an atomic snapshot; missed intervals are not
followed by a burst of catch-up samples.

PSS is disabled by default: unsampled `smaps_rollup_bytes` is **null**, never
forward-filled. For a separate diagnostic pass, `--pss-interval 30` reads PSS at
startup, then at least 30 s after its previous read finishes. A large-VMA PSS walk
may perturb VM locks and tails even at that lower cadence; do not call it free.

## Counter interpretation and measured observer cost

- `/proc kB` means 1024 bytes. Missing/unknown values stay null; a real zero stays
  zero. PID data are discarded on reuse/change; unavailable reads retain errors.
- PSS, status RSS and GPU backing are different views, not additive quantities.
  AMD sysfs is whole-device; visible VRAM is a subset of VRAM. PSI is whole-host.
- DRM requested and resident remain separate. AMD `drm-memory-*` aliases resident,
  not requested. Deduplication keeps the first **whole** snapshot per device/client,
  flags differing duplicates and leaves unidentified FDs unaggregated. Different
  clients can share BOs; do not sum them blindly. Raw engine counters are not frame
  GPU times or automatically percentages. Units/source keys remain available.
- Phoenix quiet `A1-sparse` (2026-11-30/12-01), 299 pinned/no-PSS observations:
  collection wall median **2.087641 ms**, maximum **6.259722 ms**, no invalid process
  samples or missed intervals. Source telemetry SHA-256:
  `dd7bff6cd2ad4f3d7ad6c63267330b3064a87d4eaeb96b5de49eefa96e84eedb`.
  Earlier diagnostic run `20261130-233715`, full-FD + smaps at 1 Hz: median about
  **278 ms**. These are observer collection costs in different runs, **not an
  FPS speedup or a measured title-thread stall**. Check cost on each workload;
  one run does not replace sampler-on/off A/A overhead qualification.

## Provenance and fixture tests

Ported from the local `boxon-memory-rnd-27e21de-2026-11-30.tar.gz` research and
its Phoenix follow-up. Archive SHA-256:
`28a342532544732bf89d59029b86090bad28f6493b30013dc7fa43c247f34be8`.
`phoenix_sample.py` is the **byte-identical A13 core**, SHA-256
`16d202bbf2524aebd0853ef2987982f0b2121e3dac022c42d078683538805e8e`.
Its historical `SOURCE_REFERENCE` and A13 report-path docstring are preserved;
they do not verify the current checkout. This README supplies local interpretation.
`sample_light.py` differs from the measured Phoenix collector
`39a4d8910706d75f9ccd31f0807f508add87e8baaa8acd790ee26cc25fc583bb`
only in its docstring and loading that core from its sibling path. Metadata records
the actual local collector/core hashes. No external cache or LAB import is needed.

The existing **7 light-collector tests** are unchanged. The existing **9 A13
tests** retain all fixtures/assertions; only module lookup changed. That suite
also tests summary coverage and frec *input availability*: their unchanged small
dependencies live under `test_support/` solely to keep these fixtures runnable.
They are not the collector's runtime dependencies or a new frame-time reader.
`native_frames.py` was **not** ported; use the standard frec reader for frame times.

```bash
export TMPDIR="$HOME/.cache/opencode-tmp/opencode"
nice -n 19 ionice -c3 python3 -I -B tools/research/phoenix-memory/test_sample_light.py
nice -n 19 ionice -c3 python3 -I -B tools/research/phoenix-memory/test_phoenix_tools.py
```

Tests are CPU-only, synthetic proc/sysfs/JSONL fixtures. Temporary directories
honor TMPDIR and are removed automatically. They do not read the current game,
launch anything, build crates or establish GPU/performance correctness.
