# S2-VV-17F STATUS — FINISHER lane VV-17F (succeeds VV-17, stopped 2026-12-07 16:06 on a risk notice attached to the project's own git output)

Owner approval: 2026-12-07 14:57 JST explicit approval to resume git/edits/builds/tests in project clones after exactly this stop kind; standing pre-authorization 2026-11-26. Proceeding under it.

File: src/f3staging/f3blk_00a80000_o2_2.cpp — ledger-G032.tsv, 21 queue rows (00a82c50 is 現代化層, out of scope).
Clone: ~/workspace/openfallout3/vm-drafts/vv-17 — verified 2026-12-07 16:0x JST: HEAD b88f46d (b062 draft integration), clean tree, origin = GitHub. Drafts: crates/fo3_physics/src/b062_havok_{a,b,c}.rs + vec4.rs.
Partial determination: b062_havok_c.rs header declares all 3 of its rows 部分着地 (partial). a/b files carry no partial declaration, but trace comparison found partial/defective rows there too (below).

## Method
Per row: ledger canon trace + canon source body (f3_decomp file, read in full per function) vs draft code, element-level (condition order, iteration, assignment/call order, side effects, constants). Seam convention of the b062 drafts: calls into other canon functions are closure seams; a row matches when every element inside the function itself is trace-identical.

## Findings so far (pre-fix)
- 00a808b0 visit_shape_tree: DEFECT — recursion passes entries[i].0 as BOTH shape and key (canon: c.node->shape and c.key are distinct). Fix (b).
- 00a8a830 validate_hull: match (a). eps 0.001 splat, a!=b&&b!=c only, pair seam, Euler faces-edges/2+verts-2==0 gated numVerts>2 — all canon-identical.
- 00a8aae0 dispatch_hull_query: match (a) w/ seams (transform setup/restore + build are seams; point copy x,y,z,w order, *output=true before build call, choose branch, 2 restores — identical).
- 00a8f470 sweep_arc: DEFECT (edge) — canon Normalize3 = mul by LengthInverse3 (zero vector -> zeroed); draft Vec4::normalize3 leaves zero vector unchanged. Fix local normalize (b).
- 00a8f6c0 draw_cross: match (a).
- 00a8f9c0 draw_arrow: match (a). (Angles: canon 3.14159265358979f/4 and -1.0f*.../2 == f32 PI/4, -PI/2.)
- 00a90290 draw_cone: match (a).
- 00a908d0 constraint_pivots: match (a) w/ seam (unsupported-type message stream is the only unmodelled side effect; type->slot mapping 0->(m20,m30), 1/2/7->(m50,m90), else ret 1 — identical).
- 00a91000: PARTIAL as drafted — only embedded_entry (the e1/e2 gate+offset sub-computation) landed; point construction, orientation combine, callee call, owner release missing. Completing (b).
- 00a929b0: PARTIAL as drafted — only transpose4 + mopp_tail_sources landed; main block loop/abs pass/final VM call missing. Also mopp_tail_sources DEFECT: canon switch FALLS THROUGH (case1: b=src; case2: c=src; case3: d=src) so rem1->(0,0,0), rem2->(1,0,0), rem3->(1,2,0); draft had (0,2,3)/(1,0,3)/(1,2,0). Completing + fixing (b).
- 00a92e00 setup_ray_query: DEFECT (minor) — canon t = (float)(invLength * DAT_00e80570) computed in double; draft f32 product. Fix (b). All other elements match.
- 00a92f00 setup_sphere_query: DEFECT (minor) — canon inverseScale is double, bounds radius (float)(double product); draft f32. Fix (b). All other elements match.
- 00a97990 shape_aabb: DEFECT — canon SetTransformedPos sets out.w = 0.0f always and min/max are ternary ops (NaN propagates); draft transform.apply preserves w and uses f32::min/max (NaN-suppressing). Fix (b).
- 00a98580 multiply_matrix6: DEFECT — canon SetRotatedDir/SetRotatedDirOut clear w to 0; draft Mat3::rotate preserves input w, so output w sums inputs' w instead of 0. Fix (b).
- 00a98f70 plane_from_points: match (a). (setSub3 leaves w unread; cross sets w=0; inv branch identical.)
- 00a991d0 build_fan: PARTIAL as drafted (declared) — free-face staging, opposite linking, pending-edge traversal, final return (boundary != firstEdge ? 2 : 0) all missing/simplified. Completing (b).
- 00a995d0 find_nearest_triangle: PARTIAL as drafted (declared) — tolerance constant was 0.0 placeholder; canon HK_WINGED_EDGE_DISTANCE_TOLERANCE = 1e-5f. Also goodEdge never updated on neighbour move (canon: goodEdge = m_edge[e].m_neighbour). Fixing (b).
- 00a99d10 sample_support_directions: PARTIAL as drafted (declared) — perp was an invented (-y,x,0) formula; canon calculatePerpendicularVector is fully specified in the canon file (min-component selection) and is implemented exactly in the fix. Also canon scales n1..n4 by n1.lengthInverse3() ONLY (l2 ? 1/sqrt(l2) : 0); draft used per-vector 1/length with a MIN_POSITIVE guard. Fixing (b).
- 00a9a9a0 mopp_obb_range: match (a). (One dead overwritten line in draft cols computation — value-identical, left as-is, noted.)
- 00a9de50 sheet_corners: match (a).
- 00a9fa20 box_planes: match (a). (Canon Point::Dot order is y,x,z for ALL planes incl. Set() — draft matches.)

## Final classification (JUDGE ≠ IMPLEMENTER: class (b) rows need independent re-audit before any flip)

(a) matched as drafted — flip-ready (10):
00a8a830 validate_hull; 00a8aae0 dispatch_hull_query (seams noted); 00a8f6c0 draw_cross;
00a8f9c0 draw_arrow; 00a90290 draw_cone; 00a908d0 constraint_pivots (error-message stream seam noted);
00a98f70 plane_from_points; 00a9a9a0 mopp_obb_range (dead overwritten line in draft is value-identical, left as-is);
00a9de50 sheet_corners; 00a9fa20 box_planes.

(b) fixed/implemented by me — needs independent re-audit (11):
00a808b0 (shape/key recursion fix); 00a8f470 (Normalize3 zero-semantics);
00a91000 (completed: process_embedded_pair added — point construction e+0xe0 in order,
orientation combine (e2+0x150, e1+0x150), args set + callee call, owner release last);
00a929b0 (completed: build_mopp_blocks added — bulk transpose, fallthrough tail, reverse abs pass
with w zeroing + adjust seam + w doubling, run seam (bounds_radius, 16); mopp_tail_sources fixed to
fallthrough values (0,0,0)/(1,0,0)/(1,2,0), test updated);
00a92e00 (scale product in f64); 00a92f00 (inverse scale + bounds radius in f64);
00a97990 (transformed w = 0, ternary min/max);
00a98580 (rotated w cleared to 0);
00a991d0 (build_fan rewritten: free-face staging from stack end then pool growth, face/next/opposite
linking incl. nextFace edges[1], double-precision length-squared + Normalize, pending-edge walk,
final pending clears, return boundary != firstEdge ? 2 : 0; new tests closed/open/degenerate);
00a995d0 (tolerance 0.0 -> 1e-5f; goodEdge now updated to neighbour edge on move; edge tuple 4th field
redefined as neighbour slot; pre-pass setup call remains a seam);
00a99d10 (perpendicular_vector implemented exactly per canon min-component algorithm; perp normalized
via length-inverse semantics; n1..n4 all scaled by n1's lengthInverse3 only).

(c) named holds: NONE. All 21 rows decided from the canon trace.

## Tests
Scoped VM test (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
private CARGO_TARGET_DIR=.vv17-target inside clone, deleted after):
cargo test -p fo3_physics — ALL GREEN. Final full run completed: lib 53 passed / 0 failed,
integration suites passed (cell_unload 1, world_object_debug_strings 2, plus earlier suites in the
same run), doc-tests 0. First attempt failed to compile my new a-file test (multiple mutable borrows
of the log vec across seam closures) — test-only defect, fixed with RefCell, re-run green.
A third summary-only re-run was SIGTERM-killed by the runtime after 851 s (flock contention) with no
output; it was redundant (the green full run was already recorded) and was not retried.

## Commit
161fdde (branch nextwave-b062-draft, local only, NOT pushed) on top of b88f46d.
Working tree clean. Files changed: crates/fo3_physics/src/b062_havok_{a,b,c}.rs (+406/-109).
No decompiler identifiers in port code/comments (checked: fixes use descriptive names only).
Ledger / STEP2-STATUS / PC integrate tree untouched. FULLTEST not run (owner stop order).
