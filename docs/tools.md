# Debugging tools catalog

See [native configure, build, launch, capture and measurement](native-run.md) for the run procedure.
In commands below, `run` is the printed absolute run folder and `tools/play.sh` sets the capture base
to `$run/shot`. Use a separate diagnostic run for probes that stall or change frame timing. The donor
catalog, including descriptions of its scratch procedures, is at `git show fbf8a5e5:docs/tools.md`.

## Picture: which draw is wrong, and why

### F9 mark while playing (hotkey.rs, f9cap)

Press **F9** in the focused title window, or `printf 'F9\n' >> "$run/keys.txt"`. `grep -a '^vkback mark' "$run/vk.log"`
shows mark time, title present number and screenshot status. The mark writes `shot-markN.png` for the
shown frame; a missed readback is logged. A desktop-wide F9 binding can intercept the physical key.

### Screenshots: `<VKB_LIVE_SHOT>.req` / `.src` (present/shot.rs, fastshot 2026-11-29)

`printf '3\n' > "$run/shot.req"` requests three shown frames as `shot-K.ppm` (empty means one).
`touch "$run/shot.src"` dumps the raw title present source before window scaling (`shot-K.src.bin` and
`.src.txt`). Wait for the request to clear and check `grep -a '^vkback shot' "$run/vk.log"` for skips/drops
before treating a burst as consecutive. Ordinary screenshots use asynchronous readback and file writes;
the raw source path allocates a separate buffer.

### RenderDoc frame capture (F9 while playing)

Use the [capture procedure](native-run.md#capture) for full Vulkan frame state. The layer disables the
vkback pipeline cache for that run. World captures are expensive to write and replay; a donor world
capture exceeded the replay machine's practical 31 GiB RAM limit.

### Pixel history of one frame (pixprobe)

Write normalized screen coordinates `x y [win]` (one point per line) to `$run/shot.probe`, for example
`printf '0.5 0.5\n' > "$run/shot.probe"`. Read appended results in `shot.probe.txt`: draw/dispatch,
pipeline shaders, changed texels and NaN/Inf counts. The serialized probe in `greenfield/vkback/src/pixprobe.rs`
can freeze a busy world frame for minutes. Only changes are logged.

### Every value of one pixel shader in one frame (VKB_VALDUMP)

Start with `EXTRA_ENV="VKB_VALDUMP=$prefix" tools/play.sh` (`prefix` is the pixel-shader hash prefix;
optional suffix `:WxH`),
then request a pixel probe. The square is centered on the first point; if no invocation arrives it can
re-arm at the shader's largest output. Read `shot.valdump.bin` and the matching `valdump-*.spv/.slots`
with `python3 greenfield/tools/valdump.py "$run" [--px X,Y] [--trace ID]` (NumPy and `spirv-dis`).
The probe instruments one fragment shader for 32-bit scalar results: helper lanes have
no records, a loop slot holds its last iteration, and every frame using the patched shader is slower.

### Rule-32 errors and strict mode (VKB_STRICT)

`grep -aE 'ERROR rule32|ERROR invariant|rule-32 errors this window' "$run/vk.log"` finds invalid title
input and runtime invariants. Also check PE `log.txt`. Use `EXTRA_ENV=VKB_STRICT=1 tools/play.sh` to
abort on the first strict error with its context and stack. Normal runs limit detailed lines per kind.
The reporters live in `greenfield/umem/src/loud.rs`, `greenfield/vkback/src/notes.rs` and
`crates/victory-hle/src/loud.rs`.

### Indirect-argument read-early check (VKB_CLAMP_VERIFY=1)

`EXTRA_ENV=VKB_CLAMP_VERIFY=1 tools/play.sh` compares at-risk indirect arguments with the earlier
epoch clamp read. Search `vk.log` for `arguments changed` (reason 64) and the sync counters. It adds
command-buffer/barrier/dispatch work at each checked op; the normal clamp report is already logged
without the switch (`sync.rs`, `clampreport.rs`, `shaders/clamp.comp`).

## Memory and streaming

### Low-overhead process/DRM/pressure telemetry (Phoenix)

Use the [pinned-client procedure](../tools/research/phoenix-memory/README.md#discovery-then-pinned-client-collection)
to discover the actual Linux DRM-owner PID, then sample RSS/swap, DRM requested/resident memory,
AMD device VRAM/GTT and host PSI. At 1 Hz with PSS off, one quiet measured run had **2.09 ms median /
6.26 ms max** collection wall time. This measures observer cost, not frame impact. Rediscover after
each process/boot; pinned collection does not discover newly opened DRM clients. Keep unknown fields,
read brackets and overlap between process, client and device counters visible.

### Memory timeline: what a hole is (UMEM_TIMELINE, memoutside)

`EXTRA_ENV=UMEM_TIMELINE=1 tools/play.sh` classifies unmapped reads as never mapped, after unmap,
racing a replacement or other tracked reasons. Read `umem timeline:` and `memory timeline` in `vk.log`,
and `title memory outside umem` in `log.txt`. The timeline keeps per-64 KiB-page history and adds
locking to map/unmap and hole reads. A class identifies when a hole arose, not who caused it.

### DirectStorage stage log (VICTORY_DSTORAGE_LOG)

Export `VICTORY_DSTORAGE_LOG` as an absolute Wine path before `tools/play.sh`. The HLE writer
(`crates/victory-hle/src/modules/dstorage/stream_log.rs`) records request queue wait, read, decode,
copy and notification times plus periodic scheduler state. This is diagnostic I/O.

The standard logs also include `texture life:` / `memory:` in `vk.log`, and save calls and
`XMemAllocDefault: memory type seen` in PE `log.txt`.

## Translator and fork review

### Console ISA vs translated SPIR-V (isa-disasm)

`cargo build --release --manifest-path greenfield/tools/isa-disasm/Cargo.toml` builds the console
disassembler. Run `greenfield/tools/isa-disasm/target/release/isa-disasm --words <container.bin>` on a
local shader container. It shows the ISA before driver export patches. For a translated shader,
run `dxil-probe <shader.dxil> <out.spv> --push-base <base> --user-dwords <n>` (`base` is 32 for pixel,
0 otherwise; use `user_dwords` from the matching translation metadata) and `spirv-dis --raw-id <out.spv>`.
No title run needed.

### Whole-store DXIL diff between two translator builds (uprev/xl/ab.sh) — standard pre-run check for translator changes

The donor wrapper is historical. With a private corpus named `<stage>-<hash>.bin`, run each build's
`translate-dir <corpus-dir> <fresh-output-dir>` under the same translation settings (`RAYON_NUM_THREADS=6`,
`VICTORY_SHADER_LOOP_LIMIT=4096` match the normal tools). Compare `failures.tsv` and per-stage DXIL/metadata
against baseline. Disassemble representative changed shaders and verify the intended semantic change.
This consumes CPU and disk; it does not dispatch shaders or replace a runtime picture check.

### Windows-only tests under Proton

The committed [`tools/proton-run.sh`](../tools/proton-run.sh) can be Cargo's runner for PE tests:

```bash
export CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUNNER="$PWD/tools/proton-run.sh"
cargo xwin test -p victory-hle --lib --features diagnostics --target x86_64-pc-windows-msvc
cargo xwin test -p victory-shader --lib --target x86_64-pc-windows-msvc
```

Linux-only tests omit the Windows wave64/VALU/waterfall cases. Hardware portions of these inherited
shader tests require a D3D12 device; a skip establishes no hardware result. The HLE NTFS hard-link test
is filesystem-dependent.

## Standalone Vulkan tools (greenfield/tools)

Build optional binaries from the `greenfield/vkback` crate; the sources are in
[`greenfield/vkback/src/bin`](../greenfield/vkback/src/bin).

- `vk-replay <capture> --containers DIR --present N`: replay a recorded present with its shader
  containers. `VKB_DRY=1` stops after collecting the present and preparing its shaders.
- `vk-texdiff <capture> [--presents N] [--dump DIR]`: compare replay texture contents.
- `vk-scopetest [log2-leaves] [rounds]`: on-card memory-scope probe; run separately from a title session.
- `vk-restore-test <capture> <hex-address> <bytes>`: time restoring one recorded memory range.
- `vk-store stat [--check]`: inspect the `VKB_SHADER_STORE` database (entries and optional checks).
  See [native setup](native-run.md#configure-and-build) for the standard store and warm-up.

## Performance

### Frame flight recorder: every frame of a run, the slow ones explained (frec + frames.py, boat30, boat30-2)

Use the [measurement procedure](native-run.md#measure) for `VKB_LAT` and
`python3 -I greenfield/tools/frec/frames.py <trace-dir> [from_s to_s] [--no-perf]`. It ranks long
renderer-present intervals using title waits, renderer self-time, GPU and shader-work counters;
its cause classes are heuristics. The display-side `qpresent` series is separate. The bundled
`schedsamp.py` and `perfrun.sh` assume the donor's per-run `victory.exe` layout and are not drop-in
samplers for `tools/play.sh`.

To dig into a slow window, use `VKB_FREC_ARM=from_s,to_s[,min_ms]` with `VKB_LAT`. The arming clock
is seconds after the first renderer present; profiled frames have `prof=1` and are serialized even
when the report is filtered out by `min_ms`. Treat those times as diagnostic.

### GPU time per op, attributed by the title's shader names (gpuprof + attr.py)

`touch "$run/shot.gpuprof"` records one frame; read `gpuprof op/pipe/passdesc` in `vk.log`. Use
`python3 greenfield/tools/gpuprof/attr.py "$run" --names /absolute/path/names.tsv` to group by shader
family. The bundled `names.py` reads the donor's default store path, not `VKB_SHADER_STORE`.
The profiling marks serialize work: times are upper bounds useful for attribution, not FPS evidence.

- With `EXTRA_ENV=VKB_STATS=p1` and `VKB_LIGHTING` unset, a one-shot profile adds invocation counts
  for selected indirect probe dispatches. Scratch arguments are read after the frame; a nonzero
  count alone does not establish valid probe output.
- With `EXTRA_ENV=VKB_LIGHTING=probe`, read completed `lighting Resolve contract GPU sample` rows in
  `vk.log` for read-only lighting operand/selector observations; this does not change title output.

### Translation cost ranking (vk-xlcost + rank.py)

Run `vk-xlcost <translate-dir-output> <output-dir>/host.tsv --probe <absolute-dxil-probe>` to compile
the translated compute corpus with RADV. The explicit `--probe` avoids the donor path. Run
[`rank.py`](../greenfield/tools/xlcost/rank.py) on the output directory with `ALL` set to the input
container directory, `--names` and `--runs` set to your files and profile runs, to join host ISA
counts with console and GPU timings. Static counts are leads, not measured frame gains.

### Phoenix 2026-12-01 context-pack tools

The [performance cycle](learnings/phoenix-performance-2026-12-01.md) has a separate reproducibility pack under `/home/stfu/.cache/opencode-tmp/opencode/boxon-long-horizon-20261201` on Phoenix. Its `tools/renderer_cpu_compare.py` cross-checks the existing recorder against pinned scheduler CPU; `tools/shown-window.py` audits fully enclosed shown-counter intervals; `tools/quiet_memory_compare.py` keeps process, client and device memory scopes distinct. Read the pack's `READ-ME-FIRST.md` and `FINAL-STATE.json` before using its exact-path wrappers.

The private `P2d` count-only SO and `reports/private/p2d` replay tools classify Resolved/Exit/accepted-job routes. It is a diagnostic bundle, not a production switch; its counts do not measure physical stores or CPU cycles. Synthetic P1/P3 and private hardware-BVH fixtures are separately bounded and must not run alongside a quiet title interval. Keep private driver ABI limitations and the legal finite sparse-window gate explicit.
