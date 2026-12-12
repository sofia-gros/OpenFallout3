# S2-REATK-B1-15B STATUS (B1-15b, f3blk_005a0000 band body_lines 251–500)

Owner pre-approval: standing (2026-11-26, 2026-12-06 11:48). No approval waits.

## Extraction (measured)
- From parent named_holds.tsv, body_lines 251..=500: **18 VA, total 6,597 body lines** (under ~11,000 cap → all 18 in scope, no returns).
- Parent drafted.tsv = 41 VA; overlap with this band = **0** (mechanical comm check).
- Bodies reused from parent bodies/ (no re-recovery).
- Scratch: step2-scratch-reatk-b1-5a0000b/ (fallback standalone crate route).

## Result: COMPLETE
- All 18 VA drafted (drafted.tsv, 18 rows, 6,597 body lines).
- Modules (all ≤400 lines): band_a 332, band_b 211, band_c 225, band_c2 197,
  band_d 304, band_e 257, band_e2 155, band_f 233, band_f2 229, band_g 160, band_h 90.
- Tests: **141 passed; 0 failed** (from test4.log line: "test result: ok. 141 passed; 0 failed").
- Naming grep over self-authored .rs for the decompiled-identifier patterns: **0 hits**
  (no descriptive-English partial-match judgement needed).
- Private CARGO_TARGET_DIR removed after use.

## Re-acquisitions (flock runs: 5 total)
1. check1 (mid checkpoint after first module group): type error — EvalEntry lacked Default. Type-error class.
2. test1: type errors — nested mutable seam borrows (band_f ×3) + slice type mismatch (band_d). Type-error class.
3. test2: type error — ambiguous RefId from dual glob import (band_f/band_f2 both defined it; fixed by re-export). Type-error class.
4. test3: compiled; 4 test failures — all mock-default 0-id collisions in tests_c
   (special-base/form seam defaults 0 == absent id 0). **Test-expectation side**
   (mock precondition setup), not a canon-trace misreading: fixed by giving the
   mocks distinct non-zero special ids (900/901), matching MAPPING preconditions.
5. test4: all green.
- Test-expectation-caused re-acquisitions: **yes, 1 batch (run 4)** — mock setup only;
  no MAPPING derivation was wrong. One MAPPING self-check correction occurred BEFORE
  any test run: 0x005a6b70 balanced blockSize 19→18 (the flags byte goes through a
  separate file reader and does not advance the block stream cursor).
- flock log: flock.log (request/done timestamps per run; run durations incl. compile:
  ~2m17s, ~1m57s, then seconds once the target cache was warm; no long lock waits observed).

## Resume point
Done. FIN lane integrates per PLACEMENT.md (cross-module re-export paths noted there).
