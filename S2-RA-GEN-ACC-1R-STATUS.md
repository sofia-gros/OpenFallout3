# S2-RA-GEN-ACC-1R STATUS
Lane: S2-RA-GEN-ACC-1R (independent re-audit, READ-ONLY, VM-side)
Subject: commit 7cf4d1ebcb17a4e60336390aa4382ad137bb7b93 on port/s2-w31 (parent 9c12fe2), 38 accessor rows + 1 exclusion (S016:14)
Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe MD5 verified cca1519163124089e768cfe336c416a5 OK
Scratch: ~/workspace/openfallout3/step2-scratch-ra-gen-acc-1r/ (audit.py/audit2.py/audit3.py/audit5.py, files/, diff_ai_form.txt)
Status: COMPLETE — verdict 38 PASS / 0 FAIL + exclusion PASS

## Blob identity (LF-normalized git blob SHA-1 of fetched content == ls-tree at 7cf4d1e, 16/16)
- crates/fo3_bsa/src/archive_accessors.rs 7bb48285fbdf9ba7b351d6a2a5d5d2ccca547b37
- crates/fo3_bsa/src/lib.rs 4f686c7fe0df1cee82f9f26b54981fa37d9ba548
- crates/fo3_combat/src/ai_process.rs 7f1f57bbd1f26b22ef1118406b1ffb6db27ea696
- crates/fo3_esm/src/form_accessors.rs 1b5667ea3812b1e8f002a31253003768c1a21f14
- crates/fo3_esm/src/form_runtime.rs e171a08783eb7a88746d0e1b3f145cb4298b5ef8
- crates/fo3_esm/src/lib.rs b4b867e2ad4f4a251fe134f0083a85cb2e137cd5
- crates/fo3_gamebryo_core/src/lib.rs 28ed77503f4e4e0d3ad96d0ab763dbd1af0cd2fb
- crates/fo3_gamebryo_core/src/mobile_object.rs b3ebff4146b2f2e75c4cf7c5d1e2dc0614b398d2
- crates/fo3_navigation/src/lib.rs df1261f0145435b3a27f5ff037eb7076479d3165
- crates/fo3_navigation/src/path_handler.rs e4d06fd7478d08f078bd278c935a8f0bfa4c7dd6
- crates/fo3_physics/src/character_controller.rs 96baf657e9f976015681b2d6530de23c786be9c0
- crates/fo3_physics/src/lib.rs 93c0b0b54ecada92ccdc07e57365e0f351236679
- crates/fo3_save/src/lib.rs 839178d2596f5a1bd0db904e5bed26f99e6a4049
- crates/fo3_save/src/load_save_accessors.rs 1ab95c5a41cf276f5df5c7684080d9c3741158d5
- crates/fo3_ui/src/lib.rs 95d26c3c6fa3a8ef99940c2a6efb6d137b0f4140
- crates/fo3_ui/src/tile_accessors.rs 6c135a12f088b24c65e4a0de7fdc6b141a93b35d

## Own exe sweep (capstone, all 39 bodies re-derived by me; every byte matches the port)
0x4017d0 movzx eax,byte[ecx+4] ret | 0x4018a0 lea eax,[ecx+0x88] ret | 0x405e40 lea eax,[ecx+0x6c] ret
0x4ae330/340/350 mov al,[ecx+0x48/49/4a] ret | 0x4ae3a0 mov ax,[ecx+0x4c] ret | 0x4ae3e0/f0,0x4ae400/410 fld [ecx+0x54/58/5c/60] ret
0x4b1c70 lea eax,[ecx+0xbc] ret | 0x4ba420 mov eax,0x400 ret | 0x4bafb0/afd0/aff0,0x4bb010/030 fld [ecx+0x6c/70/74/78/7c] ret
0x4bb050 fild dword[ecx+0x80] ret | 0x5010d0 fld [ecx+0xc8] ret | 0x5010e0 fld [ecx+0xcc] ret
0x51e120 mov eax,0x385(901) | 0x53dd00 mov eax,0x389(905) | 0xbf1a00 mov eax,0x387(903) | 0xbf1b50 mov eax,0x388(904)
0x6a30c0 mov eax,0xc0(192) | 0x6a8d60 fld [ecx+0x28] ret 4 | 0x6b75e0 fld1 ret 0xc | 0x6c0eb0 mov al,3 ret (excluded row)
0x6d4180 mov eax,0x15(21) ret | 0x6e04b0 mov al,[ecx+0x1c] ret | 0x6f0570 mov ax,0x20(32) ret 4
0x6f7f20 mov eax,[ecx+0x13c] ret | 0x7e1280 mov al,[ecx+0xde] ret | 0x7eb080 mov eax,[ecx+0xb0] ret | 0x7eb090 mov eax,[ecx+0xb4] ret
0xbc8610 mov eax,[ecx+0x154] ret | 0xbc8640 mov eax,[ecx+0x168] ret | 0xbd09b0 mov al,2 ret

## PROBABLE confirmations re-run by me (all hold)
- S001:166 TESObjectTREE: primary vtable base 0xdcaaec — slot99=0x405e40, slots 101/103/105/107/109/111 = 0x4bafb0/afd0/aff0,0x4bb010/030/050 (the IDENTIFIED fld/fild cluster). Other occurrence 0xdb48ec has the 0x405e30/40/50 run in a base-subobject context. CONFIRMED.
- S007:19 TESWorldSpace: site 0x4d05b2 — ecx=[esi+0x20] object → call feeder 0x4d3780 (body: eax=0; if ![ecx+0x24]&1 then eax=[ecx+0xc0]; ret) → mov ecx,eax → call 0x5010d0. CONFIRMED.
- S007:20 TESWorldSpace: site 0x4d53e5 — ecx=[esi+0xc0] directly (same +0xc0 pointee) → call 0x5010e0; second site 0x4d555a exists. CONFIRMED.
- G022:125 MiddleLowProcess: sites 0x72de77 and 0x72e76f — at 0x72de6e/77 ecx=ebp (same object) for calls to 0x7eb090 then 0x7eb080; at 0x72e766/76f ecx=ebx for both. Pairing on identical ecx with the IDENTIFIED +0xb4 getter. CONFIRMED.
- S023:150 ArchiveFile: primary vtable base 0xea82b4 — slot8=0xbcde40, slot9=0xbc8610, slot12=0xbcd600, slot13=0xbcdcd0. CompressedArchiveFile vtable base 0xea8304 — slot6=0xbc8640 (its own), slot8=0xbcde40 inherited, slot9=0xbc8640 override, slots12/13 inherited. ArchiveFile is unique primary owner. CONFIRMED.

## S016:320 save_version (trace verified)
Body mov eax,0x15; ret (ignores this). 8 direct call sites (0x6ce93e, 0x6cea68, 0x6cece3, 0x6d7381, 0x6d756c, 0x6d7f1b, 0x6e0ca7, 0x6e0d97); `mov ecx,[0x010799fc]` singleton loads found immediately preceding the sites (0x6ce935→6ce93e, 0x6cecd4→6cece3, 0x6d735c, 0x6d7544, 0x6d7f15→6d7f1b, 0x6e0c95→6e0ca7, 0x6e0d85→6e0d97). Port SaveGameManagerState::save_version()->21 as a method reproduces the observable trace exactly (this ignored in both). PASS.

## TESForm S001:16
Exe displacement +0x4 (vtable 0x0..0x4, type byte at 0x4 per form_core.rs proven layout). Port: TesForm::form_type_value returns self.form_type (first field of the semantic TesForm, u8) as i32 — zero-extension matches movzx exactly. PASS.

## ai_process.rs disjointness
Committed file parsed: LowProcessState {58,a4,ac}, MiddleHighProcessState {e0..238}, HighProcessState {2e4,2e8,3a4,3a8}, CharacterState {1a8,1a9,1ac}, CreatureState {1a0}, new ActorState {13c}, new MiddleLowProcessState {b0,b4}. MiddleLowProcessState's offsets appear in no other process struct; the new structs are separate owner structs, per-struct union stays offset-disjoint. New methods' displacements (0x13c, 0xb0, 0xb4) match exe. PASS.

## Exclusion S016:14 (0x6c0eb0, mov al,3) — PASS (evidence-based)
Exactly 2 vtable occurrences (0xe0c940, 0xe15c98). In both, the entry sits at slot 11 of a derived-class vtable whose preceding slots are the shared base tail (…0xaa53e0, 0xaa5320, 0xc24b70, 0x4241c0, slot10=0xaa5240) and is followed by the RTTI name strings "Radio conv…" / "LipTask". No occurrence at any BSTask/IOTask-level (smaller) vtable; the slot is carried identically by the two derived classes only — indistinguishable from an ICF fold, no grounded single owner. Exclusion justified.

## Tests (20 new, all read)
form_accessors 8 (incl. TesForm 0x2e/0xff zero-extension, fild −7→−7.0f64, pointer-difference offsets 0x88/0xbc/0x6c, size_of tails), tile 1 (901/903/904/905), save 3 (21, byte −5/127, 32), bsa 3 (0x154/0x168 values + sizes, byte 2), mobile 1, path_handler 1, character_controller 1 (192), ai_process acc1r 2. Expected values are the exe constants/displacements I verified from bytes, not implementation output restated. PASS.

## Naming grep over the whole commit diff
Diff (all 16 files) contains no FUN_/DAT_/Cls_/GlobalObjectO2 and no canon VAs in code/comments/tests. (FUN_ strings exist in fo3_ui/src/lib.rs lines 10–14 but are pre-existing header text untouched by this commit — not part of the diff.)

## Per-row verdicts (38 PASS / 0 FAIL)
fo3_esm (22): S001:16 TESForm PASS · S001:26 AlchemyItem PASS · S001:166 TESObjectTREE lea PASS · S004:301 PASS · S004:302 PASS · S004:303 PASS · S004:306 PASS · S004:309 PASS · S004:310 PASS · S004:311 PASS · S004:312 PASS · S004:385 TESObjectLIGH PASS · S004:537 TESTexture1024=1024 PASS · S004:553 PASS · S004:555 PASS · S004:557 PASS · S004:559 PASS · S004:561 PASS · S004:563 TESObjectTREE fild [ecx+0x80]→port `field_0x80: i32 as f64` PASS (fild converts signed dword to float; port converts i32 to f64 — exact) · S007:19 PASS · S007:20 PASS · S015:520 MagicTarget fld1 ret12 → f32 1.0, 3 ignored args PASS
fo3_ui (4): S007:611 TileRect 901 PASS · S008:683 TileMenu 905 PASS · S024:306 TileText 903 PASS · S024:309 Tile3D 904 PASS
fo3_physics (1): S015:48 bhkCharacterController 192 PASS
fo3_gamebryo_core (1): S015:229 MobileObject fld [ecx+0x28] ret4 → f32 field, 1 ignored f32 arg PASS
fo3_save (3): S016:320 save_version=21 PASS · S017:4 BGSLoadFormBuffer PASS · S017:215 SeenData 32 ret4 → i16, 1 ignored arg PASS
fo3_combat (3): S017:493 Actor [ecx+0x13c] PASS · G022:125 MiddleLowProcess [ecx+0xb0] PASS · G022:126 MiddleLowProcess [ecx+0xb4] PASS
fo3_navigation (1): G022:22 DetailedActorPathHandler [ecx+0xde] PASS
fo3_bsa (3): S023:150 ArchiveFile [ecx+0x154] PASS · S023:152 CompressedArchiveFile [ecx+0x168] PASS · S023:389 AudioLoadTask mov al,2 PASS
Exclusion: S016:14 PASS (lane judgement correct)

## Non-blocking seams (named, do not block the flip)
1. Byte/word return signedness is a semantic-layer choice where the exe only sets AL/AX (TESGrass u8/i16 vs BGSLoadFormBuffer/DetailedActorPathHandler/AudioLoadTask i8): the returned bits are identical in every row; no observable trace element differs.
2. lea rows' pointee types (AlchemyItem &i32, TESObjectLIGH &[u8;4]) are not proven by the lea body itself (only the address is); the returned addresses are exact at 0x88/0xbc. Same convention as prior accepted ACC batches.
3. Several tests assert offsets via repr(C) pad layout + size_of tails rather than per-field pointer differences for every field; the three lea/first-field rows do use pointer differences. Layout is structurally forced, so this does not weaken the verdict.
