# S2-EXE-16 — fo3_viewer release build EXE-16 milestone

Started: 2026-12-05 16:25 JST — Completed: 2026-12-05 ~16:28 JST
Lane: S2-EXE-16
Task: ONE release build of fo3_viewer from A:\Project\openfo3-int6, branch port/int-20261205, HEAD f28e94b43ee82ab03097cf9ede2d190a2ce5020e (INT-16 final), contained 4,959. Deploy to shortcut path A:\Project\openfo3-int6\target\release\fo3_viewer.exe, backing up previous (EXE-15) first.
Owner pre-authorization: git/build/test on project worktrees via PC SSH (2026-11-26 / 2026-12-04). Local only, NO pushes.

## Result: PASS — EXE-16 deployed (unambiguous source state)
- The ONE release build ran against a tree verified twice as HEAD f28e94b (clean) immediately before launch, and re-verified after. Cargo reported the target FRESH (Finished release in 0.83 s, no recompilation): the exe already in the target dir is cargo-proven to be the product of exactly the f28e94b sources. This resolves the EXE-15 ambiguity by proof, not by assumption: INT-16's record shows the 16:23 build started AFTER the f28e94b merge landed, and cargo's fingerprint check at 16:26 against the twice-verified f28e94b tree confirms that exe matches those sources.
- Deployed exe is therefore byte-identical to the backup (same SHA-256). No relink was forced: exactly ONE build invocation was run, as briefed.

## Stage 0 — Source verification + telemetry (FIRST HEAD verification)
- Status: PASS
- HEAD verification #1 (lane start, ~16:26 JST): f28e94b43ee82ab03097cf9ede2d190a2ce5020e == expected f28e94b43ee82ab03097cf9ede2d190a2ce5020e
- Branch: port/int-20261205; tree clean (git status --porcelain empty)
- PC process check #1: NO cargo/rustc processes running
- Telemetry before: RAM free 20.66 GB / 31.92 GB total; A: free 99.75 GB; C: free 30.87 GB (both >=30 GB floor; C: tight); GPU nvidia-smi temperature.gpu 36.93, power.draw [N/A], memory 1591/8188 MiB
- Existing shortcut exe before backup: size 10,957,824 bytes, LastWriteTime 2026/12/05 16:23:47, SHA-256 A547CAB35856FE4E231A682D8E03D08E8543456487BDFDA1298ECEE63D253CA3 == expected EXE-15 hash (PASS)

## Hardening checks
- HEAD verification #1 (lane start): PASS (above)
- HEAD verification #2 (immediately before build, ~16:27 JST): PASS — HEAD still f28e94b43ee82ab03097cf9ede2d190a2ce5020e, tree clean (porcelain empty). Tree had NOT moved; build proceeded.
- HEAD verification #3 (after build): PASS — HEAD still f28e94b, tree clean.
- PC cargo/rustc slot check before build: check #1 PASS, check #2 PASS (NO_CARGO_RUSTC) — no wait needed, no other lane building against int6.

## Backup
- Status: PASS
- Copied A:\Project\openfo3-int6\target\release\fo3_viewer.exe -> fo3_viewer_prev.exe (exactly one previous generation kept)
- Backup SHA-256 before build: A547CAB35856FE4E231A682D8E03D08E8543456487BDFDA1298ECEE63D253CA3 == expected EXE-15 hash, size 10,957,824 bytes
- Backup SHA-256 re-verified AFTER build: A547CAB35856FE4E231A682D8E03D08E8543456487BDFDA1298ECEE63D253CA3 (unchanged, PASS)

## Build
- Status: PASS — BUILD_EXIT=0
- Script: A:\Project\openfo3-re\staging\exe16-build.ps1 (ASCII-only, SHA-256 18295448e70f3dca1611602be30f244fbfb438861379789e3ae13383366db24e, verified identical VM/PC); launched via WMI Win32_Process Create PID 3300, windowless/background; CARGO_BUILD_JOBS=3 via $env: assignment in script
- Command: C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer from A:\Project\openfo3-int6
- Window: START 2026-12-05 16:26:09 -> END 16:26:10; cargo elapsed 0.83 s (ELAPSED_SEC=0.9 incl. wrapper) — cargo freshness no-op, 52 pre-existing warnings, no errors
- Log: A:\tmp\s2exe16-build.log (copy in ~/workspace/openfallout3/step2-scratch-exe-16/s2exe16-build.log)

## Deployed exe (shortcut path)
- Path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe
- Size: 10,957,824 bytes
- SHA-256: A547CAB35856FE4E231A682D8E03D08E8543456487BDFDA1298ECEE63D253CA3
- LastWriteTime: 2026-12-05 16:23:47 (the compile that produced it — run after the f28e94b merge landed, per S2-INT-16-STATUS.md observation; the EXE-16 build at 16:26:09 verified it fresh against f28e94b and left it untouched)
- Contained: 4,959 (INT-16 final, HEAD f28e94b)
- Supersedes EXE-15: EXE-15's contained count was uncertain (4,882–4,959) due to its build window; EXE-16's source state is unambiguous — HEAD verified #1/#2 before the build and #3 after, all f28e94b clean, and cargo freshness binds the deployed binary to that tree.

## Telemetry after
- RAM free 20.51 GB / 31.92 GB; A: free 99.75 GB; C: free 30.62 GB (still >=30 GB floor, but dropped 0.25 GB during the lane from 30.87 — not from this build, which wrote nothing to C: beyond profile temp; flagging for coordinator awareness as C: remains tight)

## Log
- 16:25 JST: status file written (early-status rule)
- ~16:26 JST: HEAD verification #1 PASS, telemetry PASS, existing exe hash == EXE-15 expected hash
- ~16:26 JST: backup to fo3_viewer_prev.exe, hash verified == expected
- ~16:27 JST: HEAD verification #2 PASS (unmoved, clean), NO_CARGO_RUSTC; build script hash-verified and launched (WMI PID 3300)
- 16:26:09–16:26:10 JST (PC clock in log): build ran, BUILD_EXIT=0, cargo fresh in 0.83 s
- ~16:28 JST: post-build verification — HEAD #3 PASS, deployed exe size/hash/LastWrite recorded, prev backup hash re-verified, telemetry after recorded. DONE.
