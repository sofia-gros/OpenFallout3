# S2-MG-16 STATUS — merge lane: f3blk_009a0000_o2_2.cpp (ledger-G029, 54 rows)

Date: 2026-12-07 17:37–17:5x JST
File: src/f3staging/f3blk_009a0000_o2_2.cpp (ledger-G029, 54 rows)
Game role: 物理ソルバ（関節つき剛体の解法計算）
State after this job: **(a) 部品として検証済み (main accumulation only)** — not (b);
(b) requires a later build-lane swap-in + build check against the run tree.

## Pre-state (verified by MG-16 before acting)
- PC tree A:\Project\openfo3-integrate: local main tip cf71e4f (f3blk_00500000_o2_2
  merged, push pending 1), integrate tip e694efa, branch integrate, clean.
- Ledger global PASS = 7,384 (recounted by MG-16 before the flip).
- Flip-readiness: VV-08F verdicts 48 (a) + 6 (b) at e5444bf; the 6 (b) rows
  re-audited by independent RA lanes, last one 009ae220 closed by RA-33 PASS
  on the VV-08F3 final form at 635b511 (plain `< 0.0` sign test, clamped acos
  with constant exactly 3.14159274f32, 2 regression tests, fo3_physics lib 88).
- Ledger composition for this file: 54 rows = 53 関数がない未実装 + 1 row
  009bada0 marked 現代化層. Note: 009bada0 was NOT a modernisation-layer row in
  substance — VV-08F found it absent from the draft and implemented it from
  scratch (b079_agents.rs scratch-block register), class (b), later re-audit
  PASS; it is one of the 54 flip targets per the brief. All 54 flipped.
- Dedup check: PC fo3_physics lib.rs had NO b079_* modules (only b052_matrix4
  from the sibling f3blk_009a0000_o2.cpp merge) and no b079_*.rs files existed
  on the PC — no shared-module collision; registrations appended cleanly.

## Payload (final form at vv-08f2 @ 635b511; draft base da77641 + 6ed9e2a + e5444bf + 635b511)
16 modules under crates/fo3_physics/src/: b079_agents, b079_agents2,
b079_agents3, b079_convexlist, b079_core, b079_flip, b079_flip2,
b079_heightfield, b079_heightfield2, b079_shapes, b079_shapes2, b079_solver,
b079_solver2, b079_solver3 (carries the 009ae220 fix), b079_world, b079_world2.
lib.rs registration: the 16 `pub mod b079_*;` lines appended at the END of the
PC lib.rs (+17 lines incl. blank), per procedure.

## Hash proof (INV-02 — blob-based)
SHA-256 of VM blobs (git show 635b511:<path>) = PC worktree Get-FileHash for
all 16 files; git blob ids identical in all three trees (VM 635b511 =
integrate de813ba = main 2b51dcb). Full table:
| file | SHA-256 | blob |
|---|---|---|
| b079_agents.rs | b689424d4c2576f216f7d5f4ec2e9e975ff2ced275d10cca6c56323d5dd22470 | c500a6dc262cbedce5f35341e2b25ab5a35c25a8 |
| b079_agents2.rs | 7fe63f909123c106ca867ac340335a4399a7ddd6eccdc61da6782911eada5580 | 96eaa190f1235fe5b032641646b939f1aa4ca243 |
| b079_agents3.rs | 98da1185c9ed30bdad36a56f30130fd9cf6694d0ca8f85184c74886b37c124d6 | 7dcab3150d8b6146bf2c23033c3710262133d504 |
| b079_convexlist.rs | 61532677a4f0e77c89ba2a8789c4e9c7b50a65076eadde4fa096f344521b1558 | 34017957c9be002b1c0ff8a691594fd8c295c794 |
| b079_core.rs | 9cbb9d5f568cbee7672def0fd267b5a28f92f62fce6204d40fb98b4f25d67465 | 9c93612adcc5405f08de2ec46e70f5ef3ad36728 |
| b079_flip.rs | bfbcdb5a5ca51c3832a6fbbd19df2e2e6916fc594e16cfd9ddcbecc070717ee3 | 9d29a9814cd7c87eb9d55e4d18b52a4e4f0ca239 |
| b079_flip2.rs | 68258fb5a5e1e29de1c04b6bf342dfc055b1ee7372c6faa1caa4d70818b2cced | f8dcd9e23fba3b61d30a5f360531e93d785c9d4a |
| b079_heightfield.rs | c89682cb3b51bbbb4c64e851bb620f2d733f88f20bffaf47461e935e1dae42de | c05d3319d465a70bf031dc6992d179bbd79a7e9c |
| b079_heightfield2.rs | 104f32c62934890908679bdc415d4b194b97b2deae10cf19ea009e009bbeac27 | e09a9da26a9e61a248ce7b349b670c822056667f |
| b079_shapes.rs | e7b3329372a0e786d4df6e2a2a6bc9b6416b2694cbeba402bb7beaaa34c84469 | 39120e7795ff858fb27e9a2470028d4637fe6eef |
| b079_shapes2.rs | f01605c67a9399bda2351e5fc09ed7c9a34cd0921dd79af44d38dce29d75ce6b | 38e10f525afaf774a6de58c001a62834daa2c242 |
| b079_solver.rs | 1079513c1b61a9110875e10aa58d14acd2282bfaf334feb6f59e62cd475a80db | eb503b5aa02a88ece2f7c803d8d3cf0345c06139 |
| b079_solver2.rs | 5dce7a9d0976b1897b2ffd6211925b8459e5d79da11bd0db0e30311134e1de7e | 2bae77f7de0105c20d963370822bcb6e0a4ce9ca |
| b079_solver3.rs | ebad07cd148327af048ace25c42c27da0185c3cc2a871d5dccfa50cbc940a24c | b0c463030a040f8cabfb6fa6846d3ee78f356968 |
| b079_world.rs | afa7d0e50850f6dafc36d308a17fb61b334ee44c2edb788124543573a1f64665 | abe37b350223806585e86a35dd001824aea97f53 |
| b079_world2.rs | 8fda586bcfde61529802a3536a6162d0077db029e49a46bf35f27c9811986493 | 6623d1464e379eacf868aee75967d620e12ee151 |
No CR-stripped comparison was needed (blob identity is the proof; PC worktree
hashes matched the LF blob hashes directly). Transfer was one explicit-path
scp copy of the 16 payload files only (options inline and quoted, via the
Tailscale proxy); the main-side replay took the non-lib files from the
integrate tip via `git checkout integrate -- <paths>`.
Note: during the first PC hash pass, b079_shapes.rs was transiently locked by
another process; a retry seconds later hashed it fine and matching.

## PC scoped test
`cargo test --offline -p fo3_physics` (SSH session 0, windowless), judged by
"test result: ok" lines, run on BOTH the integrate tree and the main tree:
**all suites ok — lib 163 passed / 0 failed** (75 pre-existing + the 88
b079-suite tests incl. the 2 hinged regression tests), plus 14 + 7 + 1 + 2
passed in the other fo3_physics test targets, doc 0, on each tree.

## Commits (PC local only; NOT pushed to GitHub in this job)
- integrate: **de813ba** "integrate f3blk_009a0000_o2_2.cpp (ledger-G029,
  54 rows verified)" on top of e694efa. 17 files, +4315.
- main: **2b51dcb** "merge to main: src/f3staging/f3blk_009a0000_o2_2.cpp
  (ledger-G029, 54 rows verified)", on top of cf71e4f. Same 17-file +4315
  payload replay (non-lib files from the integrate tip; lib.rs lines
  appended at end, deduplicated — main had no b079_* modules).
- Push pending is now **2 commits** over origin/main (verified by count).
  NOT pushed in this job, per instructions.
- PC tree left on branch `integrate` @ de813ba, working tree clean.

## Ledger flip + recount proof
- Script: step2-verify-coord/ledger-reflect-60/reflect_mg16_g029.py
  (log: reflect_mg16_g029.log; change log: change_log_mg16_g029.tsv;
  backup: backup-before/ledger-G029.tsv.mg16-pre; payload copies under
  ledger-reflect-60/payload/).
- ledger-G029.tsv: exactly the 54 rows for
  src/f3staging/f3blk_009a0000_o2_2.cpp flipped field 5 → 合格 (53 from
  関数がない未実装, 009bada0 from 現代化層 — see pre-state note); field-5-only
  diff proven (all other fields identical); all other files' G029 rows
  untouched; after the flip all 54 rows for this file read 合格.
- Full-chunk recount in the same step: **global PASS 7,384 → 7,438**
  (+54 exactly). Census agrees.

## Bottom line
f3blk_009a0000_o2_2.cpp is fully merged: payload blob-identical in integrate
(de813ba) and local main (2b51dcb), scoped PC tests green on both trees
(fo3_physics lib 163/163), 54 G029 rows flipped, global PASS
7,384 → 7,438 proven by recount. No GitHub push in this job. State (a) only.
