# S2-GEN-ACC-5-IMPL STATUS
Lane: S2-GEN-ACC-5-IMPL (ACC-5 slice: f3blk_00580000 7 + f3blk_00660000 7 + f3blk_004c0000 7 + f3blk_00900000 7 + f3blk_00740000 6 + f3blk_00420000 6 + f3blk_00700000 6 + f3blk_005a0000 5)
Worktree: A:\Project\openfo3-s2-w31, branch port/s2-w31, HEAD 2062aec803fe3837475e97f42797c72d52d0bb17 verified, tree clean (git status --porcelain empty).
Exe: VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 re-verified cca1519163124089e768cfe336c416a5 OK.
Scratch: ~/workspace/openfallout3/step2-scratch-gen-acc-5/
SLICE-SIZE NOTE: the brief says "49-row slice definition, 28 generation-ready". The measured slice (PREP-REPORT §6 + classid.tsv slice=ACC-5) is **51 rows**: IDENTIFIED 28 / PROBABLE 11 / UNIDENTIFIED 12. The 28 generation-ready figure reproduces exactly; the 49 does not (ACC-4 was 49 — likely a carry-over). This lane implements the measured 51-row slice and records the discrepancy here rather than silently dropping 2 rows.
CLASSID (step2-scratch-classid-acc/classid.tsv): IDENTIFIED 28 / PROBABLE 11 / UNIDENTIFIED 12.

## Pre-coding verification (all done before any code was written)
- Canonical ledger recheck (audit/chunks/ledger-*.tsv, VA-keyed, field 5 = verdict): ALL 51 candidates are 関数がない未実装, port_location -. None already-合格. Full SIGs + bodies saved in scratch precheck.json (precheck.py; S011 VA-format quirk fixed by VA-match — all 7 S011 rows verified 未実装 individually).
- Own exe sweep (scratch precheck.py, capstone on exe bytes): all 51 bodies re-derived; every skeleton+parameter matches prep/classid exactly. Width notes from the binary: S002:70 movzx WORD [ecx+0xe]; S002:576 movzx WORD [ecx+0x174]; S005:191 movzx BYTE [ecx+0x1c]; S012:238 movsx BYTE [ecx+0]; S012:266 movzx BYTE [ecx+0]; G019:106 fldz ret 8 (2 stdcall args); G025 trio lea [ecx+0x98]/[ecx+0x98]/[ecx+0xa0].
- Tree grep (git grep on w31): no landed BSFaceGen* / hkpRigidBody / hkpShapePhantom / FloatAction / BSTempEffect accessor types (hits only in rtti_objects.rs name tables). ActorState, MiddleHighProcessState, BaseProcessState already exist in fo3_combat::ai_process (ACC-1R/2/3/4) and are EXTENDED here; menu constants append to fo3_ui::menu_accessors (ACC-4 file).

## PROBABLE confirmations (executed this lane; scratch confirm_vtables.py / confirm_land.py, binary-first)
- S002:126 (0x00424320, mov eax,[ecx+0x1a0]) → CONFIRMED MiddleHighProcess. Slot-neighbour comparison: in the HighProcess/MiddleHighProcess primary vtables the VA sits at slot 463 whose neighbours are the process cluster (slot 465 = 0x0043bd00, the IDENTIFIED MiddleHighProcess row S002:556 reading the adjacent field +0x1a4; slot 464 = 0x0073b460 process region). In Character's vtable (slot 122) the neighbours are scattered unrelated functions (0x004f5430/0x006f8f30/0x004e82d0/0x00728ef0) — an identical-body fold. Adjacent-field pair +0x1a0/+0x1a4 in MHP is decisive.
- G018:116 (0x0070c910, mov eax,[ecx+0x194]) → CONFIRMED Actor. Actor primary vtable slot 180, neighbours slot 182 = 0x0070c920 (the IDENTIFIED Actor row G018:117, adjacent field +0x198) and actor-region slots 178/179/181. The TESNPC presence is a col_offset=48 base-subobject vtable (27 entries, form-side functions 0x005556b0/0x0054de40/0x00830d20) — a fold, per the ACC-1R S023:150 reasoning. Unique primary-vtable defining owner = Actor.
- G025:122/123/124 (lea trio 0x0090afa0/afb0/afc0, +0x98/+0x98/+0xa0) → CONFIRMED hkpEntity line (implemented on HkpRigidBodyState). The specified header match against the exe-generated Havok reflection headers (f3_decomp/include/havok, generated from this exe's reflection data): hkpEntity (base of hkpRigidBody) has exactly the adjacent pointer members m_pEntityUserData at +0x98 and m_pShape at +0xa0; the only other +0x98 candidate in the file's family, hkpPhantom, has no member starting at +0xa0 (its +0xa0 is inside its listener array), so the coherent +0x98/+0xa0 pair matches the entity layout only. The two distinct +0x98 functions are two original functions returning the same member address (entity-line and rigid-body-line copies); both are implemented as separate methods. Precedent: the IDENTIFIED G025:153 (+0xe0, also an hkpEntity member — the embedded motion) is owned by hkpRigidBody in this file.
- S005:4/5/6 (land trio 0x004c0150/160/170, fld [ecx+0x28/+0x3c/+0x38]) → CONFIRMATION INCONCLUSIVE → EXCLUDED. The specified one-more-hop trace executed: the trio has no direct call sites; its only callers are tail-jumps from FUN_004d4f20/60/a0, which set ecx = [ecx+0xd8] (a stored pointer of the land-cluster object whose this is [global 0x0107a0d8]+0x34) gated by flag bits of [ecx+0xdc]. The hop names the source field (+0xd8) but no binary evidence names the pointee's class (the +0xc0 pointee of the same object was proven TESWorldSpace in ACC-1R; the +0xd8 pointee is a different object with floats at +0x28/+0x38/+0x3c). Never guessed.
- S005:192 (0x004d2b20, mov al,[ecx+0x1f]) → CONFIRMATION INCONCLUSIVE → EXCLUDED. The specified trace executed: at the FUN_004ce6b0 sites ecx = [eax+0x14/0x10/0xc/0x8/0x4/0x0] where eax = [[esi+0x28]+ebp] — the pointees are elements' pointer fields of an array-of-structs member; at the FUN_004d0820 sites the same pattern via [ebx+0x28]. The eax field load traces to a container element, not to a named object type; no RTTI name is reachable. Never guessed.
- G025:27 (0x00902500, mov eax,[ecx+0x18c]) → CONFIRMATION FAILED → EXCLUDED. The specified header match executed: +0x18c is not a member start in the hkpWorldObject (size 0x8c) or hkpEntity layouts — it falls inside hkpEntity's embedded motion sub-object (motion base +0xf0, offset +0x9c, inside the swept-transform/delta-angle region), i.e. the match does not identify a member or single out an owner; the sole call site is a twin-space free function in hkpworld.cpp. Never guessed.
- G025:192 (0x0090efc0, mov eax,22) → CONFIRMATION FAILED → EXCLUDED. The specified step executed: hkpShapeCollection's own primary vtable (0xe7d17c, col_offset 0) has 9 slots (0–8, ending 0x99f040 — the same slot 8 both siblings carry); the returns-22 function appears only as slot 9 in the two sibling shapes hkNiTriStripsShape and hkPackedNiTriStripsShape, i.e. it is NOT introduced at the hkpShapeCollection level. Two identical sibling overrides with no grounded single defining owner — the ACC-1R S016:14 pattern. Never guessed.

## Crate homes (owner-type ownership; ACC-1R/2/3/4 repr(C) State convention)
- fo3_combat (append/edit src/ai_process.rs): Actor (6 rows: G018:106/107/111/113/116/117 — extends existing ActorState), MiddleHighProcess (7 rows: S002:126/556, G019:161/163/196/204/280 — extends existing MiddleHighProcessState), BaseProcess (1 row: G019:106 — extends existing BaseProcessState).
- fo3_ui (append src/menu_accessors.rs): MapMenu, MessageMenu, RaceSexMenu, RepairMenu, RepairServicesMenu, SleepWaitMenu, StartMenu (7 menu-ID constants). (append src/tile_accessors.rs): TileFloatAction (FloatAction@Tile, 1 row).
- fo3_gamebryo_core (new src/facegen_accessors.rs): BSFaceGenAnimationData (1), BSFaceGenNiNode (4).
- fo3_esm (append src/form_accessors.rs): BSTempEffect (1 constant).
- fo3_physics (new src/havok_accessors.rs): HkpRigidBody (4 rows: G025:122/123/124/153), HkpShapePhantom (1 row: G025:174).

## Candidate list (BEFORE coding) — 51 rows
Field-5 verdicts: all 51 = 関数がない未実装 (see above).

### IDENTIFIED (28)
- S002:556 0x0043bd00 mov eax,[ecx+0x1a4] — MiddleHighProcess
- S011:154 0x00588000 mov al,[ecx+0x18e] — BSFaceGenAnimationData
- S011:426 0x005998a0 mov al,[ecx+0xd6]; S011:428 0x005998c0 mov al,[ecx+0xd8]; S011:430 0x005998e0 mov al,[ecx+0xd5]; S011:432 0x00599900 mov eax,[ecx+0xac] — BSFaceGenNiNode
- S012:270 0x005ad6f0 fld [ecx+0xc] — FloatAction@Tile
- S012:315 0x005af3f0 mov ax,12 — BSTempEffect
- G016:67 0x00666c70 mov eax,1023 MapMenu; G016:85 0x00668b80 1001 MessageMenu; G016:151 0x0066cde0 1036 RaceSexMenu; G016:184 0x00672970 1035 RepairMenu; G016:203 0x006743a0 1058 RepairServicesMenu; G016:207 0x006744d0 1012 SleepWaitMenu; G016:376 0x0067f590 1013 StartMenu
- G018:106 0x0070c870 mov al,[ecx+0x138]; G018:107 0x0070c880 mov eax,73; G018:111 0x0070c8c0 mov eax,[ecx+0x19c]; G018:113 0x0070c8e0 mov al,[ecx+0x139]; G018:117 0x0070c920 mov eax,[ecx+0x198] — Actor
- G019:106 0x0074c8b0 fldz ret 8 — BaseProcess; G019:161 0x007526c0 mov al,[ecx+0x134]; G019:163 0x007526e0 mov al,[ecx+0x135]; G019:196 0x00754580 lea [ecx+0x148]; G019:204 0x00754e10 mov al,[ecx+0x1da]; G019:280 0x0075d430 fld [ecx+0x234] — MiddleHighProcess
- G025:153 0x0090cbe0 lea [ecx+0xe0] — hkpRigidBody; G025:174 0x0090dc30 lea [ecx+0xa0] — hkpShapePhantom

### PROBABLE (11) — confirmation step must run first
- S002:126 0x00424320 — MiddleHighProcess (slot-neighbour comparison) → CONFIRMED (above)
- S005:4/5/6 0x004c0150/160/170 — land-object family (trace ecx in FUN_004d4f20/60/a0 one more hop) → INCONCLUSIVE, excluded
- S005:192 0x004d2b20 — land-object family (trace eax field load at FUN_004ce6b0 sites) → INCONCLUSIVE, excluded
- G018:116 0x0070c910 — Actor (slot neighbours Actor vs TESNPC) → CONFIRMED (above)
- G025:27 0x00902500 — Havok family (match +0x18c against havok headers) → FAILED, excluded
- G025:122/123/124 0x0090afa0/afb0/afc0 — Havok family (match +0x98/+0xa0 against havok headers) → CONFIRMED (above)
- G025:192 0x0090efc0 — hkpShapeCollection (check its vtable for this slot) → FAILED, excluded

### UNIDENTIFIED (12) — excluded with CLASSID reasons
- S002:70 0x00422880, S002:100 0x00423bd0, S002:462 0x004343d0, S002:576 0x0043c5f0, S005:191 0x004d2b10, S005:252 0x004d3f10, S005:286 0x004d5110, S011:25 0x00581a50, S011:41 0x00582630, S012:238 0x005acce0, S012:266 0x005ad6b0, S012:412 0x005b8e30. All: no vtable entry, call sites stand-in only / untraceable ecx, neighbours disagree, decomp owner stand-in.

## Stages
- [x] Inputs read (PREP-REPORT slice plan, CLASSID-REPORT + classid.tsv ACC-5 rows, ACC-1R + ACC-4 status conventions)
- [x] Canonical ledger field-5 recheck + SIG extraction per candidate (all 51 未実装)
- [x] Own exe sweep (51/51 byte-exact vs classid/prep)
- [x] PROBABLE confirmations (5 confirmed, 6 excluded — 4 inconclusive, 2 failed)
- [x] Worktree HEAD 2062aec + clean tree verified; tree grep per owner
- [x] Implementation + tests (33 rows: 28 IDENTIFIED + 5 PROBABLE-confirmed; 18 excluded)
- [x] Scoped cargo tests per touched crate
- [x] Commit + record immediately

## COMMIT (recorded immediately after committing)
COMMITTED: **e78ad892f41f25cad2f89d2ae0268291172740f0** on port/s2-w31 (parent 2062aec). 8 files changed, 552 insertions, 10 deletions. Tree clean after commit. Local only, no push.
Files: edits to crates/fo3_combat/src/ai_process.rs (ActorState extended to 0x1a0, MiddleHighProcessState fields added in place, BaseProcessState 2-arg zero constant, acc5_tests), crates/fo3_ui/src/menu_accessors.rs (+7 menu states), crates/fo3_ui/src/tile_accessors.rs (+TileFloatActionState), crates/fo3_esm/src/form_accessors.rs (+BsTempEffectState); new crates/fo3_gamebryo_core/src/facegen_accessors.rs, crates/fo3_physics/src/havok_accessors.rs; +mod lines in fo3_gamebryo_core/src/lib.rs and fo3_physics/src/lib.rs. Placed-file SHA-256 verified on PC after scp (ai_process 375302ea…, facegen b86c4e08…, havok 945467f5…).
Pre-commit process check: no cargo.exe / rustc.exe running at commit time (the earlier full-suite cargo had finished with results recorded below).
Telemetry before the runs: RAM free ~21.5 GB, A: free 104.7 GB, C: free 33.1 GB (above the 30 GB floor), GPU 37 C.

## Scoped test results (CARGO_TARGET_DIR=A:\tmp\s2t-w31, CARGO_BUILD_JOBS=2, all on PC)
New acc5 tests (10 total, all passed):
- fo3_combat `cargo test -p fo3_combat acc5`: 3 passed (acc5_actor_fields, acc5_middle_high_process_fields, acc5_base_process_float_zero_two_args)
- fo3_ui `cargo test -p fo3_ui acc5`: 2 passed (acc5_menu_identifiers, acc5_float_action_field)
- fo3_esm `cargo test -p fo3_esm acc5`: 1 passed (acc5_temp_effect_constant)
- fo3_gamebryo_core `cargo test -p fo3_gamebryo_core acc5`: 2 passed (acc5_facegen_animation_data_field, acc5_facegen_node_fields)
- fo3_physics `cargo test -p fo3_physics acc5`: 2 passed (acc5_rigid_body_addresses, acc5_shape_phantom_address)
Full-crate regression run (all 5 touched crates, `cargo test -p fo3_combat -p fo3_ui -p fo3_esm -p fo3_gamebryo_core -p fo3_physics`): every binary ok, 0 failed. Per-crate totals vs baselines at 2062aec:
- fo3_combat: 39 → **42** (+3 new)
- fo3_ui: 202 → **204** (+2 new)
- fo3_esm: 364 → **365** (+1 new)
- fo3_gamebryo_core: 25 → **27** (+2 new)
- fo3_physics: **20** (no baseline in the brief; +2 new acc5 tests included)
No ledger rows flipped by this lane.

## Implemented rows (33)
Format: ledger line · VA · exe skeleton (own sweep) · owner · port accessor.
### fo3_combat ai_process (14)
- G018 106 · 0x0070c870 · mov al,[ecx+0x138] · Actor · ActorState::field_0x138 -> u8
- G018 107 · 0x0070c880 · mov eax,73 · Actor · ActorState::constant_int_73 -> i32
- G018 111 · 0x0070c8c0 · mov eax,[ecx+0x19c] · Actor · ActorState::field_0x19c -> i32
- G018 113 · 0x0070c8e0 · mov al,[ecx+0x139] · Actor · ActorState::field_0x139 -> u8
- G018 116 · 0x0070c910 · mov eax,[ecx+0x194] · Actor (PROBABLE, confirmed) · ActorState::field_0x194 -> i32
- G018 117 · 0x0070c920 · mov eax,[ecx+0x198] · Actor · ActorState::field_0x198 -> i32
- S002 126 · 0x00424320 · mov eax,[ecx+0x1a0] · MiddleHighProcess (PROBABLE, confirmed) · MiddleHighProcessState::field_0x1a0 -> i32
- S002 556 · 0x0043bd00 · mov eax,[ecx+0x1a4] · MiddleHighProcess · MiddleHighProcessState::field_0x1a4 -> i32
- G019 106 · 0x0074c8b0 · fldz ret 8 · BaseProcess · BaseProcessState::constant_float_zero_two_args(i32, i32) -> f32
- G019 161 · 0x007526c0 · mov al,[ecx+0x134] · MiddleHighProcess · field_0x134 -> u8
- G019 163 · 0x007526e0 · mov al,[ecx+0x135] · MiddleHighProcess · field_0x135 -> u8
- G019 196 · 0x00754580 · lea [ecx+0x148] · MiddleHighProcess · field_0x148_ref -> &i32 (SIG int&)
- G019 204 · 0x00754e10 · mov al,[ecx+0x1da] · MiddleHighProcess · field_0x1da -> u8
- G019 280 · 0x0075d430 · fld [ecx+0x234] · MiddleHighProcess · field_0x234 -> f32
### fo3_ui menu_accessors (7 constant_int rows)
- G016 67 · 0x00666c70 · 1023 · MapMenu · MapMenuState::constant_int_1023 -> i32
- G016 85 · 0x00668b80 · 1001 · MessageMenu · MessageMenuState::constant_int_1001 -> i32
- G016 151 · 0x0066cde0 · 1036 · RaceSexMenu · RaceSexMenuState::constant_int_1036 -> i32
- G016 184 · 0x00672970 · 1035 · RepairMenu · RepairMenuState::constant_int_1035 -> u32 (SIG unsigned int)
- G016 203 · 0x006743a0 · 1058 · RepairServicesMenu · RepairServicesMenuState::constant_int_1058 -> i32
- G016 207 · 0x006744d0 · 1012 · SleepWaitMenu · SleepWaitMenuState::constant_int_1012 -> i32
- G016 376 · 0x0067f590 · 1013 · StartMenu · StartMenuState::constant_int_1013 -> i32
### fo3_ui tile_accessors (1)
- S012 270 · 0x005ad6f0 · fld [ecx+0xc] · FloatAction@Tile · TileFloatActionState::field_0xc -> f32
### fo3_gamebryo_core facegen_accessors (5)
- S011 154 · 0x00588000 · mov al,[ecx+0x18e] · BSFaceGenAnimationData · BsFaceGenAnimationDataState::field_0x18e -> u8
- S011 426 · 0x005998a0 · mov al,[ecx+0xd6] · BSFaceGenNiNode · field_0xd6 -> u8
- S011 428 · 0x005998c0 · mov al,[ecx+0xd8] · BSFaceGenNiNode · field_0xd8 -> u8
- S011 430 · 0x005998e0 · mov al,[ecx+0xd5] · BSFaceGenNiNode · field_0xd5 -> u8
- S011 432 · 0x00599900 · mov eax,[ecx+0xac] · BSFaceGenNiNode · field_0xac -> i32
### fo3_esm form_accessors (1)
- S012 315 · 0x005af3f0 · mov ax,12 · BSTempEffect · BsTempEffectState::constant_short_12 -> i16 (SIG short)
### fo3_physics havok_accessors (5)
- G025 122 · 0x0090afa0 · lea [ecx+0x98] · hkpRigidBody (PROBABLE, confirmed) · HkpRigidBodyState::field_0x98_ref -> &i32
- G025 123 · 0x0090afb0 · lea [ecx+0x98] · hkpRigidBody (PROBABLE, confirmed) · HkpRigidBodyState::field_0x98_ref_second -> &i32 (second original function, same member)
- G025 124 · 0x0090afc0 · lea [ecx+0xa0] · hkpRigidBody (PROBABLE, confirmed) · HkpRigidBodyState::field_0xa0_ref -> &i32
- G025 153 · 0x0090cbe0 · lea [ecx+0xe0] · hkpRigidBody · HkpRigidBodyState::field_0xe0_ref -> &i32
- G025 174 · 0x0090dc30 · lea [ecx+0xa0] · hkpShapePhantom · HkpShapePhantomState::field_0xa0_ref -> &i32
(Count check: 14+7+1+5+1+5 = 33 ✓)

## Excluded rows (18)
- PROBABLE confirmation inconclusive/failed (6, evidence in the confirmations section above): S005:4 0x004c0150, S005:5 0x004c0160, S005:6 0x004c0170, S005:192 0x004d2b20, G025:27 0x00902500, G025:192 0x0090efc0.
- UNIDENTIFIED (12, CLASSID reasons: no vtable entry; call sites stand-in only / untraceable ecx; neighbours disagree; decomp owner stand-in): S002:70 0x00422880, S002:100 0x00423bd0, S002:462 0x004343d0, S002:576 0x0043c5f0, S005:191 0x004d2b10, S005:252 0x004d3f10, S005:286 0x004d5110, S011:25 0x00581a50, S011:41 0x00582630, S012:238 0x005acce0, S012:266 0x005ad6b0, S012:412 0x005b8e30.

## Ledger defects found
None new. Slice-size discrepancy (brief 49 vs measured 51) recorded at the top of this file; the 51-row measured slice is the one implemented.
