# S2-VV-30-STATUS — verification lane VV-30 (READ-ONLY re-audit; edit/build blocked, see Blocker)

File: src/f3staging/f3blk_004e0000_o2_2.cpp (ledger-G012)
Queue: 4 rows (関数がない未実装): 004e2320, 004e7690, 004f18c0, 004f85a0. 1 現代化層 row 004fecc0 out of scope.
Plain description: このファイルは、物理ワールドの大域生成、参照オブジェクトの追加データ再帰探索、参照への問い合わせ応答生成、参照の物理ボディ生成という、ゲーム内オブジェクトと物理まわりの土台処理を集めた断片群。

## Evidence chain (draft location)
- CENSUS-MASTER.tsv: all 4 VAs "drafted" citing step2-scratch-wv-m46/landed.tsv — but that landed.tsv entry is only a mention of the status-file name S2-NEXTWAVE-B014-DRAFT-STATUS.md, not code (mention-matching).
- TREESCAN.tsv / TREESCAN2.tsv / treescan_unknowns.tsv: all 4 VAs "not_found / record_claims_draft_but_scan_not_found".
- Actual code (verified by reading the .rs files): vm-drafts/b014 @ 8432c5a, crates/fo3_gamebryo_core/src/b014_game_b.rs (find_extra_recursive, refr_query) and b014_game_c.rs (update_global_position, create_physics_body). B014 draft lane labelled all 4 rows 部分 (partial).
- Clone made: ~/workspace/openfallout3/vm-drafts/vv-30 (git clone --local from b014, branch nextwave-b014-draft, HEAD 8432c5a, origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git, identity set). No push.

## Blocker (execution-risk flag)
The exec result that completed the clone was delivered with a system security notice: the clone's content failed an execution-risk check; do not run/clone/checkout/build/test/git inside it, do not edit it; plain file viewing only, and ask before any such processing. Accordingly this lane did READ-ONLY trace verification only (canon + b014 source read as text). No edits, no cargo tests, no commit were performed in vv-30. Fixes/tests/commit below are therefore pending an explicit go-ahead to process the clone (the task brief's owner pre-authorization of 2026-12-07 14:57 for git/edit/build/test in project clones is noted and is for the parent/owner to reconcile with this flag).

## Element-v1 trace records (canon vs port)

### 004e2320 — update_global_position (b014_game_c.rs) — class (a)
Canon: position := DAT_0108ec68 (copy); DAT_0107152c := 0; DAT_01071564 := FUN_004e1e00(&position); if DAT_00f4faa8 > 2048.0f { DAT_00f4faa8 := 2048.0f }.
Port: position := state.position (the port state struct's field for that global); state.flag := 0; state.cached_world := lookup_world(&position); if state.value > 2048.0 { state.value := 2048.0 }.
Element match: copy → zero → lookup-call-result assign → f32 compare >2048.0 → clamp assign, same order, same constant. Callee represented 1:1 by the lookup closure. RefPointer refcount side effects of the canon assignment are memory-management layer, not game-visible computation.

### 004f18c0 — refr_query (b014_game_b.rs) — class (a)
Canon: if out==0 ret; out.unk00:=0; if req==0 ret; t:=unk18.Get(); ebp:=t.unk0c; flag:=false; switch(req.unk0c): case1: if t.FUN_004e6b10() flag:=true, fallthrough; case3/5: if req.unk08==t.FUN_004d4c00() || flag { out.unk00:=DAT_00f4a768; out.unk08:=ebp; out.unk0c:=6; out.unk04:=0; out.unk10:=0 }; case6: if req.unk08==ebp { out.unk00:=DAT_00f4a768; r:=FUN_004eb8f0(); out.unk08:=ebp; out.unk0c:= r?8:9; out.unk04:=0; out.unk10:=0 }; default: nothing.
Port: out.value:=0 (out is &mut, null case unrepresentable); req None → return; ebp:=seam.base_ptr() (= Get()+unk0c field read); flag:=false; match branch: 1: if seam.case1_extra() flag:=true; then same guard req.match_value==seam.query_id() || flag and same assignment order (value, base, code=6, field04=0, field10=0); 3|5: identical body; 6: guard match_value==ebp, then value:=global, r:=seam.case6_check(), base:=ebp, code:= r?8:9, field04=0, field10=0 — same call placement (check called after first assign, before base assign); default: nothing.
Element match: every condition, short-circuit order (query_id() evaluated as left operand of || before flag), assignment order and constants 6/8/9/0 match. Callees 1:1 seams.

### 004e7690 — find_extra_recursive (b014_game_b.rs) — class (c) HOLD
Canon: extra:=&extra40; result:=extra.FUN_0040a4c0(0x2a); if !result { holder:=extra.FUN_0040aac0(); if holder && holder.FUN_004237e0() { parent:=holder.FUN_004237e0(); result:=parent.FUN_004e7690(); } } ret result. NOTE: FUN_004237e0 is called TWICE (condition + assignment).
Port: result:=chain.get_typed(0x2a); if some ret; if let Some(parent):=chain.holder_parent() { return find_extra_recursive(parent) } ; None.
Mismatch: the port seam holder_parent() merges FUN_0040aac0 and FUN_004237e0 into one call and calls the parent getter ONCE; canon calls it twice, and the two-step null checks (holder null, then parent null) are conflated. Call count/order therefore not 100%.
Fix needed (not applied — clone processing blocked): split the seam into holder lookup + parent getter, invoke the parent getter twice in canon order (check, then take), recurse on the second result.
Hold reason: fix requires editing/building inside the flagged vv-30 clone; awaiting go-ahead.

### 004f85a0 — create_physics_body (b014_game_c.rs) — class (c) HOLD
Canon order: bound:=bounds.FUN_0040cdd0(); if !cell ret; world:=(cell.flags&1)? cell.world.FUN_00410f00() : DAT_01071564; if !world ret; FUN_004ebb30(1.0f); node:=GetScene(); node.scale:=(float)fabs(1.0f); GetScene().FUN_008264c0(update); transform:=FUN_004e7c10() (result unused, call only); GetPosition() (result discarded); ext:=bound.extent; half_i:=(float)(ext_i * DAT_00dbe7c0) [double constant, double multiply, then cast]; box:=new FUN_00916750(half, DAT_00f7ad9c); aux:=new Aux; shape:=new FUN_00915f80(box,aux); info.shape:=shape; info.motion:=7; q.FUN_00837260((char*)GetScene()+0x34); pos:=GetPosition(); position_i:=(float)(pos_i * DAT_00dbe7c0); info.filter:=0x50015; info.position:=position; info.rotation:=(q.x,q.y,q.z,q.w); body:=new FUN_004f06c0(info); coll:=new Collision(GetScene()); extra:=new FUN_00aa5fa0; extra.flags|=2; GetScene().FUN_00824920(extra); coll.FUN_008da000(body); body.FUN_008f9c30(GetScene(),0); if body body.AddWorld(world).
Port matches (in code, in order): cell-absent return; world branch on flags&1 (cell_world vs global); world==0 return; half=extent*factor; position=pos*factor; motion=7; filter=0x50015.
Mismatches:
 1. Canon calls bounds.FUN_0040cdd0() FIRST, before the cell check, and never null-checks bound; port takes bound_present: bool and returns None on !bound_present before the cell check — an added guard and the retrieval call absent.
 2. prepare_scene() merges five canon steps (FUN_004ebb30(1.0f); scale:=fabs(1.0f); FUN_008264c0(update); FUN_004e7c10(); discarded GetPosition()) into one seam call — not element-visible in port code.
 3. Scaling arithmetic: port multiplies f32*f32; canon multiplies by the double constant DAT_00dbe7c0 in double precision and casts to float — rounding/overflow semantics differ.
 4. Box construction seam create_box_shape(half) does not pass the canon second argument DAT_00f7ad9c, and the aux/shape wrapper construction is inside the seam.
 5. create_body(&info, world) merges the whole tail sequence (body ctor, Collision ctor, extra ctor + flags|=2 + scene attach, coll.FUN_008da000(body), body.FUN_008f9c30(scene,0), AddWorld) into one seam call.
Fix needed (not applied — clone processing blocked): compute half/position as (ext as f64 * SCALE_D) as f32 with the canon double constant value read from canon data; split prepare_scene/create_body seams to the canon call sequence; move bound retrieval before the cell check without an added null guard.
Hold reason: same clone-processing block; also the exact f64 value of DAT_00dbe7c0 must be taken from the canon binary data, not guessed.

## Tests
- Scoped tests run by this lane: 0 (cargo execution inside the flagged clone is prohibited by the security notice; FULLTEST remains stopped per owner order regardless).
- Prior draft-lane record (not a verification result): B014 run reported fo3_gamebryo_core b014 tests 18 passed / 0 failed within its 48-test B014 total.

## Commit
- None. vv-30 HEAD remains the cloned base 8432c5a. No push (never authorized for this lane).

## Totals
- (a) matched as drafted (flip-ready, subject to the VERIFICATION.md gate incl. scoped tests still to run): 2 — 004e2320, 004f18c0
- (b) fixed/implemented by this lane: 0
- (c) named holds: 2 — 004e7690 (parent-getter call count/seam split), 004f85a0 (bound-call order/guard, merged prepare/body seams, f32-vs-double scaling, missing box constant)
