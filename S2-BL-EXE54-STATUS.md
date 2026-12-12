# S2-BL-EXE54 STATUS — build lane BL-EXE54 (OpenFallout3 step 2 / 手順⑦)

Started: 2026-12-07 21:19 JST
Lane: BL-EXE54
Jobs:
- JOB 1: EXE-54 milestone build in A:\Project\openfo3-int6
- JOB 2: (a)/(b) formal determination for MG-43's 50-row payload of f3blk_00640000_o2.cpp

## Log
- Pre-authorization header noted (owner standing 2026-11-26; reaffirmed 2026-12-07). Test-evidence rule: counts only from output actually read.
- Context read: STEP2-STATUS.md, RULES.md, S2-BL-EXE53-STATUS.md (method + EXE-53 = 10,957,312 bytes, SHA-256 3B72F138…B100EC25C, int6 HEAD 417d80b), S2-MG-43-STATUS.md (payload = fo3_ui nw_b111_core/extra/cmp/traits/tests + wv_b20_rangeset; integrate 71d4615 / main 03b00a8; preliminary observation "(a) direction, references only lib.rs registration lines").
- Running totals before this job (per brief): (b) 8 / (a) 108.
- No project output was flagged during this lane.

## JOB 2 (done first, as evidence for the record) — MG-43 payload = (a) only; NO addition to file-level (a)/(b) totals
Evidence (from bl-exe54_check_out.txt output actually read; script ~/workspace/openfallout3/bl-exe54_check.ps1, scp'd to A:\Project\bl-exe54_check.ps1 with inline quoted scp options and run via ssh-pc PowerShell -File):

### int6 side (execution tree, HEAD 417d80bcb03b6c9fce3ddf5c778576a362474e5e, branch port/int-20261205 — unchanged as briefed)
- All 6 payload files ABSENT: nw_b111_core.rs / nw_b111_extra.rs / nw_b111_cmp.rs / nw_b111_traits.rs / nw_b111_tests.rs / wv_b20_rangeset.rs — exists=False for every one.
- git grep over int6 crates = 0 hits for ALL spot identifiers: nw_b111_core, nw_b111_extra, nw_b111_cmp, nw_b111_traits, nw_b111_tests, wv_b20_rangeset, b111_00640000_grid_permute, b111_0065d590_tile_set_zero, b111_0065d860_set_if_holder, b111_0065d890, TraitIdRegistry, HandlerSlots.
- Viewer references = 0.
- int6 fo3_ui lib.rs SHA-256 86840262… (no MG-43 registration lines present).

### Positive control — integrate side (HEAD 71d46159ca020999a966d691a8660a2e73551e94 = MG-43's 71d4615 ✓, branch integrate; log -1 confirms the MG-43 commit message)
- All 6 payload files exist; SHA-256 match MG-43's payload hashes EXACTLY:
  - nw_b111_core.rs 95469925F804…EB23238 = MG-43 95469925…
  - nw_b111_extra.rs 14D74C307504…5E8B1C8 = MG-43 14d74c30…
  - nw_b111_cmp.rs 87B79F72FDA4…E4D28D298 = MG-43 87b79f72…
  - nw_b111_traits.rs 007D0C3978CE…2975A856 = MG-43 007d0c39…
  - nw_b111_tests.rs 17E6BC0AA477…D1BDC83946F = MG-43 17e6bc0a…
  - wv_b20_rangeset.rs 0179D4B425D4…62CB999D = MG-43 0179d4b4…
  - lib.rs A34F3EA5…65DB = MG-43 integrate-form a34f3ea5…
- Module registration in integrate lib.rs: :107 nw_b111_cmp, :108 nw_b111_core, :109 nw_b111_extra, :110 nw_b111_traits, :111 wv_b20_rangeset, :113 mod nw_b111_tests (#[cfg(test)]).
- Call-path check on integrate: every non-definition reference to the payload APIs is inside nw_b111_tests.rs (test module) or the payload files' own internal test code (HandlerSlots at wv_b20_rangeset.rs:64 is its own #[cfg(test)] code), plus the lib.rs registration lines. Examples measured: b111_00640000_grid_permute = definition (nw_b111_core.rs:6) + 1 test call (nw_b111_tests.rs:10); b111_0065d590_tile_set_zero = definition (:145) + 2 test calls (:288/:308); b111_0065d860_set_if_holder = definition (:183, covers VA 0065d860/0065d890 per its doc line) + 3 test calls. Viewer references = 0 even on integrate. No live call path from any game body / viewer into these modules.
- This independently confirms MG-43's preliminary observation.

### Verdict
- Per the CALL-01 strengthened standard used by BL-EXE49–53, (b) requires the verified payload present in int6 AND a live call path there. Payload presence in int6 fails completely (0/6 files, 0 identifier hits), and even on integrate the only references are registration + tests. Therefore: **(a) only** — parts verified and integrated on integrate/main, no executable path in the exe tree.
- Cumulative impact: **NONE.** This is a partial flip of an incomplete canon file (f3blk_00640000_o2.cpp: 262 rows, 合格 62 after MG-43, file NOT complete; completed-file count stays 118). Per the BL-EXE49–53 convention for partial-file payloads, file-level totals are not incremented: **(b) 8 / (a) 108 — unchanged.**

## JOB 1 — DONE: EXE-54 built, byte-identical to EXE-53
- Pre-state VERIFIED (from bl-exe54_check_out.txt actually read): int6 HEAD = 417d80bcb03b6c9fce3ddf5c778576a362474e5e (417d80b) — unchanged since EXE-49…53; branch port/int-20261205 as briefed; git status showed only pre-existing untracked files (int31–int35 logs, target-int* dirs), NO tracked modifications. Current exe before build = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C = EXE-53 exactly.
- Preserve FIRST: copied fo3_viewer.exe -> fo3_viewer_prev.exe; prev after copy = 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C, verified; re-verified after build: unchanged.
- Build command: Set-Location A:\Project\openfo3-int6; C:\Users\metal\.cargo\bin\cargo.exe build --release -p fo3_viewer (script bl-exe54_build.ps1 on PC at A:\Project\bl-exe54_build.ps1, copied from the BL-EXE53 build script, content identical; VM output copy ~/workspace/openfallout3/bl-exe54_build_out.txt).
- Result (from build output actually read): `Finished release profile [optimized] target(s) in 1.31s` (52 warnings, no errors). Cargo found tree up-to-date (HEAD unchanged), no recompilation.
- EXE-54: A:\Project\openfo3-int6\target\release\fo3_viewer.exe — 10,957,312 bytes, SHA-256 3B72F138D7AAC8AD992DD52F64DD2E7E220082A7872E9DDCC84F704B100EC25C
- Byte-identical to EXE-53: YES (same size, same SHA-256) — matches the brief's expectation for unchanged int6 HEAD.
- Post-build: HEAD still 417d80b, git diff --name-only HEAD = empty.
- Exe NOT launched (build-verified only). Nothing pushed. Ledger not edited. No visible windows (SSH/PowerShell hidden session 0).

## Summary
- JOB 1: EXE-54 milestone complete; byte-identical to EXE-53 because int6 HEAD (417d80b) did not change (MG-43 merged to integrate/main only, not int6). Prev preserved and verified.
- JOB 2: MG-43's 50-row payload = (a) only, independently measured (int6: 0/6 files, 0 identifier hits, 0 viewer refs; integrate 71d4615: all hashes match MG-43 exactly, references = lib.rs registration + test modules only). File-level cumulative unchanged: (b) 8 / (a) 108, because the target canon file is not complete (partial flip).
Finished: 2026-12-07 21:2x JST
State: COMPLETE
