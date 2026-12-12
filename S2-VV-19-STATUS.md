# S2-VV-19 STATUS — verification lane VV-19
- File: src/bsshader/shadowscenelight.cpp (ledger-G008, 18 queue rows, all 関数がない未実装）
- Started: 2026-12-07 16:07 JST. VM only; no PC use.
- Evidence chain: ledger ~/workspace/openfallout3/audit/chunks/ledger-G008.tsv lines 4,9,32,91,92,235,239,240,241,242,243,244,245,246,247,248,249,406 → census step2-scratch-nextwave-b055/rows.json (same 18 rows) → draft lane S2-NEXTWAVE-B055-DRAFT-STATUS.md: drafts in vm-drafts/b055 @ e6a089b, crates/fo3_gamebryo_core/src/b055_shadow_list.rs (174 lines) + b055_shadow_light.rs (221 lines). Draft code EXISTS (verified by reading both files in my clone). Draft lane self-classification: 10 実装 / 7 部分 / 1 HELD-implemented (line 248).
- Clone: ~/workspace/openfallout3/vm-drafts/vv-19, git clone --local from b055 (branch nextwave-b055-draft, HEAD e6a089b), origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git, git identity sofia-gros <sofiagros4@gmail.com>. Never pushed.
- Canon: f3_decomp/src/bsshader/shadowscenelight.cpp read in full (all 18 bodies located in-file).

## Element-v1 comparison (canon trace vs draft), per row

### (a) matched as drafted — flip-ready (8 rows)
- L4 00469c50 PopFront (b055_shadow_list.rs RefList::pop_front): canon pkNode=head; head=head.next; IF head THEN head.prev=0 ELSE tail=0; element=pkNode.element (copy before release); ReleaseRefCountedNode; count--; RET element. Draft: identical order/branches; element moved out of taken node before count--. Null-head deref in canon = UB, out of scope.
- L9 0058b9a0 PopBack (pop_back): mirror image, identical trace.
- L32 00ab43e0 RemovalList remove-at-position (remove_at): canon head→position=next, RemoveHead; tail→position=0, RemoveTail; else previous/next read, position=next, relink prev.next/next.prev (each IF present), element copy, FreeItem, --count. Draft identical (head/tail delegate to pop_front/pop_back, whose traces match L4/L9).
- L91 00af0700 remove-element (remove_element + find_pos): canon kPos=FindPos(element) (head-order walk, RefPtr == ); RET kPos ? remove_at(kPos) : element. Draft identical (T: PartialEq models handle identity).
- L92 00af07e0 ActivatePending (activate_pending): canon IF pending.count>0 THEN result=pending.PopBack(); active append-tail(result); RET result (default empty otherwise). Draft identical.
- L235 00b1df20 ComputeLightAttenuation (compute_light_attenuation): canon IF pkLight==ignore || flag(+0xec)==1 RET 0.0 (no store); color=light.color; color*=dimmer; stored=1.0; IF use_distance(+0xf4): fd=Length(point-pos)/radius; fd=MinF(1, fd<0?0:fd); stored=1-fd*fd; stored=MaxF(r,MaxF(g,b))*stored; RET stored. Draft identical order/constants. (Canon Length uses double sqrt; draft f32 sqrt — precision detail inside the same formula, noted.)
- L247 00b21da0 ShadowSceneLight ctor defaults (shadow_scene_light_defaults): canon assignment order param3=0,param4=0,flag1=true,param5=0,skip=F,flag0=F,flag2=F,pip=F,enabled=0,ptrs=0,MatrixIdentity,spotlight read default(100)→flag1(volatile)=false→spotlight(volatile)=default,flag3=F,flag4=F,shadow_light_data=1.0,ptrs=0,param1=0,param2=1,frustum_init=F,memset frustum=0. Draft struct carries every non-trivial value in the same order (flag1 true→false overwrite and spotlight read-then-store preserved); all remaining canon fields are 0/false/null, represented by construction defaults.
- L248 00b220e0 scalar deleting destructor (scalar_deleting_destructor, census HELD/DTOR-SCALARDEL-B): canon destroy this; IF flags&1 free(this,0x250); RET this. Draft identical (size passed as argument, 0x250 at call site).

### (b) partial in draft — implementing from canon trace in this lane (needs independent re-audit)
- L239 00b20af0 ClearShaderPropRefs: draft has ONLY the range helper is_shader_prop_in_range (1..=11 ✓ vs canon IsShaderPropRange_b20af0 t>=1&&t<=11). Canon body also walks list at +0x138 (advance next BEFORE processing item), per item prop at +0xa8, if range-match clears prop+0x38, finally head=0. → implement walk (vv19_shadow_misc.rs).
- L240 00b20b40 ShadowUpdate FUN_00b9e970: draft has ONLY IsLightingShader helper (1..=11 ✓). Canon full body (frustum cull over 6 planes, cube-face fallback, distance fade for dimmer/shadow, alpha multiply, param1 blend, dirty-marking state-change block, texture release) present in canon file. → implement (vv19_shadow_update.rs).
- L241 00b21180 ShadowPass FUN_00b9f780: draft has ONLY shadow_matrix_translation (the _41/_42/_43 dot products ✓ vs canon). Full body present in canon. → implement (vv19_shadow_pass.rs).
- L242 00b215a0 ShadowSceneLight-class destructor: draft has ONLY TEARDOWN_FIELD_ORDER name list (order verified = canon order, but a name list is not behaviour). Canon body present. → implement ordered teardown (vv19_shadow_misc.rs).
- L243 00b21960 AddGeometry: draft has ONLY IsShader504 chain walk is_type_in_chain (✓ vs canon while(type){if type==target ret true; type=parent} ret false). Canon AddGeometry body present (shader cast gate, state/property type (unsigned)(type-1)<=10, search from pIter-or-head, move-before + process on match, else if !flag(12) || type==4 holder-append path). → implement (vv19_add_geometry.rs).
- L244 00b21ab0 ProcessShadowObject: draft has entry predicate process_entry_skips ✓ (is_light_node || ~bit23==0) + should_recurse_child ✓, but no walk/frustum test/recursion. Canon body present. → implement (vv19_shadow_walk.rs).
- L245 00b21ba0 AddShadowObject: draft has add_entry_needs_distance_test ✓ (bit11==0) + should_recurse_child ✓, no walk. → implement (vv19_shadow_walk.rs).
- L246 00b21c80 fence ensure FUN_00b9fba0: draft has ONLY fence_needs_creation predicate ✓. Canon body: if fence==0 { create(0); SetName("fence") } register into list at +0xe0; *(+0x138)=*(int*)(+0xe0). → implement (vv19_shadow_misc.rs).
- L249 00b22110 AddObject: draft has NO AddObject code (shares only the L244/L245 predicates). Canon body present. → implement (vv19_shadow_walk.rs).
- L406 00b5a5c0 LightView::RenderFaces: draft has ONLY face_bit ✓ (0→1,1→2,2→4,3→8,4→16,5→32, other→0; canon switch has no default so uiFaceBit stays 0 ✓). Canon full 6-face loop present. → implement (vv19_render_faces.rs).

### (c) named holds: none so far.

## Work log
- 16:07–16:20 read RULES/VERIFICATION, ledger, census, canon (full), draft status, both draft files; clone set up.
- Implemented (b) rows in new files under crates/fo3_gamebryo_core/src/: vv19_shadow_walk.rs (L244/L245/L249), vv19_shadow_misc.rs (L239 walk, L246 fence, L242 teardown), vv19_add_geometry.rs (L243), vv19_shadow_pass.rs (L241), vv19_shadow_update.rs (L240), vv19_render_faces.rs (L406), vv19_tests.rs (9 tests); lib.rs registered. All files ≤400 lines, Japanese doc comments per repo AGENTS.md.
- Scoped tests (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=.vv19-target inside clone, deleted afterwards):
  - cargo test -p fo3_gamebryo_core vv19 → 10 passed / 0 failed.
  - cargo test -p fo3_gamebryo_core b055 (regression on draft rows) → 15 passed / 0 failed.
  - Warnings in build output are pre-existing (other files); none from vv19_* files.
- Commit: 43464fd "VV-19 verification fixes: shadowscenelight.cpp partial rows implemented from canon trace" (local only, never pushed). Working tree clean; private target deleted.

## Final classification (18 rows)
- (a) matched as drafted, flip-ready: 8 rows — L4, L9, L32, L91, L92, L235, L247, L248.
- (b) fixed/implemented by VV-19, needs independent re-audit (NOT flip-ready): 10 rows — L239, L240, L241, L242, L243, L244, L245, L246, L249, L406.
- (c) named holds: 0.
- File NOT fully flip-ready: 10 rows await independent re-audit per the judge≠implementer rule.
- Lane VV-19 idle, awaiting next file assignment from coordinator.
