# S2-BL-EXE48 STATUS — build lane BL-EXE48 (OpenFallout3 step 2 / 手順⑦の②)

Started: 2026-12-07 19:48 JST
Lane: BL-EXE48
Jobs:
- JOB 1: (a)/(b) determination for hkclass.cpp (CALL-01 strengthened standard)
- JOB 2: EXE-48 milestone build in A:\Project\openfo3-int6

## Log
- 19:48 Lane started. Scratch: ~/workspace/openfallout3/bl-exe48/
- Pre-authorization header noted: project git/build/test work pre-authorized (2026-11-26 standing; reaffirmed 2026-12-07 14:57/18:35/18:39). Flagged own-output notices will be recorded precisely and work continued.
- Context read: S2-BL-EXE47-STATUS.md (EXE-47 = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C, int6 HEAD 417d80b), S2-CALL-01-STATUS.md (strengthened (b) criterion: presence + confirmed live call path from viewer required), S2-MG-36-STATUS.md (hkclass.cpp 5/5, PC integrate 1fba1a8, PC main 3d62ca1, payload = b020_havok_class.rs in fo3_physics, recorded (a) only because no live call path in int6 was confirmed).
- Running totals before this job (per brief): (b) 8 / (a) 55, completed files 65/1,267. (a) tally: 54 through tallgrassshaderproperty + 1 for hkclass at MG-36.
- JOB 1 in progress: checking b020_havok_class presence in int6 and scoped identifier searches.
- JOB 2 pending: verify int6 HEAD 417d80b + no tracked modifications, preserve exe first, then build.
- 19:5x Pre-state VERIFIED: int6 HEAD = 417d80bcb03b6c9fce3ddf5c778576a362474e5e (417d80b) — matches expected. Branch port/int-20261205. git status --porcelain: NO tracked modifications; only pre-existing untracked files (int31/int32/int33/int35-*.txt and target-int31/32/33/40/40fin/41/ dirs) — same as EXE-46/47 record.

## JOB 1 — DONE: verdict (a) only for hkclass.cpp
Presence evidence (CALL-01 strengthened standard: (b) requires b020_havok_class payload PRESENT in int6 AND confirmed live call path from running viewer):
- Test-Path in A:\Project\openfo3-int6\crates\fo3_physics\src: b020_havok_class.rs = False. Get-ChildItem -Filter b020* in that dir -> 0 files.
- Control in A:\Project\openfo3-integrate\crates\fo3_physics\src: b020_havok_class.rs = True, b020_havok_class_tests.rs present; lib.rs has `pub mod b020_havok_class;` / `mod b020_havok_class_tests;` — confirms payload exists in integrate/main only.
- Scoped findstr (ONE absolute directory scope per search, no lines = no match):
  - `b020` in A:\Project\openfo3-int6\crates\fo3_physics\src\*.rs (/s) -> no lines
  - `b020` in A:\Project\openfo3-int6\crates\fo3_viewer\src\*.rs (/s) -> no lines
  - `hkclass` in fo3_physics\src\*.rs (/s) -> hits ONLY in havok_accessors.rs (HkClassState struct, lines 149-265 incl. its own test) — a different accessor payload, NOT b020_havok_class / write_class_to_stream
  - `hkclass` in fo3_viewer\src\*.rs (/s) -> no lines
  - `write_class_to_stream` in fo3_physics\src\*.rs (/s) -> no lines
  - `write_class_to_stream` in fo3_viewer\src\*.rs (/s) -> no lines
  - `havok_class` in fo3_physics\src\*.rs (/s) -> no lines
  - `havok_class` in fo3_viewer\src\*.rs (/s) -> no lines
  - `HkClassState` in fo3_viewer\src\*.rs (/s) -> no lines
- PowerShell Select-String in int6 fo3_physics\src\lib.rs: `b020`/`havok_class`/`write_class` -> no hits (no pub mod registration in int6).
Conclusion: payload presence FAILS in int6, so no live call path into b020_havok_class (write_class_to_stream etc.) can exist in the running viewer. Verdict is (a) only, plainly — matches MG-36's own recorded state. Running totals unchanged from brief: (b) 8 / (a) 55, completed files 65/1,267 (hkclass was already counted in the 65 and in (a) 55 by MG-36; classification stays (a), so no increment, no double-count). No discrepancy in the totals as briefed: (a) 54 through tallgrassshaderproperty + 1 hkclass = 55 confirmed.

## JOB 2 — DONE: EXE-48 built, byte-identical to EXE-47
- Preserve FIRST: source exe before copy = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C — exactly EXE-47 as briefed. Copied to fo3_viewer_prev.exe; prev after copy = 10,957,312 bytes, same SHA-256, verified. Prev re-verified after build: unchanged (same size/hash).
- Build command: Set-Location A:\Project\openfo3-int6; C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer
- Result: `Finished release profile [optimized] target(s) in 0.85s` (52 warnings, no errors). Judged by Finished line per brief; ssh wrapper exit was 1 due to warning output on stderr, not a build failure. Cargo found tree up-to-date (HEAD unchanged), so no recompilation; exe mtime still 2026-12-07 16:32:59.
- EXE-48: A:\Project\openfo3-int6\target\release\fo3_viewer.exe — 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C
- Byte-identical to EXE-47: YES (same size, same SHA-256).
- Post-build: HEAD still 417d80bcb03b6c9fce3ddf5c778576a362474e5e, git diff --name-only HEAD = empty (no tracked modifications).
- Exe NOT launched. Nothing pushed. No visible windows (all via SSH/PowerShell, hidden session 0).

## Summary
- JOB 1: hkclass.cpp = (a) only — b020_havok_class payload absent from int6 (Test-Path False, 0 b020* files in fo3_physics\src, no b020/havok_class/write_class_to_stream identifier in fo3_physics or fo3_viewer, no lib.rs registration; control confirms payload present in integrate with lib.rs registrations; the only hkclass hits in int6 are the unrelated HkClassState in havok_accessors.rs, with no viewer caller). Presence fails, so no live call path can exist under CALL-01 strengthened standard. Totals unchanged: (b) 8 / (a) 55, completed files 65/1,267.
- JOB 2: EXE-48 milestone complete; exe byte-identical to EXE-47 because int6 HEAD (417d80b) did not change. Prev preserved and verified.
Finished: 2026-12-07 ~19:5x JST
State: COMPLETE
