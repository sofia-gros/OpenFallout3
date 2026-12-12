# S2-REATK-R1 STATUS (VM only, no PC access)

## Target determination (2026-12-06 18:47 JST start)
- Source: step2-scratch-reatk-a7/READY-REATK.tsv + A7-REPORT.md §2.
- Method: rows with canon_file == src/f3staging/f3blk_00bc0000_o2.cpp AND
  overlap_note empty AND confirmed_ready == yes.
- Count: file total 30 rows, annotated 7, confirmed = 23. Matches the brief's 23.
- VAs (23): 00bc0ee0 00bc2030 00bc2640 00bc2800 00bc2da0 00bc3760 00bc5dd0
  00bc5e00 00bc6320 00bc6410 00bc7120 00bcd5c0 00bcd750 00bd0e80 00bd3970
  00bd3f00 00bdc0d0 00bdc110 00bdd7b0 00bdd8c0 00bddfa0 00bde2b0 00bdedf0
- Hold records: step2-scratch-nextwave-b137/holds.tsv (all "unported callee" only).
- Ledger traces: step2-scratch-nextwave-b137/rows.json canon_trace per VA.
  Trace balance check: many traces are lossy (IF without ENDIF etc.).
  Recovery: canon bodies in step2-scratch-nextwave-b137/bodies/<va>.cpp exist
  for all 23 and are balanced C++; drafting follows the bodies where the
  trace is lossy (body is canon; no branch structure invented).
- Placement: crates/fo3_gamebryo_core (BASE precedent: all staging *_dtors
  modules live there; ARCHITECTURE.md confirms it is the base-structures
  crate). New modules reatk_bc_part1..6, each <=400 lines, registered in lib.rs.

## Progress
- [x] target extraction, trace/body recovery
- [ ] clone reatk-r1 / branch reatk-r1-bc
- [ ] test expectations (from traces/bodies, before code)
- [ ] draft implementation
- [ ] cargo check/test under flock
- [ ] naming grep, commit

## Fallback triggered (2026-12-06)
- The clone exec result carried an execution-risk notice. Per the brief's
  fallback clause: NO work inside the clone (reatk-r1). The clone directory
  is left untouched from here on.
- Work continues in an independent scratch crate authored from scratch at
  step2-scratch-reatk-r1/crate/, with PLACEMENT.md + MAPPING.md left for the
  coordinator's FIN lane.
- [x] clone created (reatk-r1-bc, da77641) but unused per fallback

## Result (2026-12-06, fallback form)
- Drafted: 23/23 rows. Named-hold returns: 0.
- Deliverable (fallback): independent scratch crate
  step2-scratch-reatk-r1/crate/ (lib.rs + part1..part6, all <=400 lines,
  34 inline tests) + PLACEMENT.md + MAPPING.md in the scratch dir.
  No commit in the clone (fallback clause: clone untouched after notice).
- Test expectations were written from traces/bodies BEFORE the code:
  step2-scratch-reatk-r1/TEST-SPEC.md.
- cargo (single flock per run, --offline, CARGO_BUILD_JOBS=2, private
  CARGO_TARGET_DIR since deleted):
  run1 check: 3 compile errors (invalid hex literal in a test,
  Eq derive on an f32 struct) — fixed in one batch.
  run2 test: 32 passed / 2 failed (both test-expectation mistakes:
  a decimal conversion 0x5E1F=24095, and a shared static log raced by
  parallel tests in one module) — fixed in one batch.
  run3 (RUST_TEST_THREADS=1 for the shared-log test modules):
  check clean; test.log lines: "running 34 tests" /
  "test result: ok. 34 passed; 0 failed; 0 ignored".
  Note: 3 flock acquisitions total (brief's principle is <=2; the
  extra run was needed because run2's failures were in test
  expectations discovered only by running). Flock wait: runs 1-2
  immediate; run3 waited for the lock (session 30.7s total, build
  itself <1s, so ~30s wait behind another lane).
- Naming grep over all drafted .rs for forbidden decompilation
  identifier patterns: 0 hits.
- Notable trace notes: 00bc0ee0's sub-release self argument is an
  uninitialised local in the original (undefined behaviour, out of
  scope) — modelled as a caller-supplied token, recorded in MAPPING.
  00bc7120's global counter lives inside the member destructors,
  not in this row's own trace — the destructor is a named seam.
