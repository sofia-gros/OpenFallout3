# S2-MG-13 STATUS — merge lane: f3blk_00a60000_o2_2.cpp (ledger-G032, 53 rows)

Date: 2026-12-07 17:3x JST
File: src/f3staging/f3blk_00a60000_o2_2.cpp (ledger-G032, 53 rows)
Game role: 物理の拘束（関節やバネのような繋ぎ）の計算
State after this job: **(a) 部品として検証済み (main accumulation only)** — not (b);
(b) requires a later build-lane swap-in + build check against the run tree.

## Pre-state (verified by MG-13 before acting)
- PC tree A:\Project\openfo3-integrate: local main tip 0e553bf (f3blk_00aa0000_o2_2
  merged, not yet pushed; push pending was 8 commits), integrate tip 93de284,
  branch integrate, working tree clean. PC tree had NO b080_* modules on either
  branch (no dedup needed; lib.rs append still guarded by a presence check).
- Flip-readiness: VV-09 audit (a) 40 rows + VV-09F fixes (b) 13 rows at commit
  fd84471 in vm-drafts/vv-09; RA-27 independent re-audit 13/13 PASS with its own
  scoped test 68/68 (fo3_physics in the vv-09 clone).
- Ledger G032 rows for this canon file: 66 total = 53 関数がない未実装 (flip
  targets) + 13 現代化層 (out of scope, untouched).
- CAUTION honoured: G032 is a shared chunk — only this file's 53 rows flipped;
  the file's 13 現代化層 rows and all other files' G032 rows untouched.

## Payload (final form at vv-09 @ fd84471; draft aa5d83e + fixes fd84471 vs base da77641)
- crates/fo3_physics/src/b080_constraints.rs (265 lines)
- crates/fo3_physics/src/b080_core.rs (258 lines)
- crates/fo3_physics/src/b080_curves.rs (169 lines)
- crates/fo3_physics/src/b080_display.rs (300 lines)
- crates/fo3_physics/src/b080_drawers.rs (220 lines)
- crates/fo3_physics/src/b080_render_cmd.rs (373 lines)
- crates/fo3_physics/src/b080_solver.rs (413 lines)
- lib.rs registration appended at the END of the PC lib.rs (+8 lines incl. blank):
  `pub mod b080_constraints;` … `pub mod b080_solver;` (7 modules; the draft's
  mid-file insertion point was NOT reproduced — end-append per procedure).
- Note (from VV-09F, not restructured here): b080_solver.rs is 413 lines,
  above the repo 400-line guideline.

## Hash proof (INV-02 — blob-based)
SHA-256 of the VM blobs (git show fd84471:<path>, LF):
| file | SHA-256 |
|---|---|
| b080_constraints.rs | eb7e21263e8c841d50afaf2179114a40f9d2ced22eb1bda8e3819f3d0ddc927f |
| b080_core.rs | 4e6ba515a4859145de01fac371102abc6732bafa33dce6a9966aa9341791bc25 |
| b080_curves.rs | 3eae928cc995e77c6cb9113a5a170621fb14060eaf332f9605d3e009359e2c17 |
| b080_display.rs | 95bb91e59dbfad76c9edaa9f0cd50365651d7b73e9ede61735003c73341f1ebe |
| b080_drawers.rs | de2ac684e0ffdc8b5bb898d5d70245955aac82dfd2e1e98d40dce165c0be17b9 |
| b080_render_cmd.rs | 79a7d690a3c4157addff5ba0a69e444e5c1f69035361bd141fd97742cacb3f69 |
| b080_solver.rs | 20deca1c1dff58bd4ad6cd626311175a73d62e8ac7f3256c1dc3b966dd704435 |
Git blob ids identical in all three trees (VM fd84471 = integrate ac3f1fc =
main 93e4755): b080_constraints 32b3094293a44f98b7938851a6ff7da62275af7c,
b080_core 77fffa47ac3330b77b06037e0d4e3795c7297a32,
b080_curves b9b7ff1d30826c829398970f7fd6d6dd0584fc05,
b080_display 26740895df1eda7ffda4ad549d79e4830cd10b37,
b080_drawers 4a5ef03ec413b4603c75ee201f259d26cbaec686,
b080_render_cmd 13503e8c93f810c342dbe4906e2d77202c57543f,
b080_solver 3c0f4fc288c1736b9aa3adbd75fbf3c078d036fa.
No CR-stripped comparison was needed (blob identity is the proof; PC worktree
files carry CRLF per core.autocrlf=true, as expected). Transfer was one
explicit-path scp copy of the 7 payload files only (options inline and
quoted); the main-side replay took the non-lib files from the integrate tip
via `git checkout integrate -- <paths>`.

## PC scoped test
`cargo test --offline -p fo3_physics` (SSH session 0, windowless), judged by
"test result: ok" lines, run on BOTH the integrate tree and the main tree:
- b080-filtered run (integrate): **25 passed; 0 failed** (the b080 module tests).
- Full fo3_physics run: **139 passed; 0 failed** (115+14+7+1+2) on EACH of
  integrate and main — identical results, no regression in existing modules.

## Commits (PC local only; NOT pushed to GitHub in this job)
- integrate: **ac3f1fc2c4e43609d48e87608af88669f2e66d98**
  "integrate f3blk_00a60000_o2_2.cpp (ledger-G032, 53 rows verified)"
  on top of 93de284. 8 files, +2006.
- main: **93e47554e5d2f2ba16124c7ffeb7dc3700c1f00b**
  "merge to main: src/f3staging/f3blk_00a60000_o2_2.cpp (ledger-G032,
  53 rows verified)", on top of 0e553bf. Same 8-file +2006 payload replay
  (non-lib files from the integrate tip; lib.rs lines appended at end).
- Push pending is now **9 commits** over origin/main (verified by count).
  NOT pushed in this job, per instructions.
- PC tree left on branch `integrate` @ ac3f1fc, working tree clean.

## Ledger flip + recount proof (CORR-02 interplay)
- Script: step2-verify-coord/ledger-reflect-57/reflect_mg13_g032.py
  (log: reflect_mg13_g032.log; change log: change_log_mg13_g032.tsv;
  backup: backup-before/ledger-G032.tsv.mg13-pre; payload copies under
  ledger-reflect-57/payload/).
- MG-13's own pre-flip full-chunk recount measured **7,309**, not MG-12's
  7,311: CORR-02's correction (reverting 2 unrelated flips in G071/G072)
  had already landed before this flip. Per the brief's stated arithmetic,
  the flip target was therefore 7,309 + 53 = **7,362**.
- ledger-G032.tsv: exactly the 53 rows for
  src/f3staging/f3blk_00a60000_o2_2.cpp (VAs 00a60250, 00a602b0, 00a60350,
  00a61680, 00a61800, 00a61860, 00a619f0, 00a61e50, 00a67e10, 00a687a0,
  00a68b40, 00a6a7b0, 00a6ada0, 00a6b500, 00a6b600, 00a6ba40, 00a6bb60,
  00a6c100, 00a6cc50, 00a6d020, 00a6d890, 00a6dbd0, 00a6ddd0, 00a6e460,
  00a6e650, 00a6f090, 00a6f9f0, 00a705e0, 00a70cc0, 00a710b0, 00a72170,
  00a72450, 00a72710, 00a72770, 00a72c90, 00a740c0, 00a74910, 00a74b00,
  00a75380, 00a75860, 00a75dd0, 00a75f80, 00a76d80, 00a77290, 00a798b0,
  00a7acf0, 00a7c820, 00a7d5c0, 00a7da50, 00a7e0c0, 00a7e290, 00a7e6e0,
  00a7fe10) flipped field 5 → 合格 (all 53 from 関数がない未実装);
  field-5-only diff proven (53 changed lines, all other fields identical);
  the file's 13 現代化層 G032 rows and all other files' G032 rows untouched.
- Full-chunk recount in the same step: **global PASS 7,309 → 7,362**
  (+53 exactly). Census agrees.

## Bottom line
f3blk_00a60000_o2_2.cpp is fully merged: payload blob-identical in
integrate (ac3f1fc) and local main (93e4755), scoped PC tests green on
both trees (fo3_physics 139/139, incl. 25 b080 tests), 53 G032 rows
flipped, global PASS 7,309 → 7,362 proven by recount (pre-state already
included CORR-02's −2 correction). No GitHub push in this job. State (a) only.
