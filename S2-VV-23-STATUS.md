# S2-VV-23 STATUS — verification lane (persistent, fixed role)

File: src/havok/physics/vehicle/wheelcollide/linearcast/hkpvehiclelinearcastwheelcollide.cpp
Ledger: audit/chunks/ledger-G342.tsv — 19 data rows; 18 queue rows (関数がない未実装) + 1 out-of-scope row (00923470 _strrchr thunk, 現代化層 — not in my queue, not verdicted).
Canon: f3_decomp/src/havok/physics/vehicle/wheelcollide/linearcast/hkpvehiclelinearcastwheelcollide.cpp (1882 lines, read in full).

## Evidence chain (draft location)
- Census: step2-scratch-nextwave-b058/rows.json (family HAND, all 18 rows listed).
- Draft code: scratch crate step2-scratch-nextwave-b058/crate/src/b058_linear_cast.rs + b058_linear_cast2.rs, PLACED into git tree vm-drafts/b058 @ d1c18ec ("B058 draft integration") at crates/fo3_physics/src/b058_linear_cast.rs / b058_linear_cast2.rs (identical to scratch except import path crate::→fo3_gamebryo_core:: for b058_point3_interp). Tests: crates/fo3_physics/tests/b058_tests_b.rs.
- My clone: ~/workspace/openfallout3/vm-drafts/vv-23 via git clone --local from vm-drafts/b058, branch nextwave-b058-draft, base d1c18ec; origin re-pointed to GitHub URL; git identity set. Never push.

## Per-row element-v1 verdicts (canon trace vs draft trace)

### (a) matched as drafted — flip-ready (16 rows)

1. **0079f010 FUN_00e368a0 (hit-target notify-all)** — canon: count=self->m_iEntryCount (+0x20); IF(count); FOR i<count: target=entries[i].m_pTarget; CALL vtbl[0x3f4/4](target, 0). Draft `notify_all_hit_targets`: iterates the entry slice in order, calls the seam with arg 0 for each present target. Order/arg/count all correspond; canon dereferences target unconditionally (null target = UB, out of scope per RULES). MATCH.
2. **00e36120 capsule factory** — canon: kTop.set(0,0,afHeight*0.5,0); kBottom.setNeg4(kTop) (sign-flip all 4); RET new Capsule(kTop,kBottom,fRadius,0.0). Draft `create_capsule_shape`: top=[0,0,h*0.5,0], bottom=-top componentwise (incl. -0.0), radius, extra=0.0. MATCH.
3. **00e361b0 UpdateAllWheels** — canon: numWheels=vehicle->unk1c->unk20; FOR i: status=castQuery(&found,vehicle,i,&output); IF *status!=0 applyHit ELSE noHit; wheelUpdate; results++. Draft `update_all_wheels`: identical order/branch; outcomes recorded in wheel order. MATCH.
4. **00e36250 nearest hit (FUN_00e36250)** — canon: numHits=getNumHits(iWheel); nearest=0; FOR: IF rHit.m_valid: IF !nearest || pHitObj->m_fHitDistance < nearest->m_fHitDistance: nearest=pHitObj; RET nearest. Draft `find_nearest_hit`: valid-only, strict <, first-wins on ties. MATCH.
5. **00e36360 GetTotalHits** — canon: iTotal=0; FOR u8 i<iNumWheels(GetLogicalSize): iTotal+=getNumHits(i); RET. Draft `get_total_hits`: same accumulation order. MATCH.
6. **00e363a0 wheel hit-count** — canon: table=*(this+0x10); offset=(wheelIndex+wheelIndex*2)<<5 (=wheelIndex*0x60); wheel=table[offset]; CALL vtbl[0x28/4](wheel); RET *(wheel+0xd4). Draft `wheel_hit_count`: caller supplies the entry (stride arithmetic is the caller's seam), notify seam called once, then field_at_d4 returned. MATCH at trace level.
7. **00e363d0 linear-cast command builder** — canon: iNumCommands=0; FOR wheel: IF storage: placement-new Collidable(shape,&motionTransform); phantom->RemoveOverlappingBody(); FOR j<overlapping: ++iNumCommands; cmd.A=storage; cmd.B=overlap[j]; cmd.from=translation; cmd.to=m_vTo; cmd.resultBuffer=outputStorage; resultCount=1; resultCapacity=0; startPointResultCount=0; ++outputStorage; ++commandStorage; ++storage per wheel; RET count. Draft `build_linear_cast_commands`: same nesting/order; construct seam gated on has_collidable_storage; remove-overlapping recorded per phantom; buffer_index advances per command exactly as output storage pointer; A recorded as wheel index (storage identity seam). MATCH.
8. **00e36670 RayCastWheelCollide (no-hit output)** — canon: fRestLength=params[wheel].m_fRestLength; shapeKeys=0; contactFriction=fRestLength; valueAt4C=0; contactPosition=wheel.m_vContactPointVelocity; kNormal.setNeg4(hardPointWs); separatingNormal.setXYZ(kNormal) (xyz only); suspensionLength=0; valueAt50=1.0; separatingNormal(3)=fRestLength. Draft `ray_cast_wheel_no_hit`: final separating_normal=[-hp.x,-hp.y,-hp.z,restLength], all other fields identical values/order of effect. MATCH.
9. **00e368d0 SetTargetArg** — canon: count=m_14; m_0c=arg (store BEFORE loop); FOR i<count: t=elem[i].m_00; IF t!=0: t->m_2c=arg. Draft `set_target_arg`: stores arg first, then writes arg into each present target field. MATCH.
10. **00e36900 wheel result wrap** — canon: ws=data+wheelIndex*0x60+0x10; first.FUN_00c7f690(ws,result); first.z=0.0; second.FUN_00c7f640(ws,&first); result->vec=second.vec. Draft `compute_wheel_result`: first_transform → z=0 → second_transform → return. Call order and the z-zeroing position match (helper internals are seams). MATCH.
11. **00e36950 UpdateWheelAabb** — canon: count=unk14; stateIndex=0; IF count>0: DO { FUN_00e367d0(wheel,stateIndex); FUN_00e36700(wheel,stateIndex,&aabb); obj->FUN_00cf24a0(&aabb); ++stateIndex } WHILE(stateIndex<count). Draft `update_wheel_aabbs`: setup→compute→record AABB on target[stateIndex], increment, stop at count. MATCH (wheelIndex is captured by the seams).
12. **00e369d0 CastWheel** — canon input build order: result init call (seam-internal); m_10=DAT_0104da4c; m_14=DAT_0104da4c; tmp=ws->m_vContactPosition; m_10=m_fMaxExtraPenetration; m_14=m_fMaxExtraPenetrationAgainstFixed; m_4c=DAT_0104da48; m_vTo=tmp; m_24=DAT_0104da48; m_20=&DAT_010c476c; m_50=0; shape cast call; IF m_50!=0: context call with &input.m_30, *hitOut=1 ELSE *hitOut=0. Draft `cast_wheel`: preserves the double-write order of pen_a/pen_b (eps_a then penetration overwrite), value_4c/value_24=eps_b, to=contact_position, filter token, hit_flag=0, then seam cast; hit branch notifies context with hit_data (m_30 payload) before returning 1, else 0. MATCH.
13. **00e36ab0 phantom collector** — canon: FOR wheel<wheelCount: phantom=states[wheel].m_pPhantom; IF output.count==(capacity&0x3fffffff): grow via router; append phantom; ++count. Draft `collect_wheel_phantoms`: same capacity test (mask 0x3fff_ffff) before push, grow seam, append in wheel order. MATCH.
14. **00e36c30 SetWheelPhantoms** — canon: numWheels=vehicle->m_data->m_iWheelCount; SetSizeAndGrow(numWheels); FOR i: states[i].m_pPhantom=phantoms[i]; phantoms[i]->FUN_00c90510() (addRef). Draft `set_wheel_phantoms`: resize, assign, inc_ref — same order. MATCH.
15. **00e36cc0 InitializeWheelCollisions** — canon: IF GetLogicalSize()==0: SetSizeAndGrow; FOR i: shape=FUN_00e36120(params[i].m_fMaxFriction, params[i].m_fSphereRadius); listener.chassis=vehicle->getChassis()->getCollidable(); FOR i: FUN_00e367d0; FUN_00e36700(aabb); phantom=new FUN_00cf2cb0(aabb, m_uiWheelCount); states[i].m_pPhantom=phantom; phantom->FUN_00d07de0(&listener). Draft `initialize_wheel_collisions`: same two-phase order; capsule via create_capsule_shape with (max_friction, sphere_radius); phantom construction recorded with its AABB; listener-added recorded; chassis set between phases. MATCH.
16. **00e36e20 CloneWithChassis** — canon: pkNew=new; SetSizeAndGrow(iNumWheels); FOR i: newState.shape=src.shape; shape->addRef; pkPhantom=kNewPhantoms[i]; newState.phantom=pkPhantom; pkPhantom->addRef; pkPhantom->removeListener(&src listener); pkPhantom->addListener(&pkNew listener); pkNew->listener.chassis=kNewChassis.getCollidable() (inside loop); after loop: wheelCount, maxExtraPenetration, maxExtraPenetrationAgainstFixed copied; RET pkNew. Draft `clone_with_chassis`: identical order incl. in-loop chassis assignment and post-loop scalar copies. MATCH.

### (b) fixed by me — needs independent re-audit (1 row)

17. **00e36870 host record notify** — MISMATCH FOUND. Canon: count=*(this+0x14) (independent int field); IF count>0: FOR i<count: records=*(this+0x10) (unsigned int*); value=records[i * 0x18] — pointer arithmetic on unsigned int* ⇒ element stride 24 (0x60 bytes); CALL host->FUN_00c936a0(value). Draft `notify_all_host_records`/`notify_host_records` used element stride 6 (misread 0x18 as byte size of a 6-word record) and derived count from slice length (len/6) instead of the independent count field. FIX: stride 24 elements, explicit count parameter. See Fixes.

### (c) named hold (1 row)

18. **00e36b80 destructor** — HOLD: ledger KEYING DEFECT (REPAIR ROUND 7 / F-N4-K12, recorded in ledger-G342.tsv line 17 difference column): VA 0x00e36b80 keys .rdata data (dword pointer table), not a function body; true body VA not determinable from binary evidence; do not implement or flip at this key; route to identification pass. For the record, the canon-file body text and draft `destroy_linear_cast` DO trace-match (shape removeReference → conditional listener removal when both mem flags nonzero → phantom removeReference, per wheel in order), but per the keying-defect ruling this row is NOT flip-ready at this key.

## Fixes
- DONE in clone vv-23: crates/fo3_physics/src/b058_linear_cast.rs `notify_host_records` — signature changed to take the independent `count: i32`; loop guarded by count > 0; element stride corrected 6 → 0x18 (24 u32 elements, matching canon `records[i * 0x18]` on an `unsigned int*`). Doc comment updated (Japanese, per repo AGENTS.md). No other callers of the function exist in the tree (grep-verified).
- Regression test added: crates/fo3_physics/tests/b058_tests_b.rs `notify_host_records_stride_and_count` (markers at elements 0 / 0x18 / 0x30; count=2 → [11,22]; count=0 → none; count=3 → [11,22,33]).

## Tests
- Scoped VM run (owner pre-authorized): `flock -w 1800 ~/workspace/.cargo-build.lock`, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR=clone/.vv23-target (deleted after the run), toolchain 1.99.1 from rustup bin dir.
- Command: `cargo test -p fo3_physics --test b058_tests_b` → **ok: 8 passed, 0 failed** (build_commands_counts, capsule_shape_values, notify_host_records_stride_and_count, cast_wheel_hit_flag, nearest_hit_rules, ray_cast_no_hit_output, update_all_wheels_flow, total_hits_sum). fo3_physics lib compiled with 5 pre-existing warnings (unrelated, mopp/splitter etc.). FULLTEST not run (stopped by owner order).

## Commit
- vv-23 local commit **9c89932** on branch nextwave-b058-draft (base d1c18ec), 2 files changed. Working tree clean. Never pushed.

## Summary for coordinator
- 18 queue rows: (a) matched as drafted, flip-ready: **16**. (b) fixed by me, needs independent re-audit: **1** (00e36870). (c) named hold: **1** (00e36b80, ledger keying defect — trace matches but key is .rdata, not flippable at this key).
- File is NOT all-flip-ready: rows 00e36870 (awaits re-audit) and 00e36b80 (identification pass) block full-file flip.
- Lane VV-23 remains active, awaiting next file assignment.
