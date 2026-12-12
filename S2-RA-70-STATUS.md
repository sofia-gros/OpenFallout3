# S2-RA-70 STATUS — re-audit lane RA-70 (WAVE-C-01)

- Canon file: f3blk_007c0000_o2.cpp; scope: the 305 rows VV-52 dispositioned
  drafted-match (38 fixed rows → RA-69; 10 holds excluded).
- Method: independent trace comparison vs canon bodies (f3_decomp) + ledger
  traces; defect classes watched: seam-stub-with-no-producer, doubled calls
  from ASN+CALL/CALL+RET double-listing, f32/f64 precision positions,
  dropped side effects.
- Started: 2026-12-07 19:34 JST.
- Running: 305/305 judged — 280 PASS, 25 MISMATCH, 0 HOLD — COMPLETE

## Verdicts
(per-row detail appended in ra-70/verdicts.tsv as batches complete)

## Final summary (2026-12-07 19:53 JST)
- Scope: all 305 rows VV-52 dispositioned drafted-match in f3blk_007c0000_o2.cpp, re-judged independently by own trace comparison (ledger canon_trace + canon body vs port body in vv-52/clone wv_b13). verdicts.tsv VA set verified equal to the 305-row scope (set difference 0 both ways).
- Result: 280 PASS / 25 MISMATCH / 0 HOLD. Per-row verdicts with exact elements: ~/workspace/openfallout3/ra-70/verdicts.tsv
- Tests: NONE run by this lane. Every verdict rests on trace reading; no test counts are claimed. (Per coordinator notice 19:49: no un-backed numbers reported.)
- バグ修正済み proposals: none. No HOLDs.
- Throughput: lane start 19:34 JST, complete 19:53 JST → 305 rows in ~19 min ≈ 960 rows/h (includes setup, extraction tooling, and one mid-lane verdict revision).
- Notable revision: 007d2380 first judged PASS, revised to MISMATCH after cross-checking FUN_00914770 semantics in canon (it is the not-equal point compare: canon line 47947 context + FUN_00914730 as the equal compare at line 56789). The same inverted-condition defect was then found in 007db650.
- Mismatch classes: inverted point-equality condition (007d2380, 007db650); un-applied refcount increment on stored tuple (007c8050, 007db060, 007dc450); seam log gated more narrowly than canon call (007c4ea0, 007c2780, 007dc8b0); discarded call results fed as literals (007d2d10); dropped side effects / field resets (007d7b30, 007db5c0, 007d08a0, 007c2030, 007cba30, 007c5260, 007d91b0, 007cce80); fabricated/wrong stored values (007c3f00 kind=1, 007d4c00 timer 0.0, 007de400 f32::MAX limit); unconditional logs vs canon conditional calls (007c2620, 007c9630); return representation (007c4820); f64 widening of an f32 comparison (007d02e0); missing per-call recomputation of a local (007d68f0 ready).
