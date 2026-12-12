# S2-EXE-12 Status — fo3_viewer EXE-12 milestone build

Scope: Build fo3_viewer release from INT-12 integration tree (A:\Project\openfo3-int6, HEAD 12498f1f8fa1e0e9f1fefec476bee247ea2b0fed), deploy to shortcut path A:\Project\openfo3-int6\target\release\fo3_viewer.exe, preserve EXE-11 as fo3_viewer_prev.exe. No code changes, no merges, no ledger edits, no pushes. Do NOT launch exe.
Contained verified-PASS census: 4,447.

## Stages
- [ ] Status file created (2026-12-05 ~15:03 JST)
- [x] Baseline verified (HEAD, clean tree, live exe = EXE-11 size/hash)
- [x] Slot check + telemetry before
- [x] Prev backup copied + hash-verified BEFORE build
- [x] Build launched (detached WMI, CARGO_BUILD_JOBS=3)
- [x] Build finished, result + wall time
- [x] Deployed exe verified (size/SHA-256/timestamp), prev re-verified
- [x] Telemetry after
- [x] Final report

## Result (EXE-12 DEPLOYED)
- Build: cargo build --release -p fo3_viewer, EXIT=0, cargo wall 29.12 s (warm target dir; done marker ELAPSED_SEC=29.2). Log tail: "Finished `release` profile [optimized] target(s) in 29.12s", warnings only.
- Deployed exe: A:\Project\openfo3-int6\target\release\fo3_viewer.exe = 10,958,848 bytes, SHA-256 757917AEFF1EB6364E3D2D31B695FA2D41299138B60869C046459AC17DD7C439, LastWriteTime 2026-12-05 15:04:32 JST. New hash != EXE-11 (fresh binary confirmed).
- Prev re-verified AFTER build: fo3_viewer_prev.exe = 10,958,848 bytes, SHA-256 64D9D6480CB8C301B7CA2FA0B0924BA009002C830F0452591D0677DA73D5FD24 = EXE-11. PASS.
- Telemetry after: RAM used 36.6%; GPU 42.55 C, util 2%, VRAM 1591/8188 MiB; A: free 107.0 GB, C: free 30.9 GB (both >= 30 GB floor).
- Exe NOT launched. No code changes, no merges, no ledger edits, no pushes.

## Verified facts
- Baseline: HEAD 12498f1f8fa1e0e9f1fefec476bee247ea2b0fed, git status clean, live exe 10,958,848 bytes, SHA-256 64D9D6480CB8C301B7CA2FA0B0924BA009002C830F0452591D0677DA73D5FD24 (= EXE-11). PASS.
- Telemetry before: no cargo/rustc processes running (slot free); RAM used 35.1%; GPU 42.6 C, util 2%, VRAM 1591/8188 MiB; A: free 107.5 GB, C: free 30.9 GB (both >= 30 GB floor; C: close to floor, noted).
- Prev backup BEFORE build: fo3_viewer_prev.exe = 10,958,848 bytes, SHA-256 64D9D6480CB8C301B7CA2FA0B0924BA009002C830F0452591D0677DA73D5FD24 = EXE-11. PASS.
- Build script: A:\Project\openfo3-re\staging\build-exe12.ps1, SHA-256 F6A64CC62899C0FCEF5E359E7794CF377EEC2B46147FAB099CA092E1E841268E (local == PC). Logs: A:\tmp\exe12-build.log, done marker A:\tmp\exe12-done.txt.
- Build launched 2026-12-05 15:04:03 JST via WMI Win32_Process.Create, ReturnValue=0, PID 26420.

## Log
- Lane started.
- Build running; polling for done marker.
