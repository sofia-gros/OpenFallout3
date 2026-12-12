# S2-EXE-8 STATUS

- Lane: S2-EXE-8 exe-update
- Source tree: A:\Project\openfo3-int6
- Branch: port/int-20261205
- Source HEAD (expected): 03b65aad92d0f241b7f15d2ebf9f90c371e0e70d
- Contained verified-PASS census: 3,570
- Current deployed exe (EXE-7): 10,958,848 bytes, SHA-256 926A1E8AA8A01FACAF637C4D1342A5327F121A8C97E7FF4584F53EFC40059B33
- Shortcut/deploy path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe
- Stage: COMPLETE — EXE MILESTONE #8 DEPLOYED. Contained verified-PASS census: 3,570.

## Build — PASS
- Launch: WMI Win32_Process.Create detached (windowless), PID 13532, script A:\Project\openfo3-re\staging\s2-exe8-build.ps1. cargo build --release -p fo3_viewer in A:\Project\openfo3-int6, CARGO_BUILD_JOBS=3.
- Result: PASS, exit code 0, cargo "Finished release profile in 1m 11s" (script wall DURSEC=71.6), warnings only (fo3_viewer bin 52 warnings, same as prior milestones).
- Slot wait: none (0 cargo/rustc running at check).

## Deployed exe verification — PASS (not launched)
- Path: A:\Project\openfo3-int6\target\release\fo3_viewer.exe
- Size: 10,958,848 bytes
- SHA-256: A10DF1EC093B760159538B652E672910393B7392F483B8007E42A2C664CD474A
- Timestamp: 2026-12-05 13:55:03 JST (new; hash differs from EXE-7's 926A1E8A...)
- Backup intact after build: fo3_viewer_prev.exe = 10,958,848 bytes, SHA-256 926A1E8AA8A01FACAF637C4D1342A5327F121A8C97E7FF4584F53EFC40059B33 (= EXE-7). PASS.
- Post-build int6: HEAD still 03b65aad92d0f241b7f15d2ebf9f90c371e0e70d, tree clean.
- Telemetry after: RAM 48.5% used, A: free 108.34 GB, C: free 31.13 GB (both >=30 GB floor).
- Exe was NOT launched. No pushes, local only.
- HEAD verified: 03b65aad92d0f241b7f15d2ebf9f90c371e0e70d, branch port/int-20261205, git status --porcelain EMPTY (clean). PASS.
- Backup FIRST done: fo3_viewer_prev.exe = 10,958,848 bytes, SHA-256 926A1E8AA8A01FACAF637C4D1342A5327F121A8C97E7FF4584F53EFC40059B33 (= EXE-7). PASS.
- Telemetry before: RAM 48.5% used, GPU ~44 C / 25% util, A: free 108.4 GB, C: free 31.1 GB (both >=30 GB floor). PASS.
- Slot discipline: 0 cargo/rustc processes running at check - no wait needed.
- Build script: A:\Project\openfo3-re\staging\s2-exe8-build.ps1 (ASCII, SHA-256 6B7B39837A5967A57AD428DC24CF2959A9010B81BB81F86CA104FD7297F0F3FE, matches local), $env:CARGO_BUILD_JOBS='3' no trailing space, logs A:\tmp\s2-exe8-build.out.log/.err.log, done marker A:\tmp\s2-exe8-build.done
