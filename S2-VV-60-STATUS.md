# S2-VV-60-STATUS — implementation lane VV-60 (step 2, 手順⑦の②)

- Started: 2026-12-07 19:07 JST. VM only (editing + scoped fo3_render tests under flock).
- Owner pre-authorization applied (2026-11-26; reaffirmed 2026-12-07 14:57/18:35/18:39). No execution-risk stop so far.
- Role: IMPLEMENTER only — no ledger edits, no verdict flips. A separate re-audit lane judges afterwards.
- Assignment: row 00ae2490 (shadowscenenode.cpp ProcessTargetIfEligible, port body crates/fo3_render/src/shadow_scene.rs:2757) was reverted to a false pass by CORR-05: its two callee results are dead fields (`test_accepts` :2142, `check_passes` :2157; Default false, never assigned, function itself uncalled). Implement the missing computations from canon so the trace closes end-to-end.

## Canon findings (f3_decomp, read-only)

### Row body (00ae2490) — shadowscenenode.cpp:1663-1694 (@f3 verified)
- object = *(source+0xac)+0xc chain; type = *(target+0x90); state = *(object+8) read once.
- Gate: type != 1 && type != 3 && state == 0 && (u16)(source+0xa8) > (u16)state.
- accepted = object->vtable[0x9c](object, target+0x2c); state write accepted ? 1 : 2 (re-derived through the chain).
- If accepted: walk list at this+0x1e0 in order; per item, only if *(item+0x40) == 1 call source->CheckProcStateAndPlane(args, target, item); break at first false. (args = the 12-byte ProcessArgs, i.e. the point triple.)

### Computation 1 — state-and-plane check, canon row 00c47150 (ledger G347, 関数がない未実装)
Canon body (staging/blk_00c40000_od.cpp:4616-4646, @fnv 0x00c47150; also preserved in step2-scratch-wv-b21/bodies/00c47150.cpp):
1. if (proc->unk90 == 3 || proc->unk90 == 1) return true;   // proc = target, +0x90 = target type
2. if (plane /* item non-null */):
   a. local record B (0x64 bytes); B's initialiser FUN_0045c620: 6 planes default-constructed + active mask word at +0x60 = 0x3f (f3staging/f3blk_00aa0000_o2.cpp, FUN_0045c620 struct: `unk60 = 0x3f`).
   b. plane->FUN_00c33870(point, &B) — the item builds the frustum record (see below).
   c. judged = this->unkAC->unk0c (same chain as the row body's object); if (judged->v40(&B)) { judged->unk08 = 2; return false; }  // v40 = vtable+0xa0 frustum test; on true the object's state is set to 2 and the check FAILS.
3. return true.

### FUN_00c33870 identified: rectangle-clip frustum build
- units.json maps `?FUN_00c33870@CommandPolygon@...` → 0x00a9e0b0, whose F3 body is `RcClip::FUN_00a9e0b0(RcPt point, RcFrustum* frustum)` (f3staging/f3blk_00a80000_o2.cpp:5060-5195, @f3 verified). The item is a rectangle clip: center, halfWidth, halfHeight, rot[9], type field at +0x40 (the row body's item+0x40 == 1 gate), cached corners[4], cached frustum, cached position, dirty flag, edge0..edge3 flags.
- Body trace: if (!dirty && point == cachedPos) { *frustum = cachedFrustum; return; } corners = GetCorners(); frustum->active = 0x3f; plane0 = Plane(c0,c1,c2); if (plane0.WhichSide(point) != 1) { plane0 = Plane(c0,c1,c2); active &= ~2; plane2 = Plane(c0,c1,point); plane3 = Plane(c2,c3,point); plane4 = Plane(c3,c0,point); plane5 = Plane(c1,c2,point); } else { plane0 = Plane(c1,c0,c2); active &= ~2; plane2 = Plane(c1,c0,point); plane3 = Plane(c3,c2,point); plane4 = Plane(c0,c3,point); plane5 = Plane(c2,c1,point); } if (edge0) active &= ~4; if (edge1) active &= ~8; if (edge2) active &= ~0x10; if (edge3) active &= ~0x20; cachedPos = point; cachedFrustum = *frustum; dirty = false. (Plane 1 is never written; its active bit is always cleared.)
- GetCorners (0x00a9de50, RectangleClip model, same file ~:421-450): if (!dirty) { copy cached corners; return; } horizontal = rotation * (halfWidth,0,0); vertical = rotation * (0,0,halfHeight); out[3] = center - h + v; out[2] = center - h - v; out[1] = center + h - v; out[0] = center + h + v; cache corners; dirty = false.
- Plane ctor (0x00a699d0 / 0x00832fb0): edge1 = b - a; edge2 = c - b; normal = cross(edge1, edge2); constant = normal · a. Distance(p) = normal · p - constant; WhichSide: d<0 → 2, d>0 → 1, d==0 → 0.

### Computation 2 — acceptance test, vtable+0x9c
- Canon callee: the judged object's virtual Test at vtable offset 0x9c (slot 39), called as Test(object, target + 0x2c) -> bool (shadowscenenode.cpp:1672, typedef TestCallback). The decomp models the class only as an unnamed stand-in (BoundBase in blk_00c40000_od.cpp:4287-4326: v0..v38 + `virtual bool Test(void*)` at slot 39; FNV_Target same file: v00..v39 + `virtual bool v40(FNV_Local*)` at slot 40 = 0xa0, state at +8). The same Test is called by the sibling update body FUN_00c46f60 with (context + 0x2c).
- NO concrete body for either virtual (Test @0x9c, frustum test @0xa0) exists anywhere in the canon record — they are genuine virtual dispatches to a class whose implementation is not part of these rows' canon files. Port form therefore: trait dispatch (the port's established form for C++ virtuals, cf. CullingProcess trait in fo3_gamebryo_core/src/scene_graph.rs), with the dispatch CALLED at the canon call points. Recorded here so the re-audit lane sees exactly what canon does and does not contain.

### Caller gap (canon side)
- Canon callers of 0x00ae2490 exist: a scene-walk body in f3staging/f3blk_00420000_o2.cpp (FUN_00437dc0, ~:43490-43580) calls manager->FUN_00ae2490(child, position, &collector) per scene child (manager = the global ShadowSceneNode, DAT_0116efb8), and FUN_006138e0 (f3blk_00600000_o2.cpp:12086) calls it for record first/second/third. Neither caller body has a port counterpart yet (the port's process_target_if_eligible has no caller in BASE — CORR-05 verified). This lane implements the callee side only; the caller-side rows are separate unimplemented rows — recorded, not invented.

## Plan / progress
1. DONE: local clone `git clone --local` from vm-drafts/BASE into vv-60/work (head da77641); origin re-pointed at https://github.com/sofia-gros/OpenFallout3.git; git user.name 'sofia-gros' / user.email set.
2. DONE: shadow_scene.rs rewritten (see wiring shape below).
3. DONE: scoped test run (see test record below); private target dir deleted afterwards.
4. DONE: local commit b499117 (no push) naming canon file + rows 00ae2490 + 00c47150.

## Test record (real results)
- Command: `cargo test -p fo3_render shadow` (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=vv-60/target, deleted after the run).
- Run 1: 9 passed / 1 failed — the failure was in MY OWN new test's hand-computed expectation (frustum branches test asserted plane[2] normals of two different points were exact negations; they are not — the implementation's values matched hand-recomputed canon-formula values (0,4,0) / (-10,-4,0)). Test expectation corrected to the exact hand-computed normals; no production code changed.
- Run 2 (final): lib unittests 10 passed / 0 failed (7 new: shadow_clip_plane_from_points_and_sides, shadow_rectangle_clip_corners_and_cache, shadow_rectangle_clip_frustum_branches_and_masks, shadow_rectangle_clip_frustum_cache, shadow_check_proc_state_and_plane_branches, shadow_process_target_gate_and_rejection, shadow_process_target_acceptance_walks_check_list_in_order; plus 3 pre-existing shadow tests), integration tests/shadow_stability.rs 1 passed / 0 failed.
- Commit: b499117 on top of BASE snapshot da77641, 1 file changed (crates/fo3_render/src/shadow_scene.rs), +592/-38. Not pushed.

## Lane result summary
Row 00ae2490's trace now closes end-to-end inside the port: gate → acceptance-test dispatch (vtable+0x9c equivalent) → state write 1/2 → ordered type-1 walk calling the real 00c47150 computation (record init → rectangle-clip frustum build → frustum-test dispatch → state 2 on intersection) with break-on-first-failure. Remaining open legs for the coordinator/re-audit: (a) the two virtuals' concrete class bodies are absent from canon itself (dispatch-only, recorded above); (b) the caller-side rows (FUN_00437dc0 scene walk, FUN_006138e0) remain unimplemented, so the pass is still not on a live path — callee side only, per the brief.

## Wiring shape chosen (and why)
- The dead fields are GONE: `EligibilityObject.test_accepts` and `EligibilityListItem.check_passes` no longer exist; `EligibilityListItem` itself is replaced by the real check-list entry type `RectangleClip`.
- `check_proc_state_and_plane` is a real free function with the full 00c47150 trace, called from `process_target_if_eligible` at the canon call point (per type-1 item, in order, break on first false). Its sub-computations are real code, all from canon: `ClipFrustum::new()` (record initialiser, mask 0x3f), `RectangleClip::build_frustum` (FUN_00c33870 == RcClip frustum build, incl. the point/cache early-out), `RectangleClip::corners` (GetCorners 0x00a9de50, incl. the dirty-flag corner cache), `ClipPlane::from_points` (plane ctor 0x00a699d0) and `ClipPlane::which_side`.
- The two genuine virtuals (acceptance test @ vtable+0x9c, frustum test @ vtable+0xa0) have NO concrete body anywhere in the canon record — canon models the judged class only as an unnamed stand-in with those slots. They are therefore dispatched through a new trait `EligibilityJudge` (the port's established form for C++ virtual dispatch, cf. CullingProcess in fo3_gamebryo_core/src/scene_graph.rs), held by `EligibilityObject<J>` (generic; EligibilitySource/Inner became generic over J — no other crate code used these types, verified by grep). The dispatches are CALLED at the exact canon points: acceptance test inside the gate before the state write; frustum test inside the check after the frustum build, setting state 2 on success. No result is read from a stored field anywhere on the path.
- `process_target_if_eligible` gained the canon `args` parameter as `point: Vec3` (ProcessArgs is the 12-byte point triple; the check receives it unchanged) and takes the check list as `&mut [RectangleClip]` (the frustum build mutates the clip's caches, as canon's does).
- Caller gap: unchanged from the findings above — canon callers (FUN_00437dc0 scene walk, FUN_006138e0) have no port counterparts; this lane implemented the callee side only and invented no callers.
