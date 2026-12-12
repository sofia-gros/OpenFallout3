# S2-REATK-B1-12B STATUS
- Band: named_holds.tsv body_lines 151-250 = 63 rows. Overlap with parent drafted.tsv (13 rows): 0 (machine-checked).
- Volume rule: smallest-first cumulative <= ~11,000 body lines -> take 58 rows (cum 10,977). Return 5 rows as named holds for B1-12b2: 00515270(245), 00513ee0(246), 00510230(248), 00511420(248), 005133f0(250) — reason: cumulative cap.
- Function bodies extracted to scratch fnbodies/ (brace-balanced, from parent bodies/, read-only).
- Resume point: draft modules from fnbodies.
- Test-expectation re-derivation due to tests: TBD.
Resume point: eval_a..eval_d drafted (34 rows). Next: save_load, loaders, world_a/b/c, compiler.
- Intermediate checkpoint: cargo check --offline --tests GREEN on first flock acquisition (warnings only). Type-error re-acquisitions: 0.
- All 58 take-list VAs drafted (005123c0 added after coverage diff).
- Resume point: write tests from MAPPING derivation table.
- Test run 1: 17 passed / 1 failed. Failure was a derivation-table arithmetic error (size patch: end - sizePos = 17-4 = 13, not 11); implementation matched canon pointer arithmetic. Table and expectation corrected. => Test-expectation-caused re-derivation: YES (1 case, table error, implementation unchanged).
- FINAL: cargo test --offline GREEN: 18 passed / 0 failed (test.log line: "18 passed; 0 failed"). Private CARGO_TARGET_DIR deleted after use.
- flock: requested/acquired logged in scratch flock.log (waits ~0s both runs; check run + 2 test runs, all immediate).
- Type-error re-acquisitions: 0 (check green first try). Test re-runs: 1, caused by a derivation-table arithmetic error (see above) — test-expectation-caused re-derivation: YES.
- Forbidden-identifier grep over own .rs files: 0 hits (see final check; "data" substring hits are ordinary English/field names, not identifiers from the canon).
- Returned named holds (5): see scratch named_holds_return.tsv.
- Naming-rule fix: comment references to canon FUN_/DAT_ identifiers were rewritten to hex addresses (0x........); final grep over own .rs files: 0 hits. Re-verified green after the edit (18 passed / 0 failed, test.log overwritten with the final run).
- flock waits: all acquisitions immediate (~0s).
