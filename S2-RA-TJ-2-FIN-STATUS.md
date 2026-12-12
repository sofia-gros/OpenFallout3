# S2-RA-TJ-2-FIN — Complete the two outstanding RA-TJ-2 items — STATUS
Lane: S2-RA-TJ-2-FIN | Subject: TJ-FIX snapshot 72e8414c287467b0133d8ddc8a0abb5ee1416de9
(port/s2-w119, crates/fo3_ui/src/thunk_forwarding.rs)
Started: 2026-12-06 08:15 JST

## Plan
(a) Reproduce `cargo test -p fo3_ui` on PC worktree A:\Project\openfo3-s2-w119
    (private CARGO_TARGET_DIR): expect exactly 285 passed / 0 failed, zero
    warnings attributable to thunk_forwarding.rs.
(b) Mutation experiments on a scratch COPY (never mutate the worktree):
    (i) swap targets of 0x00401850 <-> 0x00425d70 (Plain rows) in
        THUNK_FORWARDERS only -> at least one test must FAIL.
    (ii) flip 0x0096ce70 StackArg -> Member in THUNK_FORWARDERS only ->
        at least one test must FAIL.
    Discard the mutated copy afterward.
Verification only; no edits to implementation, ledgers, or STEP2-STATUS.md.

## Progress
- 08:15 JST: lane started; read S2-RA-TJ-2-STATUS.md (checks 1–3 PASS,
  check 4 EXPECTED-table comparison PASS 253/253, check 5 file-level PASS;
  items (a) and (b) outstanding, blocked by earlier PC outage).
- Next: verify PC SSH alive, worktree HEAD == 72e8414, tracked tree clean.
- 08:17 JST: PC SSH alive. Worktree A:\Project\openfo3-s2-w119: HEAD ==
  72e8414c287467b0133d8ddc8a0abb5ee1416de9 ✓, branch port/s2-w119, tracked
  tree clean (only untracked target-w119/ build dir). Committed
  thunk_forwarding.rs sha256 = 0392697493B871... ✓ (matches audited hash).
  PC RAM usage 46.8% (limit 85%) — light load, safe to proceed.

## (b) MUTATION EXPERIMENTS — COMPLETE, BOTH BITE
Scratch copy: A:\tmp\ra-tj2-mut (robocopy of the worktree excluding
.git/target/target-w119; copied thunk_forwarding.rs hash verified ==
03926974... before mutating). The committed worktree was never mutated.
Target dir A:\tmp\ra-tj2-mut-target (private). Logs: A:\tmp\ra-tj2-mut1.log,
A:\tmp\ra-tj2-mut2.log. Scratch copy and both private target dirs deleted
after the runs.

(b-i) Swap targets of two Plain rows in THUNK_FORWARDERS (PORT table) only:
0x00401850 target 0x00455c50->0x00aa53e0 and 0x00425d70 target
0x00aa53e0->0x00455c50 (EXPECTED table untouched, verified by line dump).
Result: cargo exit 101; 279 passed / 3 FAILED:
- thunk_forwarding::tests::census_tj1_every_row (assertion: row 0x00401850)
- thunk_forwarding::tests::census_tj2_every_row (assertion: row 0x00425d70)
- thunk_forwarding::tests::table_matches_independent_expected
  (assertion: row 0x00401850 target)
=> census FAILS as required ✓.

(b-ii) File restored from the worktree (hash re-verified == 03926974...),
then flip 0x0096ce70 StackArg->Member in THUNK_FORWARDERS only (EXPECTED
tuple left as StackArg, verified by line dump).
Result: cargo exit 101; 278 passed / 4 FAILED:
- thunk_forwarding::tests::census_tj4_every_row (assertion: row 0x0096ce70)
- thunk_forwarding::tests::family_counts_match_the_census
- thunk_forwarding::tests::stackarg_row_0096ce70_loads_stack_argument_not_member
- thunk_forwarding::tests::table_matches_independent_expected
  (assertion: row 0x0096ce70 shape)
=> census FAILS as required ✓.

## Final integrity check (after cleanup)
- Worktree A:\Project\openfo3-s2-w119: HEAD still
  72e8414c287467b0133d8ddc8a0abb5ee1416de9, tracked tree clean (only the
  pre-existing untracked target-w119/), thunk_forwarding.rs sha256 still
  0392697493B871D5B28418E235833CA513214AF4C911F0ABE183348902377FDB.
- PC RAM stayed ~46% throughout (limit 85%); no anomaly; all runs
  windowless over SSH; builds scoped to -p fo3_ui only.

## VERDICT
Both outstanding RA-TJ-2 items are COMPLETE:
- Check 5's reproduction part now PASS (285 passed / 0 failed exactly,
  zero warnings attributable to thunk_forwarding.rs).
- Check 4's mutation part now PASS (both mutations make tests fail,
  proving the de-self-referenced census actually bites).
With RA-TJ-2 checks 1–3 already PASS and check 4's EXPECTED-table
comparison already PASS (253/253), the RA-TJ-2 audit CONCLUDES PASS
253/253 for TJ-FIX 72e8414.
No implementation, ledger, or STEP2-STATUS.md edits were made by this lane.

## (a) REPRODUCTION — COMPLETE, MATCHES EXACTLY
- Command: cargo test -p fo3_ui, CARGO_TARGET_DIR=A:\tmp\ra-tj2-fin-target
  (private), CARGO_BUILD_JOBS=2, exit code 0. Log: A:\tmp\ra-tj2-fin-test.log.
- Results: unit tests 282 passed; golden_formulas 1 passed;
  golden_real_data 2 passed; doc-tests 0. TOTAL = 285 passed / 0 failed —
  exactly the expected 285/0 ✓.
- Warnings: zero attributable to thunk_forwarding.rs (0 file-location
  mentions of thunk_forwarding.rs in the log; the 62 "thunk_forwarding"
  mentions are passing test names). The only warnings in the run belong to
  other crates: fo3_bsa lib 1 warning, fo3_esm lib 2 warnings (pre-existing,
  unrelated to this audit).
