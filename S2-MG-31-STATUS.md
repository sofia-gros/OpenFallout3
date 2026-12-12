# S2-MG-31 STATUS — merge lane: bsdistanttreeshader.cpp (ledger G007, 3 rows, file completes 3/3)

Date: 2026-12-07 19:18–19:2x JST
File: src/bsshader/bsdistanttreeshader.cpp (ledger-G007, 14 rows: 11 現代化層 + 3 target rows)
Rows: 00b382c0 (program selection), 00b38710 (UpdateLighting), 00b38ba0 (CopyParticlesFromSource)
Game role: 遠景樹シェーダのプログラム選択・照明定数・粒子複製を担う描画部品
State after this job: **(a) 部品として検証済み (main accumulation only)** — not (b); no live call path from the running tree (int6) into distant_tree_lighting etc. was confirmed by this lane under the CALL-01 strengthened standard, and (b) determination belongs to the build lane.

Owner pre-authorization applied: this project's own git/build/test work is pre-authorized (2026-11-26 standing; reaffirmed 2026-12-07 14:57/18:35/18:39). No execution-risk stop occurred in this job.

## Pre-state (verified by MG-31 before acting)
- Proof records read in full: RA-50 (element PASS 00b382c0 + 00b38ba0; own test leg stopped by a flag, TEST-04 green per RA-58's record), RA-58 (PASS 00b38710, own scoped run 13/13 at 885bbe5, constants independently byte-verified), VV-48F (payload commit 885bbe5 atop ead1bfa in vv-48f/clone).
- PC: A:\Project\openfo3-integrate on branch integrate @ 37aaaba, local main @ 3172bad, origin/main b727ba7, working tree clean, push pending 6 — exactly as briefed.
- Ledger: G007 lines 23/26/29 (00b382c0/00b38710/00b38ba0) all field5=関数がない未実装; the file's other 11 rows 現代化層. Exactly as briefed.

## Payload — MERGE REQUIRED (conflict found and resolved, recorded prominently)
The brief's expectation that MG-25 had already placed the payload on PC was only partly true: both PC trees carried b010_shader_a/b.rs at the OLD a85924c blobs (52cc36fb…/aa5d61a9…) from the bsshaderproperty merge. Wholesale replacement with 885bbe5's b010_shader_b.rs would have REGRESSED select_pass_list — the vv-35 form verified by RA-53 and already flipped 合格 by MG-25 (row 00b39410: ensure_spawned(1) unconditional in the 0xf branch, reset_pass_state(1) on normal rebuild) — because the vv-48f lineage carries the pre-fix form. Merged payload (script: mg-31/merge_b.py; staged under ledger-reflect-78/payload/):
| file | git blob id | SHA-256 | note |
|---|---|---|---|
| crates/fo3_gamebryo_core/src/b010_shader_a.rs | 9580d4472ed0f45c67bce5b45a1cc5fd8b514ba9 (== 885bbe5) | f9f2c885370c2ac42489494d34b9e79129a1ff13942cb7c1f31d129a3ad553fc | 885bbe5 wholesale; every A diff vs PC is a verified distant-tree fix |
| crates/fo3_gamebryo_core/src/b010_shader_b.rs | 33e9f7efea77a3ea19c778b47577059ac2841a0c (merged) | 47f1ef89a168eb80071b8f77e6d31082c8447470f23812f0ffbfeb5ffd85f7b8 | 885bbe5 + vv-35 select_pass_list function and its 2 tests restored verbatim; machine diff vs 885bbe5's B = exactly that restoration, nothing else |
- No decompiler identifiers in payload (grep FUN_/DAT_ = 0 hits). lib.rs registrations already present on both PC trees (MG-25) — no lib.rs change.

## Transfer + PC scoped tests + commits
- scp to integrate (explicit paths, options inline/quoted); PC certutil SHA-256 matched staged hashes exactly on both trees.
- Scoped test on integrate (direct cargo exe, session 0, windowless): `cargo test --offline -p fo3_gamebryo_core b010_shader` → **14 passed / 0 failed** (1156 filtered out), EXIT 0. Log: A:\Project\mg31_test_int.log. (14 = RA-58's 13 shader tests + pass_list_special_branch_rules — both verified suites present and green.)
- Commit on integrate: **1feea77** "integrate bsdistanttreeshader.cpp (ledger-G007, 3 rows verified)" on top of 37aaaba; 2 files, +226/−47; clean after.
- Main replay: same files scp'd onto main checkout (hashes re-verified), scoped test on main: **14 passed / 0 failed** (986 filtered out), EXIT 0. Log: A:\Project\mg31_test_main.log.
- Commit on main: **2eeaf9d** "merge to main: src/bsshader/bsdistanttreeshader.cpp (ledger-G007, 3 rows verified)" on top of 3172bad; 2 files, +226/−47. (PC local only; NOT pushed — coordinator's batch.)
- Blob identity: b010_shader_a.rs 9580d447… identical in vv-48f/clone @885bbe5, PC integrate (1feea77) and PC main (2eeaf9d); merged b010_shader_b.rs 33e9f7ef… identical on both PC branches (derivation above).
- Push pending after: **7 commits**. PC tree left on branch `integrate` @ 1feea77, working tree clean. No exe rebuild (build lane's cycle).

## Ledger flip + recount proof
- Script: step2-verify-coord/ledger-reflect-78/reflect_mg31_g007.py (log: reflect_mg31_g007.log; change log: change_log_mg31_g007.tsv citing RA-50 + RA-58; backup: backup-before/ledger-G007.tsv.mg31-pre; payload copies under ledger-reflect-78/payload/).
- ledger-G007.tsv lines 23/26/29, rows 00b382c0/00b38710/00b38ba0: field5 関数がない未実装 → 合格 (script aborts on any other starting state). Machine diff vs backup: exactly these three lines, field 5 only, nothing else.
- Full-chunk recount in the same step: **global PASS 7,583 → 7,586 (+3 exactly)**.
- File census after: bsdistanttreeshader.cpp 合格 3 / 現代化層 11 of 14 rows — all 3 target rows 合格, **file completes 3/3**.
- Completed files (merge-record derivation: MG-30 closed the count at 61 completed files; this job's flip makes every non-現代化層 row of bsdistanttreeshader.cpp 合格, so it joins the completed set): **61 → 62** / 1,267.

## Bottom line
bsdistanttreeshader.cpp is fully merged at 3/3: the RA-50 + RA-58 verified implementation (VV-48F 885bbe5) is integrated into PC integrate (1feea77) and PC local main (2eeaf9d) — A blob-identical to 885bbe5, B merged with MG-25's verified select_pass_list preserved (no regression of the already-flipped bsshaderproperty row); PC scoped tests green on both trees (b010_shader 14/14); the 3 G007 ledger rows are flipped to 合格 and the global PASS total is 7,586 by raw recount (+3 exactly). Completed files 61 → 62. Remaining for the coordinator: push PC local main 2eeaf9d (7 commits in the batch) and the exe rebuild in the build cycle. State (a) only.
