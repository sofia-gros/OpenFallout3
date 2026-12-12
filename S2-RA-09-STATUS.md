# S2-RA-09 STATUS — independent re-audit of VA 00785750 (placement function)

Lane: RA-09 (independent re-audit; did NOT implement this row).
Canon file: src/f3staging/f3blk_00780000_o2_2.cpp (body lines 816–900, helpers in-file).
Ledger: audit/chunks/ledger-G020.tsv line 391.
Port final form: clone ~/workspace/openfallout3/vm-drafts/vv-05 @ d71013e,
module crates/fo3_gamebryo_core/src/b031_staging_d.rs (`try_place_item`),
connected to the six helpers in b031_staging_b.rs (pre-verified by VV-05).
Records read: S2-VV-05-STATUS.md, S2-VV-05I-STATUS.md, RULES.md, VERIFICATION.md.

## Element-v1 record (canon ↔ port), traced element by element

1. span: canon `span = item extent call * 2.0f` (f32). Port `span = item_extent * 2.0`
   (callee result as value input). MATCH.
2. minGap / ToGame: canon `ToGame(v) { return v * 6.999040126800537; }` — f32 v widened
   to double, double product, truncated to float on return. Port
   `(gap_setting as f64 * 6.999_040_126_800_537) as f32`. MATCH (same widening,
   same double constant, same truncation point). Computed second, as in canon.
3. placeDist: canon `placeDist = base call * global scale` (f32 × f32 global).
   Port `place_dist = dist_base * dist_scale`. MATCH. The global scale is
   extern-only in canon; port takes it as an input — NO value invented. MATCH.
4. eye/aim: canon eye/aim call with third arg `true`, once, after placeDist,
   before the spin block. Port seam `eye_and_aim()` called once at exactly that
   position (true arg seam-internal). MATCH.
5. Spin advance: canon IF advance { IF(angle!=0) angle += Asin1(Min2(1, span*0.5/placeDist));
   MakeZ(angle); saved = angle; angle += Asin1(Min2(1, span*0.5/placeDist));
   IF(angle > full-turn) angle -= full-turn } ELSE MakeZ(saved).
   Port: verified helper `advance_spin_angle` returns (used, next);
   `spin.saved_angle = used; spin.angle = next;` rotation uses `used`;
   non-advance uses `saved_angle` with no state write. MATCH.
   Full-turn constant note: canon compares/subtracts the double global at the
   wrap; the canon file's own note on the step literal states that global is the
   compiler-widened form of the f32 literal 6.2831855f. Widening is exact, the
   double subtraction of two f32-valued operands is exact in f64 and its f32
   truncation equals the port's f32 subtraction; the comparison is likewise
   exact under promotion. Port FULL_TURN = 6.2831855f32 therefore traces
   identically. MATCH.
6. Z-rotation apply: canon MakeZ matrix applied as x' = c*x + s*y, y' = -s*x + c*y,
   z' = z. Port `rotate_z`: `[c*v0 + s*v1, -s*v0 + c*v1, v2]` with sin_cos. MATCH.
7. Loop head: canon `placed=false; tries = tryAround ? 10 : 0;
   FOR(i=0; !placed && i<=tries; ++i)`. Port helper `placement_tries`;
   `while !placed && i <= tries` with increment at body end — same condition
   order and short-circuit (!placed first). MATCH.
8. Per-try dir: canon `dir = spin * aim`. Port `dir = rotate_z(spin_used, aim)`. MATCH.
9. i!=0 block: canon `dir.z = 0; unitize(dir); step = (i-1) * (6.2831855f / tries);
   stepMat.MakeZ(step); dir = stepMat * dir`. Port: `dir[2]=0.0; unitize;
   placement_step_angle(i, tries); rotate_z(step, dir)` — same order. MATCH.
   Unitize (canon body in-file): `len = sqrt(x²+y²+z²); IF(len > 1e-6f) scale by
   1.0f/len ELSE zero all`. Port `unitize` identical: threshold literal 1e-6
   (same f32 value), `inv = 1.0/len`, componentwise scale, else zero. MATCH.
10. Cast setup: canon `PutLayer(MakeFilter(42, group call #1)); PutStart(&eye);
    PutDelta(dir * float(placeDist + span)); hits; PutSink; space = own area
    space; CastRay`. MakeFilter (canon in-file): `word = group << 16; word |= layer`.
    Port: `filter = make_filter(42, collision_group())` — group call #1 in canon
    position, before the cast; `make_filter` = `(group as u32) << 16 | layer`
    via named intermediate, identical; delta = dir components × (place_dist + span)
    (f32 add then multiply, original dir before any pullback); start/delta
    physics-unit conversion, sink and space are seam-internal to `cast_ray`,
    which returns Some(first-hit fraction) iff the cast hit. MATCH.
11. Hit branch: canon `hitLen = (float)((double)(placeDist + span) * hits[0].frac)`
    (double multiply, truncated to float); `pullBack = hitLen - span/2`;
    `dir *= pullBack`; `*outPos = eye + dir`; `flat = (dir.x, dir.y, 0)`;
    `gap = flat.Magnitude() - span/2`; `IF(gap - minGap > 0) clear = true`.
    Port: `hit_len = ((place_dist + span) as f64 * frac as f64) as f32`;
    helper `placement_pullback`; componentwise scale; out assigned at same
    point; `flat_len = sqrt(dir.x² + dir.y²)` (canon Magnitude adds 0.0² — same);
    helper `placement_clear` = ((flat − span/2) − min_gap) > 0.0, same operation
    order. MATCH.
12. Miss branch: canon `dir *= float(span/2.0 + placeDist); *outPos = eye + dir;
    clear = true`. Port identical (`reach = span/2.0 + place_dist`, same operand
    order). MATCH.
13. Ghost block (only if clear): canon order — ball = new sphere(span/2, true);
    shapeLayer = MakeFilter(42, group call #2); desc.layerInfo = shapeLayer;
    desc.shapeObj = ball ? native : 0; desc transform identity; ToHk(outPos)
    into desc position; ghost create from desc; ghost attach(own area space);
    overlaps.Clear(); ghost GatherPairs; ghost remove; ball = 0;
    IF(!overlaps.count) placed = true.
    Port: `shape_filter = make_filter(42, collision_group())` (group call #2),
    then seam `ghost_overlap_count(shape_filter, span/2.0, *out_pos)` performing
    ball creation, descriptor setup (identity + ToHk conversion), ghost
    creation/attach, Clear, GatherPairs, remove, ball release internally in
    canon order; `if overlaps == 0 { placed = true }`. MATCH (see §nuance).
    Physics-unit conversion factor (ToHk multiplier) is extern-only in canon;
    kept seam-internal — NO value invented. MATCH.
14. Fallback: canon `IF(!placed && tryAround) { lift = Min2(64.0f, span/2.0);
    *outPos = *ownPos; outPos.z += lift; RET true } RET placed`.
    Port: helper `placement_lift`; `*out_pos = own_pos; out_pos[2] += lift;
    return true`; else return `placed`. MATCH. Canon number of tries before
    fallback: i = 0..=10 (11 casts) when tryAround — port loop bound identical.
15. Extern-only values check: (a) place-distance global scale — port input
    `dist_scale`, no literal anywhere in the module; (b) physics-unit
    conversion factor — never appears in the module (seam-internal). Neither
    value invented. MATCH.

## Flagged nuance — adjudication (ghost block group call #2 order)
VV-05I flagged: in port-visible order the second `collision_group()` call sits
before the seam invocation, while canon creates the ball first and calls the
group getter second (ball creation is seam-internal in the port).
Adjudication: NO observable computation order differs.
- The canon group getter returns a plain struct by value and the body uses only
  its `.group` field; nothing in the canon trace shows it reading ball state or
  producing a side effect consumed by ball construction.
- Ball construction (radius span/2, flag true, allocation + refcount) does not
  consume the group value; the group value is consumed only by MakeFilter for
  desc.layerInfo, which in both traces is computed from the same getter result
  before the descriptor is used.
- The two operations are data-independent; swapping their relative order
  changes no value, no condition outcome, and no downstream call argument.
Therefore the reordering is not a trace difference. The nuance is recorded and
closed in the port's favour.

## Test run (this lane, real result)
Run by RA-09 itself in the clone @ d71013e: flock -w 1800
~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private
CARGO_TARGET_DIR=clone/.ra09-target, toolchain 1.99.1 from the on-disk rustup
dir: `cargo test -p fo3_gamebryo_core` → **1047 passed / 0 failed** (lib),
doc-tests 0. This independently reproduces VV-05I's reported result.
Private target deleted afterwards; `git status` clean; HEAD still d71013e;
no code edited, nothing committed by this lane.
Also verified by this lane: lib.rs registers the module (line 332);
decompiler-identifier grep (FUN_/DAT_/Cls_/param_/unkNNN) on
b031_staging_d.rs = 0 hits; no literal for either extern-only canon value
appears in the module.

## Verdict
**PASS** — VA 00785750 placement function: the port body in
b031_staging_d.rs @ d71013e matches the canon computation trace element by
element (all 15 record items above), including the span/placeDist computation,
eye/aim acquisition order, Z-rotation apply, unitize with the 1e-6 threshold,
the (group<<16)|42 filter construction with both collision-group acquisitions
in their canon positions, the ray-cast loop (11 tries max, step-angle advance,
pullback/lift, hit-length double multiply), the ToGame double product
×6.999040126800537 truncated to float, the ghost-overlap test, and the lifted
fallback after 11 tries. Neither extern-only canon value was invented. The
flagged ghost-block ordering nuance is adjudicated as no observable
computation-order difference (see above).
Flip prerequisites per VERIFICATION.md §4: (a) element-level RA record = this
file; (b) scoped test green, measured by this lane (1047/0); (c) judge RA-09
≠ implementer VV-05I and ≠ helper verifier VV-05. Row is flip-ready on this
audit; RA-09 does not itself flip the ledger.
