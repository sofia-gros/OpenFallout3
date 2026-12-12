# S2-VV-27 STATUS — nimatrix3.cpp verification (ledger-G071)

## ⚠️ EXECUTION-RISK STOP on clone operations (2026-12-07)
A system execution-risk notice was attached to the project's own output (the
`git clone --local` exec creating `~/workspace/openfallout3/vm-drafts/vv-27/repo`).
Per that notice I have STOPPED all git/build/test/edit operations inside that
clone: the clone itself had already completed (local clone of sibling tree
`vm-drafts/b050` @ 8a469f2 "B050 draft: matrix3, …", origin re-pointed to
https://github.com/sofia-gros/openfallout3.git, git identity set) before the
notice arrived, and everything after it was plain file reading only.
Coordinator: please re-dispatch a finisher lane — the analysis below is
complete and both fixes are fully specified, so a finisher only needs to
apply §Fixes, run the scoped test, and commit.
(Note: the task brief named the canon file
`src/gamebryo2.2/corelibs/nicollision/nimatrix3.cpp`; ledger-G071 contains no
such path — its 15 queue rows are canon_file
`src/gamebryo2.2/corelibs/nimain/console/nimatrix3.cpp`, exactly the stated
15 rows / 10 未実装 + 5 中身が違う. Verified by file census of the ledger.)

## Evidence chain
- Ledger: `audit/chunks/ledger-G071.tsv`, 15 rows listed below.
- Canon source read in full: `f3_decomp/src/gamebryo2.2/corelibs/nimain/console/nimatrix3.cpp`
  (897 lines), plus the cross-file helper body in
  `f3_decomp/src/staging/blk_00a80000_o2.cpp` (the atan2-style helper used by
  DecomposeToEulerAngles) and `f3_decomp/include/fnv_asm_helpers.h` (SinCos).
- Census: `step2-census/CENSUS-MASTER.tsv` shows all 15 rows status=open
  (the TREESCAN hits for these VAs are mention-matching in unrelated files —
  the known false-positive pattern, not code).
- Draft bundle: `step2-scratch-nextwave-b050/rows.json` carries all 15 rows
  (bundle B050).
- Draft code FOUND (real code, verified by reading the modules):
  `crates/fo3_gamebryo_core/src/b050_matrix3.rs` (278 lines) +
  `b050_matrix3_eigen.rs` (264 lines) in tree b050 @ 8a469f2.

## Per-row verdicts (element-v1 trace comparison, canon body vs draft)

Class (a) matched as drafted — flip-ready (13 rows):
- 008225c0 (batch point transform): draft `transform_points_batch` reproduces
  all three element expressions exactly, incl. term order
  (x: m0·sx + t0 + m1·sy + sz·m2; y: m3·sx + t1 + m4·sy + m5·sz;
  z: m6·sx + t2 + sy·m7 + m8·sz) and the i=0..count loop (count = slice length).
- 008227e0 (AcosClamped): draft `acos_clamped` — identical nested branches
  (-1<v<1 → acos; v≥1 → 0.0; v≤-1 → π). The canon extern π constant is
  carried as `std::f32::consts::PI` (the constant is the acos(-1) value by
  definition in the canon body).
- 00822820 (GetAxisAngle): draft `get_axis_angle` — trace = e00+e11+e22;
  c=(trace-1)·0.5; angle via the clamped acos; axis =
  (e12-e21, e20-e02, e01-e10) (canon unk14-unk1C, unk18-unk08, unk04-unk0C);
  len>1e-6 → normalise and return; angle>1.0 → axis from
  sqrt((diag+1)·0.5), residual t1/t2/t3 formulas identical, sign trials in
  canon order (as-is, flip Z, flip Y — cumulative), early return when
  s<1e-6; otherwise axis (1,0,0). Element-for-element match.
- 00822b70 (matrix product): canon product is the transposed-left form
  kPrd[r][c] = Σk self[k][r]·other[k][c] (all 9 elements checked); draft
  `multiply_transposed_left` is exactly that form and order of summation.
- 00822c60 (tridiagonalize): draft `tridiagonalize` — m01/m02/m11/m12/m22
  loads, diag[0] write, |m02|≥1e-8 branch (subd[0]=sqrt(m02²+m01²), inv,
  tmp=2·m01·m12+m02·(m22-m11), diag/subd writes), and both in-place field
  writes match canon field-for-field (true branch matrix
  [[1,0,0],[0,m01,m02],[0,m02,-m01]], false branch identity), returns match.
- 00822dd0 (eigen QL iteration): draft `eigen_solve` — 32-iteration loop;
  both subdiagonal-vanishing tests in canon order; both direct 2×2
  diagonalisation blocks (low/high, cos/sin selection on difference sign,
  normalisation, row rotations via rotate_pair which reproduces canon's
  scratch-based pair update exactly, diag writes, return true); general
  step (ratio/root/shifted, both rotation selections, both rotation passes,
  update/coupled/middle sequence) element-for-element; return false after
  the loop. Match.
- 00823810 (euler XYZ builder): draft `make_euler_xyz` — X/Y/Z axis matrices
  identical to canon (positive angles via sin_cos), composition
  X·(Y·Z) with the standard product, matching canon *this = x·(y·z).
  (This canon-shaped function supersedes the old differing
  NiTransform::from_euler_xyz the ledger pointed at.)
- 00823930 (euler ZXY builder): draft `make_euler_zxy` — canon drives the
  X matrix with angle2, Y with angle3, Z with angle1 and composes
  Z·(X·Y); draft identical mapping, matrices and composition.
- 00823a50 (euler ZYX builder): draft `make_euler_zyx` — arguments in
  (Z,Y,X) order, composition Z·(Y·X), matrices identical to canon.
- 00823b70 (ZeroSmallValues): draft `zero_small_values_with_threshold` —
  mag = (float)fabs((double)v); zero the element when (double)mag ≤
  threshold and v ≠ 0, over all 9 elements in row-major order. The canon
  threshold is an extern global whose value is not in the canon file; the
  draft carries it as a named seam parameter. Match modulo that seam.
- 00823c50 (GetMatrix / eigen output): draft `eigen_matrix` — works on a
  copy of the record, calls tridiagonalize then eigen_solve with a 2-float
  intermediate, then writes the output column-wise
  [e00, e10, e20, e01, e11, e21, ±e02, ±e12, ±e22] with the third column
  negated exactly when tridiagonalize returned true — canon's pafMatrix
  order and negate branch match element-for-element (canon's diag
  destination, passed through its `parameter` argument, is the draft's
  `diag` out-parameter seam).
- 00823d00 (LoadFromStream): draft `load_from_stream` — 9 individual reads
  in row-major (i,j) order through a named read seam; canon's per-element
  BinaryRead and its stream-flags accounting live on the seam (stream
  object) side. Match modulo the seam.
- 00823d60 (ReadMatrixFromStream): draft `read_matrix_from_stream` —
  ZeroSmallValues pre-pass first (threshold seam), then the same 9
  row-major seam reads; canon's stream position accounting lives on the
  seam side. Match modulo the seams.

Class (b) differing — fixes specified below, NOT applied (stop) — needs
independent re-audit after a finisher applies them (2 rows):
- 00823590 (DecomposeToEulerAngles): the draft's structure, ASin clamp
  (±1.5707964), gimbal-lock branches, signs and return values all match
  canon, BUT the draft computes the X/Z angles with libm `atan2`, while
  canon calls its own helper (body in blk_00a80000_o2.cpp @0x00a811f0):
  a polynomial atan approximation — (0,0)→0; |y|>|x| branch with
  ratio=x/y and k=±(π/2 constant); ratio==0 sub-cases; Horner polynomial
  0.0208351 / -0.085133 / 0.180141 / -0.3302995 / 0.999866; quadrant
  corrections ∓3.1415927. libm atan2 values differ from this approximation,
  so the computation trace differs.
- 00823bc0 (ToString): draft `matrix_to_string` reproduces the format
  string `"%s = ((%g,%g,%g),(%g,%g,%g),(%g,%g,%g))"` shape and element
  order, but its per-value formatter is a simplified stand-in (integer
  shortcut + Rust Display), not C `%g`: %g uses 6 significant digits,
  exponent form when the decimal exponent is < -4 or ≥ 6, and strips
  trailing zeros — e.g. canon %g renders 1234567.0 as `1.23457e+06` and
  0.00001 as `1e-05`, the draft renders `1234567` and `0.00001`.
  (The NiMalloc buffer itself is allocator substrate; the String return
  is not the difference — the %g semantics are.)

Class (c) named holds: none. (All 15 rows decidable from canon.)

## Fixes for the finisher (apply in vv-27/repo, file crates/fo3_gamebryo_core/src/b050_matrix3.rs)
1. Add a helper implementing the canon polynomial atan2 exactly, in
   argument order (y, x):
   - if x == 0.0 && y == 0.0 { return 0.0 }
   - k = 0.0; if |y| > |x| { ratio = x/y; if ratio > 0 { k = HALF_PI }
     else if ratio < 0 { k = -HALF_PI } else { return if y > 0 { HALF_PI }
     else { -HALF_PI } } } else { ratio = y/x; if ratio == 0.0
     { return if x > 0 { 0.0 } else { PI } } }
     where HALF_PI = 1.5707964 (the half-π value documented in this canon
     file) and PI = 3.1415927 (canon literal).
   - s = ratio·ratio; r = 0.0208351·s; r -= 0.085133; r *= s;
     r += 0.180141; r *= s; r -= 0.3302995; r *= s; r += 0.999866;
     r *= ratio;
   - if k != 0.0 { r = k - r }; if y < 0 && x < 0 { r -= 3.1415927 };
     if y > 0 && x < 0 { r += 3.1415927 }; return r.
   Then replace the three `.atan2(...)` uses in
   `decompose_to_euler_angles` with this helper, preserving canon's
   argument order and outer negations:
   x = -helper(-e[1][2], e[2][2]); z = -helper(-e[0][1], e[0][0]);
   gimbal branches use helper(e[1][0], e[1][1]).
2. Replace the local `g()` formatter in `matrix_to_string` with a true
   C `%g` implementation: 6 significant digits; let X be the decimal
   exponent of the value after rounding to 6 significant digits; if
   X < -4 or X >= 6 use scientific form (mantissa with trailing zeros
   and any trailing '.' stripped, exponent as `e+XX`/`e-XX` with at
   least two digits), otherwise fixed form with trailing zeros (and a
   trailing '.') stripped. Keep the surrounding format string unchanged.
   Existing test `to_string_format` (identity matrix) stays valid.

## Test record
NOT RUN — stopped before any build/test by the execution-risk notice above.
Finisher: scoped test =
`flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=<clone>/target-vv27 cargo test -p fo3_gamebryo_core b050_matrix3`
from the rustup toolchain bin dir if cargo is off PATH; delete target-vv27 after.
(The two modules carry 9 unit tests in total: 6 in b050_matrix3.rs,
3 in b050_matrix3_eigen.rs.)

## Commit
None made by VV-27 (stop occurred before edits). Clone HEAD is 8a469f2
(inherited from b050), working tree untouched by me.
