# Native idle and the sparse queue

## Current state

On the shared device, `vkDeviceWaitIdle` must externally synchronize **all**
queues, not just graphics. The native sparse sender can be in
`vkQueueBindSparse` while the renderer waits on the device. Validation
reproduced `UNASSIGNED-Threading-MultipleThreads-Write` naming a `VkQueue` at
`vkDeviceWaitIdle` in the previous sender regression run.

`Dev::wait_idle` takes the graphics lock, then `Memory::device_wait_idle`
takes the sparse sending lock. This matches the graphics submission's lock
order; no umem allocator state is held across the wait. Prepared sparse
batches depend on **submitted** graphics serials, not future reserved serials.
The wait covers submitted device work; it neither publishes nor flushes the
CPU-side sparse outbox. Both memory retirement guards are unchanged.

Presenter recreation/drop settles its queued presentation callbacks **before**
either queue lock; Presenter also retains the shared `Arc<Memory>` through its
Drop body. Backend Drop flushes held work and drains the submission worker
before it takes the locks. The test harness calls the same umem idle seam.

This does not make reader-semaphore destruction safe by itself. A sparse
batch already prepared on the CPU can still name the old semaphore after a
null store, the reaper can concurrently query it, and the Wine fence watcher
is a separate host borrower. The detach protocol also has to close old
producers and retire their cutoffs before resetting the reader watermarks.

## Phoenix qualification, 2026-12-01

- Previous lifecycle build reproduced the VVL threading diagnostic in
  `bind_wait_covers_flushes_with_the_sender_thread`. The idle fix passed the
  targeted test three times in isolation and three times after merge, using
  VVL 1.4.350 and the selected patched Navi22 RADV. No threading diagnostics,
  validation errors or warnings in those targeted repeats. Known harness
  high-address rule-32 messages remain visible; this does not certify every
  sparse test, the native window size, or the image/buffer transport.
- umem CPU: 22 passed. vkback CPU with the separately committed self-read
  repair: 146 passed, 3 ignored; project policy 6 passed. Independent review
  confirmed shared lock order and callback sequencing.
- In D2 (`20261201-014120`), the verified candidate module rendered intro
  and room scenes. Changing only the X11 child geometry did not prove the
  parent-configure recreation branch; the diagnostic restored it manually.
- D3 (`20261201-014825`) changed the actual game parent through KWin. The
  exact requested 1280×672 was not attained (helper exit 1), but the native
  renderer explicitly logged swapchain recreation at 1833×1002 and again
  at restored 1920×1008. Game-window frames before and after were visually
  checked and presentation continued. Launcher exit 124 is the bounded
  timeout, not a graceful renderer shutdown test. Private mixer cleanup
  passed. The run is not an FPS comparison.

Private evidence: `E/reports/idle-merged-review.md`,
`E/idle-merged-validation-audit.json`, `E/quiet/{D2-idle,D3-parent-resize}`,
and the native run directories. The two X11 resize probes are diagnostic
only; the runtime does not use either helper.
