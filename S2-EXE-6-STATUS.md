# S2-EXE-6 — EXE Milestone #6 Status
Started: 2026-12-05 11:42 JST (dispatch)
Source tree: A:\Project\openfo3-int6 @ expected HEAD eb467e04616e1e6213eba8cec001b7903100bf94 (branch port/int-20261205, INT-6 final)
Deploy path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe (owner shortcut path)
Prior milestone EXE-5: int6 @ 35293f58, exe 10,958,848 bytes, SHA-256 C6233EEFD658D7DB71137C3AFEA3E685342C4F052CBCE09DA6C645162C15753F
Contained verified-PASS census (per brief): **3,160**
Status: COMPLETE — EXE MILESTONE #6 DEPLOYED. Integrated census contained: **3,160** 合格.

## Build — PASS
- Command (run directly over SSH, windowless, in A:\Project\openfo3-int6): `$env:CARGO_BUILD_JOBS='3'; & C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer` (log A:\tmp\s2-exe6-build.log)
- Result: **PASS, exit code 0**, cargo duration **1m 00s** (SSH wall 63.8s), **0 compile errors** (the 9 log lines matching "error" are the `ChargenError` identifier in warnings plus PowerShell's NativeCommandError stderr marker), warnings only (fo3_viewer bin 52 warnings, same as EXE-3/4/5 precedent).
- Telemetry after: RAM 30.3% used, A: free 109.65 GB, C: free 31.61 GB (both >=30 GB floor).

## Deployed exe verification — PASS (not launched)
- Path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe
- Size: **10,958,848 bytes**
- SHA-256: **FFC71071C65A6A5C25D9622C9566A95912D8E875BC94030C71DDCAD57DA814CF**
- Timestamp: 2026-12-05 11:43:56 JST (new; hash differs from EXE-5's C6233EEF...; size coincidentally identical at 10,958,848 bytes).
- Backup intact after build: fo3_viewer_prev.exe = 10,958,848 bytes, SHA-256 C6233EEFD658D7DB71137C3AFEA3E685342C4F052CBCE09DA6C645162C15753F (EXE-5 exe).
- Post-build int6: HEAD still eb467e04616e1e6213eba8cec001b7903100bf94, tree clean.
- Exe was NOT launched. No pushes, no GitHub writes, no code/ledger edits.

## FINAL RESULT (S2-EXE-6, 2026-12-05)
- EXE MILESTONE #6 deployed at the shortcut path from INT-6 final HEAD eb467e04, containing integrated census **3,160 合格** (3,075 + CA-30 25 + CA-31 25 + NEXT27 10 + CA-32 25, per INT-6 accounting).

## Pre-build verification (2026-12-05 ~11:44 JST, PC read-only)
- HEAD: eb467e04616e1e6213eba8cec001b7903100bf94, branch port/int-20261205, `git status --porcelain` EMPTY (clean), no MERGE_HEAD. PASS.
- Slot: 0 cargo/rustc processes running — free (0/5).
- Telemetry before: RAM 29.9% used, GPU 37.93 C / 0% util, A: free 109.68 GB, C: free 31.61 GB (both >=30 GB floor).
- Current deployed exe BEFORE backup: size 10,958,848, SHA-256 C6233EEFD658D7DB71137C3AFEA3E685342C4F052CBCE09DA6C645162C15753F — matches EXE-5 exactly. PASS.

## Backup FIRST (done before build)
- Copied fo3_viewer.exe -> fo3_viewer_prev.exe (same dir, -Force). Verified: PREV size 10,958,848, SHA-256 C6233EEFD658D7DB71137C3AFEA3E685342C4F052CBCE09DA6C645162C15753F = EXE-5 exe. PASS.

## Stages
- [x] HEAD verification
- [x] Slot + telemetry check
- [x] Backup FIRST (hash = EXE-5)
- [x] Release build — PASS 1m 00s
- [x] Deployed exe verification

## Log
- 11:42 JST: status file created; EXE-5 and INT-6 records read. Proven build invocation (EXE-5): PowerShell `$env:CARGO_BUILD_JOBS='3'; & C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer` in A:\Project\openfo3-int6, windowless via SSH, log A:\tmp\s2-exe5-build.log.
- 11:44 JST: HEAD/slot/telemetry verified; backup copied and hash-verified (= EXE-5). Build run: PASS exit 0 in 1m 00s. Deployed exe verified (new hash FFC71071..., prev intact).
