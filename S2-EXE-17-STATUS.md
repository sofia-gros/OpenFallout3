# S2-EXE-17 — fo3_viewer release build EXE-17 milestone

Started: 2026-12-05 16:42 JST — Completed: 2026-12-05 ~16:45 JST
Lane: S2-EXE-17
Task: ONE release build of fo3_viewer from A:\Project\openfo3-int6, branch port/int-20261205, HEAD 39d7d22f33508c211e3f23b62c71186a2c4fe550 (INT-17: ACC-4 merged), contained 4,997. Deploy to shortcut path A:\Project\openfo3-int6\target\release\fo3_viewer.exe, backing up previous (EXE-16) first.
Owner pre-authorization: git/build/test on project worktrees via PC SSH (2026-11-26 / 2026-12-04). Local only, NO pushes.

## Result: PASS — EXE-17 deployed
- ONE release build, BUILD_EXIT=0, real recompilation (NOT a freshness no-op): cargo compiled fo3_esm, fo3_gamebryo_core, fo3_script, fo3_nif, fo3_physics, fo3_render, fo3_navigation, fo3_ui, fo3_viewer and relinked fo3_viewer.exe (new SHA-256, new LastWriteTime), as expected since INT-17 changed sources.
- Deployed exe hash differs from EXE-16 (73129436… vs A547CAB3…); size coincidentally identical at 10,957,824 bytes.

## Stage 0 — Source verification + telemetry (FIRST HEAD verification)
- HEAD verification #1 (lane start, ~16:42 JST): PASS — 39d7d22f33508c211e3f23b62c71186a2c4fe550 == expected; branch port/int-20261205; tree clean (git status --porcelain empty)
- PC process check #1: NO_CARGO_RUSTC — no verification batches running, no wait needed
- Telemetry before: RAM free 20.61 GB / 31.92 GB total; A: free 97.95 GB; C: free 30.86 GB (both >= 30 GB floor; C: tight as usual); GPU temp 36.81 C, memory 1591/8188 MiB
- Existing shortcut exe before backup: size 10,957,824 bytes, LastWriteTime 2026-12-05 16:23:47, SHA-256 A547CAB35856FE4E231A682D8E03D08E8543456487BDFDA1298ECEE63D253CA3 == expected EXE-16 hash (PASS)

## Hardening checks
- HEAD verification #2 (immediately before build, after backup, ~16:42 JST): PASS — HEAD still 39d7d22f33508c211e3f23b62c71186a2c4fe550, tree clean; NO_CARGO_RUSTC confirmed again. Build proceeded.
- HEAD verification #3 (after build, ~16:44 JST): PASS — HEAD still 39d7d22, tree clean.

## Backup
- Status: PASS
- Copied A:\Project\openfo3-int6\target\release\fo3_viewer.exe -> fo3_viewer_prev.exe BEFORE building (exactly one previous generation kept)
- Backup SHA-256 before build: A547CAB35856FE4E231A682D8E03D08E8543456487BDFDA1298ECEE63D253CA3 == expected EXE-16 hash, size 10,957,824 bytes (PASS)
- Backup SHA-256 re-verified AFTER build: A547CAB35856FE4E231A682D8E03D08E8543456487BDFDA1298ECEE63D253CA3 (unchanged, PASS)

## Build
- Status: PASS — BUILD_EXIT=0
- Script: A:\Project\openfo3-re\staging\exe17-build.ps1 (ASCII-only, SHA-256 299bf0f17cd98212067b1d9a16b2a2679342dc5e0c147f29b49c5d958fbb50b7, verified identical VM/PC); launched via WMI Win32_Process Create PID 19104, windowless/background; CARGO_BUILD_JOBS=3 via $env: assignment in script
- Command: C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer from A:\Project\openfo3-int6 (its own target dir)
- Window: START 2026-12-05 16:42:40 -> END 16:43:47; ELAPSED_SEC=66.8 (cargo: Finished release in 1m 06s)
- Log: A:\tmp\s2exe17-build.log (copy in ~/workspace/openfallout3/step2-scratch-exe-17/s2exe17-build.log)

## Deployed exe (shortcut path)
- Path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe
- Size: 10,957,824 bytes
- SHA-256: 731294368AE69D273999AA82F4D961EEFEFADB321755462BFAB787C8AFE1ECF6
- LastWriteTime: 2026-12-05 16:43:47
- Contained: 4,997 (INT-17, HEAD 39d7d22)

## Telemetry after
- RAM free 20.20 GB / 31.92 GB; A: free 97.52 GB; C: free 30.90 GB (still >= 30 GB floor)

## Log
- 16:42 JST: status file written (early-status rule)
- ~16:42 JST: HEAD verification #1 PASS, telemetry PASS, NO_CARGO_RUSTC (no wait), existing exe hash == EXE-16 expected hash
- ~16:42 JST: backup to fo3_viewer_prev.exe, hash verified == A547CAB3… (PASS); HEAD verification #2 PASS (unmoved, clean), NO_CARGO_RUSTC
- 16:42:40–16:43:47 JST (PC clock in log): build ran via WMI PID 19104, BUILD_EXIT=0, real recompilation of 9 crates, Finished in 1m 06s
- ~16:44 JST: post-build verification — HEAD #3 PASS, deployed exe size/hash/LastWrite recorded, prev backup hash re-verified == A547CAB3…, telemetry after recorded. DONE.
