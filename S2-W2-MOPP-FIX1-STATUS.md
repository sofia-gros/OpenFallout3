# S2-W2-MOPP-FIX1 STATUS

Lane: S2-W2-MOPP-FIX1 (fix lane, PC worktree A:\Project\openfo3-s2-w26,
branch port/s2-w26). Applies the values resolved by S2-W2-MOPP-RDATA
(S2-W2-MOPP-RDATA-STATUS.md) to the MOPP builder port from commit
df1ab56. Values + one expression widening only; no other logic changes.

State: **COMPLETE — committed locally 2026-12-05, commit `0b97247`**
(stacked on df1ab56). No push. No builds/tests run (per brief: the
stacked HEAD verifies as one batch by the verification lane).

## Constants applied

### crates/fo3_physics/src/mopp/assembler.rs
- `DIRECTION_THRESHOLD_HIGH: f64` (line 23): 0.5 → **0.10000000149011612**
- `DIRECTION_THRESHOLD_LOW: f64` (line 24): -0.5 → **-0.10000000149011612**
- Provenance comment added (binary read-only data at 0x00dc0ac8 /
  0x00e00da8; no decompiler identifiers used).

### crates/fo3_physics/src/mopp/splitter.rs
- `RESPONSE_MIDPOINT_FACTOR: f64 = 0.5` (line 15) — unchanged, confirmed;
  provenance comment added (0x00db7de8).
- `RESPONSE_COEFF_SQUARE: f64` (line 20): 0.0 → **2.9000000953674316**
- `RESPONSE_COEFF_FOURTH: f64 = 3.0` (line 26) — unchanged, confirmed
  exact; "sibling literal" comment replaced with provenance (0x00dc8050).
- `RESPONSE_COEFF_EIGHTH: f64` (line 32): 0.0 → **1500.0**
- `RESPONSE_FALLBACK_FACTOR: f32` (line 38): f32::MAX →
  **f32::from_bits(0x7dcc_ccbf)** (= 3.402820170493728e+37)
- `SCORE_DIFFERENCE_OFFSET: f64 = 0.75` / `SCORE_DIFFERENCE_SCALE: f64 = 6.0`
  (lines 45–46) — unchanged, confirmed exact; "sibling scorer" comment
  replaced with provenance (0x00dbe5e0 / 0x00dd27a0).
- `SEARCH_RANGE_EPSILON: f32` (line 1579): 0.0 → **0.001**
- `SEARCH_INITIAL_BEST: f32` (line 1585): f32::MAX → **10000000.0**
- `SEARCH_NARROW_SPAN_FACTOR: f64` (line 1591): 1.0 →
  **-0.029999999329447746** (negative)
- Penalty expression widening in `SequentialSearch::search` (line 1668):
  `self.scorer.f18 * SEARCH_NARROW_SPAN_FACTOR as f32` →
  `(self.scorer.f18 as f64 * SEARCH_NARROW_SPAN_FACTOR) as f32`

## Verification of the change itself
- Edited files staged in ~/workspace/openfallout3/step2-scratch-mopp-fix1/,
  scp'd to the worktree (options inline + quoted); SHA-256 verified equal
  on both sides (assembler e542d633…, splitter 44c51412…).
- `git diff` on the worktree confirmed the change is exactly the constants,
  provenance comments, and the one penalty-expression widening — nothing else.
  Diff stat: 2 files, 48 insertions, 12 deletions. CRLF line endings preserved.
- Not done (by design, recorded for the verification lane): the RDATA lane's
  note that the port's `distance_score` computes in pure f32 where the binary
  uses an f64 path — constant values identical, no change made here.

## Commit
- `0b97247` — "STEP2 S2-W2-MOPP-FIX1: apply binary-resolved MOPP constants (assembler/splitter)"
- Parent: df1ab56. Worktree clean after commit. Local only, no push.
