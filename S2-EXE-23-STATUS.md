# S2-EXE-23 STATUS — EXE MILESTONE #23

- Lane: S2-EXE-23 (exe-milestone)
- Started: 2026-12-05 21:23 JST
- Target tree: A:\Project\openfo3-int6
- Expected HEAD: e4ba0ba889e2bc371f396ab9e2c64cc6f89b689b
- Contained verified-PASS: 5,279
- Prior deployed: EXE-22, SHA-256 435E8394C1984F2D50990542590DBEF9068D52E2ADD0F5388C9EC9A998124D8A, 10,959,872 bytes
- Deploy path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe
- Backup path: A:\Project\openfo3-int6\target\release\fo3_viewer_prev.exe

## Log
- 21:23 status file created; starting HEAD verify + backup + telemetry.
- HEAD verified e4ba0ba889e2bc371f396ab9e2c64cc6f89b689b, tree clean. Telemetry pre: A free 123,558,105,088 B, C free 34,880,647,168 B (both >=30GB floor), RAM free ~23,365,112 KB, GPU 1090/8188 MiB 37.95C. No cargo/rustc running (slot clear).
- Backup done: fo3_viewer_prev.exe SHA-256 = 435E8394C1984F2D50990542590DBEF9068D52E2ADD0F5388C9EC9A998124D8A verified (= EXE-22), 10,959,872 B.
- Launching release build (CARGO_BUILD_JOBS=2, real cargo.exe, foreground SSH).
- BUILD PASS: Finished release profile in 1m 24s, exit 0, warnings only.
- DEPLOYED EXE-23: A:\Project\openfo3-int6\target\release\fo3_viewer.exe, timestamp 2026-12-05 21:25:07 JST, 10,955,264 bytes, SHA-256 A09457B41C31121F3D6D3EC2A7BA1193E33631464EBEB69DEEAA3BAAC1E83435.
- Prev re-verified after build: fo3_viewer_prev.exe SHA-256 = 435E8394C1984F2D50990542590DBEF9068D52E2ADD0F5388C9EC9A998124D8A (= EXE-22). HEAD re-verified e4ba0ba after build.
- Telemetry post: A free 123,465,011,200 B, C free 34,877,157,376 B (both >=30GB floor), RAM free 23,073,448 KB, GPU 1090/8188 MiB 37.26C.
- Contained verified-PASS: 5,279. Milestone recorded in STEP2-STATUS.md. DONE.
