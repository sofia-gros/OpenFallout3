# S2-MG-27 STATUS — merge lane: tallgrassgroup.cpp (ledger-G008, 3 rows)

Date: 2026-12-07 18:59– JST
File: src/bsshader/tallgrassgroup.cpp (ledger-G008; the brief names it
src/speedtree/tallgrassgroup.cpp — the ledger/RA-54 canon path is the
bsshader one, same file)
Rows: 00b59950 Reset / 00b599c0 Constructor / 00b59e70 Destroy
Game role: 丈の高い草グループ（頂点バッファ・境界・参照ノード）の
生成／リセット／破棄を行う部品
State after this job: **(a) 部品として検証済み (main accumulation
only)** — not (b); no live call path from the running tree (int6)
into these grass-group functions was confirmed per the CALL-01
standard, and (b) requires a later build-lane swap-in + build check
against the run tree.

Owner pre-authorization applied: running builds, tests and git on this
project's worktrees is pre-authorized by the owner (2026-12-07 14:57 /
18:35 / 18:39 JST). No execution-risk stop has occurred in this job
(to be updated if one does).

## Pre-state (verified by MG-27 before acting)
- Proof records read: S2-RA-54-STATUS.md — independent element-level
  PASS on all 3 rows @ 7ebb741 (clone vv-36/work, branch
  nextwave-b010-draft); RA-54's own scoped leg `cargo test
  -p fo3_gamebryo_core b010_geometry` → 12 passed / 0 failed.
  Previous merge patterns: S2-MG-25-STATUS.md (transfer case),
  S2-MG-26-STATUS.md (transplant case).
- Verified implementation: vv-36/work HEAD = 7ebb741 "VV-36F:
  implement tallgrassgroup.cpp constructor row 00b599c0 (G008) +
  scoped tests for all 3 rows". The commit adds
  crates/fo3_gamebryo_core/src/b010_geometry_d.rs (470 lines, blob
  a367385782bf71e90f43666247d15994e8f23cc7) + lib.rs registration
  `pub mod b010_geometry_d;`. Reset/Destroy live in
  b010_geometry_a.rs (blob @7ebb741: 3cacd28879f0f40ecf840af5c0b675e8006072dd),
  which b010_geometry_d imports (reset_grass_group; tests also import
  destroy_grass_group etc.). No decompiler identifiers in
  b010_geometry_d.rs (grep FUN_/DAT_ = 0 hits). 470 lines exceeds the
  400-line house guideline — RA-54 recorded this as a cosmetic note,
  not a verdict input; carried here as record-only.
- Ledger pre-state (G008, verified by direct read of
  audit/chunks/ledger-G008.tsv): rows 00b59950 (line 403), 00b599c0
  (line 404), 00b59e70 (line 405), all field 5 = 関数がない未実装.
- PC pre-state (verified 19:0x by MG-27): A:\Project\openfo3-integrate
  on branch integrate @ a49603d (MG-26's commit), local main aa87b30,
  origin/main b727ba7 — exactly the brief's stated state; working tree
  clean (0 changes). Push pending = 2 commits (coordinator's batch).
  PC has NO b010_geometry_* modules (only b010_shader_a/b from MG-25).

## Payload — NOT yet on PC; transfer required
The 3 verified rows span two files: Reset/Destroy live in
b010_geometry_a.rs, the Constructor + all 3 rows' tests (5 #[test])
live in b010_geometry_d.rs, which imports reset/destroy from
geometry_a. geometry_a is self-contained (no crate:: imports) and
carries other files' draft rows as well (bolt shape, falloff, sort,
clip) — transferred wholesale as the required companion, exactly the
MG-25 shader_a precedent; only the 3 tallgrassgroup rows flip.
| file | git blob id (@ 7ebb741) | SHA-256 (staged) | lines |
|---|---|---|---|
| crates/fo3_gamebryo_core/src/b010_geometry_a.rs | 3cacd28879f0f40ecf840af5c0b675e8006072dd | 7b4d7d7100c79352ea83b0a6b3f4ca1942deb527a729025d156b524b15892c8b | 373 |
| crates/fo3_gamebryo_core/src/b010_geometry_d.rs | a367385782bf71e90f43666247d15994e8f23cc7 | e42ccdfdb7d1f3680bc8f5d4e10d83ea210ac77ee79a7e9b488fd49a03a46486 | 470 |
Staged under step2-verify-coord/ledger-reflect-72/payload/; blob ids
re-verified by hash-object after staging. lib.rs: `pub mod
b010_geometry_a;` + `pub mod b010_geometry_d;` to be added on both PC
trees (each tree edited on its own content, per MG-25).

## Transfer + PC scoped tests + commits
- scp to the PC integrate tree (explicit paths, options inline/quoted);
  PC-side certutil SHA-256 matched both staged hashes exactly
  (7b4d7d71… / e42ccdfd…). lib.rs: `pub mod b010_geometry_a;` +
  `pub mod b010_geometry_d;` appended at the end (MG-25 shape);
  tail read-back confirmed.
- Scoped test on integrate (direct cargo exe, session 0, windowless):
  `cargo test --offline -p fo3_gamebryo_core b010_geometry` → lib
  suite **test result: ok. 5 passed; 0 failed** (1144 filtered out);
  other suites 0 tests, all ok. The 5 are exactly the tallgrassgroup
  tests: reset_row_zeroes_and_marks (00b59950),
  destroy_row_event_order (00b59e70), construct_row_style_one_high_quality
  / construct_row_style_two_flag_clearing /
  construct_row_flag_bit_already_set_keeps_field (00b599c0).
  (RA-54's 12 = all b010_geometry modules a–d in the clone; only a+d
  are this payload.) Log: A:\Project\mg27_test_int.log.
  Note: the exec call carrying this test was interrupted by a service
  restart; completion was proven from the log file itself, not assumed.
- Commit on integrate: **4d3ad7d** "integrate tallgrassgroup.cpp
  (ledger-G008, 3 rows verified)" on top of a49603d; 3 files, +845;
  working tree clean after.
- Main replay: same two files scp'd onto the main checkout (hashes
  re-verified on the PC: 7b4d7d71… / e42ccdfd…), same lib.rs append,
  scoped test on main: **test result: ok. 5 passed; 0 failed**
  (974 filtered out); other suites 0 tests, all ok.
  Log: A:\Project\mg27_test_main.log.
- Commit on main: **b71c6b7** "merge to main: tallgrassgroup.cpp
  (ledger-G008, 3 rows verified)" on top of aa87b30; 3 files, +845.
  (PC local only; NOT pushed — the push is the coordinator's batch.)
- Blob identity (three-way): b010_geometry_a.rs 3cacd288… and
  b010_geometry_d.rs a3673857… identical in vv-36/work @ 7ebb741,
  PC integrate (4d3ad7d) and PC main (b71c6b7) — verified by git
  ls-tree on both PC branches.
- Push pending after: **3 commits** (`git rev-list --count
  origin/main..main` = 3). No exe rebuild in this job.
- PC tree left on branch `integrate` @ 4d3ad7d, working tree clean.

## Progress log
- 18:59 lane start; records read; clone + ledger pre-state verified.
- 19:0x PC pre-state verified; payload staged + hash-verified.
- 19:1x integrate transfer + scoped test green (5/5); commit 4d3ad7d.
- 19:2x main replay: transfer, scoped test green (5/5), commit
  b71c6b7; blob identity verified; tree restored to integrate, clean.
- 19:3x ledger flip applied and recount-proven (7,572). Job complete.

## Ledger flip + recount proof
- Script: step2-verify-coord/ledger-reflect-72/reflect_mg27_g008.py
  (log: reflect_mg27_g008.log; change log: change_log_mg27_g008.tsv;
  backup: backup-before/ledger-G008.tsv.mg27-pre; payload copies
  under ledger-reflect-72/payload/).
- ledger-G008.tsv lines 403 / 404 / 405, rows 00b59950 / 00b599c0 /
  00b59e70: field 5 関数がない未実装 → 合格 (script aborts on any
  other starting state). Machine diff vs backup: exactly these three
  lines changed, field 5 only (field index 4), nothing else.
- Full-chunk recount in the same step: **global PASS 7,569 → 7,572**
  (+3 exactly). The 7,569 starting point already includes CORR-04's
  ledger-reflect-71 reclassification (3 rows 合格 → バグ修正済み:
  00823bc0 / 00824920 / 0084fdb0), which had taken the MG-26 total
  of 7,572 down to 7,569 before this flip; the delta attributable
  to MG-27 is exactly +3 and the live total after is 7,572.
- File census after (all G008 rows of the file): 合格 3 of 3 —
  tallgrassgroup.cpp is **3/3**, file complete.
- Completed files (integration-record basis, coordinator's
  counting): **59 → 60** / 1,267.

## Bottom line
tallgrassgroup.cpp is fully merged at 3/3: the verified
implementation (VV-36F @ 7ebb741, RA-54 element-level PASS on all 3
rows, RA-54 scoped leg 12/12) is blob-identical in PC integrate
(4d3ad7d) and PC local main (b71c6b7) — b010_geometry_a.rs
3cacd288… (companion carrying Reset/Destroy) and
b010_geometry_d.rs a3673857… (Constructor + the 3 rows' tests),
both == 7ebb741; the PC scoped test is green on both trees
(b010_geometry filter 5/5 — exactly the file's 5 tests); the 3
G008 ledger rows are flipped to 合格 and the global PASS total is
7,572 by raw recount (+3 over the post-CORR-04 live total of
7,569). Remaining for the coordinator: push PC local main b71c6b7
(3 commits in the batch incl. MG-25's 9827865 and MG-26's aa87b30,
over origin/main b727ba7) and the exe rebuild in the build cycle.
State (a) only. Record-only: b010_geometry_d.rs is 470 lines vs
the 400-line house guideline (RA-54 cosmetic note, not a verdict
input).
