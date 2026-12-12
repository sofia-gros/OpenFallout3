# S2-EXE-21 STATUS — fo3_viewer EXE milestone #21

- Lane: S2-EXE-21 (PC lane, OpenFallout3 STEP 2)
- Started: 2026-12-05 20:07 JST
- Scope: Rebuild fo3_viewer release exe from integration tree after INT-26 and deploy to owner's shortcut path. No ledger edits, no source changes, no pushes/GitHub writes.
- Integration tree: A:\Project\openfo3-int6, branch port/int-20261205
- Expected int6 HEAD: 0865b66c5718b03d8a08e8b45982f57b573be767 (INT-26)
- Contained verified-PASS in this build: 5,121 (up from 5,104 at EXE-20)
- Deploy target: A:\Project\openfo3-int6\target\release\fo3_viewer.exe
- Previous generation: A:\Project\openfo3-int6\target\release\fo3_viewer_prev.exe
- Previous exe (EXE-20): SHA-256 3A58CCD7E159D4197DEFAE3C0E0C57DC5229347094AF1B33A6DA7F4767ACE715, 10,959,872 bytes, exe timestamp 2026-12-05 19:50:43 JST

## Progress
- [x] Status file created
- [x] Verify int6 HEAD == 0865b66... and clean tree (1/3 at start)
- [x] Verify current deployed exe SHA-256 == EXE-20 3A58CCD7...
- [x] Backup current exe to fo3_viewer_prev.exe and hash-verify backup
- [x] Telemetry (RAM free, A:/C: free >=30GB, GPU, other cargo/rustc)
- [x] Re-verify HEAD immediately before build (2/3)
- [x] Build cargo build --release -p fo3_viewer (CARGO_BUILD_JOBS=3)
- [x] Record new exe size/hash/timestamp; verify prev exe hash after build; re-verify HEAD (3/3)

## RESULT — EXE-21 DEPLOYED OK (2026-12-05)
- Contained verified-PASS: 5,121 (INT-26, int6 @ 0865b66)
- Build: cargo build --release -p fo3_viewer, CARGO_BUILD_JOBS=3, int6 own target dir on A: — SUCCESS, exit 0, cargo "Finished release profile in 58.96s" (wall ~62 s incl. SSH). Warnings only (52 warnings in fo3_viewer bin), no errors. Log: A:\tmp\exe21-build.log on PC.
- HEAD checks: start / immediately-before-build / after-build — all 0865b66c5718b03d8a08e8b45982f57b573be767, tree clean each time.
- NEW deployed exe: A:\Project\openfo3-int6\target\release\fo3_viewer.exe — 10,959,872 bytes, LastWriteTime 2026-12-05 20:22:11, SHA-256 3EE92A98AD19EB7E854B5067A2CB2F5E6415A5776095262FA964D4A52A4C4C71
- Prev verifications: before build current exe = 3A58CCD7E159D4197DEFAE3C0E0C57DC5229347094AF1B33A6DA7F4767ACE715 (EXE-20) OK; backup fo3_viewer_prev.exe after copy = same hash OK; AFTER build fo3_viewer_prev.exe STILL = 3A58CCD7E159D4197DEFAE3C0E0C57DC5229347094AF1B33A6DA7F4767ACE715 (10,959,872 bytes) OK.
- Telemetry before build: RAM free 22.51 GB / 31.92 GB (22.78 GB at build launch); A: free 79.77 GB, C: free 32.50 GB; GPU util 6%, mem 1105/8188 MiB.
- Slot wait: at first check other verification work was running (cargo test -p fo3_gamebryo_core x2, cargo test -p fo3_combat x2, rustc into A:\tmp\s2t-w53\debug — snapshot batch w53). Waited ~14 min polling until cargo/rustc count reached 0, then re-verified HEAD and launched the build into the free slot (no stacking).
- Post-build disks: A: free 74.16 GB, C: free 32.50 GB — both above 30 GB floor.
- No ledger edits, no source changes, no pushes / no GitHub writes. Done.

## Log
- 20:07 JST lane start, status file written.
- Pre-state verified (check 1/3): HEAD=0865b66c5718b03d8a08e8b45982f57b573be767 OK, branch port/int-20261205, git status clean (empty porcelain).
- Current deployed exe: SHA-256 3A58CCD7E159D4197DEFAE3C0E0C57DC5229347094AF1B33A6DA7F4767ACE715 MATCHES EXE-20, size 10,959,872, timestamp 2026-12-05 19:50:43.
- Telemetry before build: RAM free 22.51 GB / 31.92 GB; A: free 79.77 GB, C: free 32.50 GB (both >=30 GB floor); GPU util 6%, mem 1105/8188 MiB.
- Other work running at first check: cargo test -p fo3_gamebryo_core x2 and cargo test -p fo3_combat x2, rustc compiling into A:\tmp\s2t-w53\debug (snapshot batch w53) — heavy release build waited for a free slot per procedure (~14 min of polling; counts fluctuated 1-7, then 0).
- Backup done BEFORE build: fo3_viewer_prev.exe hash 3A58CCD7E159D4197DEFAE3C0E0C57DC5229347094AF1B33A6DA7F4767ACE715, size 10,959,872 — verified == EXE-20.
- Check 2/3 immediately before build (after wait): HEAD=0865b66c5718b03d8a08e8b45982f57b573be767, clean, cargo/rustc count 0, RAM free 22.78 GB, A: 75.42 GB, C: 32.50 GB.
- Build launched 20:21 JST: SUCCESS exit 0, cargo finished in 58.96s.
- Check 3/3 after build: HEAD=0865b66c5718b03d8a08e8b45982f57b573be767, clean. New exe 3EE92A98AD19EB7E854B5067A2CB2F5E6415A5776095262FA964D4A52A4C4C71 / 10,959,872 bytes / 2026-12-05 20:22:11. Prev exe unchanged 3A58CCD7... Post-build disks A: 74.16 GB, C: 32.50 GB.
