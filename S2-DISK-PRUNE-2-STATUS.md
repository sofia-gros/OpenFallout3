# S2-DISK-PRUNE-2 — cargo target dir prune (2026-12-05)

Lane: S2-DISK-PRUNE-2 (STEP 2 disk-floor maintenance, owner-delegated deletion inside project dirs)
Machine: Gros's PC (DESKTOP-RF3JTNI) via ssh-pc.sh, windowless PowerShell.

## Scope (only these two directories)
- `A:\tmp\s2t-w02` — F004 batch complete, 422 rows flipped (ledger-S038 at 423)
- `A:\tmp\s2t-w27` — RTTI batch complete, 429 rows flipped (ledger-S052 at 429)

## Pre-delete safety checks
1. **Process check — PASS (with identification).** One cargo process was running at check time (2026-12-05 ~08:08 JST): `cargo.exe` PID 3384, `cargo test -p fo3_esm`. Its parent chain showed it belongs to the **w01 lane** (cmd.exe: `cd /d A:\Project\openfo3-s2-w01`, `CARGO_TARGET_DIR=A:\tmp\s2t-w01`) — the in-flight dir that must NOT be touched. A full process-list scan found **no process with `s2t-w02` or `s2t-w27` in its command line** (`NO_TARGETDIR_PROCS`). Deletion proceeded on that basis; the w01 build was not disturbed.
2. **Worktrees preserved — confirmed.** `A:\Project\openfo3-s2-w02` and `A:\Project\openfo3-s2-w27` both existed before the delete and still exist after; only the `A:\tmp` target dirs were removed. Git state untouched.
3. **Dir sizes before delete:** s2t-w02 = 2.74 GB (last write 2026-12-05 08:02:41), s2t-w27 = 1.44 GB (last write 2026-12-05 07:49:54).

## A: free space
- Before: **108.5 GB**
- After: **112.5 GB**
- **Reclaimed: +4.0 GB** (sum of dir sizes 4.18 GB; the 0.1 GB-granularity delta also nets out concurrent w01 test activity writing to s2t-w01 during the window)

## Per-dir outcome
| Dir | Outcome |
|---|---|
| `A:\tmp\s2t-w02` | DELETED cleanly (`Remove-Item -Recurse -Force`, no errors); `Test-Path` after = False |
| `A:\tmp\s2t-w27` | DELETED cleanly (`Remove-Item -Recurse -Force`, no errors); `Test-Path` after = False |

No locked files, no partial deletes, no processes killed.

## Not touched
- `A:\tmp\s2t-w01` — verified still present after (in-flight w01 build kept running).
- `A:\tmp\s2t-w05` — verified still present after.
- `A:\tmp\s2t-w13` — not targeted; a post-check `Test-Path` returned False (it did not exist under that exact name at check time; this lane issued no command against it — deletes used literal paths for w02/w27 only).
- int6 tree and its target dir — untouched.
