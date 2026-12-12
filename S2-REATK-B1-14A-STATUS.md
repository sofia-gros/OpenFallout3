# S2-REATK-B1-14A STATUS (B1-14a, f3blk_00560000, body_lines ≤250 band) — COMPLETE

- Owner pre-approval: standing (2026-11-26; 2026-12-06 11:48). No approval waits occurred.
- Extraction (measured): named_holds.tsv rows with body_lines ≤250 = **49 VA**. Breakdown: ≤100 = 3, 101–150 = 7, 151–250 = 39. Matches brief.
- Overlap with parent drafted.tsv (18 VA): **0** (mechanical comm check).
- Total body lines of band: **8,828** ≤ ~11,000 capacity → all 49 drafted, **no returns**.
- Bodies: reused from parent bodies/ (all 49 files present, verified). No re-recovery.
- Scratch: ~/workspace/openfallout3/step2-scratch-reatk-b1-560000a/ — crate/, MAPPING.md, PLACEMENT.md, drafted.tsv (49 rows, coverage diff vs target_vas.tsv = OK), flock.log, check/test logs.
- Modules (all ≤400 lines): band_a 347, band_b 309, band_c 199, band_d 283, band_e 233, band_f 306, band_g 284. Tests: tests_a–g.
- Midpoint check (Window 121): after group 1, `cargo check --offline --tests` exit 0. flock wait 86 s (requested 1796576204, acquired 1796576290).
- Final run (single flock): check exit 0; first test run 53 passed / 3 failed → all 3 failures were **test-expectation errors** (re-derived from canon trace: event index off-by-one; packed-color decimal arithmetic; response-name truncation only when sum > 25). Model code unchanged. Re-test: **56 passed; 0 failed** (test2.log line: "test result: ok. 56 passed; 0 failed").
- Re-acquisitions: type errors 0; test-expectation-caused 1 (the retest above; flock wait 0 s).
- テスト期待値起因の再取得: **あり（1回、上記3件）**。型エラー起因の再取得はなし。
- Naming grep over own .rs for forbidden identifier patterns: **0 hits**. Hex addresses appear only in comments as evidence anchors (allowed). No descriptive-English substring false positives required judgement.
- Private CARGO_TARGET_DIR (target_priv) deleted after use.
- 再開点: DONE. Nothing pending in this lane.

## Handoff notes for verification lane
- Partial models (tail beyond recovered/read body portion is seam-modelled): 00564650 (candidate pick tail), 00576bf0 (mode visibility tail), 00568eb0 (collision query tail), 0057de00 (region reset iteration modelled as one event).
- UB recorded, not reproduced: 0056ff70 empty-list division by count 0; 00576280 canon null-material deref in the !previous sub-branch (model guards); 00566de0 canon dereferences topic/quest chain where file may be null in the diagnostic path (model uses report seam).
- Constants carried as seams (values not in bodies): byte_scale (0057b1b0), bound-scale/min sentinels (005706d0, 0056d2d0), splash thresholds/scales (00571d90), buoyancy tier globals (00572480), weather duration/adjust (0057de00), scale_a/scale_b (0056ff70), color packing function (0056c5e0, 005693d0 — argument order preserved).
- Exact-trace anchors verified by tests: 0.1428767293691635 scale (00569d60/00568be0), packed write (0056c580), phase weights (0057a6a0), fade bands (0057ebc0), name limits (00562ac0), grid placement (005693d0), wall group counter wrap to 10 (0056e2d0).
