# S2-MG-36 STATUS — merge lane: hkclass.cpp completion flip (ledger-G111 row 23 only)

Date: 2026-12-07 19:44– JST
File: src/havok/common/base/reflection/hkclass.cpp (ledger chunk G111)
Row in scope (1): G111:23 VA 009b09b0 WriteToStream — parent-class recursion
element implemented by VV-59 commit dd6468b (on top of 0461700), independently
re-audited PASS by RA-64 (own 12/12 test run). Rows 6/22/24/25 already flipped
by MG-30 (payload = 0461700 form, on both PC trees).
This flip completes hkclass.cpp 5/5.

Owner pre-authorization applied: this project's own git/builds/tests are
pre-authorized (2026-11-26 standing; reaffirmed 2026-12-07 14:57 / 18:35 /
18:39). Any execution-risk flag will be recorded here precisely and the work
continued.

## Pre-state (verified by MG-36)
- vv-59 clone HEAD = dd6468b (parent 0461700), tree clean. Diff
  0461700..dd6468b = exactly 2 files: b020_havok_class.rs (+source delta)
  and b020_havok_tests.rs (combined tests). Source delta read in full:
  parent_chain field removal, write_parent_class seam removal,
  write_class_to_stream doc/signature (+2 getter params) and guard-block
  recursion body. Nothing else.
- Ledger live: G111 row 009b09b0 field 5 = 関数がない未実装, canon =
  src/havok/common/base/reflection/hkclass.cpp, 8 fields. ✓ as briefed.
- Global pre-state per MG-35 closing recount: PASS 7,713 / バグ修正済み 8 /
  completed files 64 (will be re-recounted live by this lane's script).
- ledger-reflect-82 = MG-35's (verified: reflect_mg35_g012.py present);
  ledger-reflect-83 is free → this lane uses 83.
- PC pre-state: A:\Project\openfo3-integrate on branch integrate @ 132ee78,
  working tree clean (0 changes), local main @ 7c108a2, origin/main @
  b727ba7, push pending on main = 10 commits (origin/main..main). ✓ as
  briefed. (Note: integrate itself is 39 ahead of origin/main and is not a
  descendant of main — main is the separate replay line, per prior lanes.)

## Plan
1. Payload: source = dd6468b blob of b020_havok_class.rs verbatim.
   Tests = MG-30's PC-layout b020_havok_class_tests.rs (0461700 form)
   + the row-23 delta only (RecordingArchive write_parent_class removal,
   write_class_alt_type signature/field fix, 2 new tests verbatim from
   dd6468b combined file).
2. Machine-diff the built payload against BOTH the 0461700 PC forms and
   the dd6468b clone forms: every differing hunk must be exactly the
   row-23 recursion delta; rows 6/22/24/25 functions byte-identical.
3. Transfer to BOTH PC trees (integrate + main replay), SHA-256 proof
   (certutil), scoped tests `cargo test --offline -p fo3_physics --lib
   b020` on both — expect 12 passed / 0 failed (7 hkclass tests in PC
   layout: 5 old + 2 new; the b020 filter on PC also matches any other
   b020_* tests present — report what is measured).
   NOTE: brief says expect 12; in PC layout the hkclass tests are 7.
   The 12 figure is the clone's combined-file count (5 b020_havok module
   tests + 7 hkclass tests). Report the measured number and its split.
4. Commits on integrate + main (no push; coordinator batches).
5. Ledger reflect in ledger-reflect-83/: backup, assert live verdict,
   flip 009b09b0 only, machine diff = exactly 1 row field 5, recount
   PASS 7,713 → 7,714. hkclass.cpp completes 5/5 (census 合格 5 /
   現代化層 20) → completed files 64 → 65.
6. No exe rebuild. PC tree left on integrate, clean. State (a) unless a
   live int6 call path is confirmed under CALL-01 (not expected).

## Payload (staged: step2-verify-coord/ledger-reflect-83/payload/)
| file | git blob id | SHA-256 | lines |
|---|---|---|---|
| b020_havok_class.rs | 3c479f763fb8289996e076b0dbad9849e8cb63f1 (== dd6468b blob) | 85877069d8c7528830e10d23ec61fc9c16453f5ccbf6c17cc537121ad2b3af02 | 267 |
| b020_havok_class_tests.rs | a8b69703ed404648e3130436f4e5ca771bf82bc7 | c853d5d4b430a50880c175e0ba84c3ad150bfb896a270a7aa7110fa3483fc4da | 284 |

## Machine-diff verification (mandatory lesson applied)
- Payload source vs PC 0461700 form: exactly 4 hunks = the row-23 delta
  (parent_chain field + doc removal; write_parent_class seam + doc
  removal; write_class_to_stream doc rewrite; +2 getter params;
  guard-block recursion body). Changed-line count 20 == clone git diff
  0461700..dd6468b for the same file (22 raw +/- lines incl. 2 header
  lines). Rows 6/22/24/25 functions (init_bit_offset, variant_set_data,
  compute_class_signature, get_member_value) are outside every hunk →
  byte-identical.
- Payload tests vs MG-30 PC-layout 0461700 form: exactly the delta —
  RecordingArchive write_parent_class impl removed, parent_chain line
  removed, write_class_alt_type call extended with `&|_| None, &|_| None`,
  2 new tests inserted after write_class_alt_type.
- Per-function byte-identity vs dd6468b combined tests file: all 7
  hkclass tests identical (bit_offset, variant_set_data,
  write_class_alt_type, the 2 new recursion tests, class_signature,
  member_value — member_value's splitter tail difference is only the
  following b020_havok section in the combined file; body identical).
  Combined-only tests are the 5 b020_havok module tests, not in scope.
- No decompiler identifiers (grep FUN_ = 0 in both payload files); no
  parent_chain / write_parent_class remnants in either payload file.
  Brace balance of tests payload = 0.

## Progress log
- 19:44 lane start; RA-64 + VV-59 + MG-30 + MG-35 records read; pre-state
  verified on VM and PC (above).
- 19:5x payload built + machine-diff verified (above).
- PC integrate pre-transfer hashes = MG-30's 0461700 forms exactly
  (454908e7… / 44b26bc1…). scp transfer (options inline/quoted); PC
  certutil SHA-256 after = payload hashes exactly; only the 2 files
  modified.
- Scoped test on integrate: `cargo test --offline -p fo3_physics --lib
  b020` → **7 passed / 0 failed**, EXIT 0 (log A:\Project\mg36_test_int.log).
  The 7 are exactly the PC-layout hkclass tests (5 old + 2 new recursion
  tests, both ok). The brief's "12" is the clone's combined-file count
  (7 hkclass + 5 b020_havok module tests, the latter not present on PC);
  measured PC number is 7/7 with the same 2 new tests green.
- Commit on integrate: **1fba1a8** "integrate hkclass.cpp completion
  (ledger-G111 row 23 verified)", 2 files +122/-14, tree clean. Blobs:
  source 3c479f76… (== dd6468b), tests a8b69703….
- Main replay: main's committed blobs pre-state = 0461700 forms
  (698a2e84… / 36c8b7b7…); same files scp'd (hashes re-verified), scoped
  test on main **7 passed / 0 failed**, EXIT 0 (log
  A:\Project\mg36_test_main.log). Commit on main: **3d62ca1** "merge to
  main: hkclass.cpp completion (ledger-G111 row 23 verified)", blobs
  identical to integrate's. Tree restored to integrate @ 1fba1a8, clean.
  Push pending on main = **11** (10 + this one; NOT pushed).
- Ledger flip (step2-verify-coord/ledger-reflect-83/reflect_mg36_g111.py;
  log + change_log_mg36_g111.tsv + backup-before/ledger-G111.tsv.mg36-pre):
  live verdict of 009b09b0 asserted 関数がない未実装 before flipping;
  machine diff vs backup = exactly 1 row, field 5 only. Raw recount:
  **global PASS 7,713 → 7,714 (+1 exactly)**; バグ修正済み unchanged 8;
  total rows 81,851 unchanged. hkclass.cpp census after: **合格 5 /
  現代化層 20 → file COMPLETES 5/5**; completed files 64 → 65
  (merge-record derivation).

## State (a)/(b)
**(a) 部品として検証済み (main accumulation only)** — not (b); no live
call path from the running tree (int6) into write_class_to_stream was
confirmed by this lane per the CALL-01 standard.

## Bottom line
hkclass.cpp COMPLETION merge done: VV-59 dd6468b's row-23 parent-class
recursion (RA-64 PASS) is integrated into PC integrate (1fba1a8) and PC
local main (3d62ca1) — b020_havok_class.rs blob 3c479f76… == dd6468b
verbatim; b020_havok_class_tests.rs = MG-30 PC-layout file + only the
row-23 delta (blob a8b69703…, identical on both PC branches).
Machine-diffed against both the 0461700 PC forms and the dd6468b clone
forms: every differing hunk is exactly the row-23 recursion delta
(guard block, 2 new accessors, parent_chain / write_parent_class
removal, 2 new tests); rows 6/22/24/25 functions byte-identical.
PC scoped tests green on both trees (b020 filter 7/7 — the 7 PC-layout
hkclass tests incl. both new recursion tests; the clone's 12/12
included 5 b020_havok module tests that do not exist on PC). Ledger
row 009b09b0 flipped to 合格; global PASS 7,714 by raw recount (+1
exactly); hkclass.cpp completes 5/5 (合格 5 / 現代化層 20) →
completed files 65. No exe rebuild. NOT pushed — push pending on PC
local main is now 11 commits for the coordinator's batch. PC tree left
on branch integrate @ 1fba1a8, working tree clean. State (a) only.
