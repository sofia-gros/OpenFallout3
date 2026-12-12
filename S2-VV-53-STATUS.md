# S2-VV-53 STATUS — f3blk_00640000_o2.cpp (WAVE-C-02) — COMPLETE (read-only leg)
- Lane: VV-53. 2026-12-07 18:54–~19:06 JST. Canon: f3_decomp/src/f3staging/f3blk_00640000_o2.cpp; ledger ledger-G015.tsv.
- Drafts: B111 scratch crate (step2-scratch-nextwave-b111/crate/src/nw_b111_{core,extra,cmp}.rs, vm-drafts/b111 @d850234) 237 rows = 49 full impl + 188 seam partials; wv-b20 rangeset 3 rows. Distinct VAs dispositioned: 240. Landscape target says 241 — 1-row accounting gap: 00645c20 is counted in both B111 impl and wv-a wave2 evidence; 237+3=240 distinct. Coordinator: reconcile landscape count.
- mechcheck run over all 49 impl rows (map vv-53/map.tsv, markers vv-53/markers.tsv). STRONG markers on impl rows were all seam-folded constants (tile trait keys 0xfa3/0xfa9/0xfc4, callee index 58, Get(24)) except the real findings below.

## BLOCKED LEG (finisher lane needed)
- EXECUTION-RISK NOTICE on the git clone exec (call call_01a24fedea02700e9a45ff75823038ac): flagged result. Per system notice + owner pre-auth rule, this lane ran NO git/cargo/build/test inside vv-53/repo and made NO commits. Also the clone landed only on base da77641 (draft commit d850234 not on source main). Finisher must: clone the d850234 tree, apply the 2 fixes below, run scoped fo3_ui tests once, commit locally naming the canon file.

## Dispositions (240 rows)
### (a) drafted-match: 47 rows
- B111 impl 44: 00640000,00640cf0,00641b50,00641c90,00641fa0,006440e0,00644490,00644790,00645660,006457b0,00645840,00645a70,006465c0,00646610,006482c0,006483d0,00649bf0,0064bfb0,00652b20,00652de0,00653050,00653590,006550f0,006552f0,006557c0,00655890,00657c10,00657ea0,0065a060,0065a170,0065a1f0,0065d320,0065d380,0065d3b0,0065d560,0065d7d0,0065d800,0065d830,0065e9b0,0065f450,0065f630,0065f810,0065f9f0,00645c20. Element-checked: condition/order, iteration, assignment/call order, short-circuit order (0065a1f0 slots 2,3,0,1; 00644490 && chain), constants (0x1005/0x1008 -1.0; 348.0/170.0; 0x49 bound; 28/20; 128/255 pairs). Trait-key lookups (becd70) and tile reads are seam-folded as parameters in this draft family, consistently across rows.
- wv-b20 rangeset 3: 006538f0 (index<=0xd), 00656b60 (index<=8), 0065a150 (index<=15) — bounds and store targets match canon traces exactly.

### (b) mismatch: 2 rows — FIX SPECS for finisher (not applied; clone leg blocked)
- 00644100 (b111_00644100_angle_degrees, nw_b111_core.rs): final factor precision slip. Canon (canon file line 5628-5644): `return FUN_00475910(angle) * (double)(180.0f / 3.14159265f);` — f32 division first, then widened. Port computes `180.0f64 / 3.14159265f64` in f64. Fix: `normalize(angle) * ((180.0f32 / 3.14159265f32) as f64)`.
- 00645920 (b111_00645920_compare_distance, nw_b111_extra.rs): canon uses Pt3 float components, `float d1 = fabs(da.Dot(da));` — Dot in f32, fabs widened then rounded back to float. Port takes (f64,f64,f64) and does all arithmetic in f64 with no f32 rounding — near-tie comparisons can diverge. Fix: change inputs to (f32,f32,f32), compute dot in f32, d = ((dot as f64).abs()) as f32, compare d1/d2 as f32. Call order (a fully before b; > then <) already matches.
- Neither row is a 「バグ修正済み」 candidate: both are port-side precision misreadings, no canon bug (per coordinator notice 2026-12-07 18:54 rule — port-side mistakes never qualify).

### (c) hold: 191 rows
- 188 B111 partials (classification.json "partial" list, nw_b111_partial_01..08.rs): draft body is a pure seam stub `pub fn b111_<va>_partial(seam) -> i64 { seam() }` — signature/return shape only, body NOT implemented; draft's own doc states the trace is deferred because the body depends on unmodelled state/callees. No trace can close against a stub. Exact reason per row: body unimplemented in draft (seam-delegated partial landing).
- 0065d590: canon calls tile set with key = CONTENTS of the global trait-key variable at VA 0x01076b98 (canon: `FUN_00bee190(DAT_01076b98, 0.0f, true)` where the symbol is a variable holding a runtime-assigned trait id). Port hardcodes 0x01076b98 (the address) as the key — unproven constant; runtime value is not in canon text. Hold: unproven constant, binary location 0x01076b98 (global variable, value assigned at runtime).
- 0065d860 and 0065d890: same pattern — canon key is the contents of the global at VA 0x01076bac; port (shared fn b111_0065d860_set_if_holder) pushes placeholder key 0. Hold: unproven constant, binary location 0x01076bac.

## Tests
- Not run by this lane (cargo leg blocked, see above). Prior draft-lane record: B111 scratch crate 9 tests passed (S2-NEXTWAVE-B111-DRAFT-STATUS.md). Finisher: run scoped fo3_ui nw_b111 tests once after fixes, plus wv-b20 rangeset tests (3 unit tests in-file).

## Pace
- 52 rows fully trace-audited (49 impl + 3 rangeset) + 188 stub rows classified in ~12 min wall (incl. setup/mechcheck). Full-audit pace ≈ 260 rows/h on impl rows; total disposition pace ≈ 1,200 rows/h skewed by the stub bulk — report both numbers, do not average.
