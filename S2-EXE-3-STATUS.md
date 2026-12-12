# S2-EXE-3 — EXE MILESTONE #3

- Lane: S2-EXE-3, started 2026-12-05 ~10:29 JST
- Target: ONE release build of fo3_viewer from A:\Project\openfo3-int6 @ 217fcab864f96c440abdfa4b3534bc488af1c9be (branch port/int-20261205, INT-3 final)
- Deploy path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe (shortcut path)
- Scratch: ~/workspace/openfallout3/step2-scratch-exe3/ only
- Constraints: local only, no pushes/GitHub writes/code edits/ledger edits; exe NOT launched

## Integrated census contained (recomputed locally)
- Recompute: `awk -F'\t' 'FNR>1 {c[$5]++}' ledger-*.tsv` in ~/workspace/openfallout3/audit/chunks → 合格 = **2,958**
  - Full field-5 distribution: 合格 2958, 関数がない未実装 25849, 関数あるが中身が違う 822, 現代化層 51013, データ差異 286, 移植側にのみ存在 238, SPLIT-FOLDED 226, PASS 19, NOT-YET-READ 4, (blank) 8
- Subtract flipped-but-NOT-integrated: CA-25's 25 rows (ledger-S026, commit 57ce305c1bd447ae5d260134d4de58bd757fffbb, deliberately NOT merged in INT-3; verified in S2-BATCH-F3BLK-CA-25-STATUS.md: pre-flip S026 合格 600 → post-flip 625, exactly 25 flipped; S026 current total 合格 = 625 confirmed by direct awk on ledger-S026.tsv)
- NEXT25 rows: not yet flipped, commits not merged — in neither number.
- **Integrated census contained = 2,958 − 25 = 2,933** — matches expected 2,933. No discrepancy.

## PC verification (2026-12-05 ~10:31 JST, via ssh-pc.sh)
- HEAD = 217fcab864f96c440abdfa4b3534bc488af1c9be — MATCHES required. Branch = port/int-20261205. `git status --porcelain` EMPTY (clean). PASS.
- Current deployed exe BEFORE build: size 10,959,360 bytes, SHA-256 79d712bfb9809f0a9b89d9e4cb0a040bbe6ef4655e815b0a75ed7685be5eb11e, mtime 2026-12-05 08:28:38 — MATCHES EXE-2 exactly. PASS (no stop condition).
- Slot check: 1 cargo process active on PC (PID 24156, another lane) — 1/5 slots used, a free slot exists. Proceed.
- Telemetry before: RAM 31.7% used (≤85% OK), GPU 37.73 C / 0% util, A: free 110.12 GB, C: free 34.43 GB (both ≥30 GB floor OK).

## Backup FIRST (before build)
- Copied fo3_viewer.exe → fo3_viewer_prev.exe in A:\Project\openfo3-int6\target\release\
- Verified backup: size 10,959,360 bytes, SHA-256 79d712bfb9809f0a9b89d9e4cb0a040bbe6ef4655e815b0a75ed7685be5eb11e (= EXE-2). PASS.

## Stage log
- [10:29 JST] Status file created; census recomputed (above).
- [~10:31 JST] PC verification + telemetry + backup complete (above).
- [~10:30 JST PC clock] BUILD RUNNING: `cargo build --release -p fo3_viewer`, CARGO_BUILD_JOBS=3, cargo = C:\Users\metal\.cargo\bin\cargo.exe, cwd A:\Project\openfo3-int6, log A:\tmp\s2-exe3-build.log, windowless over SSH (foreground driver).

## Build result — PASS
- Command: `set CARGO_BUILD_JOBS=3 && cd /d A:\Project\openfo3-int6 && C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer > A:\tmp\s2-exe3-build.log 2>&1`
- Exit: 0 (BUILD_EXIT_0). Cargo log tail: `Finished release profile [optimized] target(s) in 1m 02s`; wall time incl. SSH ≈ 65 s.
- Errors: 0 compile errors (all 8 'error' string hits in the log are the `ChargenError` type name inside warnings). Warnings: `fo3_viewer` bin generated 52 warnings — same count as EXE-2 precedent.
- Telemetry after: RAM 30.5% used, GPU 37.90 C / 0% util, A: free 110.11 GB, C: free 34.41 GB — all within limits.

## Deployed exe (shortcut path) — VERIFIED, NOT launched
- Path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe
- Size: **10,957,824 bytes**
- SHA-256: **658c6dcd07a65d984e480902c33d9a1701c2e460f6d0e38cb4dc9d602380cd85**
- Header: MZ confirmed. Timestamp: 2026-12-05 10:31:14 (PC clock) — new (EXE-2 was 08:28:38).
- Previous generation preserved: fo3_viewer_prev.exe = 10,959,360 bytes, SHA-256 79d712bfb9809f0a9b89d9e4cb0a040bbe6ef4655e815b0a75ed7685be5eb11e (= EXE-2), re-verified after the build.
- Post-build tree check: HEAD still 217fcab864f96c440abdfa4b3534bc488af1c9be, `git status --porcelain` empty (clean).

## Summary
- **EXE MILESTONE #3 DEPLOYED**: fo3_viewer release build from int6 @ 217fcab (INT-3 final) is at the shortcut path.
- Integrated census contained in this exe: **2,933 合格** (ledger total 2,958 − CA-25's 25 flipped-but-not-integrated rows).
- No pushes, no GitHub writes, no code/ledger edits, exe not launched.
- Stage: COMPLETE 2026-12-05 ~10:36 JST.
