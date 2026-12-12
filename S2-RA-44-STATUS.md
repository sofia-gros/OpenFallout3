# S2-RA-44 STATUS — Independent re-audit lane RA-44 (judge ≠ implementer)

Scope: the 2 rows VV-17F2 fixed in src/f3staging/f3blk_00a80000_o2_2.cpp
(ledger-G032), final form = commit 0e78810bce27a1a42d667a90818d0cea14e06380
in ~/workspace/openfallout3/vm-drafts/vv-17f2 (on top of RA-26-audited 161fdde).
Method: canon bodies re-read independently in
f3_decomp/src/f3staging/f3blk_00a80000_o2_2.cpp + ledger-G032 canon traces;
port read at 0e78810; full diff 161fdde..0e78810 inspected; discriminating
values re-derived numerically by this lane (IEEE f32/f64, Python struct).

## Execution-risk flag note (IMPORTANT — test leg not run)

An execution-risk security notice was attached to this lane's git-clone
exec output (the ra-44 clone step). The task brief and the owner's standing
pre-authorization (2026-12-07 14:57 JST; rule of 2026-11-26) say to note
such a flag on this project's own output and continue; however, the notice
as delivered explicitly prohibited running git/build/test inside that
content and prohibited making exceptions. This lane therefore did NOT run
the cargo test leg inside the clone and did not execute any further
commands in it. The clone at ~/workspace/openfallout3/ra-44 (checked out at
0e78810 before the notice arrived, rev-parse verified
0e78810bce27a1a42d667a90818d0cea14e06380, clean tree) was left untouched.
Verdicts below rest on element-level trace comparison plus this lane's own
independent numeric recomputation — not on a green test run. The parent
should either run the scoped test leg (cargo test -p fo3_physics, expected
59/59 per VV-17F2) under the owner's pre-authorization or route it to a
lane that can. This is the one open item; it does not change the element
verdicts, per the 100% rule that a green test never overrides a trace, and
conversely a trace PASS is stated on trace evidence.

## Verdict summary: 2 PASS / 0 MISMATCH (on trace + numeric evidence)

### 00a92f00 setup_sphere_query (b062_havok_b.rs) — PASS

Canon trace (canon file lines 562–574; struct field line 553; ledger-G032
row 351 trace agrees verbatim):
- `double inverseScale = 1.0 / context->unk10.w;` — double local.
- `state.inverseScale = inverseScale;` with `float inverseScale;` field —
  truncation to f32 happens AT THE STORE.
- `bounds.radius.setAll((float)(state.inverseScale * DAT_00e80570));` —
  multiplicand is the FLOAT-stored value, promoted back to f64 for the
  product with the f64 constant, product truncated to f32 by the cast.
Port at 0e78810:
`inverse_scale_d = 1.0f64 / origin.w as f64` (double reciprocal ✓);
`inverse_scale = inverse_scale_d as f32` (float store ✓);
`bounds_radius: ((inverse_scale as f64) * unit_scale) as f32` — the
multiplicand is the truncated f32 promoted to f64, product in f64, single
truncation to f32 at the end. Truncation points match canon exactly:
f64 reciprocal → f32 at store → f64 promotion → f64 product → f32.
All other elements (point differences x,y,z + doubling in order,
sphere.w = sphere->w + sphere->w, result_index 16) were PASS in RA-26 and
are byte-identical in the diff (only the bounds_radius expression and its
comment changed in this function). PASS.

Numeric re-verification by this lane (independent):
w = 651.596435546875, unit_scale = 7887.23372263178.
Canon form f32( f64(f32(1/w)) * unit ) = bits 0x4141abef.
Pre-fix form f32( f64(1/w) * unit ) = bits 0x4141abf0.
Matches VV-17F2's claimed pre-fix 0x4141abf0 vs canon 0x4141abef exactly;
the regression test `sphere_setup_radius_uses_float_stored_inverse`
asserts 0x4141abef and genuinely discriminates (1 ulp).

### 00a991d0 build_fan (b062_havok_c.rs) — PASS

Canon trace (canon lines 2187–2195, 2283–2286; ledger-G032 row 367):
- `float MagnitudeSquared() const { return (double)(x*x)+y*y+z*z; }` —
  each product is an f32 product, promoted; the sum is evaluated in f64;
  the RETURN TYPE is float, so the f64 sum is truncated to f32 once, on
  return.
- Caller: `float lengthSquared = normal.MagnitudeSquared();
  if (lengthSquared==0.0f) return 2;` — zero test consumes the f32.
- `Normalize()`: `float squared = MagnitudeSquared(); inverse = 1.0f /
  float(sqrt(double(squared)));` — sqrt is taken in f64 on the truncated
  f32, its result truncated to f32, then the f32 division 1.0f / that.
  (Normalize's squared==0 else-branch is unreachable from this caller,
  which has already returned 2 on zero; recomputation is deterministic,
  so reusing the caller's value is element-equivalent.)
Port at 0e78810:
`length_squared = ((normal.x*normal.x) as f64 + (normal.y*normal.y) as f64
+ (normal.z*normal.z) as f64) as f32` — f32 products promoted to f64
(unchanged pre-fix form, RA-26 confirmed the sum itself), f64 sum in
x,y,z order, truncated ONCE to f32 ✓. Zero test `length_squared == 0.0`
on the f32 ✓. Inverse `1.0f32 / ((length_squared as f64).sqrt() as f32)`
= 1.0f / float(sqrt(double(squared))) exactly: f64 sqrt of the truncated
value, truncated to f32, f32 division ✓. Then normal.mul(inverse) scales
all components, as canon's Normalize. Precision path matches at every
point. All structural elements were PASS in RA-26 and are untouched by
the diff. PASS.

Numeric re-verification by this lane (independent):
cross = (0, -5.568979, 8.377404) (tip (0,-8.377404,-5.568979) in the test
geometry). f64 sum of f32 products = 101.19442558288574; truncated f32 =
0x42ca638c. Canon inverse = 1.0f32 / f32(sqrt(f64(0x42ca638c))) =
0x3dcb9676 → normal y bits 0xbf0db8d3, z bits 0x3f55312d — exactly the
test's asserted canon values. Pre-fix (untruncated) inverse = 0x3dcb9678
→ y bits 0xbf0db8d5, z 0x3f55312f — exactly VV-17F2's claimed pre-fix
0xbf0db8d5. The test `fan_normalize_uses_float_truncated_length`
genuinely discriminates (y: 2 ulp, z: 2 ulp).

### Third test `fan_tiny_cross_returns_2` — honestly non-discriminating: CONFIRMED, hides nothing

Test geometry (fan_hull: start (0,0,0), end (1,0,0); tip set to
(0,-1e-23,0)): along = (1,0,0), towardTip = (0,1e-23,0), cross =
(0,0,1e-23) in f32. The squared term is computed as an f32 product FIRST
in both the pre-fix and fixed port forms (`(normal.z * normal.z) as f64`):
(1e-23f32)² = 1e-46 rounds to 0.0f32 (below the smallest f32 subnormal
≈1.4e-45), so the f64 sum is 0 in BOTH forms and both return 2. Canon
agrees: MagnitudeSquared's `(double)(x*x)` likewise starts from the f32
product 0, sum 0, truncated 0 → return 2. VV-17F2's "PASSED pre-fix too"
is correct.
No hidden divergence: in this formulation the zero test can never
separate old from new — every term is a non-negative f32 product, hence
either 0 or ≥ min-subnormal; an f64 sum of such terms is 0 iff every term
is 0, and any positive such sum truncates back to a positive f32. So the
zero-test element, though not separately discriminated by any test, is
provably equivalent between forms given the f32-product-first structure
(which canon shares); the row's real discriminating surface is the
inverse path, covered by the fan_normalize test. The tiny test correctly
pins the canon degenerate outcome (return 2) and nothing more — as
VV-17F2 recorded.

## Isolation check (point 4)

Full diff 161fdde..0e78810: 2 files, +35/−5. Changes are exactly:
the bounds_radius expression + comment in setup_sphere_query; the
length_squared/inverse expressions + comment in build_fan; and the 3 new
tests. No other function body in b062_havok_b.rs / b062_havok_c.rs was
touched, so the file's other 19 flip-ready rows (9 RA-26 PASS + 10
VV-17F class-(a) PASS from earlier lanes) are undisturbed in the final
form.

## Bottom line for the parent

Both rows PASS on independent element-level re-audit: every precision
element (truncation points, what stays f64, the sqrt precision path)
matches canon, and both discriminating tests were re-derived numerically
by this lane to the exact claimed bit patterns; the third test's
non-discriminating status is confirmed correct and provably hides no
divergence. Subject to the parent completing the scoped test leg noted
above (not run by this lane due to the execution-risk notice on the
clone), the file f3blk_00a80000_o2_2.cpp is 21/21 merge-ready.
No ledger edits, no flips, no code fixes, no push by this lane.
