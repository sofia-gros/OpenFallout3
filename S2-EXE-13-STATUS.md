# S2-EXE-13 Status — fo3_viewer EXE-13 milestone build

Scope: Build fo3_viewer release from INT-13B integration tree (A:\Project\openfo3-int6, branch port/int-20261205, HEAD b26b6d51832f6dac1ff0cc5663fecba145d5cded), deploy to shortcut path A:\Project\openfo3-int6\target\release\fo3_viewer.exe, preserve EXE-12 as fo3_viewer_prev.exe. No code changes, no merges, no ledger edits, no pushes. Do NOT launch exe.
Contained verified-PASS census: 4,774.
Expected current exe (EXE-12): 10,958,848 bytes, SHA-256 757917AEFF1EB6364E3D2D31B695FA2D41299138B60869C046459AC17DD7C439.

## Stages
- [x] Status file created (2026-12-05 15:40 JST lane start)
- [x] Baseline verified (HEAD, clean tree, live exe = EXE-12 size/hash)
- [x] Slot check + telemetry before
- [x] Prev backup copied + hash-verified BEFORE build
- [x] Build launched (detached WMI, CARGO_BUILD_JOBS=3)
- [x] Build finished, result + wall time
- [x] Deployed exe verified (size/SHA-256/timestamp), prev re-verified
- [x] Telemetry after
- [x] Final report

## Result (EXE-13 DEPLOYED)
- Timestamp: 2026-12-05 15:43:10 JST (exe LastWriteTime); build launched 2026-12-05 15:42 JST.
- Contained verified-PASS: 4,774.
- Build: cargo build --release -p fo3_viewer, EXIT=0, ELAPSED_SEC=62.3 (done marker). Log tail: "Finished `release` profile [optimized] target(s) in 1m 02s", warnings only (52 warnings in fo3_viewer bin).
- Deployed exe: A:\Project\openfo3-int6\target\release\fo3_viewer.exe = 10,958,848 bytes, SHA-256 C216835BE87A420C4CF08579D7AB3525F5FCC3BDA1BDCE37B1F05B1070C6B902, LastWriteTime 2026-12-05 15:43:10 JST. New hash != EXE-12 (fresh binary confirmed).
- Prev re-verified AFTER build: fo3_viewer_prev.exe = 10,958,848 bytes, SHA-256 757917AEFF1EB6364E3D2D31B695FA2D41299138B60869C046459AC17DD7C439 = EXE-12. PASS.
- Telemetry after: RAM used 35.4%; GPU 39.51 C, util 3%, VRAM 1591/8188 MiB; A: free 104.4 GB, C: free 30.9 GB (both >= 30 GB floor).
- Tree after build: HEAD still b26b6d51832f6dac1ff0cc5663fecba145d5cded, git status clean.
- Exe NOT launched. No code changes, no merges, no ledger edits, no pushes.

## Verified facts
- Baseline: HEAD b26b6d51832f6dac1ff0cc5663fecba145d5cded, branch port/int-20261205, git status --porcelain empty (clean). PASS.
- Live exe BEFORE build: 10,958,848 bytes, SHA-256 757917AEFF1EB6364E3D2D31B695FA2D41299138B60869C046459AC17DD7C439 (= EXE-12), LastWriteTime 2026-12-05 15:04:32. PASS.
- Prev BEFORE backup was EXE-11 (64D9D6480CB8C301B7CA2FA0B0924BA009002C830F0452591D0677DA73D5FD24).
- Telemetry before: no cargo/rustc processes running (slot free, no wait needed); RAM used 35.3%, free 20.65 GB; GPU 39.51 C, util 1%, VRAM 1591/8188 MiB; A: free 104.4 GB, C: free 30.9 GB (both >= 30 GB floor; C: close to floor, noted).
- Prev backup BEFORE build: copied live exe to fo3_viewer_prev.exe, verified 10,958,848 bytes, SHA-256 757917AEFF1EB6364E3D2D31B695FA2D41299138B60869C046459AC17DD7C439 = EXE-12. PASS.
- Build script: A:\Project\openfo3-re\staging\build-exe13.ps1, SHA-256 2655B9A2FF4E4B28A2DA5245DAC5DEADA940879FC8B6D7ACB9C8A3078A39D3F7 (local == PC). Logs: A:\tmp\exe13-build.log, done marker A:\tmp\exe13-done.txt.
- Build launched 2026-12-05 15:42 JST via WMI Win32_Process.Create, ReturnValue=0, PID 1756. CARGO_BUILD_JOBS=3 via $env assignment in script (no trailing-space defect).

## Log
- 2026-12-05 15:40 JST Lane started. Scratch: ~/workspace/openfallout3/step2-scratch-exe-13/
- Baseline + telemetry + prev backup verified, build launched, EXIT=0 in 62.3 s, deployed exe + prev verified, telemetry after recorded.
