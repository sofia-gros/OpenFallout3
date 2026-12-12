# S2-RA-40-STATUS — independent re-audit lane RA-40 (判定者≠実装者; did not write the code)

File: src/f3staging/f3blk_004e0000_o2_2.cpp (ledger-G012)
Rows judged: 2 — 004e7690 (find_extra_recursive), 004f85a0 (create_physics_body), final form at commit 0aff76f in vm-drafts/vv-30f.
Plain description: 参照オブジェクトの追加データ再帰探索と、参照の物理ボディ生成という2関数の、修正レーン VV-30F による最終形を、正典と要素単位で独立に再判定した記録。

## Execution-risk flag note
The exec result that completed the ra-40 local clone carried an execution-risk notice attached to this project's own output. Per the owner's explicit pre-authorization (2026-12-07 14:57 JST; builds/tests/git on this project's worktrees are pre-authorized) and the standing AGENTS.md rule, the flag is noted here and work continued; the lane did not park. (Same handling as VV-30F.)

## Method
Canon re-derived by this lane directly from f3_decomp/src/f3staging/f3blk_004e0000_o2_2.cpp (004e7690 body lines 144–181 region; 004f85a0 body, Target::FUN_004f85a0) and cross-checked against the ledger-G012.tsv trace rows for both VAs. Port read at 0aff76f: crates/fo3_gamebryo_core/src/b014_game_b.rs (find_extra_recursive, ExtraChain/ExtraHolder seams) and b014_game_c.rs (create_physics_body, BodyCreateSeam), plus tests/b014_vv30f.rs. Verdicts rest on the variable/computation trace (condition evaluation + order, call order and counts, side effects, constants), not on test greenness.

## Constant verification (independent, this lane — not taken from VV-30F)
- Double scale (canon DAT_00dbe7c0), TWO independent chains, both re-run by this lane:
  1. units.json symbol map: f3_decomp/build/units.json — symbol `__real@3fc249c8e0000000` maps to address 0x00dbe7c0 (found in units 150/159/161/185/219/244 symbols by this lane's own scan).
  2. Canon binary bytes: playercam-work/Fallout3.exe (the VM-side canon copy named in S2-VV-30F-STATUS.md), PE parsed by this lane (imagebase 0x400000): VA 0x00dbe7c0 lies in .rdata, file offset 0x9bd1c0, bytes `00 00 00 e0 c8 49 c2 3f` → f64 bits 0x3fc249c8e0000000 = 0.1428767293691635. Chains agree exactly.
  Port: `BOUND_SCALE: f64 = f64::from_bits(0x3fc2_49c8_e000_0000)` — identical bits. ✓
- Box second argument (canon DAT_00f7ad9c): canon binary, VA 0x00f7ad9c lies in .data, file offset 0xb78f9c, bytes `cd cc 4c 3d` → f32 bits 0x3d4ccccd = 0.05000000074505806 (this lane's own PE read).
  Port: `BOX_RADIUS: f32 = f32::from_bits(0x3d4c_cccd)`, passed as create_box's second argument. ✓
- Derived check: 7.0 × 0.1428767293691635 = 1.0001371055841446 (f64), cast to f32 = 1.0001370906829834 — consistent with the integration test's asserted 1.0001371 within 1e-6.

## Row 004e7690 — find_extra_recursive — PASS
Canon trace: result := extra.get_typed(0x2a); if !result { holder := extra.holder_lookup(); if (holder && holder.parent_getter()) { parent := holder.parent_getter(); result := recurse(parent) } }; return result. Parent getter called TWICE; second call only if the first is truthy (short-circuit &&); holder-null short-circuits before any parent call.
Port final trace: result := chain.get_typed(0x2a); if Some, return it (no intervening side effects — equivalent to canon's fall-through return); holder := chain.holder() (own None check); if holder.parent().is_some() { parent := holder.parent(); if Some(parent) { return recurse(parent) } }; return None.
Element verdicts: get_typed argument 0x2a ✓; holder lookup separate seam, called once ✓; parent getter call count 2 on the found path, 1 on the parent-absent path, 0 when holder absent ✓; short-circuit order preserved (second call gated on first returning Some) ✓; recursion target = second call's result ✓; return value = recursion result / original result / None matching canon's result variable in all paths ✓. The merged holder_parent() seam of the draft is gone (grep-verified: no holder_parent / FUN_ / DAT_ identifiers remain in either port file).

## Row 004f85a0 — create_physics_body — PASS (all five VV-30 sub-items)
Canon trace (from the canon body read by this lane): bound := bounds.retrieve(); if !cell return; world := (cell.flags&1) ? cell.world() : global_cached; if !world return; prepare(1.0f); node := GetScene(); node.scale := (float)fabs(1.0f); GetScene().update(); transform := compute_transform() (unused); GetPosition() (discarded); ext := bound.extent; half_i := (float)(ext_i × DOUBLE); box := new Box(half, BOXARG); aux := new Aux; shape := new Shape(box, aux); info.shape := shape; info.motion := 7; q.build((char*)GetScene()+0x34); pos := GetPosition(); position_i := (float)(pos_i × DOUBLE); info.filter := 0x50015; info.position := position; info.rotation := (q.x,q.y,q.z,q.w); body := new Body(info); coll := new Collision(GetScene()); extra := new Extra; extra.flags |= 2; GetScene().attach(extra); coll.attach(body); body.scene_call(GetScene(), 0); if (body) body.AddWorld(world).
Port final trace: extent := seam.retrieve_bound() FIRST; if !has_cell return None; world := (cell_flags()&1 != 0) ? cell_world() : global_world param; if world == 0 return None; prepare_unit(1.0); set_scene_scale(1.0f32.abs()); update_scene(); compute_transform() (result unused); position() with result discarded (call #1); half_i := (extent_i as f64 × BOUND_SCALE) as f32; box_id := create_box(half, BOX_RADIUS); aux_id := create_aux(); shape := wrap_shape(box_id, aux_id); rotation := build_rotation(); pos := position() (call #2); position_i := (pos_i as f64 × BOUND_SCALE) as f32; info := { shape, motion: 7, filter: 0x50015, position, rotation }; body := construct_body(&info); collision := construct_collision(); extra := construct_extra(); set_extra_flag2(extra); attach_extra_to_scene(extra); attach_collision_to_body(collision, body); body_scene_call(body, 0); if body != 0 { add_world(body, world) }; return Some(info).
Sub-item verdicts:
1. Bound retrieval first, draft's added bound_present guard removed (parameter deleted from the signature) ✓ — no added null guard; retrieval precedes the cell check exactly as canon.
2. prepare_scene split into the five canon elements in order: prepare(1.0) → scale := fabs(1.0) → update → transform (unused) → discarded GetPosition ✓, each element-visible as its own seam call in port code.
3. Double-precision scaling: (value as f64 × BOUND_SCALE) as f32 for both half-extents and position ✓ (was f32×f32 in the draft; the scale_factor seam is gone, grep-verified). Constant proven above.
4. Box construction passes the proven second argument BOX_RADIUS ✓; aux creation and shape wrapping are separate seam calls in canon order (box → aux → wrap) ✓.
5. create_body split into the canon tail sequence: construct_body → construct_collision → construct_extra → set_extra_flag2 → attach_extra_to_scene → attach_collision_to_body → body_scene_call(body, 0) → add_world only if body != 0 ✓ — order, arguments and the single guard's placement (AddWorld only; scene_call unconditional, as canon) all match.
Also matching (carried from the draft, re-verified): world branch on flags&1, world==0 return, motion = 7, filter = 0x50015, rotation built before the second position take, position taken twice total (once discarded, once for info). Canon's half-extents Vec4 w component is uninitialised in the original (undefined behaviour, out of scope per RULES); the port's [f32; 3] representation is not a mismatch.

## Test leg (this lane's own run, fresh LOCAL clone ra-40 of vv-30f @ 0aff76f)
Under `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR (deleted after the runs), rustup toolchain 1.99.1 bin prepended to PATH:
- `cargo test -p fo3_gamebryo_core b014` → 18 passed / 0 failed. (Matches VV-30F's claimed baseline 18/18.)
- `cargo test -p fo3_gamebryo_core --test b014_vv30f` → 2 passed / 0 failed: find_extra_calls_parent_getter_twice (asserts exactly 2 parent calls on the found path, 1 on the absent path, recursion result), physics_body_call_sequence_and_scaling (asserts the full seam log in canon order — bound first, prep/scale/update/transform, box with radius, aux, wrap, rotation, body/coll/extra/flag2/attach_extra/attach_coll/scene_call0/add_world — plus motion 7, filter 0x50015, and the double-precision result 1.0001371; and bound-first on the no-cell path). (Matches the claimed 2/2.)

## Totals
- PASS: 2 — 004e7690, 004f85a0
- MISMATCH: 0
- Holds: 0

## Merge-readiness statement
Both re-audited rows PASS. Together with VV-30's class-(a) verdicts on 004e2320 and 004f18c0 (whose missing test leg VV-30F completed and this lane's own b014 18/18 run re-confirms), the file src/f3staging/f3blk_004e0000_o2_2.cpp is 4/4 merge-ready.
No ledger rows flipped, no code fixed, nothing pushed by this lane.
