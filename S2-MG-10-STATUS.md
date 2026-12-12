# S2-MG-10 STATUS — merge lane: bsstrippsysdata.cpp (ledger-G072, 15 rows)

Date: 2026-12-07 17:14–17:2x JST
File: src/gamebryo2.2/corelibs/niparticle/bsstrippsysdata.cpp (ledger-G072, 15 rows)
Game role: パーティクルの帯状データの保持と読み書き
State after this job: **(a) 部品として検証済み (main accumulation only)** — not (b);
(b) requires a later build-lane swap-in + build check against the run tree.

## Pre-state (verified by MG-10 before acting)
- PC tree A:\Project\openfo3-integrate: local main tip c99590f (nimatrix3
  merged, not yet pushed; push pending was 5 commits: 7877c76, e4a0830,
  3589e2c, 9c7448d, c99590f), integrate tip ae17085, branch integrate,
  working tree clean.
- Ledger global PASS = 7,262 (MG-10's own full-chunk recount over
  audit/chunks/ledger-*.tsv, field 5 == 合格, in the flip step).
- Flip-readiness: VV-20 audit (a) 7 rows + VV-20 fixes (b) 8 rows at commit
  e21edfe in vm-drafts/vv-20 + RA-19 independent re-audit 8/8 PASS with its
  own scoped test 29/29. RA-19 judged the 00ac5c50 format-template caveat
  non-blocking; carried as-is, not re-litigated.
- PC tree had NO b057 modules on either branch.

## Payload (final form at vv-20 @ e21edfe)
- crates/fo3_gamebryo_core/src/b057_strip_data.rs (302 lines) — byte-identical
  to the e21edfe blob; the only module this file's 15 rows map to. Its sole
  cross-crate dependency is crate::rtti_objects (already in the PC tree).
- crates/fo3_gamebryo_core/src/b057_strip_tests.rs (new, merge-lane
  extraction): the shared b057_tests.rs at e21edfe covers ALL b057 modules
  (mesh particle / screen / time — not yet merged), so it cannot land whole.
  This file carries ONLY the 10 strip-data tests, extracted verbatim from
  b057_tests.rs @ e21edfe (test bodies unchanged; header + `use
  crate::b057_strip_data::*;` adapted). The other 19 b057 bundle tests stay
  with their own files' future merges.
- lib.rs registration: `pub mod b057_strip_data;` + `pub mod
  b057_strip_tests;` appended at the END of the PC lib.rs (+3 lines incl.
  blank), per the established replay procedure.
- CAUTION honoured: only this file's 15 G072 rows flipped; the b057 chunk's
  other files' rows (incl. nimeshparticlesystem's b057_mesh_particle rows)
  untouched.

## Hash proof (INV-02 — blob-based)
| file | VM source SHA-256 | PC worktree | integrate blob 3f4fb04 | main blob b710db9 |
|---|---|---|---|---|
| b057_strip_data.rs | 7a5a15fbaba68ab148c594e373e70e1b16104e544dcd1eeeb0055c9128a5650c (git show e21edfe blob) | same | same | same |
| b057_strip_tests.rs | 6fd7c1c2b97f45516fedd91b9d4d1b6d78453defa052443bad8c328d391c6b4c (extracted file) | same | same | same |
Git blob ids identical in all three trees (VM e21edfe = integrate 3f4fb04 =
main b710db9): b057_strip_data.rs 7d5b28244a73a7f3eff21b60cd76237644791f9d,
b057_strip_tests.rs 6e163976bebefd2638d40532fc8f5c9191bf5858. No CR-stripped
comparison was needed. Transfer was two explicit-path scp copies of the
payload files only (options inline and quoted).

## PC scoped test
`cargo test --offline -p fo3_gamebryo_core b057` (SSH session 0, windowless),
judged by "test result: ok" lines, run on BOTH the integrate tree and the
main tree: **test result: ok. 10 passed; 0 failed; 0 ignored** on each —
exactly this file's 10 strip-data tests (the remaining 19 of VV-20/RA-19's
29 b057 bundle tests belong to the not-yet-merged b057 files).

## Commits (PC local only; NOT pushed to GitHub in this job)
- integrate: **3f4fb043473eeda997b759778a157d66721f232b**
  "integrate bsstrippsysdata.cpp (ledger-G072, 15 rows verified)"
  on top of ae17085. 3 files, +419.
- main: **b710db91a42e35a347c171ace17576f2fc1466f3**
  "merge to main: src/gamebryo2.2/corelibs/niparticle/bsstrippsysdata.cpp
  (ledger-G072, 15 rows verified)", on top of c99590f.
  Same 3-file +419 payload replay (non-lib files taken from the integrate
  tip via `git show`; lib.rs lines appended at end).
- Push pending is now 6 commits (7877c76 + e4a0830 + 3589e2c + 9c7448d +
  c99590f + b710db9) over origin/main. NOT pushed in this job, per
  instructions.
- PC tree left on branch `integrate` @ 3f4fb04, working tree clean.

## Ledger flip + recount proof
- Script: step2-verify-coord/ledger-reflect-54/reflect_mg10_g072.py
  (log: reflect_mg10_g072.log; change log: change_log_mg10_g072.tsv;
  backup: backup-before/ledger-G072.tsv.mg10-pre).
- ledger-G072.tsv: exactly the 15 rows for
  src/gamebryo2.2/corelibs/niparticle/bsstrippsysdata.cpp (VAs 00ac46e0,
  00ac5340, 00ac53b0, 00ac53e0, 00ac5400, 00ac5420, 00ac5440, 00ac5470,
  00ac5490, 00ac54b0, 00ac5540, 00ac5600, 00ac5b90, 00ac5c50, 00c25ee0)
  flipped field 5 → 合格 (all 15 from 関数がない未実装); field-5-only diff
  proven (15 changed lines, all other fields identical); the file's other
  rows (3 合格 / 3 中身が違う / 1 現代化層) and all other files' G072 rows
  untouched.
- Full-chunk recount in the same step: **global PASS 7,262 → 7,277**
  (+15 exactly). Census agrees.

## Bottom line
bsstrippsysdata.cpp is fully merged: payload byte-identical in integrate
(3f4fb04) and local main (b710db9), scoped PC test 10/10 green on both
trees, 15 G072 rows flipped, global PASS 7,262 → 7,277 proven by recount.
No GitHub push in this job. State (a) only.
