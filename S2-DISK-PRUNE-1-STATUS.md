# S2-DISK-PRUNE-1 — cargo target prune

Started: 2026-12-05 06:01 JST
Completed: 2026-12-05 (same session)
Scope: delete ONLY cargo target dirs of completed+verified step-2 worktrees.
Worktrees, git state and source untouched — only build output deleted.

## Free space BEFORE
- A: 109,062,479,872 bytes = 101.572 GiB free
- C: 34,777,473,024 bytes = 32.389 GiB free

## Per-directory results
| Directory | Size before (bytes) | Size (GiB) | Files | Result |
|---|---|---|---|---|
| A:\tmp\s2t-w08 | 258,364,693 | 0.241 | 1,223 | DELETED, verified gone |
| A:\tmp\s2t-w13 | 136,358,633 | 0.127 | 462 | DELETED, verified gone |
| A:\tmp\s2t-w16 | 143,223,707 | 0.133 | 555 | DELETED, verified gone |
| A:\tmp\s2t-w18 | 507,709,257 | 0.473 | 1,419 | DELETED, verified gone |
| A:\tmp\s2t-w19 | 1,483,555,335 | 1.382 | 2,843 | DELETED, verified gone |
| A:\tmp\s2t-w21 | 1,502,557,212 | 1.399 | 2,841 | DELETED, verified gone |
| A:\tmp\s2t-w24 | 506,253,128 | 0.471 | 1,352 | DELETED, verified gone |
| A:\tmp\s2t-w25 | 1,503,810,771 | 1.401 | 2,847 | DELETED, verified gone |
| A:\tmp\s2t-w26 | 499,134,332 | 0.465 | 1,360 | DELETED, verified gone |
| A:\tmp\s2t-w29 | 145,658,253 | 0.136 | 510 | DELETED, verified gone |
| A:\tmp\s2t-w30 | 1,498,548,509 | 1.396 | 2,834 | DELETED, verified gone |

Sum of measured directory sizes: 8,185,173,830 bytes = 7.624 GiB
Already-absent: none. Failed: none.

## Free space AFTER
- A: 117,200,920,576 bytes = 109.152 GiB free
- C: 34,779,074,560 bytes = 32.391 GiB free

## Total reclaimed
- Net A: free increase: 117,200,920,576 - 109,062,479,872 = 8,138,440,704 bytes = 7.580 GiB
  (slightly less than the 7.624 GiB sum of deleted dirs — ~44 MB difference attributable to concurrent activity/other writes on A: during the prune; no deletion failures occurred)
- C: change: +1,601,536 bytes (noise; nothing on C: was touched)

## Untouched verification
- A:\tmp\s2t-w01 EXISTS=True (untouched, in-flight lane)
- A:\tmp\s2t-w27 EXISTS=True (untouched, frontier open)
- No A:\Project directory touched, no other A:\tmp\s2t-* touched, nothing on C: deleted.
- No builds/tests run, no worktree edits, no pushes.

Status: COMPLETE — 11/11 deleted.
