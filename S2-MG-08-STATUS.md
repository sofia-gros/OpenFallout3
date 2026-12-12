# S2-MG-08 STATUS — merge lane: crt_callback_status_o2_variant.cpp (ledger-G076, 19 rows)

Date: 2026-12-07 17:08–17:1x JST
File: src/generated/crt_callback_status_o2_variant.cpp (ledger-G076, 19 rows)
  (task brief named it src/f3staging/crt_callback_status_o2_variant.cpp; the
  ledger's canon_file field — used for the flip match — is src/generated/…)
Game role: 標準ライブラリのコールバック登録
State after this job: **(a) 部品として検証済み (main accumulation only)** — not (b);
(b) requires a later build-lane swap-in + build check against the run tree.

## Pre-state (verified by MG-08 before acting)
- PC tree A:\Project\openfo3-integrate: local main tip 3589e2c (nipsysfieldmodifier
  merged, not yet pushed; push pending was 3 commits: 7877c76, e4a0830, 3589e2c),
  integrate tip 7f9da06, branch integrate, working tree clean.
- Ledger global PASS = 7,228 (MG-08's own full-chunk recount over
  audit/chunks/ledger-*.tsv, field 5 == 合格).
- Flip-readiness: VV-18 audit (a) 18 rows + VV-18F fix of row 008a51a0
  (Flags=0x14 write position) at commit e046890 in vm-drafts/vv-18 +
  RA-17 independent re-audit PASS of 008a51a0 with its own scoped test 4/4.
  All 19 rows flip-ready.
- PC tree had NO b058_crt_callbacks modules (only MG-05's b058_mesh_update /
  b058_point3_* family); no lib.rs duplication risk materialized — the two
  crt_callbacks registrations were absent on both PC branches.

## Payload (from vm-drafts/vv-18 @ e046890, final form incl. the VV-18F fix)
3 new files + lib.rs registration (2 `pub mod` lines; appended at the END of
the PC lib.rs per the established replay procedure, +3 lines incl. blank):
- crates/fo3_gamebryo_core/src/b058_crt_callbacks.rs (290 lines, 12 fns)
- crates/fo3_gamebryo_core/src/b058_crt_callbacks2.rs (152 lines, 7 fns)
- crates/fo3_gamebryo_core/tests/b058_tests_b.rs (48 lines, 4 tests)
The b058_mesh_update / b058_point3 files from the same B058 draft commit
d1c18ec were NOT part of this payload — already merged by MG-05.

## Hash proof (INV-02 — blob-based, all identical, NO CR difference)
| file | VM blob e046890 SHA-256 | PC worktree | integrate blob 6847ac0 | main blob 9c7448d |
|---|---|---|---|---|
| b058_crt_callbacks.rs | 3b35d46619ae64001c3dcc21aa9dea30489e8090651e355ec572d0cab16c1c40 | same | same | same |
| b058_crt_callbacks2.rs | e713009cd0b3a84b678dc3af0a1d3aa12e248b21a021e2d76dbd9a417268a243 | same | same | same |
| b058_tests_b.rs | 5d4a03562bbb14749827cdaf91824242d50a7e9e0fb87513ad071b095b7eafab | same | same | same |
Git blob ids are likewise identical in all three trees (VM e046890 =
integrate 6847ac0 = main 9c7448d): b058_crt_callbacks.rs
6943a99efada8858314a0ff8b0eb38456eaf985e, b058_crt_callbacks2.rs
5e2f18ef3f7b1b11bc76d42b55b4f24ce15213be, b058_tests_b.rs
02b05f2113174dee07fa6a523e3ff522bdc48d4e. VM hashes taken from
`git show e046890:<path>` blobs; PC worktree hashes via certutil SHA256.
No CR-stripped comparison was needed. Transfer was three explicit-path scp
copies of the extracted payload files only (options inline and quoted).

## PC scoped test
`cargo test --offline -p fo3_gamebryo_core --test b058_tests_b` (SSH
session 0, windowless), judged by "test result: ok" lines, run on BOTH the
integrate tree and the main tree:
**test result: ok. 4 passed; 0 failed; 0 ignored** on each
(register_once_only, register_calls_recorded, table_set_key_size,
all_registrars_return_one_then_zero). Matches VV-18F's and RA-17's 4/4.
The main-tree run also proves the final lib.rs (with MG-05's modules plus
the two new registrations, no duplicates) compiles.

## Commits (PC local only; NOT pushed to GitHub in this job)
- integrate: **6847ac023f1377faf4bc9bc870fb4f9d48b746d5**
  "integrate crt_callback_status_o2_variant.cpp (ledger-G076, 19 rows verified)"
  on top of 7f9da06. 4 files, +493.
- main: **9c7448d88042cd89b81fe2f0d23625adb376d466**
  "merge to main: src/generated/crt_callback_status_o2_variant.cpp
  (ledger-G076, 19 rows verified)", on top of 3589e2c.
  Same 4-file +493 payload replay (non-lib files taken from the integrate
  tip via `git show`; lib.rs lines appended at end).
- Push pending is now 4 commits (7877c76 + e4a0830 + 3589e2c + 9c7448d)
  over origin/main. NOT pushed in this job, per instructions.
- PC tree left on branch `integrate` @ 6847ac0, working tree clean.

## Ledger flip + recount proof
- Script: step2-verify-coord/ledger-reflect-52/reflect_mg08_g076.py
  (log: reflect_mg08_g076.log; change log: change_log_mg08_g076.tsv;
  backup: backup-before/ledger-G076.tsv.mg08-pre).
- ledger-G076.tsv: exactly the 19 rows for
  src/generated/crt_callback_status_o2_variant.cpp (lines 2–20, VAs
  008a1850…008a7ad0 incl. fixed row 008a51a0) flipped field 5
  関数がない未実装 → 合格; field-5-only diff proven (19 changed lines,
  all other fields identical); other files' rows in G076 untouched.
- Full-chunk recount in the same step: **global PASS 7,228 → 7,247**
  (+19 exactly). Census agrees.

## Bottom line
crt_callback_status_o2_variant.cpp is fully merged: payload byte-identical
in integrate (6847ac0) and local main (9c7448d), scoped PC test 4/4 green
on both trees, 19 G076 rows flipped, global PASS 7,228 → 7,247 proven by
recount. No GitHub push in this job. State (a) only.
