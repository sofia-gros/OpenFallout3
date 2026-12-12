# S2-RA-GEN-ACC-5 STATUS — INDEPENDENT re-audit of ACC-5 (VM, read-only) — COMPLETE

Lane: S2-RA-GEN-ACC-5. Target: GEN-ACC-5-IMPL commit e78ad892f41f25cad2f89d2ae0268291172740f0 (port/s2-w31, parent 2062aec).
Method (all independent, this lane): own capstone sweep of all 51 VAs on VM exe (MD5 cca1519163124089e768cfe336c416a5 re-verified); own RTTI/vtable reconstruction (2,914 vtables, same count as CLASSID) for the vtable confirmations; own disassembly of the land-trio wrappers + one S005:192 call site; own read of the exe-generated Havok headers (f3_decomp/include/havok/hkpEntity.h, hkpWorldObject.h, hkpPhantom.h); port text from the lane's placed copies (step2-scratch-gen-acc-5/w31 + gen) cross-checked against the IMPL record and the ledger SIGs (precheck.json); naming grep on the diff files. Scratch: step2-scratch-ra-acc5/ (sweep.py, vt.py, vt.out). No code/ledger changes, no flips.

## Slice-membership judgement — lane CORRECT, brief wrong (NON-BLOCKING)
classid.tsv slice=ACC-5 recount by this lane: **51 rows = IDENTIFIED 28 / PROBABLE 11 / UNIDENTIFIED 12**; PREP §6 ACC-5 row also sums to 51 (7+7+7+7+6+6+6+5). The briefed 49 equals PREP's ACC-4 size (49) — a carry-over, as the lane recorded. The 28 generation-ready figure reproduces exactly. Implementing the measured 51 was right; silently dropping 2 would have been the error.

## Per-row verdicts — implemented (33): ALL PASS
Exe element (own sweep) vs port (IMPL record + placed copies + SIG):
| row | VA | exe element | port | verdict |
|---|---|---|---|---|
| G018:106 | 0x0070c870 | mov al,[ecx+0x138]; ret | ActorState::field_0x138 -> u8 (SIG unsigned char) | PASS |
| G018:107 | 0x0070c880 | mov eax,73; ret | constant_int_73 -> i32 (SIG int) | PASS |
| G018:111 | 0x0070c8c0 | mov eax,[ecx+0x19c]; ret | field_0x19c -> i32 (SIG int) | PASS |
| G018:113 | 0x0070c8e0 | mov al,[ecx+0x139]; ret | field_0x139 -> u8 | PASS |
| G018:116 | 0x0070c910 | mov eax,[ecx+0x194]; ret | field_0x194 -> i32, Actor (PROBABLE confirmed, §below) | PASS |
| G018:117 | 0x0070c920 | mov eax,[ecx+0x198]; ret | field_0x198 -> i32 | PASS |
| S002:126 | 0x00424320 | mov eax,[ecx+0x1a0]; ret | MHP field_0x1a0 -> i32 (PROBABLE confirmed) | PASS |
| S002:556 | 0x0043bd00 | mov eax,[ecx+0x1a4]; ret | MHP field_0x1a4 -> i32 | PASS |
| G019:106 | 0x0074c8b0 | fldz; ret 8 | BaseProcessState::constant_float_zero_two_args(i32,i32) -> f32 (SIG float __stdcall(int,int)) | PASS |
| G019:161 | 0x007526c0 | mov al,[ecx+0x134]; ret | MHP field_0x134 -> u8 | PASS |
| G019:163 | 0x007526e0 | mov al,[ecx+0x135]; ret | MHP field_0x135 -> u8 | PASS |
| G019:196 | 0x00754580 | lea eax,[ecx+0x148]; ret | MHP field_0x148_ref -> &i32 (SIG int&) | PASS |
| G019:204 | 0x00754e10 | mov al,[ecx+0x1da]; ret | MHP field_0x1da -> u8 | PASS |
| G019:280 | 0x0075d430 | fld dword [ecx+0x234]; ret | MHP field_0x234 -> f32 | PASS |
| G016:67 | 0x00666c70 | mov eax,1023; ret | MapMenuState::constant_int_1023 -> i32 | PASS |
| G016:85 | 0x00668b80 | mov eax,1001; ret | MessageMenuState::constant_int_1001 -> i32 | PASS |
| G016:151 | 0x0066cde0 | mov eax,1036; ret | RaceSexMenuState::constant_int_1036 -> i32 | PASS |
| G016:184 | 0x00672970 | mov eax,1035; ret | RepairMenuState::constant_int_1035 -> **u32** (SIG unsigned int) | PASS |
| G016:203 | 0x006743a0 | mov eax,1058; ret | RepairServicesMenuState::constant_int_1058 -> i32 | PASS |
| G016:207 | 0x006744d0 | mov eax,1012; ret | SleepWaitMenuState::constant_int_1012 -> i32 | PASS |
| G016:376 | 0x0067f590 | mov eax,1013; ret | StartMenuState::constant_int_1013 -> i32 | PASS |
| S012:270 | 0x005ad6f0 | fld dword [ecx+0xc]; ret | TileFloatActionState::field_0xc -> f32 (FloatAction@Tile, M1 slot 0) | PASS |
| S011:154 | 0x00588000 | mov al,[ecx+0x18e]; ret | BsFaceGenAnimationDataState::field_0x18e -> u8 | PASS |
| S011:426 | 0x005998a0 | mov al,[ecx+0xd6]; ret | BsFaceGenNiNodeState::field_0xd6 -> u8 | PASS |
| S011:428 | 0x005998c0 | mov al,[ecx+0xd8]; ret | field_0xd8 -> u8 | PASS |
| S011:430 | 0x005998e0 | mov al,[ecx+0xd5]; ret | field_0xd5 -> u8 | PASS |
| S011:432 | 0x00599900 | mov eax,[ecx+0xac]; ret | field_0xac -> i32 (SIG int) | PASS |
| S012:315 | 0x005af3f0 | mov ax,12; ret (66 b8 0c00) | BsTempEffectState::constant_short_12 -> **i16** (SIG short) | PASS |
| G025:122 | 0x0090afa0 | lea eax,[ecx+0x98]; ret | HkpRigidBodyState::field_0x98_ref -> &i32 (PROBABLE confirmed) | PASS |
| G025:123 | 0x0090afb0 | lea eax,[ecx+0x98]; ret — distinct VA, byte-identical body | field_0x98_ref_second -> &i32, separate method (no dedup; R3 honoured) | PASS |
| G025:124 | 0x0090afc0 | lea eax,[ecx+0xa0]; ret | field_0xa0_ref -> &i32 (PROBABLE confirmed) | PASS |
| G025:153 | 0x0090cbe0 | lea eax,[ecx+0xe0]; ret | field_0xe0_ref -> &i32 (hkpRigidBody M1 slot 4) | PASS |
| G025:174 | 0x0090dc30 | lea eax,[ecx+0xa0]; ret | HkpShapePhantomState::field_0xa0_ref -> &i32 (M1 slot 4) | PASS |

All 33 bodies byte-match my sweep; every displacement, width, channel (al/eax/x87), constant and ret-imm matches; owner placements match CLASSID M1 (unique base-most) for the 28 IDENTIFIED.

## PROBABLE confirmations — independently re-executed, all reproduce
- **S002:126 → MiddleHighProcess CONFIRMED.** My vtable scan: VA at HighProcess/MiddleHighProcess slot 463; slot 465 = 0x0043bd00 (S002:556, IDENTIFIED MHP, adjacent field +0x1a4); slot 464 = 0x0073b460. In Character's vtable it sits at slot 122 with scattered neighbours (0x004f5430/0x006f8f30/0x004e82d0/0x00728ef0) — the fold. Adjacent-field pair is decisive.
- **G018:116 → Actor CONFIRMED.** My scan: Actor primary vtable (coff=0) slot 180, slot 182 = 0x0070c920 (G018:117 IDENTIFIED Actor, +0x198). TESNPC presence is coff=48, 27 entries, form-side neighbours (0x005556b0/0x0054de40/0x00830d20) — a fold.
- **G025:122/123/124 → hkpEntity line CONFIRMED.** Headers: hkpEntity has exactly m_pEntityUserData at +0x98 and m_pShape at +0xA0 (adjacent pointer pair); hkpPhantom's +0x98 member is hkArray m_kPhantomListeners (12 bytes), so +0xA0 is inside that array, not a member start — the coherent pair singles out the entity layout. Placement on HkpRigidBodyState follows the IDENTIFIED G025:153 precedent (+0xE0 = hkpMaxSizeMotion m_pMotionState, also an entity member, owned by hkpRigidBody in this file).
- Land trio + S005:192 + G025:27 + G025:192 confirmations were specified for the *excluded* side; re-executed under Exclusions below.

## Exclusion verdicts (18): ALL UPHELD — none should have been implemented
- **S005:4/5/6 (fld [ecx+0x28/+0x3c/+0x38]) — UPHELD.** My disassembly of 0x004d4f20/60/a0: each tests flag bits of [ecx+0xdc] (shr 4 / shr 8 / shr 7), loads ecx = [ecx+0xd8], tail-jmps the trio VA. The hop names the source field only; no binary evidence names the +0xd8 pointee's class. Inconclusive is the correct call.
- **S005:192 (mov al,[ecx+0x1f]) — UPHELD.** My disassembly at 0x004ce88e: ecx = [eax+0x14] where eax = [[esi+0x28]+ebp] — a pointer field of an array element; the +0x10/+0xc/+0x8/+0x4/+0x0 pattern repeats. Container element, no reachable RTTI name. Inconclusive correct.
- **G025:27 (mov eax,[ecx+0x18c]) — UPHELD.** Headers: hkpWorldObject ends at +0x8c (size 0x8c); hkpEntity member starts near the offset are +0xD8/+0xE0 (embedded hkpMaxSizeMotion)/+0x200 — +0x18c is not a member start in either layout; it falls inside the embedded motion. No owner singled out. (Minor note, NON-BLOCKING: the IMPL record says "motion base +0xf0"; the header places the embedded motion at +0xE0. Under either figure +0x18c is inside the motion and not a member start, so the exclusion and its reason stand; only the parenthetical offset in the lane's prose is imprecise.)
- **G025:192 (mov eax,22) — UPHELD.** My vtable scan: 0x0090efc0 appears ONLY as slot 9 in hkNiTriStripsShape and hkPackedNiTriStripsShape (both ending slot 8 = 0x99f040); it does not appear in any hkpShapeCollection vtable among the 2,914 reconstructed. Two sibling overrides, no single defining owner — exclusion correct (ACC-1R S016:14 pattern).
- **12 UNIDENTIFIED — UPHELD.** CLASSID reasons verified per row in classid.tsv (no vtable entry; stand-in/untraceable call sites; disagreeing neighbours). My sweep confirms their bodies (incl. S002:70 movzx WORD [ecx+0xe], S002:576 movzx WORD [ecx+0x174], S005:191 movzx BYTE [ecx+0x1c], S012:238 movsx BYTE [ecx+0], S012:266 movzx BYTE [ecx+0]) — semantics are known but ownership is not, and ownership is the generation blocker. None is implementable without a guess.

## Special shapes
- BaseProcess fldz ret 8: exe bytes d9 ee c2 08 00; port takes exactly 2 i32 args and returns 0.0f32; test asserts to_bits()==0 for two arg pairs. PASS.
- Duplicate +0x98 (G025:122 vs 123): two distinct VAs with byte-identical lea bodies, implemented as two separate methods — correct per R3 (key by VA, never dedup).
- RepairMenu 1035 as u32: SIG is `unsigned int` (precheck.json) while its six sibling menus are SIG int -> i32. Port matches the SIG exactly. PASS.
- BSTempEffect: exe `mov ax,12` (16-bit channel), SIG short -> i16 constant 12. PASS.

## Tests (10) — judgement: canon-semantic, PASS
fo3_combat acc5_actor_fields / acc5_middle_high_process_fields (field values incl. negative i32, offset_of! for every implemented displacement, struct sizes 0x1a0/0x23c, float checked by bit pattern 0xbf000000), acc5_base_process_float_zero_two_args (bits==0, two arg pairs); fo3_ui acc5_menu_identifiers (all 7 constants, RepairMenu asserted as 1035u32 — the type is part of the assertion) + acc5_float_action_field; fo3_esm acc5_temp_effect_constant (12i16 — width/signedness asserted); gamebryo acc5_facegen_* (values + offsets + sizes); physics acc5_rigid_body_addresses / acc5_shape_phantom_address (lea semantics checked by actual address arithmetic base+0x98/+0xa0/+0xe0, not just value equality). Minor, NON-BLOCKING: field_0x98_ref_second is asserted by value equality with field_0x98_ref rather than by its own address arithmetic — since both methods return the same field by construction, the canon element (same member address) is still covered.

## Naming grep
Diff files (ai_process.rs acc5 sections, menu/tile/form appends, facegen_accessors.rs, havok_accessors.rs, lib.rs mod lines): **no** FUN_/DAT_/Cls_/GlobalObjectO2 identifiers, no canon VAs in code/comments. (FUN_ hits exist in a pre-existing unrelated lib.rs in the scratch w31 folder; that file is not among the commit's 8 files.) Canon data names (BSFaceGenAnimationData, hkpRigidBody, menu class names) match RTTI spellings.

## Seam judgements
- BLOCKING: none.
- NON-BLOCKING notes: (1) brief slice size 49 vs measured 51 — brief error, lane handled correctly; (2) IMPL prose "motion base +0xf0" vs header +0xE0 for G025:27 — exclusion unaffected; (3) field_0x98_ref_second test asserts value, not address — covered transitively.

## OVERALL VERDICT: PASS — 33/33 implemented rows PASS, 18/18 exclusions upheld, 5/5 PROBABLE confirmations independently reproduced. No FAIL. The slice is fit for the CK/PC-batch gates as recorded by the lane (scoped tests 10/10 new, full touched-crate regressions green per IMPL record — test execution itself is the lane's PC record, not re-run in this read-only VM audit).
