# S2-VV-27F STATUS — nimatrix3.cpp verification finisher (ledger-G071)

Finisher lane succeeding VV-27 (trace audit complete in S2-VV-27-STATUS.md;
stopped before fixes/tests/commit by an execution-risk notice on the
project's own output). Owner pre-authorization (2026-12-07 14:57 JST) covers
git/edit/build/test inside this project's own clones; proceeding per the
standing 2026-11-26 rule.

## Clone state (verified 2026-12-07 16:34 JST)
- `~/workspace/openfallout3/vm-drafts/vv-27/repo` @ 8a469f2, working tree
  clean, origin = https://github.com/sofia-gros/openfallout3.git. Usable
  as-is; no re-creation needed. Never pushed.

## Canon re-verification by VV-27F (not copied on faith)
- Canon file: `f3_decomp/src/gamebryo2.2/corelibs/nimain/console/nimatrix3.cpp`.
  - Half-π constant in-file: line 561 `static float DAT_011a9444 = 1.5707964f;`
    (the ASin clamp / gimbal threshold) — confirms the 1.5707964 value.
  - DecomposeToEulerAngles body (lines 586–616): Y = -ASin(e[0][2]);
    normal branch X = -atanhelper(-e[1][2], e[2][2]),
    Z = -atanhelper(-e[0][1], e[0][0]), return true; low gimbal branch
    X = helper(e[1][0], e[1][1]) - 0, Z = 0, return false; high gimbal
    branch X = 0 - helper(e[1][0], e[1][1]), Z = 0, return false.
  - ToString body (lines 715–721): `_NiSprintf(result, size,
    "%s = ((%g,%g,%g),(%g,%g,%g),(%g,%g,%g))", name, m00..m22 row-major)`
    into a NiMalloc buffer of strlen(name)+128 — C `%g` semantics confirmed
    as the differing element (buffer allocation is allocator substrate).
- Cross-file atan helper body: `f3_decomp/src/staging/blk_00a80000_o2.cpp`
  lines 972–1012, read in full by VV-27F. Re-derived trace:
  - (x==0 && y==0) → 0.
  - |y|>|x|: ratio = x/y; ratio>0 → k = +HALFPI_EXTERN; ratio<0 → k =
    -HALFPI_EXTERN; ratio==0 → return (y>0 ? +HALFPI_EXTERN : -HALFPI_EXTERN).
  - else: ratio = y/x; ratio==0 → return (x>0 ? 0 : 3.1415927).
  - s = ratio²; Horner: r = 0.0208351·s; r -= 0.085133; r *= s;
    r += 0.180141; r *= s; r -= 0.3302995; r *= s; r += 0.999866; r *= ratio.
  - k≠0 → r = k - r; (y<0 && x<0) → r -= 3.1415927;
    (y>0 && x<0) → r += 3.1415927; return r.
  - All coefficients and quadrant rules match VV-27's spec exactly.
  - Seam note: the helper's half-π is an extern float (DAT_011ab3f8) whose
    value is not present in the canon sources read; the fix uses
    1.5707964, the half-π value documented in the canon nimatrix3.cpp
    itself (DAT_011a9444). Flagged here as the one assumed constant.

## Fixes applied (in clone, file crates/fo3_gamebryo_core/src/b050_matrix3.rs)
1. 00823590 DecomposeToEulerAngles: added private helper
   `polynomial_atan2(y, x)` implementing the canon polynomial atan exactly
   as re-derived above ((0,0)→0; |y|>|x| branch with ratio=x/y and
   k=±1.5707964; ratio==0 early returns; Horner 0.0208351 / -0.085133 /
   0.180141 / -0.3302995 / 0.999866; k−r correction; ∓3.1415927 quadrant
   corrections), and replaced all four libm `.atan2(...)` uses in
   `decompose_to_euler_angles` with it, preserving canon's argument order
   and outer negations (X = -helper(-e[1][2], e[2][2]);
   Z = -helper(-e[0][1], e[0][0]); gimbal branches helper(e[1][0], e[1][1])).
   One assumed constant: the helper's half-π extern value (see seam note
   above) taken as 1.5707964.
2. 00823bc0 ToString: replaced the simplified stand-in formatter with
   `format_g`, a true C `%g`: value promoted f32→f64 (as in C varargs),
   rounded to 6 significant digits; decimal exponent X of the rounded
   value decides form — X < -4 or X >= 6 → scientific (trailing zeros and
   '.' stripped, exponent `e±XX` with at least two digits), otherwise
   fixed with precision 5−X and trailing zeros/'.' stripped. Surrounding
   format string unchanged. Verified against canon examples:
   1234567.0 → `1.23457e+06`, 0.00001 → `1e-05`, 0.0001 → `0.0001`.
   Added 2 unit tests: `to_string_percent_g_examples`,
   `polynomial_atan2_special_cases`. No decompiler identifiers in port
   code/comments (checked: helper named polynomial_atan2, no FUN_/DAT_).

## Test record (scoped, run by VV-27F 2026-12-07)
Command (exactly as VV-27 specified; cargo from the rustup toolchain bin
dir since cargo is off PATH):
`flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2
CARGO_TARGET_DIR=<clone>/target-vv27 cargo test -p fo3_gamebryo_core b050_matrix3`
Result: **11 passed; 0 failed; 0 ignored; 1013 filtered out** — all 9
pre-existing tests (6 in b050_matrix3.rs, 3 in b050_matrix3_eigen.rs) plus
the 2 new tests. (13 pre-existing lib-test warnings, unrelated fn_addr_eq
lints in other modules.) target-vv27 deleted after the run.

## Commit
- Local commit **b50bcff** "VV-27F: nimatrix3 fixes (G071)" on top of
  8a469f2 (1 file changed, 109 insertions, 10 deletions). Working tree
  clean. **Never pushed.**

## Verdicts for the ledger (G071, 15 rows)
- (a) **13 rows flip-ready** — VV-27's element-level trace audit (matched
  as drafted) + the test leg now supplied by this run (11/11 green):
  008225c0, 008227e0, 00822820, 00822b70, 00822c60, 00822dd0, 00823810,
  00823930, 00823a50, 00823b70, 00823c50, 00823d00, 00823d60.
  (Flip itself is the coordinator's/integrator's step; the UNPROVEN gate
  conditions — independent RA record (VV-27), scoped tests green (here),
  auditor ≠ implementer — are met for these 13.)
- (b) **2 rows fixed by VV-27F — NOT flip-ready**: 00823590 and 00823bc0.
  Fixes are in commit b50bcff and their unit tests pass, but per the gate
  they require a **separate independent re-audit** before any flip.
- (c) Holds: none.
