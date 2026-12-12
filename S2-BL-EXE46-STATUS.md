# S2-BL-EXE46 STATUS — build lane BL-EXE46 (OpenFallout3 step 2 / 手順⑦の②)

Started: 2026-12-07 19:28 JST
Lane: BL-EXE46
Jobs:
- JOB 1: (a)/(b) determination for hkgpmesh.cpp (CALL-01 strengthened standard)
- JOB 2: EXE-46 milestone build in A:\Project\openfo3-int6

## Log
- 19:28 Lane started. Scratch: ~/workspace/openfallout3/bl-exe46/
- Pre-authorization header noted: project git/build/test work pre-authorized (2026-11-26 standing; reaffirmed 2026-12-07 14:57/18:35/18:39). Flagged own-output notices will be recorded precisely and work continued.
- Context read: S2-BL-EXE45-STATUS.md (EXE-45 = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C, int6 HEAD 417d80b), S2-CALL-01-STATUS.md (strengthened (b) criterion), S2-MG-32-STATUS.md (hkgpmesh.cpp 58/58 merged, file total 155 合格 / 4 現代化層, PC integrate 92e855a, PC main f2dcde7, payload = 17 b082_* files in fo3_physics, 16 pub mod b082_* declarations in lib.rs, recorded (a) only because no live call path in int6 was confirmed).
- Running totals before this job (per brief): (b) 8 / (a) 54, completed files 63/1,267. Note MG-32 itself brought completed 62→63.
- JOB 1 in progress: checking b082_* presence in int6 and scoped identifier searches.
- JOB 2 pending: verify int6 HEAD 417d80b + no tracked modifications, preserve exe first, then build.

## JOB 1 — DONE: verdict (a) only for hkgpmesh.cpp
Pre-state (PC, A:\Project\openfo3-int6):
- HEAD = 417d80bcb03b6c9fce3ddf5c778576a362474e5e (short 417d80b) — matches expected.
- Branch: port/int-20261205
- git status --porcelain: NO tracked modifications; only pre-existing untracked files (int31/int32/int33/int35-*.txt logs/name lists and target-int31/32/33/40/40fin/41/ dirs) — same as EXE-45 record.

Presence evidence (CALL-01 strengthened standard: (b) requires b082_* payload PRESENT in int6 AND confirmed live call path from running viewer):
- Get-ChildItem A:\Project\openfo3-int6\crates\fo3_physics\src -Filter b082* → 0 files.
- Same listing in A:\Project\openfo3-integrate\crates\fo3_physics\src → 17 files (control, confirms payload exists in integrate/main only): b082_mesh_build.rs, b082_mesh_build_check.rs, b082_mesh_build_tests.rs, b082_mesh_clip.rs, b082_mesh_composite.rs, b082_mesh_containers.rs, b082_mesh_destructors.rs, b082_mesh_fill.rs, b082_mesh_geom.rs, b082_mesh_geom2.rs, b082_mesh_merge.rs, b082_mesh_ops.rs, b082_mesh_part.rs, b082_mesh_rebuild.rs, b082_mesh_report.rs, b082_mesh_root.rs, b082_mesh_solver.rs.
- Test-Path per file in int6 fo3_physics\src for all 17 names above: ALL False.
- Scoped findstr (ONE absolute directory scope per search):
  - `b082` in A:\Project\openfo3-int6\crates\fo3_physics\src\*.rs (/s) -> no lines (no match)
  - `b082` in A:\Project\openfo3-int6\crates\fo3_viewer\src\*.rs (/s) -> no lines (no match)
  - `hkgpmesh GpMesh` in fo3_physics\src\*.rs (/s) -> only 2 doc-comment lines in geometry_mesh.rs:5852 and :6471 citing the original ".\\GeometryProcessing\\Mesh\\hkgpMesh.cpp" source path — these are comments in a pre-existing different module (geometry_mesh.rs, earlier slices), NOT the b082_* payload and NOT a call path.
  - `hkgpmesh GpMesh b082_mesh` in fo3_viewer\src\*.rs (/s) -> no lines, exit 1 (no match)
- PowerShell Select-String `b082`: fo3_physics\src\lib.rs -> no hits (no pub mod b082_* registration in int6); fo3_viewer\src\*.rs -> no hits; fo3_render\src\*.rs -> no hits.
Conclusion: payload presence FAILS in int6, so no live call path into the b082_* modules can exist in the running viewer. Verdict is (a) only, plainly — matches MG-32's own recorded state. Running totals unchanged from brief: (b) 8 / (a) 54, completed files 63/1,267 (this file was already counted in the 63 by MG-32; its classification stays (a), so (a) count does not increment again).

## JOB 2 — DONE: EXE-46 built, byte-identical to EXE-45
- Preserve FIRST: source exe before copy = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C — exactly EXE-45. Copied to fo3_viewer_prev.exe; prev after copy = 10,957,312 bytes, same SHA-256, verified. Prev re-verified after build: unchanged (same size/hash).
- Build command: Set-Location A:\Project\openfo3-int6; C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer
- Result: `Finished release profile [optimized] target(s) in 0.81s` (52 warnings, no errors). Judged by Finished line per brief; ssh wrapper exit was 1 due to warning output on stderr, not a build failure. Cargo found tree up-to-date (HEAD unchanged), so no recompilation; exe mtime still 2026-12-07 16:32:59.
- EXE-46: A:\Project\openfo3-int6\target\release\fo3_viewer.exe — 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C
- Byte-identical to EXE-45: YES (same size, same SHA-256).
- Post-build: HEAD still 417d80bcb03b6c9fce3ddf5c778576a362474e5e, git diff --name-only HEAD = empty (no tracked modifications).
- Exe NOT launched. Nothing pushed. No visible windows (all via SSH/PowerShell, hidden session 0).

## Summary
- JOB 1: hkgpmesh.cpp = (a) only — b082_* payload (17 files) absent from int6 (0 files in fo3_physics\src, all 17 Test-Path False, no b082 identifier in fo3_physics lib.rs / fo3_viewer / fo3_render, scoped findstr no matches; only unrelated doc comments in geometry_mesh.rs). Presence fails, so no live call path can exist under CALL-01 strengthened standard. Totals unchanged: (b) 8 / (a) 54, completed files 63/1,267.
- JOB 2: EXE-46 milestone complete; exe byte-identical to EXE-45 because int6 HEAD (417d80b) did not change. Prev preserved and verified.
Finished: 2026-12-07 ~19:3x JST

