# S2-MG-30 STATUS — merge lane: hkclass.cpp PARTIAL flip (ledger-G111, rows 6/22/24/25)

Date: 2026-12-07 19:14– JST
File: src/havok/common/base/reflection/hkclass.cpp (ledger chunk G111)
Rows in scope (4): G111:6 InitBitOffset / G111:22 get member value /
G111:24 ComputeSignature / G111:25 hkVariant SetData — all judged PASS
(element level) by re-audit lane RA-61 on fix lane VV-45 commit 0461700
(branch nextwave-b020-draft, clone ~/workspace/openfallout3/vv-45/clone);
RA-61's own test leg 10/10.
Row NOT in flip set: G111:23 WriteToStream — fixed elements passed but
parent-class recursion element still unimplemented (VV-59 on it).
The file does NOT complete with this job.

Owner pre-authorization applied: this project's own git/builds/tests
are pre-authorized (2026-11-26 standing; reaffirmed 2026-12-07 14:57 /
18:35 / 18:39). Any execution-risk flag will be recorded here precisely
and read-only parts continued.

## Pre-state (verified by MG-30)
- VV-45 clone HEAD = 0461700 (branch nextwave-b020-draft), exactly the
  RA-61-audited commit. Blobs @ 0461700: b020_havok_class.rs
  698a2e846526f86acf265d2cc97e04337bb5f05f; b020_havok_tests.rs
  0b8ae9cfe9387ff488d317c922caa66d64da6a96.
- Ledger pre-state (direct read of audit/chunks/ledger-G111.tsv):
  line 6 VA 0093d5b0, line 22 VA 009b0910, line 23 VA 009b09b0,
  line 24 VA 009b0bb0, line 25 VA 009b0c00 — all field 5 =
  関数がない未実装. Row 23 is NOT in the flip set.
- PC pre-state: A:\Project\openfo3-integrate on branch integrate @
  6301956 (MG-29's commit), local main 0d39296, origin/main b727ba7,
  working tree clean (0 changes), push pending 5 — exactly as briefed.
  No b020_* files exist on either PC branch (new-file transfer case).

## Payload
| file | git blob id | SHA-256 (staged) | lines |
|---|---|---|---|
| crates/fo3_physics/src/b020_havok_class.rs | 698a2e846526f86acf265d2cc97e04337bb5f05f (== 0461700) | 454908e734d11f4ae3d91c3122de6c68614a500ccc0307fabf96def3aded3994 | 265 |
| crates/fo3_physics/src/b020_havok_class_tests.rs | 36c8b7b731e50c8232949cf9cdedf7f3f7d7c7a5 (PC-layout transplant) | 44b26bc104c18bb9418a91baa18779dd99af55249feaf511c9aa02aa2e155571 | 178 |
- PC-layout transplant (MG-26 precedent): the clone's combined
  b020_havok_tests.rs also covers the separate b020_havok module
  (matrix6/box-agent tests), which is NOT part of this job and does
  not exist on the PC. Only the 5 hkclass tests (bit_offset,
  variant_set_data, write_class_alt_type, class_signature,
  member_value) were extracted VERBATIM into
  b020_havok_class_tests.rs; only the use lines were narrowed to
  b020_havok_class. The class module itself is carried wholesale,
  blob-identical to 0461700. No decompiler identifiers (grep FUN_ = 0
  in the class module).
- lib.rs on both PC trees: `pub mod b020_havok_class;` +
  `#[cfg(test)] mod b020_havok_class_tests;` appended.
- Staged under step2-verify-coord/ledger-reflect-77/payload/ via
  `git show` from vv-45/clone; blob ids re-verified by hash-object
  after staging.

## Transfer + PC scoped tests + commits
- scp to the PC integrate tree (explicit paths, options
  inline/quoted); PC-side certutil SHA-256 matched both staged hashes
  exactly on both trees. Registry note: --offline worked this time
  (MG-29's online run had re-populated the locked deps); no online
  run needed.
- Scoped test on integrate (direct cargo exe, session 0, windowless):
  `cargo test --offline -p fo3_physics --lib b020` → **5 passed /
  0 failed** (258 filtered out), EXIT 0. Log:
  A:\Project\mg30_test_int.log. (The 5 are exactly the hkclass tests;
  RA-61's VM leg ran the combined file's 10 b020 tests incl. the
  b020_havok module's 5.)
- Commit on integrate: **37aaaba** "integrate hkclass.cpp partial
  (ledger-G111 rows 6/22/24/25 verified)" on top of 6301956; 3 files,
  +448; working tree clean after.
- Main replay: same files scp'd onto the main checkout (hashes
  re-verified), same lib.rs appends, scoped test on main: **5 passed /
  0 failed**, EXIT 0. Log: A:\Project\mg30_test_main.log.
- Commit on main: **3172bad** "merge to main: hkclass.cpp partial
  (ledger-G111 rows 6/22/24/25 verified)" on top of 0d39296; 3 files,
  +448. (PC local only; NOT pushed — coordinator's batch.)
- Blob identity (three-way): b020_havok_class.rs 698a2e84… identical
  in vv-45/clone @ 0461700, PC integrate (37aaaba) and PC main
  (3172bad); b020_havok_class_tests.rs 36c8b7b7… identical on both
  PC branches.
- Push pending after: **6 commits**. PC tree left on branch
  `integrate` @ 37aaaba, working tree clean. No exe rebuild.

## Ledger flip + recount proof
- Script: step2-verify-coord/ledger-reflect-77/reflect_mg30_g111.py
  (log: reflect_mg30_g111.log; change log:
  change_log_mg30_g111.tsv; backup:
  backup-before/ledger-G111.tsv.mg30-pre; payload copies under
  ledger-reflect-77/payload/).
- ledger-G111.tsv rows 0093d5b0 (line 6) / 009b0910 (line 22) /
  009b0bb0 (line 24) / 009b0c00 (line 25): field 5 関数がない未実装
  → 合格 (script aborts on any other starting state). Machine diff
  vs backup: exactly these four lines changed, field 5 only, nothing
  else. Row 009b09b0 (line 23) verified 関数がない未実装 before and
  after — untouched, still held on the parent-class recursion.
- Full-chunk recount in the same step: **global PASS 7,579 → 7,583**
  (+4 exactly; 7,579 was MG-29's closing total, no concurrent move).
- File census after (all G111 rows of hkclass.cpp): 合格 4 /
  現代化層 20 / 関数がない未実装 1 (row 23). hkclass.cpp does NOT
  complete: **completed-file count is UNCHANGED by this job** (the
  file completes only when VV-59's recursion lands and row 23 flips).

## State (a)/(b)
**(a) 部品として検証済み (main accumulation only)** — not (b); no
live call path from the running tree (int6) into these hkclass
functions was confirmed per the CALL-01 standard, and (b) requires a
later build-lane swap-in + build check against the run tree.

## Bottom line
hkclass.cpp PARTIAL merge done: RA-61's 4 PASS rows (G111:6/22/24/25
at VV-45 0461700) are integrated blob-identical into PC integrate
(37aaaba) and PC local main (3172bad) — b020_havok_class.rs
698a2e84… == 0461700, hkclass tests transplanted verbatim into the
PC-layout b020_havok_class_tests.rs (36c8b7b7…, both PC branches);
PC scoped tests green on both trees (b020 filter 5/5); the 4 G111
ledger rows are flipped to 合格 and the global PASS total is 7,583
by raw recount (+4 exactly). Row G111:23 stays held (VV-59) and
hkclass.cpp does NOT complete — completed count unchanged.
Remaining for the coordinator: push PC local main 3172bad (6 commits
in the batch) and the exe rebuild in the build cycle. State (a) only.

## Progress log
- 19:14 lane start; RA-61 + VV-45 + MG-29 records read.
- 19:1x VM + PC pre-state verified exactly as briefed; payload staged
  + blob-verified; PC has no b020_* (new-file case, MG-29 shape) with
  MG-26-style test transplant.
- 19:2x integrate transfer + scoped test green (5/5); commit 37aaaba.
- 19:2x main replay: transfer, scoped test green (5/5), commit
  3172bad; blob identity verified; tree restored to integrate, clean.
- 19:3x ledger flip applied and recount-proven (7,579 → 7,583, +4
  exactly; row 23 untouched). Job complete.
