# S2-EXE-22 STATUS — fo3_viewer exe update (EXE-22)

- Started: 2026-12-05 20:36 JST
- Target tree: A:\Project\openfo3-int6 @ 596de0d89f29dab5e70cea00e20720d54828e5b4 (branch port/int-20261205)
- Contained verified-PASS: 5,134
- Previous exe: EXE-21, contained 5,121, SHA-256 3EE92A98AD19EB7E854B5067A2CB2F5E6415A5776095262FA964D4A52A4C4C71, 10,959,872 bytes
- Deploy path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe

## Stages
- [x] Verify HEAD + clean tree + deployed exe hash — HEAD 596de0d OK, clean, branch port/int-20261205, deployed hash 3EE92A98... OK, size 10,959,872, timestamp 2026/12/05 20:22:11
- [x] Preserve prev exe + verify hash — prev copy hash 3EE92A98... OK, size 10,959,872
- [x] Slot check + telemetry (before) — telemetry BEFORE: FreeRAM 19,040 MB / 32,690 MB, A: 67.31 GB free, C: 32.48 GB free (both >=30 GB floor), GPU RTX 4060 1111/8188 MiB, 6%, ~44C. Slot: other lanes' cargo/rustc ran 20:36-20:47 (incl. cargo test -p fo3_esm / real_esm_test); waited until NO_CARGO_RUSTC confirmed ~20:49 JST, then proceeded.
- [x] Re-verify HEAD immediately before build — HEAD=596de0d89f29dab5e70cea00e20720d54828e5b4 confirmed in the same call that launched the build. Telemetry at launch: FreeRAM 20,473 MB, A: 63.39 GB free, C: 32.49 GB free.
- [x] Release build (CARGO_BUILD_JOBS=2, windowless) — attempt 1 (detached rustup-proxy Start-Process) produced no build (0-byte logs, exe untouched; logged above). Attempt 2: foreground SSH session-0 cargo build, HEAD 596de0d printed in the same command stream immediately before build; Finished release profile in 58.92 s, exit 0, warnings only.
- [x] Verify new exe (timestamp/size/SHA-256) + prev hash after
- [x] Final report

## Result — PASS (EXE-22)
- Build: SUCCESS, cargo build --release --bin fo3_viewer from int6 @ 596de0d89f29dab5e70cea00e20720d54828e5b4, CARGO_BUILD_JOBS=2, in-place target dir.
- New exe: A:\Project\openfo3-int6\target\release\fo3_viewer.exe
  - Timestamp: 2026/12/05 20:49:16 JST (new; EXE-21 was 20:22:11)
  - Size: 10,959,872 bytes
  - SHA-256: 435E8394C1984F2D50990542590DBEF9068D52E2ADD0F5388C9EC9A998124D8A
  - Contained verified-PASS: 5,134
- Prev exe: fo3_viewer_prev.exe hash AFTER build = 3EE92A98AD19EB7E854B5067A2CB2F5E6415A5776095262FA964D4A52A4C4C71 (EXE-21), size 10,959,872 — verified before build (after copy) AND after build.
- Telemetry: BEFORE FreeRAM 19,040 MB, A: 67.31 GB, C: 32.48 GB, GPU 1111/8188 MiB 6%; AT LAUNCH FreeRAM 20,473 MB, A: 63.39 GB, C: 32.49 GB; AFTER FreeRAM 20,545 MB, A: 63.04 GB, C: 32.49 GB, GPU 1106/8188 MiB 0%. Disk floors >=30 GB held throughout.
- No pushes, no GitHub writes. Local build only.

## Log
- 20:36 JST: lane started, status file created.
- Watchdog 20:42 JST: still waiting for free slot — other lanes' cargo/rustc continuously running (one cargo PID 18352 since 20:38:38, others rotating). Not stacking the release build.
- Launch attempt 1 (~20:46 JST): Start-Process detached launch of .cargo\bin\cargo.exe (rustup proxy), PID 25308, exited within <100 s with BOTH redirect logs 0 bytes and exe untouched (still EXE-21 hash/timestamp) — detached rustup-proxy launch produced no build at all. Deployed exe state safe (old exe intact, prev copy intact). Retrying via the foreground SSH-session cargo invocation other lanes use successfully (session 0 = windowless), with HEAD printed in the same command stream immediately before the build.
