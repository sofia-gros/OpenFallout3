# S2-EXE-2 STATUS — fo3_viewer exe update (EXE MILESTONE #2, standing EXE-UPDATE RULE)

- Lane: S2-EXE-2, started 2026-12-05 ~08:26 JST
- Integration tree: A:\Project\openfo3-int6, branch port/int-20261205
- Expected HEAD: 0c2567263174ed6f7d014386dee54bc942e10eea (S2-INT-2 final, census PASS cumulative 2,425 contained)

## Pre-build verification (PC, read-only)
- int6 HEAD = 0c2567263174ed6f7d014386dee54bc942e10eea (MATCHES expected), branch port/int-20261205, `git status --porcelain` EMPTY (clean).
- Slot headroom: PC process list showed exactly 1 cargo process running (started 2026-12-05 08:25:12, a concurrent batch lane), no rustc at check time — this build takes ONE slot, total well under the cap of 5.
- Telemetry BEFORE: RAM used 28.5%; GPU 37.32 C / 0% util / 1079 MiB of 8188 MiB (nvidia-smi --format=csv); A: free 112.30 GB; C: free 32.36 GB — both above the 30 GB floor, zero anomalies.
- Current deployed exe BEFORE build: A:\Project\openfo3-int6\target\release\fo3_viewer.exe = 10,913,280 bytes, mtime 2026-12-05 07:43:02 (= EXE MILESTONE #1 build, SHA-256 490e4602e074f873704ffe92e171a7761b850f6d117bc2171df8ed62268cfdc5).

## Backup (mandatory order, taken BEFORE the build)
- Copied current deployed exe to fo3_viewer_prev.exe (overwrote the older EXE-1-era prev of 10,796,032 bytes — one previous generation kept, per rule).
- Verified after copy: fo3_viewer_prev.exe = 10,913,280 bytes, mtime 2026-12-05 07:43:02, SHA-256 490E4602E074F873704FFE92E171A7761B850F6D117BC2171DF8ED62268CFDC5 (matches EXE-1 hash exactly).

## Build
- Command: `cargo build --release -p fo3_viewer` (C:\Users\metal\.cargo\bin\cargo.exe), CARGO_BUILD_JOBS=3, int6's own target dir, windowless via SSH session; log A:\Project\openfo3-re\staging\exe2-build.log on PC. One verification slot used.
- BUILD RESULT: **PASS** — cargo exit code 0; log tail: `Finished release profile [optimized] target(s) in 1m 00s`; 0 error lines in log; warnings only (52 in the fo3_viewer bin, same count as EXE-1). Wall time incl. SSH/PowerShell wrapper: 60.4 s. No code edits made.
- Post-build tree check: HEAD still 0c2567263174ed6f7d014386dee54bc942e10eea, `git status --porcelain` EMPTY (clean).

## Deployed exe verification
- Shortcut path A:\Project\openfo3-int6\target\release\fo3_viewer.exe: size **10,959,360 bytes**, mtime **2026-12-05 08:28:38**, SHA-256 **79d712bfb9809f0a9b89d9e4cb0a040bbe6ef4655e815b0a75ed7685be5eb11e**.
- PE sanity: first two bytes read as `MZ` — valid PE header. Exe NOT launched (no visible windows).
- Previous exe preserved: fo3_viewer_prev.exe = **10,913,280 bytes** (EXE MILESTONE #1 build, SHA-256 490e4602e074f873704ffe92e171a7761b850f6d117bc2171df8ed62268cfdc5), verified after the build as well.

## Telemetry AFTER
- RAM used 28.2%; GPU 37.26 C / 0% util / 1079 MiB of 8188 MiB; A: free 112.15 GB; C: free 32.36 GB — both above the 30 GB floor, zero anomalies before or after.

## EXE MILESTONE #2 LINE
2026-12-05 08:28 JST | int6 HEAD 0c2567263174ed6f7d014386dee54bc942e10eea (port/int-20261205, clean before and after build) | census PASS cumulative contained **2,425** | build PASS in 1m 00s (cargo-reported; exit 0) | fo3_viewer.exe 10,959,360 bytes, SHA-256 79d712bfb9809f0a9b89d9e4cb0a040bbe6ef4655e815b0a75ed7685be5eb11e | prev exe preserved: fo3_viewer_prev.exe 10,913,280 bytes (EXE-1 build) | telemetry: RAM 28.5% -> 28.2%, GPU 37.32 -> 37.26 C, A: 112.30 -> 112.15 GB free, C: 32.36 GB free.

- No pushes, no GitHub writes. STEP2-STATUS.md NOT edited (coordinator records the milestone line).
- Lane complete: COMPLETE.

