# Native invalidation after synchronous file reads

## Current state

Before a host file read, `kernel_writing` opens guard blocks for the full
request and prevents the renderer from rearming those blocks during the host
call. The native renderer can consume the opening notification before the file
bytes arrive. If the wrapper then only drops exclusion, a copied texture can
keep the earlier contents and opened tail blocks can miss their rearm request.

The non-overlapped `ReadFile` and synchronous `fread` wrappers now drop
`KernelWrite` before notifying `title_memory_written(at, requested_len, false)`.
That is a conservative **invalidation**, not a record of what bytes the host
actually produced. Short reads and EOF still need the opened request tail
rearmed; the `fread` item count also does not include a partially written last
item. The host writes `ReadFile`'s output count; the wrapper does not dereference
it or modify it. Both calls preserve actual host status/return values and
`LastError`; `fread` also restores errno and `_doserrno` from the exact CRT
library used for the read.

The native route uses the existing `WRITTEN` event and `TexWatch::written`
invalidation. It does not change guards for GPU-authoritative textures, page-
destination behavior in DirectStorage, or the renderer's copy policies.
This corresponds to upstream VIctory `c75fdba`'s post-write tracking boundary;
native uses request-range `WRITTEN` rather than porting its shadow copies.

The patch is not a completion protocol for overlapped I/O. It does not hold a
physical-owner lease, report content generations, or prove visibility after
pending IOCP, cancellation, remap/PFN reuse, or media-decode completion. It
does not inject an invalidation on a pending return.

## Phoenix verification, 2026-12-01

The root Windows PE unit test built with pinned Rust/Cargo xwin and ran under
experimental Proton/Wine 11.0 in a private prefix (no `/dev/dri` or title).
File-module tests: **8/8**. The regression invokes the real host entry points,
including a 128 KiB request reading 10 bytes, EOF, invalid handle and partial
`fread` item. At the final-notice seam it verifies request extent, returned
data and unchanged tail; intentional error-state clobbering checks that the
wrapper restores host status. Source review traces the real notifier through
the native bridge. The host test does not execute concurrent native guard
rearming or prove rendered-content equivalence.

Private evidence: `E/io-sync-root-v3/`, `E/reports/io-sync-merged-review.md`.
The earlier isolated v2 build is separate; its evidence is not substituted for
the final v3 root test.
