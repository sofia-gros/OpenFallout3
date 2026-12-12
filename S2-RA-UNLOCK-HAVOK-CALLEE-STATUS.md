# S2-RA-UNLOCK-HAVOK-CALLEE — STATUS (independent re-audit)

Lane: S2-RA-UNLOCK-HAVOK-CALLEE (VM only, read-only audit; draft tree NOT modified).
Target: branch unlock-havok-callee @ 13636fe, clone ~/workspace/openfallout3/step2-scratch-unlock-havok-callee/work
Canon: f3_decomp staging bodies + audit/chunks/ledger-*.tsv + f3_decomp/include/fnv_asm_helpers.h.
Scoped suite re-run by THIS lane (flock, CARGO_BUILD_JOBS=2, lane's private target dir):
**52 passed / 0 failed** — lane's 52/0 reproduced exactly. (First attempt in a fresh
target dir hit the same transient "Disk quota exceeded (os error 122)" the lane
recorded; 44G free; retry in the lane target dir succeeded.)

## Verdict summary
- F1 (havok_unlock_aabb_util.rs): **FAIL (partial)** — init/sweep/convert structure
  proven element-by-element, but approx_transform_at carries 2 divergent
  sub-elements (D1, D2) and 1 unproven sub-element (D3, see adjudication b).
- F2 (havok_unlock_list_shape.rs): **PASS** — every element proven (canon-UB
  paths excluded per owner's UB rule, noted).
- Caller rows: G034:37 **PASS**, G034:20 **PASS**, G034:47 **FAIL**.
- **Flip-eligible rows: 2** — ledger-G034:37, ledger-G034:20. (≤3 as expected.)

## F1 element-by-element (canon: f3blk_00920000_od.cpp FUN_00931eb0 + _approxTransformAt;
## f3blk_00960000_o2_2.cpp sweepOffsetAabb + convertToUint32WithClip/convertAabbToUint32)
PROVEN:
- approx ratio: dt=(t−baseTime)*invDeltaTime ✓; translation interpolate over all
  4 lanes (w lane interpolates baseTime→invDeltaTime, as canon) ✓; centre-shift
  = rotatedDir(local centre) subtracted after translation set ✓ (order matches).
- init: end-inverse + start approx computed before banding ✓ (model evaluates
  approx before inverse in the struct literal vs canon inverse first — both are
  pure reads of the motion state, no observable order effect; immaterial).
  invDeltaTime==0 → num_transforms=0 ✓. Band ≤π/8: transforms[0]=start,
  w=1/(1−da²·0.5) ✓. Band ≤π/4: approx at baseTime+deltaTime·0.5,
  w=1/(1−da·da·0.25·0.5) ✓ (same left-assoc product order). Fan: parts=
  (da+π/8)/(π/8), partsInv=1/parts, p=1,3,5,…<parts, time=base+p·partsInv·dt,
  slot taken then num incremented, w=1.0824f ✓ all exact. π literal
  3.14159265358979f ✓.
- sweep: half=(max−min)·0.5 ✓; arm=endInv·centre ✓; start-pose min/max seed
  from centre ✓; fan loop extendedArm=(arm−local)·w+local, transformed,
  min/max ✓; radius cap: half=min(half+|half|₃·deltaAngleW, |half|₃ splat) ✓
  (canon addMul4 then setMin4(radius,·) — same); union with input box last ✓.
- convert: ((value+offset)·scale) clipped to [0, clipMax] per lane, min-side
  uses offsetLow / max-side offsetHigh ✓; with-clip helper order (add, mul,
  min-with-max, max-with-zero) ✓.
- float→int: canon hkToIntFast = fld/fistp (f3_decomp/include/fnv_asm_helpers.h
  fnv_FloatToInt) = round-to-nearest-even under default x87 CW ✓ model's
  round_ties_even correct for in-range values. CONDITIONAL (D5): for x ≥ 2³¹
  fistp-to-int32 yields the 0x80000000 indefinite value while Rust
  `round_ties_even() as u32` yields the exact/saturated value — reachable only
  if the unknown clip ceiling exceeds 2³¹−1 (see adjudication a).
DIVERGENT / UNPROVEN:
- D1 interpolate form: canon hkVector4::setInterpolate4 (body IN canon,
  f3blk_00920000_od.cpp) computes per lane s·v0 + t·v1 with s=1−t. Model
  computes start + (end−start)·ratio. Different FP computation path (can
  differ in last ulp; also different rounding of the (end−start) step).
  Affects approx quaternion + translation and the sweep centre
  (canon 0.5·max+0.5·min vs model max+(min−max)·0.5). NAMED DIVERGENCE.
- D2 normalize4: canon normalize4 = mul4(lengthInverse4), and lengthInverse4
  = l2 ? 1/sqrt(l2) : 0 (body IN canon, same packet) — reciprocal-multiply
  WITH a zero guard. Model divides each lane by sqrt(l2) with NO guard:
  zero quaternion → NaN in model vs 0-vector in canon (real behavioural
  difference), and non-zero results can differ by 1 ulp (divide vs
  multiply-by-reciprocal). NAMED DIVERGENCE.
- D3 quaternion→rotation: see adjudication (b) — formula is the standard
  definition and algebraically correct, but the body is NOT in canon
  packets; UNPROVEN element.
- Fan slot bound: for deltaAngle large enough that parts/2 > 4, canon writes
  past m_transforms[4] (UB/overflow) and the model panics on index — same
  out-of-domain class, not a defined-behaviour divergence.

## Adjudication (a) — clip ceiling as named parameter: CLAIM VERIFIED
f3blk_00960000_o2_2.cpp declares `extern __declspec(align(16)) float
hkAabbUint32MaxVal[4];` and convertAabbToUint32 only reads it. Scoped searches
of f3_decomp src/f3staging, src/havok, src/generated, src/staging and audit/
found NO definition or initializer anywhere (only the extern declaration and
copies of it in audit segment extracts). One full-tree grep attempt died on
resource limits and is NOT counted as evidence; every plausible location was
scoped-searched negative. Addendum (recovered background grep, same day):
every staging packet that mentions the symbol at all — f3blk_00960000_o2_2,
f3blk_00960000_od, f3blk_00980000_o2, f3blk_009c0000_od, f3iso_009ce380_od
(where it is a static storage declaration with no initializer),
f3iso_009cfcf0_od — contains only an extern/storage declaration and reads,
never a definition or initializer. The value is genuinely not recoverable
from canon data on the VM → the named parameter is legitimate (not an
invented value).
Consequence: any row whose output passes through convert is at best
parameter-conditional until the value is recovered from the binary's data
section (PC-side work, out of this lane's scope).

## Adjudication (b) — inverse + quaternion→rotation reductions: MIXED
- Transform inverse: SUPPORTED by canon. hkTransform::setInverse's own body
  is absent, but canon contains the sibling body hkQsTransform::setInverse
  (f3blk_008e0000_o2.cpp): translation.setRotatedInverseDir(rotation,
  translation); translation.setNeg4; rotation.setInverse — and for an
  orthonormal rotation setInverse is the transpose. The model's reduction
  (transpose columns; translation = −(Rᵀ·t)) is exactly that computation.
  Minor note: canon's negated rotated-dir yields w = −0.0, model writes
  +0.0 (value-equal; sign-of-zero only).
- Quaternion→rotation: NOT in canon packets. Only the declaration
  hkRotation::set(const hkQuaternion&) and the call m_rotation.set(q)
  (f3blk_00920000_od.cpp) exist; no body in any staging packet searched.
  The model's column formula is the standard quaternion rotation matrix and
  is algebraically the Havok definition, but it is NOT proven from canon
  data — an UNPROVEN element of the same class as the clip ceiling, and
  the lane STATUS's phrasing ("reduced out of the canon staging packets")
  overstates it: the packets contain the call, not the reduction.

## F2 element-by-element (canon: f3iso_0097dab0_o2.cpp ReserveChildren+ctor;
## f3blk_00960000_o2.cpp FUN_0097adb0 @513, FUN_0097aae0 @3801) — PASS
- reserve: capacity = flags & 0x3fffffff; grow only when capacity<requested,
  to max(requested, 2·capacity) ✓ (model's conditional form equivalent).
- fill growth: capacity<count → increased=2·capacity, if count>=increased
  increased=count ✓ exact.
- fill writes per non-null shape, in canon order: shape, filter
  (filters ? filters[i] : 0), AddReference gated on enabled flag
  (Shape25::AddReference: if(enabled) ++references), count field = total
  count, zero field = 0 ✓ all match, including write order. Null shape →
  entry untouched ✓.
- fill ends with bounds recompute ✓; ctor: base type 10, reserve 4, fill
  with filters=0, recompute again, childIds[0..8] = −1 ✓ exact (double
  recompute preserved).
- recompute merge: per lane, min updated when !(combined.min < other.min),
  max when !(combined.max > other.max) — NOT-less/NOT-greater form ✓ all
  4 lanes ✓ (NaN behaviour preserved by construction).
- recompute scaling: canon Difference/Sum in f32 then Scale(double 0.5)
  (float·double → double → float); model (max−min) in f32, cast f64, ·0.5,
  cast f32 — identical ✓. Same for centre ✓.
- Bounds seam called at DAT_010f3370 (address-bound, presumed identity) with
  tolerance 0.0f ✓ as modelled (seam note, same accepted class as other
  lanes' seams).
- Canon-UB paths: count=0 recompute reads entries[0]; a null shape leaves a
  stale entry that recompute then dereferences. Model returns early /
  panics there instead. Owner's rule puts original UB outside the 100%
  target — acceptable, NOT a divergence in defined behaviour.

## Caller rows end-to-end
- G034:37 (0097dab0 list-shape ctor) — **PASS**. Own trace (base 10,
  reserve 4, fill, recompute, 8× −1) and all three F2 callees proven above.
- G034:20 (0090de30 shape-phantom bounds) — **PASS**. Canon body
  (f3iso_0090de30_o2.cpp) is the single call getAabb(&transform,
  static_cast<float>(tolerance·0.5), out); model: (world_tolerance as f64
  ·0.5) as f32 passed to the bounds seam with the phantom transform ✓
  exact, no F1/F2 dependency.
- G034:47 (009ce380 agent3 AABB fill) — **FAIL**. Own trace proven exact
  against f3iso_009ce380_od.cpp (useContinuousPhysics read once; init once
  before loop iff continuous; per hit in order: key, getChildShape,
  getAabb(cdBody transform, tolerance), sweep iff continuous, convert,
  shapeKey stamp after convert ✓). BUT the row's output flows through F1
  approx (D1 interpolate, D2 normalize, D3 unproven quat→rotation) and
  through convert with the unproven clip ceiling (adjudication a) plus
  conditional D5. Under the computation-trace standard it cannot be
  certified PASS today. Fix path: rewrite interpolate/normalize4 to the
  canon forms (s·v0+t·v1; reciprocal-multiply with zero guard) — both
  bodies are in canon — and recover hkAabbUint32MaxVal + hkRotation::set
  from the binary data/disassembly (PC-side) or keep the row held.

## Held-list accuracy (spot checks)
- G034:56/57 claim — VERIFIED. DAT_010f3380 appears in canon only as
  `extern int DAT_010f3380;` (f3iso_00a7e7f0_od.cpp:50) reinterpret-cast to
  a Vec4 fallback direction (:150), and as extern float in
  f3blk_00a60000_o2_2.cpp — no value/initializer anywhere in staging.
  "Not extracted" is accurate; rows stay held.
- G290:10 (B005 family) — VERIFIED in substance. B005 STATUS records its
  blocker as "Init callee unmodelled; remaining assignment is a vtable
  pointer (RTTI substrate)" (hkpfixedrigidmotion InitFixedRigidMotion →
  FUN_00d1dfa0) — a different family, not unlocked by F1/F2, stays held.
  Nuance: the unlock lane's STATUS lumps all 13 B005 rows under one
  collective family list ("motor quaternion/inertia" etc.); that list is
  collective, not per-row — G290:10's own family is fixed-rigid-motion
  init. Held conclusion correct, label imprecise.

## Tests
Lane's 12 unlock tests use independent hand literals; spot-recomputed by
this lane: cos factors 1/0.995=1.0050251…, 1/0.955=1.0471204…; fan count
for da=3.0 (parts=8.639…, p=1,3,5,7 → 4, all w=1.0824); ties-to-even
2.5→2, 3.5→4, 0.5→0; sweep start-pose case (min (0,0,0), max (3,4,5));
list bounds half (1.5,2,1) / centre (0.5,2,1); capacity 4→8 for count 6.
All match canon traces. Note the tests do NOT exercise D1/D2/D3/D5 paths
(non-trivial quaternion interpolation, zero quaternion, ≥2³¹ conversion),
so green tests do not cover the divergent elements.
