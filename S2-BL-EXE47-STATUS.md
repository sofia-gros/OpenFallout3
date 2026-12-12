# S2-BL-EXE47 STATUS — build lane BL-EXE47 (OpenFallout3 step 2 / 手順⑦の②)

Started: 2026-12-07 19:35 JST
Lane: BL-EXE47
Jobs:
- JOB 1: (a)/(b) determination for tallgrassshaderproperty.cpp (CALL-01 strengthened standard)
- JOB 2: EXE-47 milestone build in A:\Project\openfo3-int6

## Log
- 19:35 Lane started. Scratch: ~/workspace/openfallout3/bl-exe47/
- Pre-authorization header noted: project git/build/test work pre-authorized (2026-11-26 standing; reaffirmed 2026-12-07 14:57/18:35/18:39). Flagged own-output notices will be recorded precisely and work continued.
- Context read: S2-BL-EXE46-STATUS.md (EXE-46 = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C, int6 HEAD 417d80b), S2-CALL-01-STATUS.md (strengthened (b) criterion: presence + confirmed live call path from viewer entry point required; wiring alone is not a call), S2-MG-33-STATUS.md (tallgrassshaderproperty.cpp 6/6 merged, PC integrate 097c0d1, PC main 71fe4f0, payload = b022_grass.rs / b022_grass_b.rs + b022_grass_b/tests.rs in fo3_render, recorded (a) only because no live call path in int6 was confirmed).
- Running totals before this job (per brief): (b) 8 / (a) 54, completed files 64/1,267. Note: tallgrassshaderproperty's merge (MG-33) already counted it in the 64 and in (a) 54 — do not double-count.
- JOB 1 in progress: checking b022_grass presence in int6 and scoped identifier searches.
- JOB 2 pending: verify int6 HEAD 417d80b + no tracked modifications, preserve exe first, then build.
- 19:4x Pre-state VERIFIED: int6 HEAD = 417d80bcb03b6c9fce3ddf5c778576a362474e5e (417d80b) — matches expected. Branch port/int-20261205. git status --porcelain: NO tracked modifications; only pre-existing untracked files (int31/int32/int33/int35-*.txt and target-int31/32/33/40/40fin/41/ dirs) — same as EXE-46 record.

## JOB 1 — DONE: verdict (a) only for tallgrassshaderproperty.cpp
Presence evidence (CALL-01 strengthened standard: (b) requires b022_grass payload PRESENT in int6 AND confirmed live call path from running viewer):
- Test-Path in A:\Project\openfo3-int6\crates\fo3_render\src: b022_grass.rs = False, b022_grass_b.rs = False, b022_grass_b (dir) = False. Get-ChildItem -Filter b022* in that dir -> 0 files.
- Control in A:\Project\openfo3-integrate\crates\fo3_render\src: b022_grass.rs = True, b022_grass_b.rs = True, b022_grass_b\tests.rs present; lib.rs:97-98 has `pub mod b022_grass;` / `pub mod b022_grass_b;` — confirms payload exists in integrate/main only.
- Scoped findstr (ONE absolute directory scope per search, all exit 1 = no match):
  - `b022` in A:\Project\openfo3-int6\crates\fo3_render\src\*.rs (/s) -> no lines
  - `b022` in A:\Project\openfo3-int6\crates\fo3_viewer\src\*.rs (/s) -> no lines
  - `TallGrass tallgrass` in fo3_render\src\*.rs (/s) -> no lines
  - `TallGrass tallgrass` in fo3_viewer\src\*.rs (/s) -> no lines
  - `grass` in fo3_render\src\*.rs (/s) -> no lines
  - `grass` in fo3_viewer\src\*.rs (/s) -> no lines
- PowerShell Select-String in int6 fo3_render\src\lib.rs: `b022` -> no hits; `grass` -> no hits (no pub mod registration in int6).
Conclusion: payload presence FAILS in int6, so no live call path (grass/populate or otherwise) into the b022_* modules can exist in the running viewer. Verdict is (a) only, plainly — matches MG-33's own recorded state. Running totals unchanged from brief: (b) 8 / (a) 54, completed files 64/1,267 (this file was already counted in the 64 and in (a) 54 by MG-33; classification stays (a), so no increment, no double-count). No inconsistency found in the totals as briefed.

## JOB 2 — DONE: EXE-47 built, byte-identical to EXE-46
- Preserve FIRST: source exe before copy = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C — exactly EXE-46 as briefed. Copied to fo3_viewer_prev.exe; prev after copy = 10,957,312 bytes, same SHA-256, verified. Prev re-verified after build: unchanged (same size/hash).
- Build command: Set-Location A:\Project\openfo3-int6; C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer
- Result: `Finished release profile [optimized] target(s) in 0.84s` (52 warnings, no errors). Judged by Finished line per brief; ssh wrapper exit was 1 due to warning output on stderr, not a build failure. Cargo found tree up-to-date (HEAD unchanged), so no recompilation; exe mtime still 2026-12-07 16:32:59.
- EXE-47: A:\Project\openfo3-int6\target\release\fo3_viewer.exe — 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C
- Byte-identical to EXE-46: YES (same size, same SHA-256).
- Post-build: HEAD still 417d80bcb03b6c9fce3ddf5c778576a362474e5e, git diff --name-only HEAD = empty (no tracked modifications).
- Exe NOT launched. Nothing pushed. No visible windows (all via SSH/PowerShell, hidden session 0).

## Summary
- JOB 1: tallgrassshaderproperty.cpp = (a) only — b022_grass payload (b022_grass.rs, b022_grass_b.rs, b022_grass_b/tests.rs) absent from int6 (all Test-Path False, 0 files in fo3_render\src, no b022/grass/TallGrass identifier in fo3_render or fo3_viewer, no lib.rs registration; control confirms payload present in integrate with lib.rs:97-98 registrations). Presence fails, so no live call path can exist under CALL-01 strengthened standard. Totals unchanged: (b) 8 / (a) 54, completed files 64/1,267.
- JOB 2: EXE-47 milestone complete; exe byte-identical to EXE-46 because int6 HEAD (417d80b) did not change. Prev preserved and verified.
Finished: 2026-12-07 ~19:5x JST
State: COMPLETE
