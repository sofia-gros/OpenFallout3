# S2-MG-25 STATUS — merge lane: bsshaderproperty.cpp (ledger-G007, 3 rows)

Date: 2026-12-07 18:32– JST
File: src/bsshader/bsshaderproperty.cpp (ledger-G007, 22 rows: 19 現代化層
対象外 + 3 target rows)
Rows: 00b2ad00 (opacity set), 00b2add0 (depth override),
00b39410 (select_pass_list)
Game role: シェーダープロパティの不透明度・深さ上書きと、描画時にどの
レンダーパス列を使うかの選択を担う描画の中核部品
State after this job: **(a) 部品として検証済み (main accumulation only)** —
not (b); (b) requires a later build-lane swap-in + build check against
the run tree.

Owner pre-authorization applied: running builds, tests and git on this
project's worktrees is pre-authorized by the owner (2026-12-07 14:57 JST).
No execution-risk stop has occurred in this job (to be updated if one does).
PC access is session 0 / windowless via ssh-pc.sh only.

## Pre-state (verified by MG-25 before acting)
- Flip-readiness records read in full: S2-VV-35-STATUS.md — rows 00b2ad00
  and 00b2add0 verdict (a) drafted-match; row 00b39410 fixed in vv-35/clone
  @ a85924c (2 missing calls restored: ensure_spawned(1) unconditional in
  the 0xf branch, reset_pass_state(1) on normal-list rebuild; 0x237 add
  gated on special_empty). S2-RA-53-STATUS.md — independent element-level
  PASS on 00b39410 @ a85924c, own scoped test leg green
  (cargo test -p fo3_gamebryo_core b010: 29/29), geometry+0x9c seam
  abstraction judged faithful (divergent inputs are canon UB, outside
  the target). Previous merge pattern: S2-MG-24-STATUS.md (already-
  integrated case) and S2-MG-23-STATUS.md (transfer case).
- Verified implementation state: vv-35/clone HEAD = a85924c
  ("VV-35: fix bsshaderproperty.cpp pass-list selection row").
- PC tree A:\Project\openfo3-integrate: local main tip b727ba7,
  integrate tip 369c3a0, branch integrate, working tree clean,
  push pending 0 (`git rev-list --count origin/main..main` = 0).
- Ledger pre-state (G007, verified by direct read): rows 00b2ad00
  (line 293), 00b2add0 (line 296), 00b39410 (line 308) all field 5 =
  関数がない未実装; the file's other 19 rows are 現代化層.
  Global PASS before: 7,568 (MG-24 recount; MG-25 recounts in the
  flip step itself).

## Payload — NOT yet on PC; transfer required
Unlike MG-24's nimatrix3 payload, no b010_* module exists on PC main or
integrate (verified by full ls-tree of crates/fo3_gamebryo_core/src on
main: no b010_* entries). The three verified rows live in
crates/fo3_gamebryo_core/src/b010_shader_b.rs @ a85924c; its test module
imports crate::b010_shader_a (distant_tree_select_program,
copy_particles_from_source), so b010_shader_a.rs @ a85924c is a required
companion. Both files are self-contained otherwise (no other crate::
deps), carry no decompiler identifiers (grep FUN_/DAT_ = 0 hits), and
are under the 400-line repo limit (263 / 252 lines).
| file | git blob id (@ a85924c) |
|---|---|
| crates/fo3_gamebryo_core/src/b010_shader_a.rs | 52cc36fb3640f0e9ad54192bbd770e692f1ce0ad |
| crates/fo3_gamebryo_core/src/b010_shader_b.rs | aa5d61a952687b9e5ebe7cf81d0677cd54d0d36f |
- lib.rs: `pub mod b010_shader_a;` + `pub mod b010_shader_b;` to be
  added on both PC trees (absent on both; main/integrate lib.rs blobs
  differ from each other, so each tree is edited on its own content).

## Transfer + PC scoped test (integrate)
- Payload staged from git blobs under
  step2-verify-coord/ledger-reflect-69/payload/ (blob ids re-verified
  after staging: 52cc36fb… / aa5d61a9…; SHA-256 a: 11bcc30f…, b: fb2fe50c…).
- scp to the PC integrate tree (explicit paths, options inline/quoted);
  PC-side certutil SHA-256 matched both staged hashes exactly.
- lib.rs: blank line + `pub mod b010_shader_a;` + `pub mod b010_shader_b;`
  appended at the end; tail read-back confirmed.
- Scoped test on integrate (direct cargo exe, session 0, windowless):
  `cargo test --offline -p fo3_gamebryo_core b010` → lib suite
  **test result: ok. 6 passed; 0 failed** (1137 filtered out); the other
  suites in the filter ran 0 tests, all ok. The 6 tests are exactly
  b010_shader_b's inline tests (incl. pass_list_rules and
  pass_list_special_branch_rules, both ok); b010_shader_a carries no
  tests. (RA-53's 29 = all 12 b010 modules in the clone; only the two
  shader modules are this payload.)
- Commit on integrate: **247487c** "integrate bsshaderproperty.cpp
  (ledger-G007, 3 rows verified)" on top of 369c3a0; 3 files, +518;
  working tree clean after.

## Main replay + commits
- Same two files scp'd onto the main checkout (hashes re-verified on
  the PC: 11bcc30f… / fb2fe50c…), same lib.rs append, scoped test on
  main: **test result: ok. 6 passed; 0 failed** (967 filtered out);
  other suites 0 tests, all ok.
- Commits (PC local only; NOT pushed to GitHub in this job):
  - integrate: **7d0921a** "integrate bsshaderproperty.cpp (ledger-G007,
    3 rows verified)" on top of 369c3a0; 3 files, +518. (First committed
    as 247487c with a noreply author email, then amended --reset-author
    to the repo's configured identity sofia-gros; content unchanged.)
  - main: **9827865** "merge to main: src/bsshader/bsshaderproperty.cpp
    (ledger-G007, 3 rows verified)" on top of b727ba7; 3 files, +518.
- Blob identity (three-way): b010_shader_a.rs 52cc36fb… and
  b010_shader_b.rs aa5d61a9… are identical in vv-35/clone @ a85924c,
  PC integrate (7d0921a) and PC main (9827865) — verified by git ls-tree
  on both PC branches.
- lib.rs registrations `pub mod b010_shader_a;` / `pub mod b010_shader_b;`
  present at the end of lib.rs on both trees (tail read-back on each).
- Push pending after: **1 commit** (`git rev-list --count
  origin/main..main` = 1: main 9827865 over origin/main b727ba7).
  For the coordinator's push batch: push PC local main 9827865
  (1 commit). No exe rebuild in this job — that is the coordinator's
  build cycle.
- PC tree left on branch `integrate` @ 7d0921a, working tree clean.
  Temp probe files MG-25 created under A:\Project root were deleted;
  the two scoped-test logs (mg25_test_int.log / mg25_test_main.log)
  remain there as evidence.

## Ledger flip + recount proof
- Script: step2-verify-coord/ledger-reflect-69/reflect_mg25_g007.py
  (log: reflect_mg25_g007.log; change log: change_log_mg25_g007.tsv;
  backup: backup-before/ledger-G007.tsv.mg25-pre; payload copies under
  ledger-reflect-69/payload/).
- ledger-G007.tsv lines 293 / 296 / 308, rows 00b2ad00 / 00b2add0 /
  00b39410: field 5 関数がない未実装 → 合格 (script aborts on any other
  starting state or changed-set mismatch). Machine diff vs backup:
  exactly these three lines changed, field 5 only, nothing else.
- Full-chunk recount in the same step: **global PASS 7,568 → 7,571**
  (+3 exactly). Census after: bsshaderproperty.cpp 合格 3 / 現代化層 19
  of 22 rows — the file's 3 target rows are all 合格 (3/3), file
  complete.
- Completed files (integration-record basis, coordinator's counting):
  **57 → 58** / 1,267.

## Bottom line
bsshaderproperty.cpp is fully merged at 3/3: the verified implementation
(a85924c lineage: VV-35 fix + RA-53 element-level PASS) is
blob-identical in PC integrate (7d0921a) and PC local main (9827865),
the PC scoped test is green on both trees (b010 filter 6/6 — the
payload's own inline tests, incl. both pass-list tests), the 3 G007
ledger rows are flipped to 合格, and the global PASS total is 7,571
by raw recount. Remaining for the coordinator: push main 9827865
(1 commit, small desktop-session batch) and the exe rebuild in the
build cycle. State (a) only.

## Progress log
- 18:32 lane start; records read; pre-state verified (above).
- 18:4x payload transferred to integrate; scoped test green; integrate
  commit (amended to 7d0921a).
- 18:5x main replay: transfer, scoped test green, main commit 9827865;
  blob identity verified; tree restored to integrate, clean.
- 19:0x ledger flip applied and recount-proven (7,571). Job complete.
