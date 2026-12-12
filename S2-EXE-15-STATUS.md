# S2-EXE-15 STATUS

- Lane: S2-EXE-15 (PC lane)
- Started: 2026-12-05 16:15 JST (task time; VM clock 07:15 UTC)
- Source: A:\Project\openfo3-int6, branch port/int-20261205
- Expected HEAD: 1cba3f1dd51b15842c0b723f1f064870b6e3eed9 (INT-15 final)
- Contained verified-PASS: 4,882 (per S2-INT-15-STATUS.md)
- Deploy target: A:\Project\openfo3-int6\target\release\fo3_viewer.exe
- Expected prev (EXE-14) SHA-256: A55557895BC029DF3AF4066363C784F86C96734643C656437DCE54F371DAD53F

## Stages
- [x] Source verification (HEAD / branch / clean tree)
- [x] Process check (waited for verification queue to drain)
- [x] Telemetry before (RAM, GPU, A:/C: free >=30 GB)
- [x] Backup current exe -> fo3_viewer_prev.exe + hash verify
- [x] Release build (cargo build --release, CARGO_BUILD_JOBS=3, windowless)
- [x] Post-build: size/hash/duration, prev hash re-verify

## RESULT — EXE-15 DEPLOYED (2026-12-05 16:23 JST)
- Build: SUCCESS, cargo exit 0, duration 64 s (cargo: Finished release in 1m 03s; warnings only)
- New exe: A:\Project\openfo3-int6\target\release\fo3_viewer.exe
  - Size: 10,957,824 bytes
  - LastWrite: 2026-12-05 16:23:47 JST
  - SHA-256: A547CAB35856FE4E231A682D8E03D08E8543456487BDFDA1298ECEE63D253CA3
- Prev backup: fo3_viewer_prev.exe SHA-256 A55557895BC029DF3AF4066363C784F86C96734643C656437DCE54F371DAD53F — verified BEFORE build, as backup, and AGAIN after build (unchanged, = EXE-14)
- Contained verified-PASS: 4,882
- Post-build disks: A: free 107,180,654,592 B; C: free 33,141,559,296 B (30.87 GiB) — both >=30 GB floor. GPU post: 36.81 C.
- Build log: ~/workspace/openfallout3/step2-scratch-exe-15/build.log

## Verification (16:17 JST)
- HEAD: 1cba3f1dd51b15842c0b723f1f064870b6e3eed9 — MATCHES expected INT-15 final
- Branch: port/int-20261205 — MATCHES
- Tree: clean (git status --porcelain empty)
- Current shortcut exe: 10,958,848 bytes, LastWrite 2026-12-05 15:54:36, SHA-256 A55557895BC029DF3AF4066363C784F86C96734643C656437DCE54F371DAD53F — MATCHES EXE-14 expected hash
- Telemetry: RAM free 21,132,832 KB / total 33,475,028 KB (~20.2 GiB free); GPU 38.01 C, power [N/A], VRAM 1591/8188 MiB; A: free 108,139,986,944 B (~100.7 GiB); C: free 33,144,598,528 B (30.87 GiB) — both >=30 GB floor, C: close to floor but passing
- PROCESS WAIT: cargo/rustc RUNNING at check time — PID 26840 `cargo test -p fo3_esm`, PID 4188 `cargo test -p fo3_gamebryo_core extra_data`, PID 20152 rustc (out-dir A:\tmp\s2gfg-target\debug\...) = snapshot/verification batch mid-flight. Per slot discipline, WAITING before building.

## Wait + Backup
- Waited 16:17-16:22 JST: verification queue batches (fo3_esm, fo3_gamebryo_core extra_data / A:\tmp\s2gfg-target, then fo3_combat) finished; process list clear and stable for 2 full minutes (16:19:59-16:21:59 JST, 6 consecutive empty checks).
- 16:22 JST backup done: fo3_viewer.exe -> fo3_viewer_prev.exe; prev SHA-256 = A55557895BC029DF3AF4066363C784F86C96734643C656437DCE54F371DAD53F — MATCHES EXE-14 expected.
- Pre-build disks re-checked: A: free 107,593,744,384 B; C: free 33,142,538,240 B (30.87 GiB) — both >=30 GB floor.

## Log
- 16:15 JST lane started, early status written. Verification in progress.
- 16:17 JST source+telemetry verified OK; competing cargo/rustc detected, entering wait loop.
- 16:22 JST queue clear (stable 2 min); backup + prev hash verified; launching release build.
- 16:23 JST build SUCCESS (64 s, exit 0); new exe hash/size recorded; prev hash re-verified unchanged. EXE-15 complete.
