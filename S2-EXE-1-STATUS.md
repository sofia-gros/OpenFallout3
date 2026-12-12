# S2-EXE-1 STATUS — fo3_viewer exe update (first run of EXE-UPDATE RULE)

- Lane start: 2026-12-05 07:40 JST (approx, per task tag)
- Integration tree: A:\Project\openfo3-int6, branch port/int-20261205, expected HEAD 1721c3147812892ab2ecc41d78ab6e89045ba692
- Census (VM, before build): **1396** verified-PASS rows — awk -F'\t' '$5=="合格"' over ~/workspace/openfallout3/audit/chunks/*.tsv | wc -l = 1396
- int6 verified: branch port/int-20261205, HEAD 1721c3147812892ab2ecc41d78ab6e89045ba692 (matches expected), git status clean.
- Telemetry before build: RAM used 27.2% (free 23.23 GB); GPU temp 36.54 (nvidia-smi --format=csv, verbatim), GPU util 0%, GPU mem 1079/8188 MiB; A: free 108.83 GB; C: free 32.37 GB (both above 30 GB floor).
- Package confirmed: workspace member crates/fo3_viewer, package name "fo3_viewer" (no custom [[bin]] name) -> cargo build --release -p fo3_viewer.
- Previous exe: existed (10,796,032 bytes, mtime 2026-12-04 18:13:29); backed up to target\release\fo3_viewer_prev.exe (verified same size/mtime).
- Status: release build RUNNING since 2026-12-05 ~07:47 JST (cargo build --release -p fo3_viewer, CARGO_BUILD_JOBS=4, int6 own target dir, log A:\Project\openfo3-re\staging\exe1-build.log). One verification slot in use.
- BUILD RESULT: **PASS**. Build start (PC clock) 2026-12-05 07:42:14.81; cargo "Finished `release` profile [optimized] target(s) in 48.20s"; warnings only (52 warnings in fo3_viewer bin), zero error lines in log (findstr error scan clean). No code edits were made.
- Note: the agent-side background SSH wrapper session lost its confirmed final result in a runtime restart after the PC-side build had already finished; success was verified directly from the PC-side build log + exe timestamp/size/hash below, not from the wrapper.
- DEPLOYED EXE (shortcut path A:\Project\openfo3-int6\target\release\fo3_viewer.exe): size **10,913,280 bytes**, mtime **2026-12-05 07:43:02**, SHA-256 **490e4602e074f873704ffe92e171a7761b850f6d117bc2171df8ed62268cfdc5** (certutil -hashfile).
- Previous exe preserved at target\release\fo3_viewer_prev.exe: 10,796,032 bytes, mtime 2026-12-04 18:13:29.
- EXE MILESTONE LINE: 2026-12-05 07:43 JST | int6 HEAD 1721c3147812892ab2ecc41d78ab6e89045ba692 (port/int-20261205, clean) | census PASS cumulative **1396** | build PASS in 48.20s | fo3_viewer.exe 10,913,280 bytes, SHA-256 490e4602e074f873704ffe92e171a7761b850f6d117bc2171df8ed62268cfdc5 | telemetry pre-build: RAM used 27.2% (free 23.23 GB), GPU temp 36.54 C (nvidia-smi verbatim), A: free 108.83 GB, C: free 32.37 GB.
- Lane complete.
