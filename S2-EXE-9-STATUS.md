# S2-EXE-9 STATUS

- Lane: S2-EXE-9 exe-update (PC exe-milestone, following EXE-1..EXE-8 pattern)
- Source tree: A:\Project\openfo3-int6
- Branch: port/int-20261205
- Source HEAD (expected): e5123ec616ae81f904028a77901bac8193459a2f
- Contained verified-PASS census: 3,945 (EXE-8 contained 3,570; +375 from CA-47/48/49 + GEN-THUNK-1/2/3)
- Current deployed exe (EXE-8): 10,958,848 bytes, SHA-256 A10DF1EC093B760159538B652E672910393B7392F483B8007E42A2C664CD474A
- Shortcut/deploy path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe
- Previous generation preserved as: A:\Project\openfo3-int6\target\release\fo3_viewer_prev.exe (exactly one prev kept)
- Stage: COMPLETE — EXE MILESTONE #9 DEPLOYED. Contained verified-PASS census: 3,945.

## Build — PASS
- Launch: WMI Win32_Process.Create detached (windowless), PID 28924, script A:\Project\openfo3-re\staging\s2-exe9-build.ps1 (ASCII, SHA-256 857E73A6B3B344685950F623BCAB969864F9AD59451BED4070334C5668A34155, matches local). cargo build --release -p fo3_viewer in A:\Project\openfo3-int6, CARGO_BUILD_JOBS=3 via $env assignment (no trailing space). Logs A:\tmp\exe-9-build.out.log/.err.log, done marker A:\tmp\exe-9-build.done.
- Result: PASS, exit code 0, wall 28.4 s (cargo "Finished release profile in 28.20s"), warnings only (fo3_viewer bin 52 warnings, same as prior milestones).
- Slot wait: none (0 cargo/rustc running at check).

## Deployed exe verification — PASS (not launched)
- Path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe
- Size: 10,958,848 bytes
- SHA-256: 594916E6645AA7D6DD3B96132AD8B145EA960F5E3DFA3B9FA090DCB453CAAB5E
- Timestamp: 2026-12-05 14:11:36 JST (new; hash differs from EXE-8's A10DF1EC...)
- Backup intact after build: fo3_viewer_prev.exe = 10,958,848 bytes, SHA-256 A10DF1EC093B760159538B652E672910393B7392F483B8007E42A2C664CD474A (= EXE-8). PASS.
- Post-build int6: HEAD still e5123ec616ae81f904028a77901bac8193459a2f, tree clean (0 dirty entries).
- Telemetry after: RAM 49.1% used, A: free 108.04 GB, C: free 31.13 GB (both >=30 GB floor).
- Exe was NOT launched. No pushes, local only. No ledger edits, no commits, no merges.
- HEAD verified: e5123ec616ae81f904028a77901bac8193459a2f, branch port/int-20261205, git status --porcelain EMPTY (clean). PASS.
- Live exe before build: 10,958,848 bytes, SHA-256 A10DF1EC093B760159538B652E672910393B7392F483B8007E42A2C664CD474A (= EXE-8), timestamp 2026-12-05 13:55:03. PASS.
- Backup FIRST done: fo3_viewer_prev.exe = 10,958,848 bytes, SHA-256 A10DF1EC093B760159538B652E672910393B7392F483B8007E42A2C664CD474A (= EXE-8). PASS.
- Slot discipline: 0 cargo/rustc processes running at check - no wait needed.
- Telemetry before: RAM 48.9% used, GPU temp ~43 C / 26% util, A: free 108.05 GB, C: free 31.13 GB (both >=30 GB floor). PASS.
- Rules: windowless always; local only, NO pushes; no ledger edits, no commits, no merges; backup of live exe to prev MUST be taken and hash-verified before building.
