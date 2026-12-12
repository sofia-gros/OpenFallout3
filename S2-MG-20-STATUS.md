# S2-MG-20 STATUS — merge lane: f3blk_004e0000_o2_2.cpp (ledger-G012, 4 rows)

Date: 2026-12-07 17:50–18:0x JST
File: src/f3staging/f3blk_004e0000_o2_2.cpp (ledger-G012, 4 rows)
Game role: 物理ワールドの生成やオブジェクト参照の探索など土台処理
State after this job: **(a) 部品として検証済み (main accumulation only)** — not (b);
(b) requires a later build-lane swap-in + build check against the run tree.

## Pre-state (verified by MG-20 before acting)
- PC tree A:\Project\openfo3-integrate: local main tip 2d5a542 (f3blk_00b80000_o2
  merged, push pending 2), integrate tip 4a66726, branch integrate, clean.
- Flip-readiness: VV-30 audit (a) 2 rows (004e2320, 004f18c0) + VV-30F fixes
  (b) 2 rows (004e7690, 004f85a0) at commit 0aff76f in vm-drafts/vv-30f +
  RA-40 independent re-audit 2/2 PASS (constants independently re-verified,
  own tests 18/18 + 2/2).
- Ledger global PASS before: 7,518 (raw recount of all chunks).

## Payload (delta 8432c5a → 0aff76f in vv-30f, deduplicated against main)
Shared-module caution honoured: b014_game_a/a2/c2 and the VV-31 form of
b014_game_c were already in main (MG-15). The delta touches 3 files:
- crates/fo3_gamebryo_core/src/b014_game_b.rs (new to main, whole file from
  0aff76f; holds find_extra_recursive 004e7690 + refr_query 004f18c0)
- crates/fo3_gamebryo_core/src/b014_game_c.rs (3-way merged: main's VV-31
  form as current, 8432c5a as base, 0aff76f as other — `git merge-file`,
  clean, no conflicts; VV-31 hunks and VV-30F hunks are in disjoint regions.
  Holds create_physics_body 004f85a0 + update_global_position 004e2320)
- crates/fo3_gamebryo_core/tests/b014_vv30f.rs (new integration tests)
- lib.rs: `pub mod b014_game_b;` appended at the END (+1 line, count==1,
  deduplicated; a/a2/c/c2 already present).

## Hash proof (INV-02 — blob-based)
| file | SHA-256 |
|---|---|
| b014_game_b.rs | 2d81cf722cb85e3c57c8a6134e0226b606365440bf3e41e84aedd1e2a8e89564 (= 0aff76f blob) |
| b014_vv30f.rs (tests) | a20057b275213b2fe04f0ff3bd356e5239883e4b45e5c9b6ef18ef7f00021ebb (= 0aff76f blob) |
| b014_game_c.rs (merged) | a50f2d29b9448126faeac7407cfdaa39629baa77fbc3bf55f2c7b899d134ca7d (new merged blob; 0aff76f-only form was fd2cf01b…) |
PC worktree Get-FileHash after scp matched all three payload hashes exactly
(no CR conversion). Git blob ids identical in integrate (1f11cb2) and main
(7b8510f): b014_game_b.rs a9cc7efe9386c36b3f2f88bb6bc62e0300f8bf07,
b014_game_c.rs 7f31d7e9ec5f7e0a5da2b34b4a8168db53276505,
tests/b014_vv30f.rs 39aeb57d0ce0eeaf66ccf9f67679359a26da1012.
Transfer: 3 explicit-path scp copies only (options inline and quoted).

## PC scoped test (SSH session 0, windowless; judged by "test result: ok")
Run on BOTH trees (integrate before its commit, main before its commit):
- `cargo test --offline -p fo3_gamebryo_core b014` → **test result: ok.
  20 passed; 0 failed** on each tree.
- `cargo test --offline -p fo3_gamebryo_core --test b014_vv30f` →
  **test result: ok. 2 passed; 0 failed** on each tree.

## Commits (PC local only; NOT pushed to GitHub in this job)
- integrate: **1f11cb2** "integrate f3blk_004e0000_o2_2.cpp (ledger-G012,
  4 rows verified)" on top of 4a66726. 4 files, +620/−28.
- main: **7b8510f** "merge to main: src/f3staging/f3blk_004e0000_o2_2.cpp
  (ledger-G012, 4 rows verified)", on top of 2d5a542. Same 4-file payload
  replay (non-lib files from the integrate tip; lib.rs line appended at
  end, deduplicated).
- Push pending is now **3 commits** over origin/main (verified by
  `git rev-list --count origin/main..main` = 3). NOT pushed in this job.
- PC tree left on branch `integrate` @ 1f11cb2, working tree clean.

## Ledger flip + recount proof
- Script: step2-verify-coord/ledger-reflect-64/reflect_mg20_g012.py
  (log: reflect_mg20_g012.log; change log: change_log_mg20_g012.tsv;
  backup: backup-before/ledger-G012.tsv.mg20-pre; payload copies under
  ledger-reflect-64/payload/).
- ledger-G012.tsv: exactly the 4 rows for
  src/f3staging/f3blk_004e0000_o2_2.cpp (VAs 004e2320, 004e7690, 004f18c0,
  004f85a0) flipped field 5 → 合格 (all from 関数がない未実装); field-5-only
  change; the 現代化層 row 004fecc0 and all other files' G012 rows untouched.
- Full-chunk recount in the same step: **global PASS 7,518 → 7,522**
  (+4 exactly). Target-file census after: 合格 4 / 現代化層 1. Agrees.

## Bottom line
f3blk_004e0000_o2_2.cpp is fully merged: payload blob-identical in integrate
(1f11cb2) and local main (7b8510f), scoped PC tests green on both trees
(b014 lib 20/20 + b014_vv30f 2/2), 4 G012 rows flipped, global PASS
7,518 → 7,522 proven by recount. No GitHub push in this job. State (a) only.
