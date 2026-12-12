# S2-REATK-B1-16A STATUS (B1-16a, f3blk_00940000_o2.cpp band <=500)
- Owner pre-approval: standing (2026-11-26; 2026-12-06 "すすめてていいよ"); project build/test/git output risk notices do not stop this lane.
- Target extraction (measured): parent named_holds.tsv has 14 rows; body_lines<=500 gives exactly 12 rows: 00955d90(250, the sole 151-250 band row), 0094d280(254), 00951970(263), 0095ef20(273), 0095d370(279), 00955370(280), 0094ffc0(314), 0095de50(317), 00949df0(321), 0094faa0(349), 0094a330(442), 00956290(478). Remaining 2 rows (614, 1012) are >500, excluded.
- Overlap vs parent drafted.tsv (88 VA + header): mechanical comm = 0.
- Landed-VA cross-check (Window 125): all other step2-scratch-*/drafted.tsv grepped for the 12 VAs = 0 hits; BASE crates grep for representative VAs = 0 hits. Full landings: 0; partial landings: 0 (to be noted per-function in MAPPING if found while drafting).
- Bodies reused from parent bodies/ (all 12 present, no re-collection).
- Resume point: drafting modules band_a..band_d.
- Checkpoint (Window 121): first cargo check attempt failed only because the empty test stubs were removed mid-run by this lane (race, not a code error); re-run after tests were written: cargo check --offline --tests exit 0 (check2.log). flock requested/acquired logged in flock.log (17:30:30Z/17:31:00Z first, then immediate).
- Tests: first run 22 passed / 3 failed (test.log). All 3 failures were TEST-EXPECTATION derivation errors by this lane, not implementation errors; re-derivation from the canon trace alone (no implementation change):
  1. load_object pos: derivation table summed 0x40+0x40+5*4 = 148 but the canon performs 8 reads (2 transforms + 5 ints + f_f8 float) = 152 (153 with the c_a2 byte). Expectations corrected in tests and MAPPING.
  2. shape_empty_first_item: derivation claimed tri v0=2 falls into item B, but B is judged against vert_base 0 (empty items do not advance it), so 2 >= 2+0 and B is empty too. Test rewritten to the canon trace, plus a new base-quirk case (A verts 1, tri (1,0,1) -> B owns it at base 0).
  => Test-expectation-caused re-derivation DID occur (2 cases, 3 tests). Type-error re-runs: 0. Implementation code was not changed to fit tests.
- Final run: 26 passed / 0 failed (test2.log, "test result: ok. 26 passed").
- Forbidden-identifier grep over all own .rs (FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_): 0 hits. Hex addresses appear only in comments as evidence.
- Modules all <= 400 lines (max band_d 296). Private CARGO_TARGET_DIR (target_local) deleted after use.
- Drafted VAs (12): band_a: 00955d90, 00955370, 00956290; band_b: 0095d370, 0095de50, 0095ef20; band_c: 0094d280, 00951970, 0094ffc0, 00949df0; band_d: 0094faa0, 0094a330. See drafted.tsv.
- Seams/UB: see MAPPING.md "Seams / UB / notes" (sync callee, model-space calc, axis-angle/twist helpers, error stream, reader/resolve seams, LoadBinary scalar endian, cyclic parent chain UB not reproduced).
- PLACEMENT cross-reference measurement (grep over all drafted .rs): band_a/band_b/band_d use crate::common::{Vec4,Quat,QsTransform}; band_c uses crate::common::Vec4 only; no other cross-module references. Placement crates verified present in BASE.
- DONE.
