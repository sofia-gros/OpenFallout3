# S2-RA-68-STATUS — independent re-audit lane RA-68 (step 2, 手順⑦の②)

- Started: 2026-12-07 19:30 JST. VM only (read-only audit + scoped fo3_render tests in a local clone under flock).
- Role: JUDGE only — no port-code edits, no ledger flips. Subject: VV-60 commit b499117 (worktree vv-60/work, crates/fo3_render/src/shadow_scene.rs), rows 00ae2490 (gate) and 00c47150 (state-and-plane check), file shadowscenenode.cpp.
- Owner pre-authorization noted (2026-11-26; reaffirmed 2026-12-07). No execution-risk stop so far.

## Canon read first-hand (f3_decomp/src)
- Row A body: bsshader/shadowscenenode.cpp:1663-1694 (@f3 0x00ae2490).
- Row B body: staging/blk_00c40000_od.cpp:4616-4646 (@fnv 0x00c47150).
- Sibling update body FUN_00c46f60: staging/blk_00c40000_od.cpp:4346+ — calls Test(context+0x2c) on the same stand-in class.
- Stand-in class: BoundBase (blk_00c40000_od.cpp:4287-4326): v0..v38 + `virtual bool Test(void*)` = slot 39 = vtable+0x9c; BoundTester adds unk04 + state (state at +8). FNV_Target: v40 at slot 40 = +0xa0.
- Record initialiser FUN_0045c620 (f3staging/f3blk_00aa0000_o2.cpp:1960-1968): 6 default planes + mask word = 0x3f.
- Frustum build FUN_00c33870 == RcClip::FUN_00a9e0b0 (f3staging/f3blk_00a80000_o2.cpp:5113-5153, @f3 0x00a9e0b0).
- GetCorners FUN_00a9de50 (same file :421-450).
- Plane ctor FUN_00a699d0 (staging/blk_00a60000_o2.cpp:585-602): normal = cross(p1−p0, p2−p1), distance = normal·p0. WhichSide/ClassifyPoint: d<0→2, d>0→1, d==0→0 (both RcPlane::WhichSide and FUN_00a699d0::ClassifyPoint agree).

## Element checks — Row B (00c47150) + sub-callees
1. Type 3 or 1 → immediate true: port check_proc_state_and_plane returns true first, before any build/test. MATCH.
2. Fresh record, mask 0x3f: port ClipFrustum::new() sets active_planes = 0x3f, default planes. MATCH.
3. Item builds frustum → judged object frustum-tests → on true state := 2 and check returns false; else true. Port order identical (build_frustum, then judge.frustum_test(&record), on true object.state = 2, return false). MATCH. (Port guards `source.inner` with if-let where canon derefs the chain unconditionally; on every path reachable from the only caller — the gate, which has already established the chain — the guard never fires. Benign modelling guard, not a trace difference.)
4. build_frustum: early-out `!dirty && point == cached_position` copies cached frustum. MATCH. active := 0x3f; plane 0 wound by which_side(point): !=1 branch planes (c0,c1,c2)/(c0,c1,pt)/(c2,c3,pt)/(c3,c0,pt)/(c1,c2,pt); ==1 branch (c1,c0,c2)/(c1,c0,pt)/(c3,c2,pt)/(c0,c3,pt)/(c2,c1,pt). MATCH, all ten windings. Plane 1 never written; bit 1 (~2) cleared in BOTH branches. MATCH. Edge flags: edge0→~4, edge1→~8, edge2→~0x10, edge3→~0x20. MATCH. Ends cached_position = point, cached_frustum = *frustum, dirty = false. MATCH.
5. corners: !dirty → cached copy; else h = rot·(halfWidth,0,0), v = rot·(0,0,halfHeight); out[3]=c−h+v, out[2]=c−h−v, out[1]=c+h−v, out[0]=c+h+v; cache + dirty=false. Port identical, incl. index order. MATCH.
6. ClipPlane::from_points: edge1 = b−a, edge2 = c−b, normal = cross(edge1, edge2), constant = normal·a. MATCH. which_side: <0→2, >0→1, ==0→0. MATCH.

## Element checks — Row A (00ae2490) wiring
- Gate: type != 1 && type != 3 && state == 0 && (u16)threshold > (u16)state, state read once from the object (canon +8). Port identical (threshold is u16; `source.threshold > state as u16`).
- Acceptance test dispatched INSIDE the gate, BEFORE the state write: port calls judge.acceptance_test(&target.payload), then object.state = accepted ? 1 : 2. MATCH (canon re-derives the object through the chain for the write; same object).
- On acceptance: list walked in order; only item_type == 1 entries call check_proc_state_and_plane(point, target, item); break at first false. Port identical.
- Dead fields: grep over all of crates/ for test_accepts / check_passes → zero hits. EligibilityListItem is gone, replaced by RectangleClip. No stored result field exists on the path: the only bools in the new types are the trait methods' return types. The acceptance argument (target+0x2c) is modelled as EligibilityPayload — argument modelling, not result modelling.
- Diff scope: b499117 touches only the eligibility types/functions in shadow_scene.rs (verified via git diff name/signature scan).

## Item 4 — concreteness of the two virtuals
Searched all of f3_decomp/src for a concrete body of either virtual of this class: `virtual bool Test(void*)` appears only as stand-in declarations (BoundBase; the same declaration at f3blk_00aa0000_o2.cpp:25343); other `Test` hits are unrelated classes (different signatures: Test(), Test(EdgeRef,EdgeRef), Test(Actor*,int), TestFlag, TestPoint). No `::Test(...)` definition exists. v40 hits are generic stand-in slots of unrelated classes; no concrete frustum-test body for the judged class exists. VV-60's claim VERIFIED: canon contains no concrete body for either virtual.
Judgment: canon's trace at these two points IS a virtual dispatch — the call, its arguments, its position in the trace, and the consumption of its result (state write 1/2; state:=2 + fail) are the entire canon content of these points. The port reproduces exactly that via EligibilityJudge trait dispatch at the identical points, with the state field (+8) modelled as a real field that is written, never a field that supplies a test result. The trace therefore matches element-for-element at everything canon specifies.

## Item 5 — producer question (CORR-05 test), value by value
- Gate inputs: target type (target data, supplied by caller-side data), object state (+8 field — written by the acceptance dispatch inside this very function and by the check's state:=2; a state field, not a result cache), source threshold (+0xa8 data). All are canon data fields, not computed results. OK.
- accepted: PRODUCED on the path by the acceptance_test dispatch at the canon point. No stored field read. OK.
- Check result per item: PRODUCED by check_proc_state_and_plane's real computation (fresh record → build_frustum → frustum_test dispatch). OK.
- Frustum record contents: PRODUCED by RectangleClip::build_frustum from the clip's geometric data via ClipPlane::from_points. OK.
- Frustum-test result: PRODUCED by the frustum_test dispatch at the canon point. OK.
Every value the gate/check consumes is now either canon input data or computed on the path the canon way. The CORR-05 defect (Default-false stored results, never assigned) is gone.

## Item 6 — caller gap
Canon callers FUN_00437dc0 (f3blk_00420000_o2.cpp:43516+, scene walk over the global manager) and FUN_006138e0 (f3blk_00600000_o2.cpp:12086) verified present in canon. Port grep: process_target_if_eligible / check_proc_state_and_plane have NO callers outside shadow_scene.rs. Judgment: this does NOT block these two rows. The rows' own traces are the callee bodies; the callers are separate canon functions with their own rows, still unimplemented. CORR-06's revert cause was the missing producer, not the missing caller; the producer now exists. (Whether the FILE shadowscenenode.cpp can be declared complete depends on those caller rows and the file's other rows — coordinator's check, outside this lane's verdict.)

## Tests (own run, 2026-12-07 19:40-19:45 JST)
- Local clone: `git clone --local` of vv-60/work into ra-68/work (head b499117, no network). Command: `cargo test -p fo3_render shadow` under flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=ra-68/target (deleted after the run; log kept at ra-68/test.log).
- Result: lib unittests 10 passed / 0 failed; integration tests/shadow_stability.rs 1 passed / 0 failed. VV-60's reported 10/10 + 1/1 CONFIRMED exactly.
- Test quality (all 7 new tests read): they pin branches, not just the happy path —
  - plane: normal/constant + all three which_side outcomes (1/2/0).
  - corners: all four corner positions in canon index order + cache hit.
  - frustum branches/masks: both windings (plane 0 normal exact negation across branches, hand-computed plane 2 normals), mask 0x3d, plane 1 left default, edge-flag bit clearing (0x3d & !4 & !0x10).
  - frustum cache: early-out returns the cached frustum even after extents change; a different point rebuilds.
  - check branches: types 3/1 pass with NO frustum-test call recorded; None entry passes; non-intersect passes with the judge observing mask 0x3d and state untouched; intersect fails the check and sets state 2.
  - gate/rejection: types 1/3 never dispatch; nonzero state blocks; threshold not exceeding state blocks; rejection → state 2, payload word 7 recorded at the dispatch, check list NOT walked; missing inner record is a no-op.
  - acceptance walk: in-order, type-2 entry skipped, break at first failing check (2 frustum calls, third scripted result never consumed), state ends 2; all-pass variant leaves state 1.

## Verdicts (2026-12-07 19:45 JST)
- ROW A — 00ae2490 (ProcessTargetIfEligible gate): **PASS**. Gate condition, dispatch points (acceptance test inside the gate before the 1/2 state write; frustum test inside the check after the frustum build), walk order and break semantics all match canon element-for-element. The CORR-05 defect is cured: no stored-field result is read anywhere on the path (crate-wide grep clean), and every consumed value has a producer on the path (item 5). The two virtuals have no concrete body in canon itself (item 4, verified), so trait dispatch at the canon points + the real state field is the complete canon trace for those calls. This row can be re-flipped to 合格.
- ROW B — 00c47150 (CheckProcStateAndPlane): **PASS**. Full trace matches: type 3/1 immediate pass; fresh 0x3f-mask record; item builds the frustum; judged object frustum-tests it; on intersection state := 2 and the check fails. All sub-callees verified element-for-element: build_frustum (cache early-out, both windings, plane 1 never written with its bit always cleared, edge-flag bit clearing, result cached), corners (dirty-flag cache, canon index order), ClipPlane ctor (normal = cross(b−a, c−b), constant = normal·a), which_side (2/1/0 on canon's conditions). The one deviation from a literal reading — the port's if-let guard on the source's inner record where canon dereferences unconditionally — never fires on any path reachable from the gate and is a modelling guard, not a trace difference.
- File-level consequence: with both rows PASS, shadowscenenode.cpp's re-completion path is OPEN. Remaining blockers are outside these rows: the canon caller rows (FUN_00437dc0 scene walk, FUN_006138e0) have no port counterparts yet, and the coordinator must check the file's other rows before scheduling the merge of b499117.
- Lane closed: no port code modified, no ledger touched. Scratch: ra-68/work (clone) + ra-68/test.log; private target dir deleted.
