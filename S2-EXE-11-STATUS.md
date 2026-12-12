# S2-EXE-11 STATUS

- Lane: S2-EXE-11 exe-update (PC exe-milestone, following EXE-1..EXE-10 pattern)
- Source tree: A:\Project\openfo3-int6
- Source HEAD (expected): 36a19bd838f044476eb228d08cf767bd40547959 (INT-11)
- Contained verified-PASS census: 4,442 (EXE-10 contained 4,302)
- Current deployed exe (EXE-10 expected): 10,958,848 bytes, SHA-256 C76517033EFAE345DA6D3F70DACD7C7D5652911433397E017B6A10A8D9DBEABD
- Shortcut/deploy path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe
- Previous generation preserved as: A:\Project\openfo3-int6\target\release\fo3_viewer_prev.exe (exactly one prev kept)
- Stage: COMPLETE — EXE MILESTONE #11 DEPLOYED. Contained verified-PASS census: 4,442.

## Build — PASS
- Launch: WMI Win32_Process.Create detached (windowless), PID 24480. cargo build --release -p fo3_viewer in A:\Project\openfo3-int6, CARGO_BUILD_JOBS=3 via $env assignment (no trailing space). Logs A:\tmp\exe-11-build.out.log/.err.log, done marker A:\tmp\exe-11-build.done.
- Result: PASS, exit code 0, wall 28.5 s (cargo "Finished release profile in 28.35s"), warnings only.
- Slot wait: none (0 cargo/rustc running at check).

## Deployed exe verification — PASS (not launched)
- Path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe
- Size: 10,958,848 bytes
- SHA-256: 64D9D6480CB8C301B7CA2FA0B0924BA009002C830F0452591D0677DA73D5FD24
- Timestamp: 2026-12-05 14:44:44 JST (new; hash differs from EXE-10's C7651703...)
- Backup intact after build: fo3_viewer_prev.exe = 10,958,848 bytes, SHA-256 C76517033EFAE345DA6D3F70DACD7C7D5652911433397E017B6A10A8D9DBEABD (= EXE-10). PASS.
- Post-build int6: HEAD still 36a19bd838f044476eb228d08cf767bd40547959, tree clean (0 dirty entries).
- Telemetry after: RAM 49.6% used, GPU temp ~44 C / 26% util, A: free 107.88 GB, C: free 30.91 GB (both >=30 GB floor).
- Exe was NOT launched. No pushes, local only. No ledger edits, no commits, no merges.
- HEAD verified: 36a19bd838f044476eb228d08cf767bd40547959, git status --porcelain EMPTY (clean). PASS.
- Live exe before build: 10,958,848 bytes, SHA-256 C76517033EFAE345DA6D3F70DACD7C7D5652911433397E017B6A10A8D9DBEABD (= EXE-10), timestamp 2026-12-05 14:30:03. PASS.
- Backup FIRST done: fo3_viewer_prev.exe = 10,958,848 bytes, SHA-256 C76517033EFAE345DA6D3F70DACD7C7D5652911433397E017B6A10A8D9DBEABD (= EXE-10). PASS.
- Slot discipline: 0 cargo/rustc processes running at check - no wait needed.
- Telemetry before: RAM 49.6% used, GPU temp ~44 C / 26% util, A: free 107.88 GB, C: free 30.90 GB (both >=30 GB floor). PASS.
- Build script: A:\Project\openfo3-re\staging\s2-exe11-build.ps1 (ASCII, SHA-256 0C15E39A8E94029D6024377B9F5AC53CA88F9AC57EFC3ED351ACD84BF50450A4, matches local). cargo build --release -p fo3_viewer in A:\Project\openfo3-int6, CARGO_BUILD_JOBS=3 via $env assignment (no trailing space). Logs A:\tmp\exe-11-build.out.log/.err.log, done marker A:\tmp\exe-11-build.done.
- Rules: windowless always; local only, NO pushes; no ledger edits, no commits, no merges; backup of live exe to prev MUST be taken and hash-verified before building.
