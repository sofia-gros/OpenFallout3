# S2-ADEP3 STATUS (coding lane, VM only)
Updated: 2026-12-07 05:40 JST start.

## Target determination (from A4 artifacts)
Method: per_row_deps.json (A4) — rows whose unresolved dep list has
exactly ONE entry (single blocker) AND that callee is verified landed
in a prior lane's own deliverables (MAPPING/crate), cross-checked
against A1-A7/R1-R5/D1/IDENT146/B141/B1 drafted.tsv, seam ledger,
BASE crates (Window 125 check): no candidate row VA appears in any
of them; A-DEP2's 15 rows have zero overlap.

Landed callees used (evidence):
- 006195d0 console_print — A5 crate console_print.rs (24 rows)
- 00600960 — A6 element_table_reset.rs (5 rows)
- 006cd570 — A6 debug_log_forward.rs (5 rows)
- 00766020 — A6 forwarded_member_getter.rs (3 rows)
- 00517950 — A1 drafted (also B1-500000d drafted.tsv) (1 row)
- 00510230 / 00510390 / 00510520 — B1 lanes 500000b2/b/d drafted.tsv (1 each)
- 004338f0 / 00433910 — B1-unbucket drafted.tsv (2 + 1)
- 00683780 — B1-680000a drafted.tsv (1)
- 006cfef0 — B1-6c0000 drafted.tsv (1)
- 005ad6b0 — IDENT146-unk drafted.tsv (1)
Total candidates: 47 rows.
NOTE (discrepancy vs brief expectation): 00bee190 (A3 landed) has
ZERO single-blocker rows in A4's per_row_deps (cluster_a2 sole=0;
its 11 A4 rows are multi-blocked) — so it contributes 0 targets.
Brief assumed more; actual breakdown recorded here per instructions.

## Progress
- [x] targets determined (47), landed check done (0 already-landed rows)
- [ ] bodies recovery + trace_check
- [ ] MAPPING.md (before first test run)
- [ ] modules + tests, flock cargo, grep naming check

## Final (2026-12-07)
- Bodies: 47/47 recovered into bodies/, brace balance 0 for all 47
  (trace_check.tsv). Total chunk lines 762 (incl. struct decls).
  All 47 are small (14-239 bytes); cumulative ~762 lines is far
  below the ~11,000-line group-1 guideline, so Group 1 = all 47,
  completed in full. named_holds.tsv: 0 rows.
- Drafted 47/47 (drafted.tsv). Modules (<=400 lines):
  script_queries.rs 261, containers.rs 116, saveload.rs 79,
  form_queries.rs 59; tests/trace_tests.rs 18 tests.
- MAPPING.md written before first test run (derivation table,
  boundary columns, byte-order enumeration, float->int notes).
- Cargo (flock, --offline, CARGO_BUILD_JOBS=2, private target dir
  deleted after; flock waits ~0-2 s each):
  (1) intermediate checkpoint `cargo check --offline --tests`
  after modules written: FAILED with 4 errors, all one root cause
  (parenthesisation of to_le_bytes on cast values in saveload.rs)
  — type/syntax class, fixed in implementation.
  (2) re-acquisition: check + test green.
  Tests: 18 passed / 0 failed (test.log line "18 passed; 0 failed").
  Re-acquisition breakdown: expectation 0, boundary 0, type/syntax 1
  cluster (4 compiler errors, 1 fix), real bugs 0. No test-
  expectation-driven re-acquisition (one expectation — the 16383
  word bytes [0xfd,0xff] — was corrected during MAPPING
  recomputation BEFORE the first run).
- Byte order enumeration: applied at 006e18e0 (word/dword LE byte
  arrays enumerated per byte in tests) and 006e0840 (LE record
  read, bytes 01 02 03 04 -> 0x04030201). Effect: pinned LE as
  canon and caught the 0xfffd expectation slip pre-run. No other
  row serialises multi-byte integers (verified, in MAPPING).
- Float->int: 00513650 (int)*out truncation modelled with `as i32`
  (divergence only in canon-UB range, recorded in MAPPING);
  005122d0/00511f00 exact; f32->f64 promotions exact.
- Seams/UB hand-off: all non-landed callees are named seams
  (closures). Canon UB recorded, not reproduced: 0050ff10
  unchecked form deref, 00510490/reader bounds unchecked in canon.
  Canon quirks preserved: 006e0840 fourth field assigned in both
  branches; 005eb2f0 resize move count arg (len-1) recorded on the
  seam event; 005a3d30 kind seam called twice on nonzero path.
- Naming grep over own .rs (src+tests): 0 hits for banned patterns
  (FUN_/DAT_/Cls_/GlobalObjectO2 and lowercase forms). No
  descriptive-word partial-match judgement calls needed.
- Placement: PLACEMENT.md (fo3_script / fo3_esm / fo3_save, all
  sight-verified in BASE). Mutual calls: data-modelled (default).
