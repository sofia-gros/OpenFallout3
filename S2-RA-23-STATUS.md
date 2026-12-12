# S2-RA-23 STATUS — independent re-audit of VV-27F fixes (ledger-G071, nimatrix3.cpp)

Lane: RA-23 (independent re-auditor; did NOT implement the fixes).
Final form judged: commit **b50bcff** in `vm-drafts/vv-27/repo`,
file `crates/fo3_gamebryo_core/src/b050_matrix3.rs` (`polynomial_atan2`,
`format_g`/`matrix_to_string`, `decompose_to_euler_angles`).
Canon read by RA-23 directly:
- `f3_decomp/src/gamebryo2.2/corelibs/nimain/console/nimatrix3.cpp`
  (ASin + DecomposeToEulerAngles lines 561–616; ToString lines 715–721)
- `f3_decomp/src/staging/blk_00a80000_o2.cpp` lines 967–1012 (atan helper @0x00a811f0)
- `f3_decomp/build/units.json` (symbol search for the half-π extern, see §3)

Execution-risk note: an execution-risk notice was attached to this project's
own grep output during this audit. Per the owner's explicit pre-authorization
(2026-12-07 14:57 JST) and the standing 2026-11-26 rule, the flag is recorded
here and work continued; nothing was parked.

## 1. Row 00823590 — DecomposeToEulerAngles / polynomial atan — **PASS** (with §3 named uncertainty)

### Canon element-v1 trace (helper FUN_00a811f0(y, x), blk_00a80000_o2.cpp:972–1012)
1. Condition/order: `x == 0.0f && y == 0.0f` → return `0.0f` (first, before any division).
2. `k = 0.0f`. Condition: `(float)fabs(y) > (float)fabs(x)`:
   - true: `fRatio = x / y`; `fRatio > 0` → `k = +DAT_011ab3f8`; else
     `fRatio < 0` → `k = -DAT_011ab3f8`; else (ratio == 0) → early return
     `y > 0 ? +DAT_011ab3f8 : -DAT_011ab3f8`.
   - false: `fRatio = y / x`; `fRatio == 0.0f` → early return
     `x > 0 ? 0.0f : kPi` where `kPi = 3.1415927f` (file-local const, line 968).
3. Computation order: `s = fRatio*fRatio`; `r = 0.0208351f*s`; `r -= 0.085133f`;
   `r *= s`; `r += 0.180141f`; `r *= s`; `r -= 0.3302995f`; `r *= s`;
   `r += 0.999866f`; `r *= fRatio` (Horner, exactly this order).
4. Corrections, in order: `k != 0.0f` → `r = k - r`;
   `y < 0 && x < 0` → `r -= 3.1415927f`; `y > 0 && x < 0` → `r += 3.1415927f`;
   return `r`.
Caller (nimatrix3.cpp:586–616): `rfYAngle = -ASin(e[0][2])` (ASin clamps to
±DAT_011a9444 = ±1.5707964f); `rfYAngle < 1.5707964` and `> -1.5707964` →
`rfXAngle = -helper(-e[1][2], e[2][2])`, `rfZAngle = -helper(-e[0][1], e[0][0])`,
return true; low gimbal → `fRmY = helper(e[1][0], e[1][1])`, `rfZAngle = 0`,
`rfXAngle = fRmY - rfZAngle`, return false; high gimbal → `rfZAngle = 0`,
`rfXAngle = rfZAngle - fRpY`, return false.

### Port trace (b050_matrix3.rs, b50bcff)
- `polynomial_atan2(y, x)`: (0,0)→0 first; `y.abs() > x.abs()` branch with
  `ratio = x/y`, `k = ±HALF_PI` on ratio sign, ratio==0 early return
  `y > 0 ? +HALF_PI : -HALF_PI`; else branch `ratio = y/x`, ratio==0 early
  return `x > 0 ? 0.0 : PI(3.1415927)`; Horner sequence coefficient-for-
  coefficient and operation-for-operation identical (0.0208351 / -0.085133 /
  0.180141 / -0.3302995 / 0.999866); `k != 0` → `r = k - r`; then
  `(y<0 && x<0) → r -= 3.1415927`, `(y>0 && x<0) → r += 3.1415927`, in canon order.
  f32 arithmetic throughout (canon is float; the `(float)fabs(double)` in canon
  yields the same f32 comparison as Rust `abs()` on f32).
- `decompose_to_euler_angles`: `y_angle = -asin_clamped_half_pi(e[0][2])`
  (clamp ±1.5707964, matching ASin/DAT_011a9444); branch conditions
  `y_angle < 1.5707964`, then `> -1.5707964`; normal branch
  `x = -polynomial_atan2(-e[1][2], e[2][2])`,
  `z = -polynomial_atan2(-e[0][1], e[0][0])`, return true-flag;
  low gimbal `x = helper(e[1][0], e[1][1]) - 0.0`, z = 0, false;
  high gimbal `x = 0.0 - helper(e[1][0], e[1][1])`, z = 0, false.
  All four call sites: canon argument order and outer negations preserved.
  No libm `atan2` remains in this function.

Element comparison: every condition, early return, constant, computation
step and call site matches 1:1. **No differing element**, except the half-π
extern value treated in §3.
Verdict: **PASS** — not silent on §3; the uncertainty is named there.

## 2. Row 00823bc0 — ToString / C %g — **PASS**

### Canon element-v1 trace (nimatrix3.cpp:715–721)
`size = strlen(name) + 128`; NiMalloc buffer (allocator substrate, not a
computation difference); `_NiSprintf(result, size,
"%s = ((%g,%g,%g),(%g,%g,%g),(%g,%g,%g))", name, m00,m01,m02,m10,m11,m12,
m20,m21,m22)` — row-major order. C `%g` (default precision 6 significant
digits, value promoted to double in varargs): exponent form iff decimal
exponent X of the 6-sig-digit-rounded value satisfies X < -4 or X >= 6,
trailing zeros (and a trailing '.') stripped in both forms, exponent
written `e+XX`/`e-XX` with at least two digits.

### Port trace (b050_matrix3.rs, b50bcff)
`matrix_to_string`: format string shape and row-major element order identical.
`format_g`: promotes f32→f64; obtains X from `{:.5e}` formatting (i.e. the
exponent after rounding to 6 significant digits — the same rounding point C
uses); X < -4 or X >= 6 → scientific, mantissa trailing zeros/'.' stripped,
exponent `e±` + at-least-two-digit magnitude; otherwise fixed with precision
`5 - X` and trailing zeros/'.' stripped; 0 → "0", -0.0 → "-0" (matches C %g).
Spot-verified against C semantics: 1234567.0 → `1.23457e+06`,
0.00001 → `1e-05`, 0.0001 → `0.0001` (X = -4, fixed), 100000 → `100000`
(X = 5, fixed), 999999 → `999999`, 0.5 → `0.5`, -2.25 → `-2.25` — all as in
the unit test `to_string_percent_g_examples`, which RA-23 re-ran green (§4).
(NaN/Inf spellings are outside the canon trace for matrix values and are not
counted as a differing element.)

Element comparison: format string, argument order, precision, form-selection
rule, stripping rule and exponent format all match. **No differing element.**
Verdict: **PASS**.

## 3. SPECIAL CHECK — the helper's half-π extern (DAT_011ab3f8)

Question: is 1.5707964 the value the canon binary uses for the helper's
extern half-π, or a named uncertainty?

Evidence found by RA-23:
1. **No initializer in canon sources.** The symbol appears in canon src only
   as `extern float DAT_011ab3f8;` (blk_00a80000_o2.cpp:967) plus its three
   uses (lines 983/985/987), and as an extern in the noeh variant file.
   A tree-wide search found no `DAT_011ab3f8 = <value>` definition anywhere.
2. **units.json does not encode its value.** units.json lists
   `"?DAT_011ab3f8@@3MA": "0x00f74618"` — a distinct *mutable float variable*
   symbol (mangled `@@3MA`) at that address, not a `__real@…` constant entry.
   It therefore gives an address only, no bit pattern. The half-π float
   constant that does exist as a `__real@` entry, `__real@3fc90fdb`
   (= 1.5707963705062866f) at 0x00dc076c, appears in many unrelated units and
   is **not** linked to DAT_011ab3f8 by anything in units.json.
3. **No contradicting evidence.** Nothing in canon suggests any value other
   than π/2: the symbol is used exactly as a half-π (k = ±value on the
   |y|>|x| branch; early return ±value when the ratio is 0 in that branch,
   i.e. the x→0 limit of atan2), and the same file family documents half-π
   as 1.5707964f — nimatrix3.cpp:561 `static float DAT_011a9444 = 1.5707964f`,
   the proven value for the ASin clamp / gimbal thresholds in the caller.
4. **Bit-level uniqueness.** As f32, 1.5707964, 1.57079637 and the full
   double π/2 all round to the identical bit pattern 0x3FC90FDB
   (1.5707963705062866) — verified computationally by RA-23. So even if the
   binary's source spelling differed, any half-π float constant lands on the
   same bits the fix uses.

Judgment: **named uncertainty, explicitly recorded — not a silent pass, and
not a MISMATCH.** The value is not directly proven from the binary data at
0x00f74618 (no canon initializer, units.json carries no value for this
symbol), so strictly it remains an assumption. But there is zero contradicting
evidence, the in-file documented half-π is exactly this value, and the f32
bit pattern is forced for any half-π float. On that basis row 00823590 is
judged PASS with this sub-point named here; if a future binary-data read of
0x00f74618 ever shows different bits, this PASS must be revoked for that
element.

## 4. Scoped test (run by RA-23, fresh local clone)

- Clone: `git clone --local` from `vm-drafts/vv-27/repo` into
  `vm-drafts/ra-23/repo`, checked out at b50bcff (detached HEAD, log verified).
- Command (VV-27F's command, toolchain bin on PATH):
  `flock -w 1800 ~/workspace/.cargo-build.lock env CARGO_BUILD_JOBS=2
  CARGO_TARGET_DIR=<ra-23 clone>/target-ra23 cargo test -p fo3_gamebryo_core b050_matrix3`
  (cargo from `/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin`)
- Result: **11 passed; 0 failed; 0 ignored; 1013 filtered out** — identical
  counts to VV-27F (8 tests in b050_matrix3.rs incl. the 2 new
  `polynomial_atan2_special_cases` and `to_string_percent_g_examples`,
  3 in b050_matrix3_eigen.rs). 13 pre-existing lib-test warnings (fn_addr_eq
  lints in other modules), unrelated.
- `target-ra23` deleted after the run (verified absent); RA-23 clone working
  tree clean. Nothing pushed; ledger not edited; no flip performed by RA-23.

## 5. Summary

- 00823590: **PASS** (half-π sub-point = named uncertainty per §3, no contradicting evidence)
- 00823bc0: **PASS**
- RA-23 scoped test: **11/11 green** at b50bcff.
- Combined with VV-27's audit + VV-27F's fixes/tests, all 15 rows of
  nimatrix3.cpp (ledger-G071) now have an independent re-audit record and a
  green scoped test: the file is merge-ready from RA-23's side (flip /
  integration remain the coordinator's step).
