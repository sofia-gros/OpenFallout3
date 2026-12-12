# S2-EXE-14 Status — fo3_viewer EXE-14 milestone build

Scope: Build fo3_viewer release from INT-14 final integration tree (A:\Project\openfo3-int6, branch port/int-20261205, HEAD 2a18c2c73d9da3e295929fd2cba4975e0dfc3c51), deploy to shortcut path A:\Project\openfo3-int6\target\release\fo3_viewer.exe, preserve EXE-13 as fo3_viewer_prev.exe. No code changes, no merges, no ledger edits, no pushes.
Contained verified-PASS census: 4,824.
Expected current exe (EXE-13): 10,958,848 bytes, SHA-256 C216835BE87A420C4CF08579D7AB3525F5FCC3BDA1BDCE37B1F05B1070C6B902.

## Stages
- [x] Status file created (2026-12-05 15:52 JST lane start)
- [x] Baseline verified (HEAD, clean tree, live exe = EXE-13 size/hash)
- [x] Slot check + telemetry before
- [x] Prev backup copied + hash-verified BEFORE build
- [x] Build launched (detached WMI, CARGO_BUILD_JOBS=3)
- [x] Build finished, result + wall time
- [x] Deployed exe verified (size/SHA-256/timestamp), prev re-verified
- [x] Telemetry after
- [x] Final report

## Result (EXE-14 DEPLOYED)
- Timestamp: 2026-12-05 15:54:36 JST (exe LastWriteTime).
- Contained verified-PASS: 4,824.
- Build: cargo build --release -p fo3_viewer, EXIT=0, ELAPSED_SEC=43.6 (done marker). Log tail: "Finished `release` profile [optimized] target(s) in 43.46s", warnings only (52 warnings in fo3_viewer bin).
- Deployed exe: A:\Project\openfo3-int6\target\release\fo3_viewer.exe = 10,958,848 bytes, SHA-256 A55557895BC029DF3AF4066363C784F86C96734643C656437DCE54F371DAD53F, LastWriteTime 2026-12-05 15:54:36 JST. New hash != EXE-13 (fresh binary confirmed).
- Prev re-verified AFTER build: fo3_viewer_prev.exe = 10,958,848 bytes, SHA-256 C216835BE87A420C4CF08579D7AB3525F5FCC3BDA1BDCE37B1F05B1070C6B902 = EXE-13. PASS.
- Telemetry after: RAM used 35.6%; GPU 39.62 C, util 2%, VRAM 1591/8188 MiB; A: free 102.9 GB, C: free 30.9 GB (both >= 30 GB floor).
- Tree after build: HEAD still 2a18c2c73d9da3e295929fd2cba4975e0dfc3c51, git status clean.
- Exe NOT launched. No code changes, no merges, no ledger edits, no pushes.

## Verified facts so far
- Baseline: HEAD 2a18c2c73d9da3e295929fd2cba4975e0dfc3c51, branch port/int-20261205, git status --porcelain empty (clean). PASS.
- Live exe BEFORE build: 10,958,848 bytes, SHA-256 C216835BE87A420C4CF08579D7AB3525F5FCC3BDA1BDCE37B1F05B1070C6B902 (= EXE-13), LastWriteTime 2026-12-05 15:43:10. PASS.
- Telemetry before: RAM used 37.6%, free 19.93 GB; GPU 39.57 C, util 1%, VRAM 1591/8188 MiB; A: free 103.4 GB, C: free 30.9 GB (both >= 30 GB floor).
- Slot check: snapshot batch w31 (cargo test -p fo3_physics, A:\tmp\s2t-snap-w31) was mid-flight at 15:52; waited for lull — cargo/rustc count = 0 at ~15:53 before proceeding. Wait recorded.
- Prev backup BEFORE build: copied live exe to fo3_viewer_prev.exe, verified 10,958,848 bytes, SHA-256 C216835BE87A420C4CF08579D7AB3525F5FCC3BDA1BDCE37B1F05B1070C6B902 = EXE-13. PASS.
- Build script: A:\Project\openfo3-re\staging\build-exe14.ps1, SHA-256 9EDF1229E6C2A50F64681CD80E24F71406C067F522A84551145FFF9A485D669C (local == PC). Logs: A:\tmp\exe14-build.log, done marker A:\tmp\exe14-done.txt.
- Build launched via WMI Win32_Process.Create, ReturnValue=0, PID 10428. CARGO_BUILD_JOBS=3 via $env assignment in script (no trailing-space defect).

## Log
- 2026-12-05 15:52 JST Lane started. Scratch: ~/workspace/openfallout3/step2-scratch-exe-14/
- Baseline + telemetry verified; waited for snapshot batch w31 lull; prev backup verified; build launched.
