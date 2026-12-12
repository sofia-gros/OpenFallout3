# S2-MG-09 STATUS — merge lane: nimatrix3.cpp (ledger-G071, 15 rows)

Date: 2026-12-07 17:11–17:2x JST
File: src/gamebryo2.2/corelibs/nimain/console/nimatrix3.cpp (ledger-G071, 15 rows)
  (task brief named the canon file src/gamebryo2.2/corelibs/nicollision/nimatrix3.cpp;
  the ledger's canon_file field — used for the flip match — is
  src/gamebryo2.2/corelibs/nimain/console/nimatrix3.cpp, exactly the stated
  15 rows / 10 未実装 + 5 中身が違う. Same note as in S2-VV-27-STATUS.md.)
Game role: 3x3行列の演算（回転の表現と分解）
State after this job: **(a) 部品として検証済み (main accumulation only)** — not (b);
(b) requires a later build-lane swap-in + build check against the run tree.

## Pre-state (verified by MG-09 before acting)
- PC tree A:\Project\openfo3-integrate: local main tip 9c7448d (crt_callback
  merged, not yet pushed; push pending was 4 commits: 7877c76, e4a0830,
  3589e2c, 9c7448d), integrate tip 6847ac0, branch integrate, working tree clean.
- Ledger global PASS = 7,247 (MG-09's own full-chunk recount over
  audit/chunks/ledger-*.tsv, field 5 == 合格).
- Flip-readiness: VV-27 audit (a) 13 rows + VV-27F fixes of 2 rows
  (00823590 polynomial atan replacing libm atan2; 00823bc0 true C %g) at
  commit b50bcff in vm-drafts/vv-27 + RA-23 independent re-audit 2/2 PASS
  with its own scoped test 11/11. RA-23's named half-π assumption
  (extern value not in canon sources; fix uses 1.5707964 documented in
  nimatrix3.cpp:561; PASS stands with a revocation condition if a future
  binary read contradicts it) is carried as-is; the flip proceeded on
  RA-23's verdict without re-litigation.
- PC tree had NO b050_matrix3 modules on either branch; no lib.rs
  duplication risk.

## Payload (from vm-drafts/vv-27 @ b50bcff, final form incl. the VV-27F fixes)
2 new files + lib.rs registration (2 `pub mod` lines; appended at the END of
the PC lib.rs per the established replay procedure, +3 lines incl. blank):
- crates/fo3_gamebryo_core/src/b050_matrix3.rs (377 lines; b50bcff form)
- crates/fo3_gamebryo_core/src/b050_matrix3_eigen.rs (264 lines; unchanged since 8a469f2)
The other B050 draft files (b050_bvtree_agent / convex_list_agent /
end_of_step / group_filter in fo3_physics) were NOT part of this payload.

## Hash proof (INV-02 — blob-based, all identical, NO CR difference)
| file | VM blob b50bcff SHA-256 | PC worktree | integrate blob ae17085 | main blob c99590f |
|---|---|---|---|---|
| b050_matrix3.rs | 103d861835bd0497351cbf0abd64c0a9ea34a0a0381712e81d93b5083c63c5a4 | same | same | same |
| b050_matrix3_eigen.rs | b77b88f37be4357ebc895a47fdf323ab812ed2dfc5bc41a115103d1f035c6060 | same | same | same |
Git blob ids are likewise identical in all three trees (VM b50bcff =
integrate ae17085 = main c99590f): b050_matrix3.rs
7834e603d712e7fe5cd05a8ba8bfdb7f5e71aa4d, b050_matrix3_eigen.rs
04852606d0899ce056e44dc4dd24f9e939935bd8. VM hashes taken from
`git show b50bcff:<path>` blobs; PC worktree hashes via certutil SHA256.
No CR-stripped comparison was needed. Transfer was two explicit-path scp
copies of the extracted payload files only (options inline and quoted).

## PC scoped test
`cargo test --offline -p fo3_gamebryo_core b050_matrix3` (SSH session 0,
windowless), judged by "test result: ok" lines, run on BOTH the integrate
tree and the main tree:
**test result: ok. 11 passed; 0 failed; 0 ignored** on each.
Matches VV-27F's and RA-23's 11/11. The main-tree run also proves the final
lib.rs (with all prior merges' modules plus the two new registrations, no
duplicates) compiles.

## Commits (PC local only; NOT pushed to GitHub in this job)
- integrate: **ae17085d1c49e206077942b69de0414bc28b60cf**
  "integrate nimatrix3.cpp (ledger-G071, 15 rows verified)"
  on top of 6847ac0. 3 files, +644.
- main: **c99590f82dcc992143c3316ff00b91a5632c5ca0**
  "merge to main: src/gamebryo2.2/corelibs/nimain/console/nimatrix3.cpp
  (ledger-G071, 15 rows verified)", on top of 9c7448d.
  Same 3-file +644 payload replay (non-lib files taken from the integrate
  tip via `git show`; lib.rs lines appended at end).
- Push pending is now 5 commits (7877c76 + e4a0830 + 3589e2c + 9c7448d +
  c99590f) over origin/main. NOT pushed in this job, per instructions.
- PC tree left on branch `integrate` @ ae17085, working tree clean.

## Ledger flip + recount proof
- Script: step2-verify-coord/ledger-reflect-53/reflect_mg09_g071.py
  (log: reflect_mg09_g071.log; change log: change_log_mg09_g071.tsv;
  backup: backup-before/ledger-G071.tsv.mg09-pre).
- ledger-G071.tsv: exactly the 15 rows for
  src/gamebryo2.2/corelibs/nimain/console/nimatrix3.cpp (lines 2–16, VAs
  008225c0…00823d60) flipped field 5 → 合格 (10 rows from 関数がない未実装,
  5 rows from 関数あるが中身が違う); field-5-only diff proven (15 changed
  lines, all other fields identical); other files' rows in G071 untouched
  (incl. the nimatrix3_h_unit.cpp row at line 32).
- Full-chunk recount in the same step: **global PASS 7,247 → 7,262**
  (+15 exactly). Census agrees.

## Bottom line
nimatrix3.cpp is fully merged: payload byte-identical in integrate
(ae17085) and local main (c99590f), scoped PC test 11/11 green on both
trees, 15 G071 rows flipped, global PASS 7,247 → 7,262 proven by recount.
No GitHub push in this job. State (a) only.
