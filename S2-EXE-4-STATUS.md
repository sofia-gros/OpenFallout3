# S2-EXE-4 — EXE Milestone #4 Status
Started: 2026-12-05 10:47 JST (dispatch)
Source tree: A:\Project\openfo3-int6 @ 59029a27b525a733d75b3b84ae578d52b60d382a (branch port/int-20261205, INT-4 final)
Deploy path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe (owner shortcut path)
Status: COMPLETE — EXE MILESTONE #4 DEPLOYED. Integrated census contained: **2,990** 合格.

## Integrated census contained (recomputed by this lane)
- Recomputed 2026-12-05: `awk -F'\t' 'FNR>1 {c[$5]++}' ledger-*.tsv` in ~/workspace/openfallout3/audit/chunks
  - 合格 = **3,015** (matches expected total 3,015; full breakdown: 現代化層 51013, 関数がない未実装 25792, 関数あるが中身が違う 822, データ差異 286, 移植側にのみ存在 238, SPLIT-FOLDED 226, PASS 19, NOT-YET-READ 4, blank 8)
- Subtract flipped-but-NOT-integrated: CA-27's 25 rows (ledger-S026, commit 8a3acd9 — deliberately NOT merged in INT-4, goes to INT-5)
- **Integrated census contained = 3,015 − 25 = 2,990** (matches expected; no discrepancy)

## Pre-build verification (2026-12-05 ~10:50 JST, PC read-only)
- HEAD: 59029a27b525a733d75b3b84ae578d52b60d382a, branch port/int-20261205, `git status --porcelain` EMPTY (clean), no MERGE_HEAD. PASS.
- Current deployed exe BEFORE backup: size 10,957,824, SHA-256 658C6DCD07A65D984E480902C33D9A1701C2E460F6D0E38CB4DC9D602380CD85 — matches EXE-3 exactly. PASS (no out-of-pipeline change).
- Telemetry before: RAM 29.2% used (≤85%), GPU 37.32 C / 0% util, A: free 109.98 GB, C: free 34.43 GB (both ≥30 GB).
- Slot: NO cargo/rustc processes running on PC — slot free (0/5).

## Backup FIRST (done before build)
- Copied fo3_viewer.exe -> fo3_viewer_prev.exe (same dir, -Force). Verified: PREV size 10,957,824, SHA-256 658C6DCD07A65D984E480902C33D9A1701C2E460F6D0E38CB4DC9D602380CD85 = EXE-3 exe. (Replaced the previous prev, which held the EXE-2 exe: 10,959,360 / 79D712BF...)

## Build — PASS
- Command (run directly over SSH, windowless, in A:\Project\openfo3-int6): `$env:CARGO_BUILD_JOBS='3'; & C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer` (log A:\tmp\s2-exe4-build.log)
- Result: **PASS, exit code 0**, cargo duration **58.06s** (SSH wall ~61s), **0 error lines**, warnings only (fo3_viewer bin 52 warnings, same as EXE-3 precedent; fo3_physics 5, fo3_esm 2, fo3_render 19).
- Note: a first invocation via cmd `set CARGO_BUILD_JOBS=3 &&` failed instantly (2.6s, before any compilation) with log line `error: could not parse '3 '. Number of parallel jobs should be 'default' or a number.` — trailing space in the cmd-style env value. No exe was touched by that attempt (backup was already in place regardless); the successful build used the PowerShell env assignment above.
- Telemetry after: RAM 29.3% used, A: free 109.98 GB, C: free 34.43 GB (both ≥30 GB floor).

## Deployed exe verification — PASS (not launched)
- Path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe
- Size: **10,958,336 bytes**
- SHA-256: **3FFBA2276E4C43BF6F0E1DA742C94F60400E2B7A0568EC73518605FD990C3490**
- Header: MZ confirmed. Timestamp: 2026-12-05 10:49:48 JST (new — EXE-3 was 10:31:14; differs in size and hash from EXE-3).
- Backup intact after build: fo3_viewer_prev.exe = 10,957,824 bytes, SHA-256 658C6DCD07A65D984E480902C33D9A1701C2E460F6D0E38CB4DC9D602380CD85 (EXE-3 exe).
- Post-build int6: HEAD still 59029a27b525a733d75b3b84ae578d52b60d382a, tree clean.
- Exe was NOT launched. No pushes, no GitHub writes, no code/ledger edits.

## FINAL RESULT (S2-EXE-4, 2026-12-05)
- EXE MILESTONE #4 deployed at the shortcut path from INT-4 final HEAD 59029a27, containing integrated census **2,990 合格** (ledger total 3,015 − CA-27's 25 not-integrated rows).

## Stages
- [x] HEAD verification
- [x] Backup FIRST
- [x] Slot + telemetry check
- [x] Release build — PASS 58.06s
- [x] Deployed exe verification
