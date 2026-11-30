# Isolated Mesa/RADV baseline

[Goal index](../2026-11-29-linux-rdna2-bringup.md) · [Contract](contract.md)

## R23

**Status: in_progress.**
- Source: dedicated Mesa RECON; user requests builds/artifacts in `.artifacts/`,
  patched Mesa as local baseline, no system installation and correctness before FPS.
- Acceptance: confirm VKD3D descriptor backend; matching stock/patched builds,
  isolated caches/driver selection, existing GPU checks and cross-wave image/
  texel-buffer reproduction; retain RAW_TYPED_LOADS absent contrary evidence.
  Adopt the validated patched baseline, retain controls, document hardware/
  performance limits; investigate lazy-L2 separately and compare future DMA-BUF
  semantics without importing the stack.
- Primary evidence: `.artifacts/mesa` source/build/SHA manifests, synthetic tests,
  matching preparation and bounded gameplay observations.
- Verified portion: baseline build, hardware coherence fix, adoption and basic
  gameplay control. **Playable FPS/hardware performance gain remain unproven**;
  the [first gameplay RGP](gpu-profiling.md#quality-verdict) has SQTT data loss.

## Driver selection and provenance

Both builds use Mesa26.3.1 with identical Release/RADV-only/x11/no-LLVM/OpenGL
options and `-j4`. Only prefix and P0 patch/version marker differ. This provides
P1's stock26.3.1 control without conflating the P0 patch with a version change.
Historical system26.2.6 is a separate control and remains unchanged.

- Build script: [tools/mesa/build-radv.sh](../../../tools/mesa/build-radv.sh).
  [Build/reproduction instructions](../../../tools/mesa/README.md).
- Archive SHA256:
  `4e4e438eac7b840a9383988cbb7c08dad8041da544b9319fc26d319fa7348961`.
- P0 patch: byte-for-byte AnyXboxX
  `4309c955035f632239b30ceaa66a2a2d064bcd77`, PR409,
  `nir-lower-memory-model-image-intrinsics.patch`. It preserves memory-model
  read/write classification for lowered image/bindless/image-heap intrinsics.
- Output: `.artifacts/mesa/26.3.1/{stock,patched}/{source,build,install}` plus
  `completed.txt`, `inputs-and-driver.sha256`, build-options JSON and logs.
  Dependencies were staged locally; no root/package/system-driver install ran.
- Both load on NAVI22 and advertise VK_EXT_descriptor_heap. Actual pinned VKD3D
  logs confirm **descriptor_heap enabled (64/16 size)**.
- Pinned VKD3D forces legacy coherent-image memory model before26.3.1
  (device_workarounds.c:879–884). That fallback is removed equally in this pair;
  old26.2.6-versus-new26.3.1 observations alone cannot isolate P0.

Ignored `.env.boxon-input` selects **26.3.1-boxon-nir-image-mm** process-locally via
VK_DRIVER_FILES/VK_ICD_FILENAMES. `.env.boxon-mesa` selects stock/patched controls;
`.env.boxon-input.system-radv` retains the old profile. Explicitly unset inherited
driver-selection variables for a system control. Prefix, saves, MangoHud, input,
RAW_TYPED_LOADS1/PUBLISH_SAFE1/marks1/sweep0/default placement remain unchanged.
The marks-off arm now points to a new **unprepared** PSO namespace; old caches stay.
Other retained local settings: alpha4/history0.5/skin-fill0, relay0 and guarded
VICTORY_NO_WATCHDOG1 (suppresses the intentional fault, not a deadlock correction).

## P0 hardware result

`coherence-sentinel-results.json` is the final reproduction:1024 threads,
16 wave64 waves, odd9-wave reader distance,8 rounds ×20 dispatches per case.
Every lane must write a nonzero eight-round completion marker; buffer lengths,
markers and stale-count bounds are checked. Missing hardware fails, not skips.

| Same test executable / RX6700XT | Stock stale /163840 | Patched stale /163840 |
|---|---:|---:|
| Typed R16_UINT texel-buffer | 68608 | **0** |
| Same program, RAW_TYPED_LOADS enabled | 67584 | **0** |
| Storage-image cross-wave case | 0 | **0** |

Stock exits101 with exactly the two texel-buffer failures; patched passes3/3.
Existing bindless1/1 and d16 typed/raw2/2 pass on both. Native shader suite273
passed/6 ignored; Windows shader test cross-build passes. Synthetic WRITE_MARKS0
is only the existing test binding ABI. Initial pre-sentinel counts69632/70656
were superseded; scheduling-dependent counts are not FPS measurements.
This does not prove every image format or in-game mouth deformation fixed.

## Preparation

Fresh external Boxon, Mesa and VKD3D roots preserve old namespaces. Only declarative
used-pipelines.bin was copied; no opaque shader/driver/PSO cache was transferred.

| Patched profile | Recipes matched | Built / loaded | DXIL hits / misses |
|---|---:|---:|---:|
| Ordinary first warm | 2877 | 2554 /288 | 0 /3096 |
| RGP warm | 2877 | 0 /2842 | 3096 /0 |
| New-process RGP repeat | 2877 | 0 /2842 | 3096 /0 |

All have0 missing shaders and35 known unsupported recipes. Repeat backend feedback:
4193 cached SPIR-V stage loads,2544 identifier successes/10 compile-required
fallbacks;2554 durations sum822.19 ms, median0.271/max1.681 ms. This is reuse of
recorded work, not all future pipelines, zero backend compilation or elapsed warm
time. [RGP cache-policy distinctions](gpu-profiling.md#cache-policy-and-repeat-process-reuse).

Archived `79c35db` gameplay executable/PDB/SHA remains fixed. R23 added synthetic
test source, not a rebuilt runtime. Shader fingerprinting includes test files:
any newly built runtime needs fresh matching translation/preparation rather than
silently using the archived binary's `d31e24d39693c6e1` namespace.
Its verified target is lanes32–64,2,294,784 views,2,048 samplers,native16=true.

## P2 and P3: no transfer

- **Lazy-L2:** actual Navi22 has12 TCC blocks,8 RB and tcc_rb_non_coherent=1.
  The first two xmem `cd811c1b5ce8` Mesa diff sections require GFX9 or GFX10+
  with `!tcc_rb_non_coherent`; that guard is false here. Import is a no-op on this
  card. Do not remove the guard to manufacture an experiment. No lazy-L2 option
  is enabled; indirect/queue/secondary-buffer/readback correctness and writeback
  benefit are not established by a dormant path.
- **Future DMA-BUF:** anoyarou/rx9070xt-wine pinned at
  `8ca47229ef9aad7f1d333f7c5dffff3a2a8ff785`, after LeanWasTaken/VIctory-bc250,
  couples sealable memfds, Wine host DMA-BUF extension enablement/udmabuf section
  import and VKD3D OpenExistingHeapFromFileMapping section import. Existing section
  backing/size/seal/lifetime semantics require joint validation; a /dev/udmabuf
  node alone proves nothing. Boxon port_placed maps a new L0 allocation over a
  reservation; xmem's custom RADV alias pNext/GPU mirror arena is a third ABI.
  Neither is equivalent to importing an existing arbitrary section. No Wine,
  VKD3D, shim, placed-memory or whole xmem transfer was made for P0.
