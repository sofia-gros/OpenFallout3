# S2-EXE-10 STATUS

- Lane: S2-EXE-10 exe-update (PC exe-milestone, following EXE-1..EXE-9 pattern)
- Source tree: A:\Project\openfo3-int6
- Source HEAD (expected): 935fe2878a29da63c154eb96d9cc651836451f89 (INT-10)
- Contained verified-PASS census: 4,302 (EXE-9 contained 3,945)
- Current deployed exe (EXE-9 expected): 10,958,848 bytes, SHA-256 594916E6645AA7D6DD3B96132AD8B145EA960F5E3DFA3B9FA090DCB453CAAB5E
- Shortcut/deploy path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe
- Previous generation preserved as: A:\Project\openfo3-int6\target\release\fo3_viewer_prev.exe (exactly one prev kept)
- Stage: COMPLETE — EXE MILESTONE #10 DEPLOYED. Contained verified-PASS census: 4,302.

## Build — PASS
- Launch: WMI Win32_Process.Create detached (windowless), PID 28332, script A:\Project\openfo3-re\staging\s2-exe10-build.ps1 (ASCII, SHA-256 5A8D66EE1BC53A39195B2DB11B29C2F84DE18CD300A6D5C3133720453432100A, matches local). cargo build --release -p fo3_viewer in A:\Project\openfo3-int6, CARGO_BUILD_JOBS=3 via $env assignment (no trailing space). Logs A:\tmp\exe-10-build.out.log/.err.log, done marker A:\tmp\exe-10-build.done.
- Result: PASS, exit code 0, wall 28.6 s (cargo "Finished release profile in 28.45s"), warnings only.
- Slot wait: none (0 cargo/rustc running at check).

## Deployed exe verification — PASS (not launched)
- Path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe
- Size: 10,958,848 bytes
- SHA-256: C76517033EFAE345DA6D3F70DACD7C7D5652911433397E017B6A10A8D9DBEABD
- Timestamp: 2026-12-05 14:30:03 JST (new; hash differs from EXE-9's 594916E6...)
- Backup intact after build: fo3_viewer_prev.exe = 10,958,848 bytes, SHA-256 594916E6645AA7D6DD3B96132AD8B145EA960F5E3DFA3B9FA090DCB453CAAB5E (= EXE-9). PASS.
- Post-build int6: HEAD still 935fe2878a29da63c154eb96d9cc651836451f89, tree clean (0 dirty entries).
- Telemetry after: RAM 49.5% used, GPU temp ~44 C / 25% util, A: free 107.93 GB, C: free 30.89 GB (both >=30 GB floor).
- Exe was NOT launched. No pushes, local only. No ledger edits, no commits, no merges.
- HEAD verified: 935fe2878a29da63c154eb96d9cc651836451f89, branch port/int-20261205, git status --porcelain EMPTY (clean). PASS.
- Live exe before build: 10,958,848 bytes, SHA-256 594916E6645AA7D6DD3B96132AD8B145EA960F5E3DFA3B9FA090DCB453CAAB5E (= EXE-9), timestamp 2026-12-05 14:11:36. PASS.
- Backup FIRST done: fo3_viewer_prev.exe = 10,958,848 bytes, SHA-256 594916E6645AA7D6DD3B96132AD8B145EA960F5E3DFA3B9FA090DCB453CAAB5E (= EXE-9). PASS.
- Slot discipline: 0 cargo/rustc processes running at check - no wait needed.
- Telemetry before: RAM 49.5% used, GPU temp ~44 C / 25% util, A: free 107.94 GB, C: free 30.88 GB (both >=30 GB floor). PASS.
- Rules: windowless always; local only, NO pushes; no ledger edits, no commits, no merges; backup of live exe to prev MUST be taken and hash-verified before building.
