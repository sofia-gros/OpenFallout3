# S2-REATK-B1-13 STATUS (f3blk_00600000_o2.cpp category B)
- Start: 2026-12-07 01:42 JST. VM-only lane. Scratch: step2-scratch-reatk-b1-600000/
- Measured targets: 124 VAs (file markers 672 ∩ catB holds). Cluster 122 = inventory-file-rows (652) ∩ catB. Diff +2 fully attributed: 0060c2b0, 006199d0 have NO FUNCTION-INVENTORY row at all -> inventory-missing candidates (inventory_missing_candidates.txt). Unattributed increment: 0.
- Bodies: 124 files, 27,387 lines, brace balance OK 124/124 (trace_check.tsv).
- Group 1 (smallest-first, cumulative 11,071 lines): 87 VAs (group1.txt).
- Landed-VA cross-check: scanned STEP2-STATUS.md, reatk-a1..a7/d1/r1..r5 artifacts, seam_ledger.tsv, IDENT146 statuses, B141 MAPPING.md (89 sources) + BASE crates grep. Overlaps: 4 VAs mentioned only as listings/callee references (00619e90 in B141 MAPPING as a callee of another function; 0061ac60/0061aef0/0061cfd0 in a4 cluster_a2.tsv as hold:B rows). NONE has a complete landed implementation -> 0 already-landed VAs, 0 cross-reference-only drafted rows. All 4 are drafted/hold normally; partial+seam landings: none found.
- Resume point: drafting group 1 modules measured_a/b/c.

## Final record (2026-12-07)
- Drafted: 22 VAs, 2,227 body lines (drafted.tsv): measured_a (10 VAs, <400 lines incl. tests split to tests_a.rs), measured_b (9), measured_c (3). Modules: measured_a.rs 94 lines, measured_b.rs 178, measured_c.rs 64; tests_a/b/c separate files, all <400.
- Drafted VAs: 006199d0 00619e90 0061e200 006191a0 006192a0 00619310 00619510 006190f0 0061dde0 0061e4a0 00607370 0060f290 00600b80 006055d0 0060fc40 00603400 00605ed0 006022a0 0061c970 00601080 006117e0 00600de0.
- Drafted counting rule: all 22 counted as body-written rows; 0 already-landed cross-reference rows (landed check found none).
- Intermediate checkpoint + final: single flock session, cargo check --offline --tests green on first run (check.log), cargo test --offline: 17 passed / 0 failed (test.log line: "17 passed; 0 failed"). Type-error re-runs: 0. Test-expectation-caused re-runs: NONE (derivation table in MAPPING.md self-verified before tests; pointer/offset arithmetic checked with element sizes: 0x118=70x4, strides 0x30/0x3C, bucket index key%2039).
- flock: requested 1796575594, acquired 1796575594, wait ~0s (flock.log). Private CARGO_TARGET_DIR under scratch used and deleted.
- Forbidden-identifier grep over all drafted .rs (incl. tests): 0 hits.
- named_holds.tsv: 102 rows (group-1 remainder 65 + beyond-group-1 37). Bands by body_lines: <=100: 16, 101-150: 26, 151-250: 29, 251-500: 24, >500: 7.
- Placement: fo3_ui / fo3_navigation / fo3_gamebryo_core per module (PLACEMENT.md, all verified present in BASE).
- Seams/UB notes: all in MAPPING.md (006192a0 null-state flag write and 0060f290 alloc-failure deref are canon UB, not reproduced).
- Resume point: follow-up band sub-lanes draft named_holds.tsv reusing bodies/; FIN lane integrates crate/ per PLACEMENT.md.
