# S2-BL-EXE53 STATUS — build lane BL-EXE53 (OpenFallout3 step 2 / 手順⑦の②)

Started: 2026-12-07 20:50 JST
Lane: BL-EXE53
Jobs:
- JOB 1: (a)/(b) determination for the 2 files completed by MG-42 (CALL-01 strengthened standard)
- JOB 2: EXE-53 milestone build in A:\Project\openfo3-int6

## Log
- 20:50 Lane started. Pre-authorization header noted (2026-11-26 standing; reaffirmed 2026-12-07 14:57/18:35/18:39). Test-evidence rule noted (2026-12-07 19:49): counts only from log output actually read.
- Context read: S2-BL-EXE52-STATUS.md (method: presence checks in int6 with integrate tree as positive control, git grep for identifiers; EXE-52 = 10,957,312 bytes, SHA-256 3B72F138…B100EC25C), S2-MG-42-STATUS.md (2 rows flipped: 009bc980 small_11060714_00.cpp, 00453bd0 f3blk_00440000_o2_8.cpp; integrate deff21b, main d5feb1b; payloads nextwave_b007_b.rs dispatch_shape wiring, b001_staging_logic.rs destroy_by_type; MG-42 noted no call sites in PC trees).
- Brief context: coordinator pushed, GitHub main = PC local main = d5feb1b, push pending 0. PC integrate = deff21b.
- Running totals before this job (per brief): (b) 8 / (a) 106. Confirmed counts: PASS 8,131 / バグ修正済み 8 / completed files 118/1,267.
- The 2 completed canon files:
  1. src/f3twins/small_11060714_00.cpp → fo3_gamebryo_core nextwave_b007_b.rs (dispatch_shape)
  2. src/f3staging/f3blk_00440000_o2_8.cpp → b001_staging_logic.rs (destroy_by_type)
- JOB 1 DONE (below): both files = (a).
- JOB 2 DONE (below): EXE-53 byte-identical to EXE-52.
- No project output was flagged during this lane.

## JOB 1 — DONE: both files = (a) only
Evidence (from bl-exe53_check_out.txt output actually read; script ~/workspace/openfallout3/bl-exe53_check.ps1, scp'd to A:\Project\bl-exe53_check.ps1 with inline quoted scp options and run via ssh-pc PowerShell -File):
- int6 (HEAD 417d80bcb03b6c9fce3ddf5c778576a362474e5e, unchanged): nextwave_b007_b.rs exists=False; b001_staging_logic.rs exists=False; git grep over int6 crates = 0 hits for ALL spot identifiers (dispatch_shape, destroy_by_type, nextwave_b007_b, b001_staging_logic, wide_path_carries_all_five_operands_in_order, destroy_dispatch); viewer references = 0.
- Positive control integrate (HEAD deff21b2d0eff73e4ac9a127ed972b13bc251a85 = MG-42's deff21b ✓): both payload files exist; SHA-256 match MG-42 payload hashes exactly (nextwave_b007_b.rs DF0862723B7F… = MG-42 df086272…; b001_staging_logic.rs B48135F9DB5B… = MG-42 b48135f9…). git grep: dispatch_shape 3 hits (definition at nextwave_b007_b.rs:332 + 2 test call sites at :360/:379 only), destroy_by_type 2 hits (definition at b001_staging_logic.rs:72 + 1 test call site at :330 only); modules registered in lib.rs (:400 nextwave_b007_b, :407 b001_staging_logic); viewer references = 0 even on integrate.
- Per CALL-01 strengthened standard, (b) requires verified payload present in int6 AND a live call path there; payload presence fails for both files, so no (b). This independently confirms MG-42's note: no call sites of either API outside their own test modules in the PC trees — the seams await callee integration.
Per-file verdicts:
1. small_11060714_00.cpp — (a). nextwave_b007_b.rs absent in int6; dispatch_shape 0 hits in int6.
2. f3blk_00440000_o2_8.cpp — (a). b001_staging_logic.rs absent in int6; destroy_by_type 0 hits in int6.
Updated totals: (b) 8 / (a) 106 + 2 = 108.

## JOB 2 — DONE: EXE-53 built, byte-identical to EXE-52
- Pre-state VERIFIED (from bl-exe53_check_out.txt actually read): int6 HEAD = 417d80bcb03b6c9fce3ddf5c778576a362474e5e (417d80b) — unchanged since EXE-49/50/51/52; git status showed only pre-existing untracked files (int31–int35 logs, target-int* dirs), NO tracked modifications. Current exe before build = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C = EXE-52 exactly.
- Preserve FIRST: copied fo3_viewer.exe -> fo3_viewer_prev.exe; prev after copy = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C, verified; re-verified after build: unchanged.
- Build command: Set-Location A:\Project\openfo3-int6; C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer (script bl-exe53_build.ps1 on PC at A:\Project\bl-exe53_build.ps1, copied on the PC from the BL-EXE52 build script, content identical; VM output copy ~/workspace/openfallout3/bl-exe53_build_out.txt).
- Result (from build output actually read): `Finished release profile [optimized] target(s) in 0.90s` (52 warnings, no errors). Cargo found tree up-to-date (HEAD unchanged), no recompilation.
- EXE-53: A:\Project\openfo3-int6\target\release\fo3_viewer.exe — 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C
- Byte-identical to EXE-52: YES (same size, same SHA-256).
- Post-build: HEAD still 417d80b, git diff --name-only HEAD = empty.
- Exe NOT launched (build-verified only). Nothing pushed. Ledger not edited. No visible windows (SSH/PowerShell hidden session 0).

## Summary
- JOB 1: both MG-42-completed files = (a) only. Neither verified payload is present in int6 (both payload files absent, every spot identifier 0 hits); positive control on integrate (deff21b) matches MG-42's payload hashes exactly. Updated totals: (b) 8 / (a) 108.
- JOB 2: EXE-53 milestone complete; byte-identical to EXE-52 because int6 HEAD (417d80b) did not change (MG-42 merged to integrate/main only, not int6). Prev preserved and verified.
- Confirmed counts (per brief): PASS 8,131 / バグ修正済み 8 / completed files 118/1,267 / push pending 0 (GitHub main = PC local main = d5feb1b).
Finished: 2026-12-07 20:5x JST
State: COMPLETE
