# S2-MG-15 STATUS — merge lane: f3blk_00500000_o2_2.cpp (ledger-G012, 4 rows)

Date: 2026-12-07 17:35–17:5x JST
File: src/f3staging/f3blk_00500000_o2_2.cpp (ledger-G012, 4 rows)
Game role: ワールドスペースのリセット、VATSカメラ用モデル表示の切替、スクリプト条件の値計算、参照オブジェクトの全リスト除去
State after this job: **(a) 部品として検証済み (main accumulation only)** — not (b);
(b) requires a later build-lane swap-in + build check against the run tree.

## Pre-state (verified by MG-15 before acting)
- PC tree A:\Project\openfo3-integrate: local main tip 24971ba (nimeshparticlesystem
  merged; GitHub main = 24971ba, push pending 0), integrate tip dec0dd3,
  branch integrate, working tree clean.
- Flip-readiness: VV-31 audit (a) 1 row (00519040) + (b) 3 rows fixed at commit
  bf34e72 in vm-drafts/vv-31 + RA-35 independent re-audit 3/3 PASS, scoped test
  22/22 in both lanes.
- Ledger G012 rows for this canon file: 5 total = 4 flip targets (00504f60,
  00507cd0, 00519040 関数がない未実装; 00511510 関数あるが中身が違う) + 1
  現代化層 (00518e30, untouched — verified still 現代化層 after the flip).
- RA-35 ledger-TRACE defect at 00504f60 honoured: the ledger's canon trace
  misreads the condition scope; canon body and port agree. Only field 5 was
  flipped; no trace fields were edited.

## Payload (final form at vv-31 @ bf34e72; draft base 8432c5a + fixes bf34e72)
- crates/fo3_gamebryo_core/src/b014_game_a.rs (259 lines; holds the (a) row
  00519040 remove_from_all_lists)
- crates/fo3_gamebryo_core/src/b014_game_a2.rs (360 lines; 00511510)
- crates/fo3_gamebryo_core/src/b014_game_c.rs (381 lines; 00504f60 + 00507cd0 後段)
- crates/fo3_gamebryo_core/src/b014_game_c2.rs (104 lines, new in bf34e72; 00507cd0 前段)
- lib.rs registration: `pub mod b014_game_a;` + `pub mod b014_game_a2;` +
  `pub mod b014_game_c;` + `pub mod b014_game_c2;` appended at the END of the
  PC lib.rs (+5 lines incl. blank), per procedure. The modules are
  self-contained (no cross-b014 dependencies); their inline tests (16) are
  this file's scoped tests. Other b014 bundle modules (b/bmp/d) stay with
  their own files' future merges.

## Hash proof (INV-02 — blob-based)
| file | SHA-256 (VM blob, git show bf34e72) | PC worktree (certutil) |
|---|---|---|
| b014_game_a.rs | ad417aa944cf3db8b9760a6de4137d4a4aaed4a67cc2f74b96acf7cff6ec19ca | same |
| b014_game_a2.rs | 9f147ba35134efd9f47b6386ccae421f8fa83eb8180ed27ea01b1adbb0216fb6 | same |
| b014_game_c.rs | 301a3fc39fd09043c767e8fea9aea5e431f9b3f346dd3ccaf38df28c51542c21 | same |
| b014_game_c2.rs | daf4118c4c01ac588c055a4932e0a4688eba07d89eb38bdf861ca277fb0f96fa | same |
Git blob ids identical in all three trees (VM bf34e72 = integrate e694efa =
main cf71e4f): b014_game_a.rs dfff935181a0f4829f0bbafec89d738f89cd7b5b,
b014_game_a2.rs a03ed1bf7d269b37a862003600c0b4b80af93d39,
b014_game_c.rs 75f9af3fe9be7d228140b4d93431d98ce93b22be,
b014_game_c2.rs 18df7a16aed4a67d61c5de620d098b7e20267eaf.
No CR-stripped comparison was needed (blob identity is the proof; PC worktree
hashes matched the LF blob hashes directly). Transfer was one explicit-path
scp copy of the 4 payload files only (options inline and quoted, via the
Tailscale proxy); the main-side replay took the non-lib files from the
integrate tip via `git checkout integrate -- <paths>`.

## PC scoped test
`cargo test --offline -p fo3_gamebryo_core --lib b014` (SSH session 0,
windowless), judged by "test result: ok" lines, run on BOTH the integrate
tree and the main tree: **test result: ok. 16 passed; 0 failed** on each —
the 16 inline tests of the 4 landed modules (VV-31/RA-35's 22 included the
other b014 bundle modules, which are not part of this file's merge).

## Commits (PC local only; NOT pushed to GitHub in this job)
- integrate: **e694efa** "integrate f3blk_00500000_o2_2.cpp (ledger-G012,
  4 rows verified)" on top of dec0dd3. 5 files, +1109.
- main: **cf71e4f** "merge to main: src/f3staging/f3blk_00500000_o2_2.cpp
  (ledger-G012, 4 rows verified)", on top of 24971ba. Same 5-file +1109
  payload replay (non-lib files from the integrate tip; lib.rs lines
  appended at end, deduplicated — main had no b014_game_* modules).
- Push pending is now **1 commit** over origin/main (verified by count).
  NOT pushed in this job, per instructions.
- PC tree left on branch `integrate` @ e694efa, working tree clean.

## Ledger flip + recount proof
- Script: step2-verify-coord/ledger-reflect-59/reflect_mg15_g012.py
  (log: reflect_mg15_g012.log; change log: change_log_mg15_g012.tsv;
  backup: backup-before/ledger-G012.tsv.mg15-pre; payload copies under
  ledger-reflect-59/payload/).
- ledger-G012.tsv: exactly the 4 rows for
  src/f3staging/f3blk_00500000_o2_2.cpp (VAs 00504f60, 00507cd0, 00511510,
  00519040) flipped field 5 → 合格 (3 from 関数がない未実装, 00511510 from
  関数あるが中身が違う); field-5-only diff proven (all other fields
  identical, incl. the defective 00504f60 trace — left as-is per
  instructions); the 現代化層 row 00518e30 and all other files' G012 rows
  untouched.
- Full-chunk recount in the same step: **global PASS 7,380 → 7,384**
  (+4 exactly). Census agrees.

## Bottom line
f3blk_00500000_o2_2.cpp is fully merged: payload blob-identical in integrate
(e694efa) and local main (cf71e4f), scoped PC tests green on both trees
(b014 landed modules 16/16), 4 G012 rows flipped, global PASS
7,380 → 7,384 proven by recount. No GitHub push in this job. State (a) only.
