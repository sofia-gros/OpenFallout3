# S2-INT-33 STATUS

Lane: S2-INT-33 (PC integration)
Tree: A:\Project\openfo3-int6, branch port/int-20261205
Required base: b373511146331af3c3f9fe3a118abb5e2af7fd31
Merge commit: 08d671467a748a6c3888e5a8a9dc6a48e0da7c5a (port/s2-w72, BESPOKE-8D2)
Expected contained PASS after: 5,464 (5,459+5)
Started: 2026-12-06 00:53 JST

## Stages
- [x] Status file created (EARLY-STATUS)
- [x] int6 base verification: HEAD b373511146331af3c3f9fe3a118abb5e2af7fd31 OK, branch port/int-20261205 OK, tracked clean (only untracked INT-31/32 leftovers). Source w72: HEAD 08d671467a748a6c3888e5a8a9dc6a48e0da7c5a, branch port/s2-w72 OK (only untracked target-w72/). Free start: A: 112,604,811,264 bytes, C: 34,871,414,784 bytes (both >30GB).
- [x] Pre-merge smoke: fo3_gamebryo_core 429 passed / 0 failed EXACT. Name list int33-base-core-names.txt = 429 names, set-identical to INT-32 final (int32-m2-core-names.txt, diff count 0 after filtering --list footer lines). Private target: target-int33.
- [x] Local fetch: git fetch A:\Project\openfo3-s2-w72 port/s2-w72:refs/int33/w72 -> 08d671467a748a6c3888e5a8a9dc6a48e0da7c5a verified; show --stat = extra_data.rs +455/-2 as expected; int6 HEAD/clean unchanged after fetch.
- [x] Merge CLEAN, no conflict: merge commit e72a558a4102af8cbb491180ac34386cbc0fa7f9 (parents b373511 + 08d6714); diff vs base = extra_data.rs +455/-2 EXACT. Exception NOT used.
- [x] Post-merge core smoke: 446 passed / 0 failed EXACT (429+17). Names 429 -> 446, LOST 0, ADDED exactly the 17 extra_data::bespoke8d2_tests names.
- [x] Full all-crate smoke at HEAD e72a558 (whole-workspace cargo test, private target target-int33) — ALL GREEN, 42 test-result lines, every one "ok", 0 failures:
  bsa 5/0; combat 108/0 (105+3); esm 385/0 (348+9+1+6+8+5+6+2+0); gamebryo_core 446/0; navigation 3/0; nif 118/0; physics 24/0 (21+1+2); render 73/0 (72+1); save 17/0 (12+5); script 42/0; testbed 0/0; ui 220/0 (217+1+2); vfs 8/0 (1+7); viewer 54 passed / 0 failed (53 + 1 ignored, +1 integration); doc-tests all 0/0 (render doc 1 ignored).
  Every INT-32 final count matched exactly, plus the gamebryo_core delta (+17); all other crates unchanged.
- [x] Final state: int6 HEAD e72a558a4102af8cbb491180ac34386cbc0fa7f9, branch port/int-20261205, tracked tree clean (only untracked lane scratch: int31/32/33 name lists + logs + target-int31/32/33/). NO PUSH performed. Free final: A: 105,416,527,872 bytes, C: 34,873,671,680 bytes (both above 30 GB floors).

## Conflict / exception
- Conflict events: NONE. Merge was clean (recursive strategy).
- Exception used: NO. Coordinator round-trips: 0.

## Result: COMPLETE
- Merge commit: e72a558a4102af8cbb491180ac34386cbc0fa7f9 (parents b373511146331af3c3f9fe3a118abb5e2af7fd31 + 08d671467a748a6c3888e5a8a9dc6a48e0da7c5a, BESPOKE-8D2, extra_data.rs +455/-2).
- Contained verified-PASS: 5,459 + 5 = 5,464 CONFIRMED (expected).
- Ready for EXE-28 dispatch from int6 HEAD e72a558a4102af8cbb491180ac34386cbc0fa7f9 (coordinator builds the exe; this lane did not).

## Notes
- Owner pre-authorization standing; all git/build/test pre-authorized, local merges only, NO PUSH.
- PC windowless only via ssh-pc.sh.
