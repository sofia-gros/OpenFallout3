# S2-MG-11 STATUS — merge lane: shadowscenelight.cpp (ledger-G008, 18 rows)

Date: 2026-12-07 17:17–17:2x JST
File: src/bsshader/shadowscenelight.cpp (ledger-G008, 18 rows)
Game role: 影を落とす光源の管理と影描画の実行
State after this job: **(a) 部品として検証済み (main accumulation only)** — not (b);
(b) requires a later build-lane swap-in + build check against the run tree.

## Pre-state (verified by MG-11 before acting)
- PC tree A:\Project\openfo3-integrate: local main tip b710db9 (bsstrippsysdata
  merged, not yet pushed; push pending was 6 commits), integrate tip 3f4fb04,
  branch integrate, working tree clean.
- Ledger global PASS = 7,277 (MG-11's own full-chunk recount over
  audit/chunks/ledger-*.tsv, field 5 == 合格, in the flip step).
- Flip-readiness: VV-19 verification (a) 8 rows matched as drafted + (b) 10 rows
  implemented at final form commit 43464fd in vm-drafts/vv-19; RA-18 independent
  re-audit 10/10 PASS; RA-18T2 independent scoped test leg green at 43464fd
  (vv19 10/10, b055 15/15).
- PC tree had NO b055_shadow_* or vv19_* modules on either branch
  (b055_staging_b/d only, from other files' merges).

## Payload (final form at vv-19 @ 43464fd)
- crates/fo3_gamebryo_core/src/b055_shadow_list.rs (174 lines) — the (a)-row
  RefList/MultiBoundLists/scalar-deleting-destructor module.
- crates/fo3_gamebryo_core/src/b055_shadow_light.rs (221 lines) — attenuation,
  shader range, defaults, face bit, matrix translation + helpers the vv19
  modules reuse.
- crates/fo3_gamebryo_core/src/vv19_shadow_walk.rs (178), vv19_shadow_misc.rs
  (167), vv19_add_geometry.rs (95), vv19_shadow_pass.rs (150),
  vv19_shadow_update.rs (250), vv19_render_faces.rs (165) — the (b)-row
  implementations; vv19_tests.rs (318, 10 tests).
- crates/fo3_gamebryo_core/src/b055_shadow_tests.rs (new, merge-lane
  extraction): the shared b055_tests.rs at 43464fd covers ALL b055 modules
  (incl. the not-yet-merged b055_staging_a/b/c files), so it cannot land
  whole. This file carries ONLY the 7 shadowscenelight tests, extracted
  verbatim from b055_tests.rs @ 43464fd (pop_front_back_order,
  remove_at_middle_and_element, activate_pending_moves_last,
  scalar_deleting_and_arg_store, attenuation_cases, shader_range_and_face_bit,
  shadow_defaults_and_translation; test bodies unchanged; header + the two
  shadow `use` lines adapted). The other 8 b055 bundle tests stay with their
  own files' future merges. (MG-10 b057_strip_tests.rs precedent.)
- lib.rs registration appended at the END of the PC lib.rs (+14 lines):
  `pub mod b055_shadow_list;`, `pub mod b055_shadow_light;`,
  `#[cfg(test)] mod b055_shadow_tests;`, the six `pub mod vv19_*;`,
  `#[cfg(test)] mod vv19_tests;` — per the established replay procedure.
- CAUTION honoured: only this file's 18 G008 rows flipped; the b055 staging
  files' rows and all other G008 rows untouched.

## Hash proof (INV-02 — blob-based)
SHA-256 of the VM blobs (git show 43464fd:<path>):
| file | SHA-256 |
|---|---|
| b055_shadow_list.rs | d1794ad03619dede093b1d2e6f2c96cb799b5b909dd8c3591bdb4479ad27fae2 |
| b055_shadow_light.rs | a5dc974903e337e79c0a9d8796c7fae768b92f990ed1063c322b56fba8de90e2 |
| b055_shadow_tests.rs (extracted) | 1e4bab907df8cca9ed9e816fe56351c5405a3762337d59c2a03860d77e7a6117 |
| vv19_add_geometry.rs | 4c9d04ffa7b2f70971e1e0eef5ba915d690bff4dd50072cac735483a2f615b42 |
| vv19_render_faces.rs | 08ae10f4d57cd2789bce90a5d7f70dedce84d411e5f9a381dcd2f2162ebf6f04 |
| vv19_shadow_misc.rs | 5479502f55f33eda9cf989a594bd4a6639945adecd98153ec9899e06a9eebbdf |
| vv19_shadow_pass.rs | 6a35fb0e3c2fe2ff4fc5a078f880a2e9171f6068987e2a814e28a91ca31e0191 |
| vv19_shadow_update.rs | 19ec99ed22d0061d8c01c5274503f65c1bfbb21fa05c703368d839e48135b496 |
| vv19_shadow_walk.rs | a3860b4db61eba2f51b13131c084c0802c0bf9ca5ba1ae05a209c68172145246 |
| vv19_tests.rs | 8433eabfea6044193156c792d8ceba9193a36b45faa91d9d6cd4eead5b827528 |
Git blob ids identical in all three trees (VM 43464fd = integrate 751b6eb =
main 6c2c14b): b055_shadow_list 78906874e7d783cea6532c58df74062fdb6f59bf,
b055_shadow_light fdc58ca44f2442cb96d4b79bdcbb261743612432,
b055_shadow_tests 11e7ce657e9d97af64fc9cf4580ef811221c1a01,
vv19_add_geometry 5dcec17e0dabfac96042738696936823d2d2b73c,
vv19_render_faces 508ffca60d3de29e4c98cb47dd7f28a3aa41102e,
vv19_shadow_misc 0415c758be1610e6d1694c5c62daf9ebf710d23a,
vv19_shadow_pass 3fae8175c6d014f5771679ab433f58f9a9f3f26e,
vv19_shadow_update a443871c677ab4ca22552c41541d720d40e9a916,
vv19_shadow_walk 2024df4c94cc44f213800f773bc6e0e0fa6ac698,
vv19_tests 6282635a29dbcb91ad1035e607da6d476a92c6d2.
No CR-stripped comparison was needed (blob identity is the proof; the PC
worktree files carry CRLF per core.autocrlf=true, as expected). Transfer was
one explicit-path scp copy of the 10 payload files only (options inline and
quoted); the main-side replay took the non-lib files from the integrate tip
via `git show`.

## PC scoped test
`cargo test --offline -p fo3_gamebryo_core vv19` and `... b055` (SSH session 0,
windowless), judged by "test result: ok" lines, run on BOTH the integrate tree
and the main tree:
- vv19: **test result: ok. 10 passed; 0 failed** on each.
- b055: **test result: ok. 7 passed; 0 failed** on each — exactly this file's
  7 extracted shadow tests (the remaining 8 of RA-18T2's 15 b055 bundle tests
  belong to the not-yet-merged b055 staging files).

## Commits (PC local only; NOT pushed to GitHub in this job)
- integrate: **751b6eb44f80e6904935ffe3cf1101602121f623**
  "integrate shadowscenelight.cpp (ledger-G008, 18 rows verified)"
  on top of 3f4fb04. 11 files, +1820.
- main: **6c2c14b921b99a15003027e7fd0b038d64511acc**
  "merge to main: src/bsshader/shadowscenelight.cpp (ledger-G008, 18 rows
  verified)", on top of b710db9. Same 11-file +1820 payload replay (non-lib
  files from the integrate tip via `git show`; lib.rs lines appended at end).
- Push pending is now 7 commits (7877c76 + e4a0830 + 3589e2c + 9c7448d +
  c99590f + b710db9 + 6c2c14b) over origin/main. NOT pushed in this job, per
  instructions.
- PC tree left on branch `integrate` @ 751b6eb, working tree clean.

## Ledger flip + recount proof
- Script: step2-verify-coord/ledger-reflect-55/reflect_mg11_g008.py
  (log: reflect_mg11_g008.log; change log: change_log_mg11_g008.tsv;
  backup: backup-before/ledger-G008.tsv.mg11-pre).
- ledger-G008.tsv: exactly the 18 rows for src/bsshader/shadowscenelight.cpp
  (VAs 00469c50, 0058b9a0, 00ab43e0, 00af0700, 00af07e0, 00b1df20, 00b20af0,
  00b20b40, 00b21180, 00b215a0, 00b21960, 00b21ab0, 00b21ba0, 00b21c80,
  00b21da0, 00b220e0, 00b22110, 00b5a5c0) flipped field 5 → 合格 (all 18 from
  関数がない未実装); field-5-only diff proven (18 changed lines, all other
  fields identical); the file's other G008 rows (incl. the line-2 合格 and
  line-3 現代化層 rows) and all other files' G008 rows untouched.
- Full-chunk recount in the same step: **global PASS 7,277 → 7,295**
  (+18 exactly). Census agrees.

## Bottom line
shadowscenelight.cpp is fully merged: payload blob-identical in integrate
(751b6eb) and local main (6c2c14b), scoped PC tests green on both trees
(vv19 10/10, b055-shadow 7/7), 18 G008 rows flipped, global PASS
7,277 → 7,295 proven by recount. No GitHub push in this job. State (a) only.
