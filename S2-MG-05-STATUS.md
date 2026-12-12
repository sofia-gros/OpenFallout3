# S2-MG-05 STATUS — merge lane: nipsysmeshupdatemodifier.cpp (ledger-G072, 18 rows)

Date: 2026-12-07 16:53–17:0x JST
File: src/gamebryo2.2/corelibs/niparticle/nipsysmeshupdatemodifier.cpp (ledger-G072, 18 rows)
Game role: パーティクルのメッシュ更新（発生した粒子の形の差し替え）
State after this job: **(a) 部品として検証済み (main accumulation only)** — not (b);
(b) requires a later build-lane swap-in + build check against the run tree.

## Pre-state (verified by MG-05 before acting)
- PC tree A:\Project\openfo3-integrate: local main tip 57148fd (hkmatrix4 merged),
  integrate tip 16b50e7, branch integrate, working tree clean.
- Ledger global PASS = 7,185 (MG-05's own full-chunk recount over
  audit/chunks/ledger-*.tsv, field 5 == 合格).
- Flip-readiness: VV-22 audit (a) 15 rows + RA-16 independent re-audit of the
  3 class-(b) rows (L159, L162, L163) 3/3 PASS, RA-16 scoped test 9/9 green.

## Payload (from vm-drafts/vv-22 @ 6d17f34b316d18789734e6609d449e5ab65a6910)
5 new files + lib.rs registration (4 `pub mod` lines; appended at the END of
the PC lib.rs per the established replay procedure, +5 lines incl. blank):
- crates/fo3_gamebryo_core/src/b058_mesh_update.rs
- crates/fo3_gamebryo_core/src/b058_mesh_update2.rs
- crates/fo3_gamebryo_core/src/b058_point3_extra.rs
- crates/fo3_gamebryo_core/src/b058_point3_interp.rs
- crates/fo3_gamebryo_core/tests/b058_mesh_update_tests.rs

## Hash proof (INV-02 check — three-way, all identical, NO CR difference)
| file | VM source | PC worktree | integrate blob a121b0f | main blob 7877c76 |
|---|---|---|---|---|
| b058_mesh_update.rs | 4dadd34254b3917457c45c4768c1a725ae1c93a4e26ef76ba67eb6ec0042e933 | same | same | same |
| b058_mesh_update2.rs | 07ea42ac682a1b34199b5f5c49f56b4b1b09c975b370e25c686060916a4ddd50 | same | same | (not re-hashed; same checkout-from-integrate replay) |
| b058_point3_extra.rs | fd4ccc948eb51592c3bd2f80d6bf2df65df8a488447c0ec6ed7ffc7dfb501f77 | same | same | (same) |
| b058_point3_interp.rs | aa7d20dbb6eb4ce2892e5664e52289085006d3b3ed2fa4f90727ab166d3bd4d0 | same | same | (same) |
| b058_mesh_update_tests.rs | 2e1c847196b13390a7b508868900b207819eee2881fdd9e7ddbb8289c2e75a3c | same | same | same |
Unlike the previous merge's payload, this one shows NO hash mismatch at any
stage: VM source, PC working tree, committed integrate blob and committed
main blob are byte-identical (LF preserved; git printed the usual
"LF will be replaced by CRLF" warning at add time but stored LF as-is).
No CR-stripped comparison was needed. INV-02 remains open for the earlier
case; this merge does not reproduce it.
Transfer note: the PC tree had no crates/fo3_gamebryo_core/tests/ directory,
so the first scp of the test file landed as a plain file named `tests`
(content verified byte-identical, 3,896 bytes, hash above); MG-05 removed
it, created the directory, and re-transferred to the correct path.

## PC scoped test
`cargo test -p fo3_gamebryo_core --test b058_mesh_update_tests` (SSH
session 0, windowless), run on BOTH the integrate tree and the main tree:
**test result: ok. 9 passed; 0 failed; 0 ignored** on each. Matches VV-22's
and RA-16's scoped 9/9.

## Commits (PC local only; NOT pushed to GitHub in this job)
- integrate: **a121b0f69b5e0710045319b94d93303b70254715**
  "integrate nipsysmeshupdatemodifier.cpp (ledger-G072, 18 rows verified)"
  on top of 16b50e7. 6 files, +1108.
- main: **7877c762a51f41391cc911a58493935b445aae45**
  "merge to main: src/gamebryo2.2/corelibs/niparticle/nipsysmeshupdatemodifier.cpp
  (ledger-G072, 18 rows verified)", on top of 57148fd.
  Same 6-file +1108 payload replay (non-lib files taken from the integrate
  tip; lib.rs lines appended at end).
- PC tree left on branch `integrate` @ a121b0f, working tree clean.

## Ledger flip + recount proof
- Script: step2-verify-coord/ledger-reflect-49/reflect_mg05_g072.py
  (log: reflect_mg05_g072.log; change log: change_log_mg05_g072.tsv;
  backup: backup-before/ledger-G072.tsv.mg05-pre).
- ledger-G072.tsv: exactly the 18 rows for
  src/gamebryo2.2/corelibs/niparticle/nipsysmeshupdatemodifier.cpp
  (lines 155–170, 529, 530) flipped field 5 関数がない未実装 → 合格;
  field-5-only diff proven (18 changed lines, all other fields identical);
  other files' rows in G072 untouched.
- Full-chunk recount in the same step: **global PASS 7,185 → 7,203**
  (+18 exactly). Census agrees.

## Bottom line
nipsysmeshupdatemodifier.cpp is fully merged: payload byte-identical in
integrate (a121b0f) and local main (7877c76), scoped PC test 9/9 green on
both trees, 18 G072 rows flipped, global PASS 7,185 → 7,203 proven by
recount. No GitHub push in this job. State (a) only.
