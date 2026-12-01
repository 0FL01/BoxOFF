# Historical isolated RADV coherence evidence

The legacy Boxon D3D12 path used the same Linux/Navi22 host. This component result motivated the isolated P0 patch; it does not prove a native descriptor-buffer benefit. See [current configuration](../../native-run.md) and [legacy round](../2026-11-29-linux-rdna2-bringup.md).

## P0 hardware result

One RX 6700 XT fixture compared otherwise matching stock/patched RADV 26.3.1. Preserving NIR memory-model classification on lowered accesses (AnyXboxX `4309c955`, PR #409) changed the cross-wave typed R16_UINT stale count **68,608→0 / 163,840** and raw-typed arm **67,584→0**. The storage-image case was zero both ways; full completion markers were checked. Stock 26.2.6 is a separate version, not this control. This qualified the tested legacy descriptor-heap coherence defect, not all image formats, lighting or FPS.

[Full original fixture and conditions at `fbf8a5e5`](https://github.com/0FL01/Boxon/blob/fbf8a5e5/docs/goals/linux-rdna2-bringup/mesa-baseline.md) · [isolation recipe](../../../tools/mesa/README.md).
