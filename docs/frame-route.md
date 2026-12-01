# Frame route

The guest GPU stream is D3D12.X API calls with title-shaped addresses, not a decoded PM4 stream. Today `victory-gpu` records calls, the Unix bridge delivers them to vkback, and `greenfield/frame/src/backend.rs` defines the backend interface shared with replay. See [architecture](architecture.md) and [current capture/replay tools](tools.md).

The [original first-frame plan](https://github.com/0FL01/Boxon/blob/fbf8a5e5/docs/frame-route.md) compared legacy captures with a proposed native backend. Its paths, milestones and procedure are not current. Legacy host-D3D12 capture/replay is [historical](https://github.com/0FL01/Boxon/blob/fbf8a5e5/docs/replay.md).
