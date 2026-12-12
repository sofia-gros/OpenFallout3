# S2-MG-14 STATUS — merge lane: nimeshparticlesystem.cpp (ledger-G072, 18 rows)

Date: 2026-12-07 17:28–17:4x JST
File: src/gamebryo2.2/corelibs/niparticle/nimeshparticlesystem.cpp (ledger-G072, 18 rows)
Game role: メッシュ状パーティクルシステムの更新と複製
State after this job: **(a) 部品として検証済み (main accumulation only)** — not (b);
(b) requires a later build-lane swap-in + build check against the run tree.

## Pre-state (verified by MG-14 before acting)
- PC tree A:\Project\openfo3-integrate: local main tip 93e4755 (f3blk_00a60000_o2_2
  merged, not yet pushed; push pending was 9 commits), integrate tip ac3f1fc,
  branch integrate, working tree clean.
- Flip-readiness: VV-21 audit (a) 11 rows + VV-21F fixes (b) 7 rows at commit
  f1a739f in vm-drafts/vv-21 + RA-29 independent re-audit 7/7 PASS with its own
  scoped test 32/32 (b057 bundle).
- Ledger G072 rows for this canon file: 19 total = 18 関数がない未実装 (flip
  targets) + 1 already 合格 (0085bff0, untouched).
- CAUTION honoured: G072 also holds bsstrippsysdata row 00ac5c50, whose flip was
  REVERTED by CORR-02 (now 関数がない未実装) — NOT touched by this flip
  (verified still 関数がない未実装 after the flip).

## Payload (final form at vv-21 @ f1a739f; draft 4cafbd4 + fixes f1a739f)
- crates/fo3_gamebryo_core/src/b057_mesh_particle.rs (356 lines) — byte-identical
  to the f1a739f blob; the only module this file's 18 rows map to. No cross-crate
  dependencies beyond itself.
- crates/fo3_gamebryo_core/src/b057_mesh_tests.rs (new, merge-lane extraction,
  109 lines): the shared b057_tests.rs at f1a739f covers ALL b057 modules
  (screen / time / strip — strip already merged by MG-10, screen/time not yet),
  so it cannot land whole. This file carries ONLY the 9 mesh-particle tests,
  extracted verbatim from b057_tests.rs @ f1a739f (test bodies unchanged; header +
  `use crate::b057_mesh_particle::*;` adapted) — the same pattern MG-10 used for
  b057_strip_tests.rs. The other 23 b057 bundle tests stay with their own files'
  future merges; no test already in main is duplicated.
- lib.rs registration: `pub mod b057_mesh_particle;` + `pub mod b057_mesh_tests;`
  appended at the END of the PC lib.rs (+3 lines incl. blank), per procedure.

## Hash proof (INV-02 — blob-based)
| file | SHA-256 (VM blob, git show f1a739f) | PC worktree | integrate blob dec0dd3 | main blob 24971ba |
|---|---|---|---|---|
| b057_mesh_particle.rs | 853630879886ca5089595f4259bffeb15f946e40d95a89bbbaf878e08ceaa2dd | same | same | same |
| b057_mesh_tests.rs | 3a0891a5facebd1f17c13c317c8f5d97eb34d8873173ca8ff778179d390fdf80 (extracted file) | same | same | same |
Git blob ids identical in all three trees (VM f1a739f = integrate dec0dd3 =
main 24971ba): b057_mesh_particle.rs 223015651b887fbab95f3d12c4f0195fe8030512,
b057_mesh_tests.rs 2518458e9bbedd02e30564cba309d6f5510af46d.
No CR-stripped comparison was needed (blob identity is the proof; PC worktree
hashes matched the LF blob hashes directly). Transfer was one explicit-path
scp copy of the 2 payload files only (options inline and quoted); the main-side
replay took the non-lib files from the integrate tip via `git checkout
integrate -- <paths>`.

## PC scoped test
`cargo test --offline -p fo3_gamebryo_core b057` (SSH session 0, windowless),
judged by "test result: ok" lines, run on BOTH the integrate tree and the
main tree: **test result: ok. 19 passed; 0 failed; 0 ignored** on each —
exactly the b057 family now in main (MG-10's 10 strip tests + this file's
9 mesh-particle tests).

## Commits (PC local only; NOT pushed to GitHub in this job)
- integrate: **dec0dd30fd4719300769c302d780f82ace6d570f**
  "integrate nimeshparticlesystem.cpp (ledger-G072, 18 rows verified)"
  on top of ac3f1fc. 3 files, +468.
- main: **24971baaa94908ae7765d54a4a2a370732506115**
  "merge to main: src/gamebryo2.2/corelibs/niparticle/nimeshparticlesystem.cpp
  (ledger-G072, 18 rows verified)", on top of 93e4755. Same 3-file +468
  payload replay (non-lib files from the integrate tip; lib.rs lines
  appended at end, deduplicated — main had no b057_mesh_* modules).
- Push pending is now **10 commits** over origin/main (verified by count).
  NOT pushed in this job, per instructions.
- PC tree left on branch `integrate` @ dec0dd3, working tree clean.

## Ledger flip + recount proof
- Script: step2-verify-coord/ledger-reflect-58/reflect_mg14_g072.py
  (log: reflect_mg14_g072.log; change log: change_log_mg14_g072.tsv;
  backup: backup-before/ledger-G072.tsv.mg14-pre; payload copies under
  ledger-reflect-58/payload/).
- ledger-G072.tsv: exactly the 18 rows for
  src/gamebryo2.2/corelibs/niparticle/nimeshparticlesystem.cpp (VAs 00abb760,
  00ac1420, 00ac1470, 00ac1520, 00ac1590, 00ac1670, 00ac16a0, 00ac16c0,
  00ac1700, 00ac1770, 00ac17c0, 00ac1930, 00ac19a0, 00ac19e0, 00ac5960,
  00c21900, 00c21bb0, 00c26350) flipped field 5 → 合格 (all 18 from
  関数がない未実装); field-5-only diff proven (18 changed lines, all other
  fields identical); the already-合格 row 0085bff0, the CORR-02-reverted
  bsstrippsysdata row 00ac5c50, and all other files' G072 rows untouched.
- Full-chunk recount in the same step: **global PASS 7,362 → 7,380**
  (+18 exactly). Census agrees.

## Bottom line
nimeshparticlesystem.cpp is fully merged: payload blob-identical in integrate
(dec0dd3) and local main (24971ba), scoped PC tests green on both trees
(b057 family 19/19, incl. this file's 9 mesh-particle tests), 18 G072 rows
flipped, global PASS 7,362 → 7,380 proven by recount. No GitHub push in this
job. State (a) only.
