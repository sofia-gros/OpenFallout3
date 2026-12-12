# S2-EXE-20 STATUS — fo3_viewer EXE milestone #20

- Lane: S2-EXE-20 (PC lane, OpenFallout3 STEP 2)
- Started: 2026-12-05 19:48 JST
- Scope: Rebuild fo3_viewer release exe from integration tree after INT-25 and deploy to owner's shortcut path. No ledger edits, no source changes, no pushes/GitHub writes.
- Integration tree: A:\Project\openfo3-int6, branch port/int-20261205
- Expected int6 HEAD: 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5 (INT-25)
- Contained verified-PASS in this build: 5,104 (up from 5,078 at EXE-19)
- Deploy target: A:\Project\openfo3-int6\target\release\fo3_viewer.exe
- Previous generation: A:\Project\openfo3-int6\target\release\fo3_viewer_prev.exe
- Previous exe (EXE-19): SHA-256 DD78E3055E30E59CC9244DB0A7E25CA090EDC3A209CC32B8B85FDEDC6A930673, 10,957,824 bytes, built from int6 @ 2a273f9

## Progress
- [x] Status file created
- [x] Verify int6 HEAD == 2b5a302 and clean tree
- [x] Verify current deployed exe SHA-256 == EXE-19 DD78E305…
- [x] Backup current exe to fo3_viewer_prev.exe and hash-verify backup
- [x] Telemetry (RAM free, A:/C: free >=30GB, GPU, other cargo/rustc)
- [x] Re-verify HEAD immediately before build
- [x] Build cargo build --release -p fo3_viewer (CARGO_BUILD_JOBS=3)
- [x] Record new exe size/hash/timestamp; verify prev exe hash after build

## RESULT — EXE-20 DEPLOYED OK (2026-12-05)
- Contained verified-PASS: 5,104 (INT-25, int6 @ 2b5a302)
- Build: cargo build --release -p fo3_viewer, CARGO_BUILD_JOBS=3, int6 own target dir on A: — SUCCESS, exit 0, cargo "Finished release profile in 1m 05s" (wall ~68 s incl. SSH). Warnings only, no errors. Log: A:\tmp\exe20-build.log on PC.
- HEAD checks: start / immediately-before-build / after-build — all 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5, tree clean each time.
- NEW deployed exe: A:\Project\openfo3-int6\target\release\fo3_viewer.exe — 10,959,872 bytes, LastWriteTime 2026-12-05 19:50:43, SHA-256 3A58CCD7E159D4197DEFAE3C0E0C57DC5229347094AF1B33A6DA7F4767ACE715
- Prev verifications: before build current exe = DD78E3055E30E59CC9244DB0A7E25CA090EDC3A209CC32B8B85FDEDC6A930673 (EXE-19) OK; backup fo3_viewer_prev.exe after copy = same hash OK; AFTER build fo3_viewer_prev.exe STILL = DD78E3055E30E59CC9244DB0A7E25CA090EDC3A209CC32B8B85FDEDC6A930673 (10,957,824 bytes) OK.
- Telemetry before build: RAM free 20.79 GB / 31.92 GB; A: free 81.82 GB, C: free 32.43 GB; GPU ~35 C, 12% util, 2100/8188 MiB; no other cargo/rustc running (free slot).
- Post-build disks: A: free 81.81 GB, C: free 32.45 GB — both above 30 GB floor.
- No ledger edits, no source changes, no pushes / no GitHub writes. Done.

## Log
- 19:48 JST lane start, status file written.
- Pre-state verified: HEAD=2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5 OK, branch port/int-20261205, git status clean (empty porcelain).
- Current deployed exe: SHA-256 DD78E3055E30E59CC9244DB0A7E25CA090EDC3A209CC32B8B85FDEDC6A930673 MATCHES EXE-19, size 10,957,824, timestamp 2026-12-05 19:25:44.
- Backup done BEFORE build: fo3_viewer_prev.exe hash DD78E3055E30E59CC9244DB0A7E25CA090EDC3A209CC32B8B85FDEDC6A930673, size 10,957,824 — verified.
- Telemetry before build: RAM free 20.79 GB / 31.92 GB; A: free 81.82 GB, C: free 32.43 GB (both >=30 GB floor); GPU ~35 C, 12% util, 2100/8188 MiB; NO cargo/rustc processes running (free slot for heavy build).
