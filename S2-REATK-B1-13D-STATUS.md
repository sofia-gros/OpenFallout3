# S2-REATK-B1-13D STATUS (f3blk_00600000, band body_lines >500) — COMPLETE
- Start: 2026-12-07 01:51 JST. VM-only. Scratch: step2-scratch-reatk-b1-600000d/
- Owner pre-approval noted (2026-11-26 standing, 2026-12-06): git/build/test pre-approved; no approval waits.
- Deterministic extraction: named_holds.tsv (parent B1-13) rows with body_lines>500 = **7 rows measured**, total **7,125 body lines** (<= ~11,000 capacity Window 113, so ALL 7 taken, 0 returned as named-hold by capacity).
  - 00604430 588, 0061fef0 679, 00618a90 743, 00607520 798, 00609370 1107, 00609220 1547, 00608760 1663.
- Overlap mechanical check: vs parent drafted.tsv (22 VAs) = 0; vs sibling band a targets.tsv = 0; sibling c had no drafted.tsv at start. Band overlap = 0.
- Bodies reused from parent bodies/ (no re-extraction).

## Final record (2026-12-07)
- Drafted: **7/7 VAs, 7,125 body lines** (drafted.tsv): big_a.rs (00604430 BuildPath), big_b.rs (0061fef0 scene graph, 00618a90 menu action), big_c.rs (00607520, 00609370, 00609220, 00608760). Modules 228/188/221 lines, tests_a/b/c separate, all <400.
- MAPPING.md derivation table written and self-verified BEFORE first test run (Window 125 combined form; pointer/offset checked: form byte offset 0xf4 = 1-byte element; counter key 0x10 is an index argument, not a byte offset; no other pointer arithmetic in these bodies).
- Intermediate checkpoint (Window 121): cargo check --offline --tests green on first run inside the single flock session that also ran the tests.
- Tests: **33 passed / 0 failed** (test.log line: "test result: ok. 33 passed; 0 failed"). Check warnings after cleanup: 0.
- Re-runs: flock sessions = 2 total. Session 1: check+test both green first try (1 unused-assignment warning). Session 2: only to verify the warning cleanup (let _ read of the SetQueued field). Type-error re-runs: 0. **Test-expectation-caused re-runs: NONE.**
- flock: session1 requested 1796576040 acquired 1796576040 (wait ~0s); session2 requested 1796576054 acquired 1796576054 (wait ~0s). Private CARGO_TARGET_DIR under scratch used and deleted.
- Forbidden-identifier grep over all drafted .rs (incl. tests): **0 hits**. (No descriptive-English substring judgement calls needed; hex addresses appear only in comments as evidence, which is permitted.)
- Placement: PLACEMENT.md — big_a -> fo3_navigation; big_b -> fo3_ui; big_c split on integration (state advance + owner refresh -> fo3_gamebryo_core, resource + tick -> fo3_navigation), split pre-noted per Window 114; big_c items are independent, no cross-crate references.
- Seams/UB handover: all callees/globals are named seams listed in MAPPING.md. No canon UB reproduced in this band; 0061fef0 height=0 is defined IEEE float division (NaN aspect), modelled as-is. Notable trace facts: 00604430 common loop has NO raycast_count increment in canon (loop ends via path drain/break); 00618a90 state_check is called twice (once per type guard); 00609370 success-branch dispatch and notify use the same dispatcher seam; 00608760 count break happens after += and before data check, and the world check seam is re-queried per queue pop and once more for the final update.
- Resume point: DONE. FIN lane integrates crate/ per PLACEMENT.md.
