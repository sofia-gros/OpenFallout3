# S2-EXE-5 — EXE Milestone #5 Status
Started: 2026-12-05 11:21 JST (dispatch)
Source tree: A:\Project\openfo3-int6 @ expected HEAD 35293f58b9b1bd7ebdfb94faa60c7245385c25d2 (branch port/int-20261205, INT-5 final)
Deploy path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe (owner shortcut path)
Prior milestone EXE-4: int6 @ 59029a2, exe 10,958,336 bytes, SHA-256 3FFBA2276E4C43BF6F0E1DA742C94F60400E2B7A0568EC73518605FD990C3490
Contained verified-PASS census (per brief): **3,075**
Status: COMPLETE — EXE MILESTONE #5 DEPLOYED. Integrated census contained: **3,075** 合格.

## Build — PASS
- Command (run directly over SSH, windowless, in A:\Project\openfo3-int6): `$env:CARGO_BUILD_JOBS='3'; & C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer` (log A:\tmp\s2-exe5-build.log)
- Result: **PASS, exit code 0**, cargo duration **58.87s** (SSH wall 59.03s), **0 error lines**, warnings only (fo3_viewer bin 52 warnings, same as EXE-3/EXE-4 precedent).
- Telemetry during/after: RAM 29.1% used, GPU 41.96 C / 0% util, A: free 109.79 GB, C: free 33.62 GB (both >=30 GB floor).

## Deployed exe verification — PASS (not launched)
- Path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe
- Size: **10,958,848 bytes**
- SHA-256: **C6233EEFD658D7DB71137C3AFEA3E685342C4F052CBCE09DA6C645162C15753F**
- Timestamp: 2026-12-05 11:23:09 JST (new; differs in size and hash from EXE-4's 10,958,336 / 3FFBA227...).
- Backup intact after build: fo3_viewer_prev.exe = 10,958,336 bytes, SHA-256 3FFBA2276E4C43BF6F0E1DA742C94F60400E2B7A0568EC73518605FD990C3490 (EXE-4 exe).
- Post-build int6: HEAD still 35293f58b9b1bd7ebdfb94faa60c7245385c25d2, tree clean.
- Exe was NOT launched. No pushes, no GitHub writes, no code/ledger edits.

## FINAL RESULT (S2-EXE-5, 2026-12-05)
- EXE MILESTONE #5 deployed at the shortcut path from INT-5 final HEAD 35293f58, containing integrated census **3,075 合格** (2,990 + CA-27 25 + NEXT26 10 + CA-28 25 + CA-29 25, per INT-5 accounting).

## Stages
- [x] HEAD verification
- [x] Backup FIRST (hash = EXE-4)
- [x] Slot + telemetry check
- [x] Release build — PASS 58.87s
- [x] Deployed exe verification

## Pre-build verification (2026-12-05 ~11:23 JST, PC read-only)
- HEAD: 35293f58b9b1bd7ebdfb94faa60c7245385c25d2, branch port/int-20261205, `git status --porcelain` EMPTY (clean), no MERGE_HEAD. PASS.
- Slot: 0 cargo/rustc processes running — free (0/5).
- Telemetry before: RAM 29.1% used, GPU 41.60 C / 0% util, A: free 109.78 GB, C: free 33.62 GB (both >=30 GB floor).
- Current deployed exe BEFORE backup: size 10,958,336, SHA-256 3FFBA2276E4C43BF6F0E1DA742C94F60400E2B7A0568EC73518605FD990C3490 — matches EXE-4 exactly. PASS.

## Backup FIRST (done before build)
- Copied fo3_viewer.exe -> fo3_viewer_prev.exe (same dir, -Force). Verified: PREV size 10,958,336, SHA-256 3FFBA2276E4C43BF6F0E1DA742C94F60400E2B7A0568EC73518605FD990C3490 = EXE-4 exe. PASS.

## Log
- 11:21 JST: status file created; EXE-4 and INT-5 records read. Proven build invocation (EXE-4): PowerShell `$env:CARGO_BUILD_JOBS='3'; & C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer` in A:\Project\openfo3-int6, windowless via SSH.
- 11:23 JST: HEAD/slot/telemetry verified; backup copied and hash-verified. Build starting.
