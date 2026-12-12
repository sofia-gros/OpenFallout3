# S2-EXE-19 — EXE milestone #19 STATUS
- Lane start: 2026-12-05 19:23 JST (task time)
- Scope: rebuild fo3_viewer (release) from integration tree A:\Project\openfo3-int6 and deploy to owner's shortcut path. No ledger edits, no source changes, no pushes.
- Integration tree: A:\Project\openfo3-int6, branch port/int-20261205, HEAD 2a273f9ae072ba94471b7d3d4e79415b330a966d (INT-24)
- Contained verified-PASS in this build: 5,078 (up from 5,030 at EXE-18)
- Deploy target: A:\Project\openfo3-int6\target\release\fo3_viewer.exe
- Previous generation: A:\Project\openfo3-int6\target\release\fo3_viewer_prev.exe (exactly one previous generation)
- Expected current deployed exe (EXE-18): SHA-256 4B2605D585F9D778C647E2BA5E1B45AE25F6E8AEAD48777E927FBE7DF1B40FD4, 10,957,824 B, built from int6 @ b206d0e
- Build invocation (same as EXE-18): cargo build --release -p fo3_viewer, CARGO_BUILD_JOBS=3, target = int6 own target dir on A:, cargo = C:\Users\metal\.cargo\bin\cargo.exe, windowless via SSH session-0
- Stage: STARTED — pre-state verification in progress
- Pre-state (2026-12-05 ~19:25 JST): HEAD=2a273f9ae072ba94471b7d3d4e79415b330a966d OK, git status clean, NO cargo/rustc processes running (free slot)
- Telemetry: RAM free ~16,657 MB / 32,690 MB; A: free 84.56 GB, C: free 32.75 GB — both above 30 GB floor (C: watched); GPU 50.5 C, 3564/8188 MiB
- Current deployed exe: 10,957,824 B, SHA-256 4B2605D585F9D778C647E2BA5E1B45AE25F6E8AEAD48777E927FBE7DF1B40FD4 — MATCHES EXE-18 expected hash OK
- Backup done: fo3_viewer_prev.exe = 10,957,824 B, SHA-256 4B2605D585F9D778C647E2BA5E1B45AE25F6E8AEAD48777E927FBE7DF1B40FD4 — MATCHES EXE-18 OK (before build)
- Stage: re-verifying HEAD immediately before build launch
- HEAD re-verified immediately before build: 2a273f9, clean tree OK (2nd check)
- Running: cargo build --release -p fo3_viewer (CARGO_BUILD_JOBS=3, target=A:\Project\openfo3-int6\target), started 2026-12-05 ~19:27 JST via SSH session-0 (windowless), log A:\tmp\exe19-build.log
- Mid-build: cargo + 4x rustc actively compiling — real recompilation in progress (warnings only in log)

## RESULT — EXE-19 DEPLOYED OK (2026-12-05 19:29 JST)
- Contained verified-PASS: 5,078 (INT-24 merge 2a273f9)
- Build: cargo build --release -p fo3_viewer, CARGO_BUILD_JOBS=3, int6 own target dir — SUCCESS, exit 0, cargo "Finished release profile in 1m 07s" (wall ~71 s incl. SSH). Warnings only, no errors. Log: A:\tmp\exe19-build.log on PC.
- HEAD checks: start / immediately-before-build / after-build — all 2a273f9ae072ba94471b7d3d4e79415b330a966d, tree clean each time (3rd check post-build OK)
- NEW deployed exe: A:\Project\openfo3-int6\target\release\fo3_viewer.exe — 10,957,824 B, LastWriteTime 2026-12-05 19:25:44 JST, SHA-256 DD78E3055E30E59CC9244DB0A7E25CA090EDC3A209CC32B8B85FDEDC6A930673
- Prev verifications: before build current exe = 4B2605D585F9D778C647E2BA5E1B45AE25F6E8AEAD48777E927FBE7DF1B40FD4 OK; backup fo3_viewer_prev.exe after copy = same hash OK; AFTER build fo3_viewer_prev.exe STILL = 4B2605D585F9D778C647E2BA5E1B45AE25F6E8AEAD48777E927FBE7DF1B40FD4 (10,957,824 B) OK
- Telemetry before build: RAM free ~16,657 MB / 32,690 MB; A: free 84.56 GB, C: free 32.75 GB; GPU 50.5 C, 3564/8188 MiB; no other cargo/rustc running (free slot)
- Post-build disks: A: free 84.41 GB, C: free 32.75 GB — both above 30 GB floor
- No pushes / no GitHub writes. Done.
