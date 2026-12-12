# S2-VV-25 STATUS — hkmatrix4.cpp verification

## ⚠️ EXECUTION-RISK STOP (2026-12-07)
A system execution-risk notice was attached to the project's own output (the
`git clone --local` / remote-setup exec for my fresh clone
`~/workspace/openfallout3/vm-drafts/vv-25/repo`). Per lane instructions I have
STOPPED all further work in that clone: no further git/build/test/edit actions
were taken after the notice. The clone command itself had already completed
(clone of sibling tree b052 @ aeba64f, origin re-pointed, git identity set)
before the notice arrived. Coordinator: please re-dispatch a finisher lane —
the analysis below is complete and the fixes are fully specified, so a
finisher only needs to apply §Fixes, run the scoped test, and commit.

## Evidence chain
- Ledger: `audit/chunks/ledger-G091.tsv`, exactly 16 queue rows with
  canon_file `src/havok/common/base/math/matrix/hkmatrix4.cpp` (VAs listed below).
- Canon source read in full: `f3_decomp/src/havok/common/base/math/matrix/hkmatrix4.cpp` (555 lines).
- Census: `step2-scratch-nextwave-b052/rows.json` lists all 16 rows.
- Draft code FOUND (real code, not a status claim): sibling tree
  `vm-drafts/b052` @ aeba64f "B052 draft: … matrix4 (80 rows)":
  `crates/fo3_physics/src/b052_matrix4.rs` + `b052_matrix4_tests.rs`.
  (wv-m46 does NOT carry these drafts — searched, no hits.)

## Per-row verdicts (element-v1 trace comparison, canon body vs draft)

Class (a) matched as drafted — flip-ready (11 rows):
- 00454410 (00de9130): canon single CALL dst->FUN_00cb20b0(this). Draft
  `convert_to` makes exactly one seam call passing &matrix.data. Trace matches
  modulo the named seam (callee lives in another canon file).
- 00de8910: canon unk00=s; u=(unsigned)(int)s; unk04=(float)(int)(u/10u).
  Draft `scalar_pair`: u=(s as i32) as u32; returns (s, ((u/10) as i32) as f32).
  Element-for-element match (incl. unsigned division, truncation order).
- 00de8c50: canon copies apRows[0..3]→row00..row30 in order, then CALL
  FUN_00de8910(value) on row00's first pair. Draft `copy_rows_and_apply`:
  *out=*rows, then apply_scalar_pair on out[0][0..1]. Match.
- 00de8c90 (MatR::Add): canon m_row0..3 += other->m_row0..3 in order, RET other.
  Draft `add_assign` flat loop i=0..16 +=, returns *other. Match (row-major
  flat order ≡ row order; Row operator+= is elementwise add).
- 00de8ea0: canon column=(data[3],data[7],data[11],data[15]); ref=(C1,C1,C1,C2);
  abs diff via sign-mask; cmp <= C1 per element; RET (movemask & 7)==7.
  Draft `fourth_column_near` identical trace; C1/C2 are extern canon constants
  (DAT_01011d78 / DAT_01012068, values not present in the canon file) carried
  as named seam parameters first_const/second_const. Match as drafted.
- 00de8f10: canon writes data[11]=0, data[7]=0, data[3]=0, data[15]=1 in that
  order. Draft `clear_fourth_column` same order/values. Match.
- 00de8f30 (TransposeTo): 16 assignments in canon order. Draft `transpose_to`
  identical sequence. Match.
- 00de8fa0: transposed load, 16 assignments. Draft `transpose_from` identical
  value sequence. Match.
- 00de9010 (CopyTo): sequential copy of 16. Draft `copy_to` array copy. Match.
- 00de9080 (CopyFromFloats): sequential copy of 16. Draft `copy_from_floats`. Match.
- 00de90f0: canon copies rows[0..3]=source[0..3], then volatile writes
  [3]=0,[7]=0,[11]=0,[15]=1 in that order. Draft `copy_rows_and_clear`:
  row-major copy then writes in the same order. Match (volatile qualifier is
  an optimisation barrier, not a computation-trace element).
- 00de9270: canon copies src rows r0..r3 into local matTmp in order, CALL
  row0->FUN_00de8910(DAT_0104da4c), then CALL this->FUN_00de8da0(dst, &matTmp).
  Draft `scaled_copy_to_dst`: tmp=*src, apply_scalar_pair(tmp[0..1], constant
  seam for DAT_0104da4c), one seam call dst(&tmp.data). Match modulo seams.

Class (b) differing — fixes specified below, NOT yet applied (stop) — needs
independent re-audit after a finisher applies them (4 rows):
- 00de8ce0 (MatrixSubtract): canon subtracts columns 0..3 in order and
  RET rhs. Draft `subtract_assign` subtracts flat 0..16 (equivalent values)
  but returns () — the RET element is missing.
- 00de8d30: canon per row m_00,m_10,m_20,m_30 (in order): reload v=*apVector,
  m_X = mul(shuffle(v,v,0), m_X); RET apVector. Draft `scale_rows_by_first`
  reloads vector[0] per row and multiplies each row by it (values match) but
  returns () — RET element missing.
- 00de8da0 (Matrix4V multiply): TWO trace differences.
  (1) Canon Dot4 summation order: product p; halves=add(shuffle(p,0x4e),p);
  sum=add(shuffle(halves,0xb1),halves) ⇒ result = (p0+p2)+(p1+p3).
  Draft `dot4` computes ((p0+p1)+p2)+p3 — different association/rounding.
  (2) Canon first CALLs columns.SwapFields (an in-file 4x4 transpose built
  from unpacklo/unpackhi/movelh/movehl — verified elementwise to be exactly
  the transpose: output vectors = columns 0,1,2,3 of left in order). Draft
  `multiply_with_swapped_columns`/`multiply_assign` take the swapped matrix
  as a pre-swapped seam input and never perform the swap.
- 00de8e50: canon t.FUN_00de8da0(*this,b); *this=t. Draft `multiply_assign`
  mirrors the temp-then-assign shape but inherits both 00de8da0 differences
  above (extra swapped_left parameter instead of *this as left operand).

Class (c) named holds: none. (All 16 rows decidable from the canon file.)

## Fixes for the finisher (apply in vv-25/repo, file crates/fo3_physics/src/b052_matrix4.rs)
1. `dot4`: change body to `(a[0]*b[0] + a[2]*b[2]) + (a[1]*b[1] + a[3]*b[3])`.
2. `subtract_assign`: return `*other` (type Matrix4), mirroring add_assign.
3. `scale_rows_by_first`: return the input vector reference (RET apVector).
4. Add a full multiply entry point that performs the transpose internally
   (reuse `transpose_to` on a snapshot of the left matrix, then the existing
   swapped-columns loop with the fixed dot4), and rewire `multiply_assign`
   to canon shape: snapshot *matrix as left, compute into a temp via the
   00de8da0 path, then matrix.data = temp. Keep
   `multiply_with_swapped_columns` for the existing tests.
   Existing tests in b052_matrix4_tests.rs remain valid under all four fixes
   (they ignore the new return values; dot4 test value is association-invariant).

## Test record
NOT RUN — stopped before any build/test by the execution-risk notice above.
Finisher: scoped test =
`flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<clone>/target-vv25 cargo test -p fo3_physics b052_matrix4`
from the rustup toolchain bin dir if cargo is off PATH; delete target-vv25 after.

## Commit
None made by VV-25 (stop occurred before edits). Clone HEAD is aeba64f
(inherited from b052), working tree untouched by me.
