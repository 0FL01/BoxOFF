# Goal: Boxon native Vulkan — forward-only architecture cutover

Status: **native Vulkan built and presenting on Navi22; world qualification open**.
Directive: user chose a hard replacement, not a hybrid or compatibility project.
Target: Fedora/Linux, RX 6700 XT/Navi22 12 GB, Ryzen 7 5700X, 32 GiB RAM.

## Source and disposition

- VKtory [8a3cb80](https://github.com/vktory6/VKtory/commit/8a3cb80a510cbf5c05b75c741db83943dcff98b2), donor tree `f04730f8ec783b377fd84f04c6214ac0363d2bdb`. Exact 532-file source snapshot verified by path/mode/blob SHA before Boxon overlays.
- Previous Boxon [22aceb1](https://github.com/0FL01/Boxon/commit/22aceb1683504e8025146736b169a24731b4653b) is preserved in `legacy-d3d12`. The latest round ended with 6.81 vs 7.02 FPS and no title DEFAULT admission; no speedup was established.
- New architecture: `greenfield/umem`, `greenfield/vkback`, `greenfield/wine`. Remaining inherited D3D12 recording/reference pieces are not another production backend.
- Retain historical docs, CPU-validated R&D archives, isolated Mesa patch/build recipe and mixer route. Legacy input implementation, vkd3d-specific changes and old shadow placement were not automatically merged into vkback. See the [native keyboard/mouse port](../input.md#native-vulkan-controls).
- Donor history and authorship remain linked in the import commit and CREDITS. The GitHub import is an exact source snapshot, not a recreation of all donor commits.

## nc-lab evidence

Linux 6.12.113, Rust 1.95.0 (installed; donor pins 1.98.1), unchanged donor lockfiles. Actual native crate tests: umem 15/15, frame 10/10, vkback 144 passed, 3 ignored. Shaderc/glslc obtained in a temporary extracted Debian package root. Native `vkback-unix` release build also passed (1m25s, 13 inherited warnings); ELF x86-64 `libvkback_unix.so` SHA-256 `528f386c674af67dd8e2674fcdbf86664e33c45c488fbacd83a1f66e94aba3fa`. No real AMD GPU or game run; no PE/Proton build qualification.

[`tools/research/umem-lookup-probe.rs`](../../tools/research/umem-lookup-probe.rs) compares the actual donor radix source to a 64 KiB flat-index candidate, with radix fallback for mixed units. Eight million exact query comparisons, 16 paired timing rows, unchanged record checksums. See [raw lookup measurements](../learnings/boxon-cutover-lookup.md). Prototype uses stable mapping snapshots only, not live concurrent migration or production placement.

Clean remote checkout at `00600dd` verified 555 tracked files with `cargo xtask policy` (PASS after moving temporary build/download outputs outside the repository); Bash/sh syntax checks passed. No `crates/victory-gpu/src/shadow.rs` remains. No GPU execution, target-machine launcher or input behavior was tested. All owned nc-lab temporary roots (about 1.4 GiB) were removed after evidence was recorded.

## First local run

Use the new `tools/vktory.example.conf`, `tools/build-dxil-probe.sh`, `tools/build.sh`, and `tools/play.sh`; use a fresh native prefix/store/cache. Point at the user's own title and external BCPack table file. Existing Boxon binary, D3D12 shader cache and PSO book are not the new baseline. The donor's PE build currently requires its diagnostics feature. Preserve the private mixer-muted launch path for the game.

Run menu and room, check real Navi22 memory types, sparse alias support, descriptor sizes, actual graphics work, image, input, VRAM/GTT pressure, frame tails and CPU/GPU timelines. Verify Series X settings/scene and compare with the historical control only as far as rendering coverage permits. The donor enables RT and uses a different workload; a raw FPS ratio would not be a controlled comparison.

### Local checkpoint: first Navi22 presentation (2026-11-30)

- Full build at `27e21de` on Fedora 45 (kernel 7.2.15, Rust 1.98.1, cargo-xwin 0.24.2): the diagnostic PE executable, `libvkback_unix.so`, `vk-store`, `translate-dir`, `rect-gs`, and `dxil-probe` at the pinned `b540c8a2` all built. Proton PE smoke bound every title import with Series X selected. The initial source snapshot rejected `[controls]`; the input port restores it. Keep the native config, caches, and prefix separate from legacy Boxon.
- `proton-11.0-2e` lacks Wine's named Unix library loading class 1002 (`0xc0000003` at both PE clients), so it does not load `umem` or `vkback`. The local `experimental-11.0-20261112` works with the same binaries, via XWayland. Logs: `$VKTORY_DATA/runs/20261130-193852` (rejected ABI) and `20261130-193936` (native Vulkan).
- System RADV Mesa 26.2.6 exposed 11.98 GiB VRAM and a 15.63 GiB system heap, graphics + separate sparse queues, sparse buffer residency and alias support, and core Vulkan 1.2 BDA capture/replay. Sampled and storage image descriptors are 64 and 32 bytes, respectively; buffer, texel-buffer and sampler descriptors are 16. Live `umem` confirmed capture/replay with zero address bias.
- Cold first boot reached the interactive onboarding screens; `vk.log` reported Navi22, 1,915 shown of 1,980 presents at a 30 FPS / 33.3 ms median interval sample, and a game-window capture confirmed title UI output. These are **startup/UI** results, not world FPS or correctness qualification. The trace and assets remain local. Shader capability warnings were present; world rendering, input behavior and residency under world load remain open.
- The cutover launcher did not activate MangoHud. `tools/play.sh` now enables the installed implicit layer with the existing user config, unless overridden. The follow-up run `20261130-194352` confirmed 64-bit layer insertion and a visible HUD in the actual game window; the user config checksum was unchanged.
- Isolated stock and patched RADV 26.3.1 from `.artifacts/mesa` both initialize the same native vkback device on Navi22. The local profile selects patched for the next launch, with isolated driver caches and a system fallback. The P0 coherence fix was demonstrated with legacy `VK_EXT_descriptor_heap`, not native `VK_EXT_descriptor_buffer`; [native A/B guidance](../../tools/mesa/README.md#native-vulkan-vkback).
- Keyboard/mouse is ported to the native GameInput path. The previous game process was stopped before rebuilding and was not relaunched. The complete build and PE config check passed; core tests 13/13, Windows HLE under Proton 180 passed, 2 ignored with the NTFS-only hard-link test excluded after it failed on the non-NTFS prefix. The launcher smoke verified isolated RADV selection and a single `Enter 10` only after the third world draw report; actual capture and skip behavior in a game window remain to be checked.

## Research direction

The root problem is [heterogeneous memory residency and coherence](../memory-residency.md). Stable flat addresses do not by themselves solve placement. Start from actual live profiles and revise the plan: physical owner/version and all alias routes; CPU-demand-aware GPU-local residency including non-host-visible VRAM; a shared total title/image/staging budget; actual CPU and GPU writes and migration. Do not rebuild blanket eager shadows as replicas.

The other major leads are hardware BVH node testing (VIctory-xmem [90338ca](https://github.com/lobomfz/VIctory-xmem/commit/90338ca28ed1c6b932c54c2130f5164d80c61fba)), native shader lowering, persistent descriptor resolution and sparse bind scheduling. Use the donor's measured roadmap as hypotheses, not fixed rails. Choose the dominant bottleneck after the local baseline. Work toward sustained 10–15, 20–30 and 30+ rendered FPS in equivalent demanding scenes, not a synthetic result or a peak.

The original source cutover claimed no game, GPU, full Windows build, or new FPS result; the local checkpoint above is separate evidence.
