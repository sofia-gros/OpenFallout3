# S2-DISK-PRUNE-3 — Status — COMPLETE

Target: A:\tmp\s2t-w05-ca12 (recovery target dir of completed S2-BATCH-CA-12)
Task: Delete ONLY this directory tree. Do NOT touch A:\tmp\s2t-w05, A:\tmp\s2t-w01, A:\tmp\s2t-w13, any worktree A:\Project\openfo3-*.

## Before
- A: Free before: 119906336768 bytes (111.67 GiB)
- Target exists: True
- Target size: 265493673 bytes (253.2 MiB, 0.247 GiB)
- File count: 1178
- Top level: debug/, tmp/, .rustc_info.json, CACHEDIR.TAG
- Process check: No cargo.exe / rustc.exe processes running. No process referencing s2t-w05-ca12 except the query's own cmd.exe/powershell.exe (self-reference). Safe to delete.

## Deletion
- Command: Remove-Item -LiteralPath 'A:\tmp\s2t-w05-ca12' -Recurse -Force (via ssh-pc.sh, windowless PowerShell)
- Result: DELETE_OK

## After / Verification
- Target exists after: False (verified twice)
- A: Free after: 120188375040 bytes (111.93 GiB)
- Reclaimed (free-space delta): 282038272 bytes (269.0 MiB, 0.263 GiB) — slightly above the file-content sum (253.2 MiB) due to directory/filesystem allocation overhead.
- Protected dirs untouched and still present: A:\tmp\s2t-w05 = True, A:\tmp\s2t-w01 = True, A:\tmp\s2t-w13 = True
- No other directories, worktrees, pushes, or GitHub writes performed.
