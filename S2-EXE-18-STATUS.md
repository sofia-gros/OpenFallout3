# S2-EXE-18 — EXE milestone #18 STATUS
- Lane start: 2026-12-05 17:33 JST (task time)
- Target: PC worktree A:\Project\openfo3-int6, HEAD b206d0e29155f889e0cf99ab57c4dea61b04001c (INT-19R), contained verified-PASS 5,030
- Stage: STARTED — pre-state verification in progress
- Pre-state (2026-12-05 ~17:34 JST): HEAD=b206d0e29155f889e0cf99ab57c4dea61b04001c OK, git status clean, NO cargo/rustc processes running
- Disks: A: free 101,384,966,144 B (~94.4 GiB), C: free 32,754,884,608 B (~30.51 GiB) — both above 30 GB floor, C: watched, nothing build-related written to C:
- RAM free ~19.6 GB / 33.5 GB total; GPU 49.6 C, 1989/8188 MiB, 27%
- Current deployed exe: 10,957,824 B, SHA-256 731294368AE69D273999AA82F4D961EEFEFADB321755462BFAB787C8AFE1ECF6 — MATCHES EXE-17 expected hash OK
- Stage: backup to fo3_viewer_prev.exe in progress
- Backup done: fo3_viewer_prev.exe = 10,957,824 B, SHA-256 731294368AE69D273999AA82F4D961EEFEFADB321755462BFAB787C8AFE1ECF6 — MATCHES EXE-17 OK (before build)
- Stage: re-verifying HEAD immediately before build launch
- HEAD re-verified immediately before build: b206d0e, clean tree OK (2nd check)
- Running: cargo build --release -p fo3_viewer (CARGO_BUILD_JOBS=3, target=A:\Project\openfo3-int6\target), started 2026-12-05 ~17:36 JST via SSH session-0 (windowless)
- Mid-build (~17:36 JST): cargo (PID 6980) + rustc (PID 17896) actively compiling — real recompilation in progress; RAM free ~19.5 GB, A: free 101,340,581,888 B, C: free 35,732,496,384 B, GPU 51.2 C
- Running: cargo build --release -p fo3_viewer since ~17:35 JST, log A:\tmp\exe18-build.log

## RESULT — EXE-18 DEPLOYED OK (2026-12-05 17:37 JST)
- Contained verified-PASS: 5,030 (INT-19R merge b206d0e)
- Build: cargo build --release -p fo3_viewer, CARGO_BUILD_JOBS=3, int6 own target dir — SUCCESS, exit 0, cargo "Finished release profile in 1m 09s" (wall ~73 s incl. SSH). Real recompilation confirmed: fo3_esm, fo3_gamebryo_core, fo3_ui, fo3_nif, fo3_render, fo3_physics, fo3_navigation, fo3_script, fo3_viewer all recompiled (warnings only, no errors). Log: A:\tmp\exe18-build.log on PC.
- HEAD checks: start / immediately-before-build / after-build — all b206d0e29155f889e0cf99ab57c4dea61b04001c, tree clean each time (3rd check post-build OK)
- NEW deployed exe: A:\Project\openfo3-int6\target\release\fo3_viewer.exe — 10,957,824 B, LastWriteTime 2026-12-05 17:35:32 JST, SHA-256 4B2605D585F9D778C647E2BA5E1B45AE25F6E8AEAD48777E927FBE7DF1B40FD4
- Prev verifications: before build current exe = 731294368AE69D273999AA82F4D961EEFEFADB321755462BFAB787C8AFE1ECF6 OK; backup fo3_viewer_prev.exe after copy = same hash OK; AFTER build fo3_viewer_prev.exe STILL = 731294368AE69D273999AA82F4D961EEFEFADB321755462BFAB787C8AFE1ECF6 (10,957,824 B) OK
- Post-build disks: A: free 101,325,508,608 B, C: free 35,720,663,040 B — both above 30 GB floor
- No pushes / no GitHub writes. Done.
