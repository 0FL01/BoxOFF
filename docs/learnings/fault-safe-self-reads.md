# Fault-safe self reads and private pipe capacity

## Current state

`vkback::selfread::Peeker` reads this process's own addresses through a private,
nonblocking pipe. The kernel copies the source fault-safely, including umem PFN
mappings that `process_vm_readv` rejects. A request is limited to 32 KiB; a
successful result means **all requested bytes** were read, not merely a prefix.

The pipe need not hold 32 KiB. Linux can give new pipes a smaller capacity at
the per-user pipe-page soft limit. The old single-write implementation returned
false for entirely valid 32 KiB ranges when an owned pipe was forced to 4/8 KiB.
Its ordinary partial-write drain was not the defect in that reproduction.

The reader now queries `F_GETPIPE_SZ` once at construction and copies through
capacity-sized chunks. It owns both descriptors before the query, so query
failure also closes both. Production never resizes or exposes those descriptors;
the cached positive capacity therefore stays valid. Positive partial writes
are drained before failure, also after preceding successful chunks. Interrupted
reads are retried. Output is usable only when the complete request succeeds.

This is **fault safety, not a content snapshot or a GPU ownership protocol**.
The caller still needs the appropriate producer completion and synchronization;
neither concurrent stores nor alias generations become atomic through this pipe.

## Phoenix evidence, 2026-12-01

- Old logic, own CPU buffer: valid 32 KiB succeeds at 65,536-byte capacity but
  fails at explicitly forced 8,192/4,096-byte capacity. No kernel parameter change.
- Actual default capacity at diagnosis was 65,536 bytes. An earlier integration
  check failed its valid-range assertion without recording capacity; its cause
  remains unproven. Do not report measured quota exhaustion for that process.
- Two focused regressions cover one-/two-page private pipes, request boundaries
  through 32 KiB, partial EFAULT after complete chunks, pipe emptiness and a
  different subsequent payload. The original unmapped-tail test is unchanged.
- Library: 146 passed, 3 ignored; policy: 6 passed. `strace` confirms 8/32-byte
  peeks still perform one write and one read, with no per-peek capacity query.
  Injected constructor-query EIO closes both descriptors.

Private evidence: `phoenix/reports/selfread-pipe.md`, `selfread-pipe-repro.py`,
`selfread-pipe-{repro,syscalls,query-failure}.txt` under the goal's evidence root.
This is a bounded correctness repair, not an FPS or residency-saving claim.
