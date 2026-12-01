# Isolated RADV correctness baseline

`bash tools/mesa/build-radv.sh stock` and then `patched` build RADV only into
ignored `.artifacts/mesa/26.3.1/{stock,patched}`. Nothing is installed system-wide
or activated automatically. `BOXON_MESA_WORK` can relocate the workspace;
`BOXON_MESA_JOBS` defaults to 4. Logs should be redirected into `.artifacts`.

Both arms use the same verified Mesa 26.3.1 archive/build options. This provides
the requested 26.3.1 stock control without confounding the P0 patch with a version
change between the two built arms. The system 26.2.6 RGP control is separate.
Build dependencies must already be available (including Python Mako/PyYAML);
local dependency prefixes can be supplied through PATH/PKG_CONFIG_PATH. The script
does not run package-manager installs, root commands or driver setup services.

## Provenance

- Memory-model patch: **byte-for-byte** from LooperSalty/AnyXboxX
  `4309c955035f632239b30ceaa66a2a2d064bcd77`,
  `tools/linux/mesa/nir-lower-memory-model-image-intrinsics.patch.txt` (PR409).
  It extends `nir_lower_memory_model`'s read/write classification to already
  lowered image, bindless-image and image-heap intrinsics. It does not implement
  lazy L2 writeback, placement/aliasing, xmem or runtime presets.
- RADV-only build flags: that revision's `build-radv.sh` and weaselrock/
  Victory-RDNA3-LINUX `scripts/linux/build-radv.sh` (26.3.1 archive checksum).
- Mesa source: `https://archive.mesa3d.org/mesa-26.3.1.tar.xz`, SHA256
  `4e4e438eac7b840a9383988cbb7c08dad8041da544b9319fc26d319fa7348961`.

Select a built driver only for an explicitly prepared process with
`VK_DRIVER_FILES` pointing at its `icd-path`. Use distinct Mesa and VKD3D caches
for stock/patched arms; never copy opaque cache blobs between them. Keep Boxon
translation settings, prefix, input/recording and RAW_TYPED_LOADS unchanged for
game comparisons. A successful build is not a correctness or performance result;
see the [baseline evidence](../../docs/goals/linux-rdna2-bringup/mesa-baseline.md)
and [goal index](../../docs/goals/2026-11-29-linux-rdna2-bringup.md) for current status.

## Legacy D3D12 coherence reproduction

Cross-build the existing shader test target (no game/runtime rebuild needed):

```sh
cargo xwin test --release --target x86_64-pc-windows-msvc \
    -p victory-shader --lib --no-run
```

Run the reported test executable through the existing prepared Proton/prefix,
filter `emit::coherence_tests:: --nocapture --test-threads=1`, once per driver.
Set `VICTORY_WRITE_MARKS=0` for the synthetic test binding ABI, and separate
`MESA_SHADER_CACHE_DIR`/`VKD3D_SHADER_CACHE_PATH` per arm. Keep RGP and shader-dump
variables unset. The tests select typed/raw lowering independently of the caller's
RAW_TYPED_LOADS default and require real hardware/per-lane completion markers.
Stock26.3.1 is expected to fail the reproduced texel-buffer checks on NAVI22;
do not suppress these failures or report the small existing d16 test as equivalent
coverage. Current [measured results and limitations](../../docs/goals/linux-rdna2-bringup/mesa-baseline.md#p0-hardware-result)
are separate from the historical Linux evidence log.
## Native Vulkan (`vkback`)

Use the same isolated ICDs, but do not source the legacy `.env.boxon-mesa`: it also
selects the old Proton, prefix and D3D12 caches. The first native run used system
RADV 26.2.6 as a control. `tools/play.sh` accepts `BOXON_MESA_ARM=patched` (the
target machine's local default), `stock`, or `system`. It selects the manifest
from the arm's `icd-path` and keeps `MESA_SHADER_CACHE_DIR` and `XDG_CACHE_HOME`
separate; leave the option unset to keep your normal Vulkan loader setup. Use
the same native build, Proton, profile and translated shader store for a comparison.

Both isolated ICDs were verified on Navi22 with `vulkaninfo` and the native
`libvkback_unix.so` device initialization (`OP_INIT`, including BDA capture/replay).
This is not evidence of a native rendering improvement. The legacy result is for
`VK_EXT_descriptor_heap`, where RADV lowers image references before
`nir_lower_memory_model`. `vkback` uses `VK_EXT_descriptor_buffer`, whose regular
descriptor lowering in this Mesa version runs after that pass. A native
stock/patched test must exercise the relevant coherent texel accesses before
calling the patch necessary or crediting it with an FPS change.
