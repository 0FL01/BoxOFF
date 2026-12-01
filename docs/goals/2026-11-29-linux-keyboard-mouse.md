# Historical Linux/Proton input port (host D3D12)

This round qualified input configuration and isolated tests, not rendered-world control in its first smoke: both game attempts reached menu/loading and exited at the first 3D pipeline. The later [legacy bring-up](2026-11-29-linux-rdna2-bringup.md) reached the room.

The first port used a resolved virtual pad and a single idempotent window lifecycle path; context was manual rather than inferred from unverified title internals. Refer to [the original decision log at `fbf8a5e5`](https://github.com/0FL01/Boxon/blob/fbf8a5e5/docs/goals/2026-11-29-linux-keyboard-mouse.md) for prior source/fixture evidence. The separate native controls work is local WIP; see [native launch](../native-run.md#launch) and [input](../input.md).
