# S2-BL-EXE55 STATUS — build lane BL-EXE55 (OpenFallout3 step 2 / 手順⑦)

Started: 2026-12-07 21:39 JST
Lane: BL-EXE55
Jobs:
- JOB 1: EXE-55 milestone build in A:\Project\openfo3-int6
- JOB 2: (a)/(b) formal determination for MG-44's 2-row payload (00644100 / 00645920) of f3blk_00640000_o2.cpp

## Log
- Pre-authorization header noted (owner standing 2026-11-26; reaffirmed 2026-12-07). Test-evidence rule: counts only from output actually read.
- Context read: STEP2-STATUS.md, RULES.md, S2-BL-EXE54-STATUS.md (method + EXE-54 = 10,957,312 bytes, SHA-256 3B72F138…B100EC25C, int6 HEAD 417d80b), S2-MG-44-STATUS.md (payload = fo3_ui nw_b111_core/extra/tests fix hunks; integrate 8951eac / main 1ffb875; payload CRLF hashes core 021c60eb… / extra ea5fe222… / tests a11855b1…; preliminary observation "(a) direction, references only registration + tests").
- Running totals before this job (per brief): (b) 8 / (a) 108.
- No project output was flagged during this lane.

## JOB 2 (done first, as evidence for the record) — MG-44 payload = (a) only; NO addition to file-level (a)/(b) totals
Evidence (from bl-exe55_check_out.txt output actually read; script ~/workspace/openfallout3/bl-exe55_check.ps1, scp'd to A:\Project\bl-exe55_check.ps1 with inline quoted scp options and run via ssh-pc PowerShell -File):

### int6 side (execution tree, HEAD 417d80bcb03b6c9fce3ddf5c778576a362474e5e, branch port/int-20261205 — unchanged as briefed)
- All 3 payload files ABSENT: nw_b111_core.rs / nw_b111_extra.rs / nw_b111_tests.rs — exists=False for every one.
- git grep over int6 crates = 0 hits for ALL spot identifiers: nw_b111_core, nw_b111_extra, nw_b111_tests, b111_00644100_angle_degrees, b111_00645920_compare_distance, angle_644100_factor_precision_f32, angle_644100_pi_addend_is_float_pi_widened, compare_distance_645920_f32_rounding.
- git grep -l 'nw_b111' over int6 crates = EMPTY (no files at all). Viewer references = 0.
- int6 fo3_ui lib.rs SHA-256 86840262773A…FC48A9 — identical to the BL-EXE54 record (no MG-44 registration lines present).

### Positive control — integrate side (HEAD 8951eac947178a2f452abdc4e549d013484bd363 = MG-44's 8951eac ✓, branch integrate; log -1 confirms the MG-44 commit message; main HEAD = 1ffb87562ffa0c9ef511fde189b57aa65a0a77f1 = MG-44's 1ffb875 ✓)
- All 3 payload files exist; SHA-256 match MG-44's payload hashes EXACTLY:
  - nw_b111_core.rs 021C60EB221A…DAB1D089 (len 9,031) = MG-44 021c60eb…
  - nw_b111_extra.rs EA5FE22264C2…529B295D5 (len 5,406) = MG-44 ea5fe222…
  - nw_b111_tests.rs A11855B1B543…73ADD1 (len 16,517) = MG-44 a11855b1…
  - lib.rs A34F3EA5…65DB — unchanged from MG-43's integrate form (registration done by MG-43, as MG-44 recorded).
- Call-path check on integrate: every non-definition reference to the two changed functions is inside nw_b111_tests.rs (test module). Measured: b111_00644100_angle_degrees = definition (nw_b111_core.rs:34) + 4 test calls (nw_b111_tests.rs:16/18/25/52); b111_00645920_compare_distance = definition (nw_b111_extra.rs:65, with the new (f32,f32,f32)×3 signature) + 5 test calls (nw_b111_tests.rs:60/61/204/205/206). The 3 new regression tests (angle_644100_factor_precision_f32 :21, angle_644100_pi_addend_is_float_pi_widened :32, compare_distance_645920_f32_rounding :56) exist only as definitions inside the test module. Module references outside the payload files = lib.rs registration lines (:108 nw_b111_core, :109 nw_b111_extra, :113 mod nw_b111_tests) + the test module's `use` lines only. git grep -l 'nw_b111' over integrate crates = lib.rs + nw_b111_tests.rs only. Viewer references = 0 even on integrate. No live call path from any game body / viewer into these modules.
- This independently confirms MG-44's preliminary observation.

### Verdict
- Per the CALL-01 strengthened standard used by BL-EXE49–54, (b) requires the verified payload present in int6 AND a live call path there. Payload presence in int6 fails completely (0/3 files, 0 identifier hits, 0 viewer refs), and even on integrate the only references are registration + tests. Therefore: **(a) only** — parts verified and integrated on integrate/main, no executable path in the exe tree.
- Cumulative impact: **NONE.** This is a partial flip of an incomplete canon file (f3blk_00640000_o2.cpp: 262 rows, 合格 64 after MG-44, file NOT complete; completed-file count stays 118). Per the BL-EXE49–54 convention for partial-file payloads, file-level totals are not incremented: **(b) 8 / (a) 108 — unchanged.**

## JOB 1 — DONE: EXE-55 built, byte-identical to EXE-54
- Pre-state VERIFIED (from bl-exe55_check_out.txt actually read): int6 HEAD = 417d80bcb03b6c9fce3ddf5c778576a362474e5e (417d80b) — unchanged since EXE-49…54; branch port/int-20261205 as briefed; git status showed only pre-existing untracked files (int31–int35 logs, target-int* dirs), NO tracked modifications. Current exe before build = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C = EXE-54 exactly.
- Preserve FIRST: copied fo3_viewer.exe -> fo3_viewer_prev.exe; prev after copy = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C, verified; re-verified after build: unchanged.
- Build command: Set-Location A:\Project\openfo3-int6; C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer (script bl-exe55_build.ps1 on PC at A:\Project\bl-exe55_build.ps1, copied from the BL-EXE54 build script, content identical; VM output copy ~/workspace/openfallout3/bl-exe55_build_out.txt).
- Result (from build output actually read): `Finished release profile [optimized] target(s) in 0.90s` (52 warnings, no errors). Cargo found tree up-to-date (HEAD unchanged), no recompilation.
- EXE-55: A:\Project\openfo3-int6\target\release\fo3_viewer.exe — 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C
- Byte-identical to EXE-54: YES (same size, same SHA-256) — matches the brief's expectation for unchanged int6 HEAD.
- Post-build: HEAD still 417d80b, git diff --name-only HEAD = empty.
- Exe NOT launched (build-verified only). Nothing pushed. Ledger not edited. No visible windows (SSH/PowerShell hidden session 0).

## Summary
- JOB 1: EXE-55 milestone complete; byte-identical to EXE-54 because int6 HEAD (417d80b) did not change (MG-44 merged to integrate/main only, not int6). Prev preserved and verified.
- JOB 2: MG-44's 2-row payload (00644100 / 00645920) = (a) only, independently measured (int6: 0/3 files, 0 identifier hits, 0 viewer refs; integrate 8951eac: all 3 file hashes match MG-44 exactly, references = lib.rs registration + test modules only). File-level cumulative unchanged: (b) 8 / (a) 108, because the target canon file is not complete (partial flip).
Finished: 2026-12-07 21:4x JST
State: COMPLETE
