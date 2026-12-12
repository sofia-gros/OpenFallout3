# S2-GEN-ACC-1R-IMPL STATUS
Lane: S2-GEN-ACC-1R-IMPL (ACC-1 remainder: CLASSID IDENTIFIED 33 + PROBABLE 6 of the 48 GEN-ACC-1 exclusions)
Worktree: A:\Project\openfo3-s2-w31, branch port/s2-w31, expected HEAD 9c12fe2 (ACC-1 + ACC-2 stacked) — verification pending
Exe: VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 must be cca1519163124089e768cfe336c416a5 — verification pending
Scratch: ~/workspace/openfallout3/step2-scratch-gen-acc-1r/
Scope note: the other 9 of the 48 exclusions are CLASSID UNIDENTIFIED (S004:579, S004:580, S007:32, S016:230, S017:364, G022:221, G022:265, S024:149, S024:170) — out of scope, remain excluded (no binary-side identification).

## Candidate list (BEFORE coding) — 39 rows
Field-5 verdict source: GEN-ACC-1-IMPL-STATUS recorded all 50 ACC-1 rows as verdict 関数がない未実装, port_location -/none (live canonical-ledger recheck in progress, recorded below when done).
Tree grep column: PENDING (tree grep on w31 in progress; filled in before coding).

| # | ledger | line | VA | skeleton+param (prep/classid) | CLASSID disposition | tree grep |
|---|---|---|---|---|---|---|
| 1 | ledger-S001.tsv | 16 | 0x004017d0 | movzx eax,[ecx+0x4] | IDENTIFIED TESForm (M1) | PENDING |
| 2 | ledger-S001.tsv | 26 | 0x004018a0 | lea eax,[ecx+0x88] | IDENTIFIED AlchemyItem (M1) | PENDING |
| 3 | ledger-S001.tsv | 166 | 0x00405e40 | lea eax,[ecx+0x6c] | PROBABLE IngredientItem or TESObjectTREE — confirm: compare this slot's neighbouring entries in both vtables vs TESForm-family layout | PENDING |
| 4 | ledger-S004.tsv | 301 | 0x004ae330 | mov al,[ecx+0x48] | IDENTIFIED TESGrass (M1) | PENDING |
| 5 | ledger-S004.tsv | 302 | 0x004ae340 | mov al,[ecx+0x49] | IDENTIFIED TESGrass (M1) | PENDING |
| 6 | ledger-S004.tsv | 303 | 0x004ae350 | mov al,[ecx+0x4a] | IDENTIFIED TESGrass (M1) | PENDING |
| 7 | ledger-S004.tsv | 306 | 0x004ae3a0 | mov ax,[ecx+0x4c] | IDENTIFIED TESGrass (M1) | PENDING |
| 8 | ledger-S004.tsv | 309 | 0x004ae3e0 | fld [ecx+0x54] | IDENTIFIED TESGrass (M1) | PENDING |
| 9 | ledger-S004.tsv | 310 | 0x004ae3f0 | fld [ecx+0x58] | IDENTIFIED TESGrass (M1) | PENDING |
| 10 | ledger-S004.tsv | 311 | 0x004ae400 | fld [ecx+0x5c] | IDENTIFIED TESGrass (M1) | PENDING |
| 11 | ledger-S004.tsv | 312 | 0x004ae410 | fld [ecx+0x60] | IDENTIFIED TESGrass (M1) | PENDING |
| 12 | ledger-S004.tsv | 385 | 0x004b1c70 | lea eax,[ecx+0xbc] | IDENTIFIED TESObjectLIGH (M1) | PENDING |
| 13 | ledger-S004.tsv | 537 | 0x004ba420 | mov eax,1024 | IDENTIFIED TESTexture1024 (M1, virtual const) | PENDING |
| 14 | ledger-S004.tsv | 553 | 0x004bafb0 | fld [ecx+0x6c] | IDENTIFIED TESObjectTREE (M1) | PENDING |
| 15 | ledger-S004.tsv | 555 | 0x004bafd0 | fld [ecx+0x70] | IDENTIFIED TESObjectTREE (M1) | PENDING |
| 16 | ledger-S004.tsv | 557 | 0x004baff0 | fld [ecx+0x74] | IDENTIFIED TESObjectTREE (M1) | PENDING |
| 17 | ledger-S004.tsv | 559 | 0x004bb010 | fld [ecx+0x78] | IDENTIFIED TESObjectTREE (M1) | PENDING |
| 18 | ledger-S004.tsv | 561 | 0x004bb030 | fld [ecx+0x7c] | IDENTIFIED TESObjectTREE (M1) | PENDING |
| 19 | ledger-S004.tsv | 563 | 0x004bb050 | fild [ecx+0x80] | IDENTIFIED TESObjectTREE (M1) | PENDING |
| 20 | ledger-S007.tsv | 19 | 0x005010d0 | fld [ecx+0xc8] | PROBABLE TESWorldSpace — confirm: identify the call whose return value feeds ecx at the FUN_004d04b0 site (expected: a worldspace getter on the land object) | PENDING |
| 21 | ledger-S007.tsv | 20 | 0x005010e0 | fld [ecx+0xcc] | PROBABLE TESWorldSpace — confirm: same as 0x005010d0 | PENDING |
| 22 | ledger-S007.tsv | 611 | 0x0051e120 | mov eax,901 | IDENTIFIED TileRect (M1, menu/tile ID) | PENDING |
| 23 | ledger-S008.tsv | 683 | 0x0053dd00 | mov eax,905 | IDENTIFIED TileMenu (M1) | PENDING |
| 24 | ledger-S015.tsv | 48 | 0x006a30c0 | mov eax,192 | IDENTIFIED bhkCharacterController (M1) | PENDING |
| 25 | ledger-S015.tsv | 229 | 0x006a8d60 | fld [ecx+0x28] ret 4 | IDENTIFIED MobileObject (M1) | PENDING |
| 26 | ledger-S015.tsv | 520 | 0x006b75e0 | fld1 ret 12 | IDENTIFIED MagicTarget (M1) | PENDING |
| 27 | ledger-S016.tsv | 14 | 0x006c0eb0 | mov al,3 | PROBABLE common base of LipTask and RadioConvTask (BSTask/IOTask family) — confirm: locate the BSTask/IOTask vtable and check whether the returns-3 slot is introduced at that level | PENDING |
| 28 | ledger-S016.tsv | 320 | 0x006d4180 | mov eax,21 | IDENTIFIED SaveGameManager singleton method (M2+M4; non-virtual, thiscall on singleton, body ignores this) | PENDING |
| 29 | ledger-S017.tsv | 4 | 0x006e04b0 | mov al,[ecx+0x1c] | IDENTIFIED BGSLoadFormBuffer (M1) | PENDING |
| 30 | ledger-S017.tsv | 215 | 0x006f0570 | mov ax,32 ret 4 | IDENTIFIED SeenData (M1) | PENDING |
| 31 | ledger-S017.tsv | 493 | 0x006f7f20 | mov eax,[ecx+0x13c] | IDENTIFIED Actor (M1) | PENDING |
| 32 | ledger-G022.tsv | 22 | 0x007e1280 | mov al,[ecx+0xde] | IDENTIFIED DetailedActorPathHandler (M1) | PENDING |
| 33 | ledger-G022.tsv | 125 | 0x007eb080 | mov eax,[ecx+0xb0] | PROBABLE actor-process family (MiddleLowProcess / path-handler cluster) — confirm: trace ecx at the FUN_0072dac0 site | PENDING |
| 34 | ledger-G022.tsv | 126 | 0x007eb090 | mov eax,[ecx+0xb4] | IDENTIFIED MiddleLowProcess (M1) | PENDING |
| 35 | ledger-S023.tsv | 150 | 0x00bc8610 | mov eax,[ecx+0x154] | PROBABLE ArchiveFile — confirm: verify this slot's neighbours in the ArchiveFile vtable match the slots CompressedArchiveFile inherits | PENDING |
| 36 | ledger-S023.tsv | 152 | 0x00bc8640 | mov eax,[ecx+0x168] | IDENTIFIED CompressedArchiveFile (M1) | PENDING |
| 37 | ledger-S023.tsv | 389 | 0x00bd09b0 | mov al,2 | IDENTIFIED AudioLoadTask (M1) | PENDING |
| 38 | ledger-S024.tsv | 306 | 0x00bf1a00 | mov eax,903 | IDENTIFIED TileText (M1) | PENDING |
| 39 | ledger-S024.tsv | 309 | 0x00bf1b50 | mov eax,904 | IDENTIFIED Tile3D (M1) | PENDING |

## Pre-coding verification (all done before any code was written)
- Canonical ledger recheck (audit/chunks/ledger-*.tsv, field 5 = verdict, row = line-1 index): ALL 39 candidates are 関数がない未実装, port_location -/none. None already-合格. Full SIGs saved in scratch ledger_rows.json.
- Exe MD5 re-verified: cca1519163124089e768cfe336c416a5 OK.
- Own exe sweep (scratch sweep_own.py / own_sweep.json): all 39 bodies re-derived from binary bytes; every skeleton+parameter matches prep/classid exactly. Notable widths: 0x004017d0 = movzx BYTE [ecx+4]; 0x004bb050 = fild DWORD [ecx+0x80] (SIG double); 0x006a8d60 = fld [ecx+0x28] ret 4 (SIG float(float), arg ignored); 0x006b75e0 = fld1 ret 12 (SIG stdcall int,int,int); 0x006f0570 = mov ax,0x20 ret 4 (SIG short stdcall(int)).
- Worktree: HEAD 9c12fe2 verified on port/s2-w31, tree clean (git status --porcelain empty).
- Tree grep (git grep on w31): NO landed type for TESGrass, TESObjectTREE, TESObjectLIGH, AlchemyItem, IngredientItem, TESWorldSpace, TileRect/Menu/Text/3D, bhkCharacterController, MobileObject, MagicTarget, SaveGameManager, BGSLoadFormBuffer, SeenData, ArchiveFile, CompressedArchiveFile, AudioLoadTask, TESTexture1024, MiddleLowProcess, DetailedActorPathHandler, Actor — all "absent" (new minimal State structs). ONE exception: TESForm exists as semantic `TesForm` in fo3_esm/src/form_runtime.rs (fields form_type: u8, flags: u32, form_id: u32, file_list); the tree's own proven form layout (fo3_esm/src/form_core.rs FormCore doc: "form type byte first, then the stored flags word, then the form ID") places the form-type byte at canon offset 0x4 (vtable at 0x0), so S001:16 is placed as a method on the existing TesForm returning its form_type byte zero-extended to i32.

## PROBABLE confirmations (executed this lane; scripts confirm_vtables.py / confirm_calls.py in scratch)
- S001:166 (0x00405e40) → CONFIRMED TESObjectTREE. TESObjectTREE primary vtable: slot 99 = 0x00405e40, neighboured by the proven TREE accessor cluster (slots 101/103/105/107/109/111 = the IDENTIFIED fld getters 0x004bafb0..0x004bb050; slot 101 reads the very field [ecx+0x6c] whose address this row returns). The IngredientItem occurrence is slot 10 of a col_offset=48 base-subobject (EffectItemList) vtable whose slots 9–11 are the 0x00405e30/40/50 run — not the TESForm-family layout. TESForm's own vtable has only 78 entries, so slot 99 is in TESObjectTREE's subclass-added region.
- S007:19 (0x005010d0) → CONFIRMED TESWorldSpace. At the FUN_004d04b0 site (0x4d05b2), ecx = return of feeder call 0x004d3780, whose body returns [ecx+0xc0] gated by flag bit [ecx+0x24]&1 — a stored-pointer getter on the land-cluster object.
- S007:20 (0x005010e0) → CONFIRMED TESWorldSpace. At sites 0x4d53e5 and 0x4d555a, ecx = [esi+0xc0] directly — the same +0xc0 pointer field the 0x005010d0 feeder returns; the pair +0xc8/+0xcc are consecutive floats on that pointee across the land functions; decomp stand-ins are literally WorldSpace1313/1314.
- S016:14 (0x006c0eb0) → CONFIRMATION FAILED → EXCLUDED. BSTask<_J> vtable has 5 entries, IOTask 8, QueuedFile 11 (slot 10 = 0xaa5240, no slot 11), QueuedFileEntry slot 11 = 0xc001e0 (a different function). The returns-3 slot is NOT introduced at the BSTask/IOTask level; LipTask and RadioConvTask each carry it at slot 11 as an override of QueuedFileEntry's different slot-11 function — two identical tiny bodies, indistinguishable from an ICF fold. No grounded single owner; never guessed.
- G022:125 (0x007eb080) → CONFIRMED MiddleLowProcess. At sites 0x72de77 and 0x72e76f the call is made on exactly the same ecx object, immediately paired with a call to 0x007eb090 — the M1-IDENTIFIED MiddleLowProcess getter (adjacent field +0xb4 vs this row's +0xb0).
- S023:150 (0x00bc8610) → CONFIRMED ArchiveFile. ArchiveFile primary vtable slot 9 = 0x00bc8610; its neighbours slots 8 (0xbcde40), 12 (0xbcd600), 13 (0xbcdcd0) are inherited unchanged by CompressedArchiveFile (whose own overrides sit at slots 5/6/7/9/10/11, incl. its proven +0x168 getter at slot 6). ArchiveFile is the unique primary-vtable owner; the PlayerCharacter occurrence is a col_offset=128 base-subobject slot (identical-body fold).

## Crate homes (owner-type ownership; ACC-2/ACC-3 repr(C) State convention for new types)
- fo3_esm (new src/form_accessors.rs + one method on existing TesForm in form_runtime.rs): TESForm, AlchemyItem, TESGrass, TESObjectLIGH, TESTexture1024, TESObjectTREE, TESWorldSpace, MagicTarget. (TESWorldSpace/MagicTarget: TES-form-side classes; fo3_esm owns the TESForm family in this tree.)
- fo3_ui (new src/tile_accessors.rs): TileRect, TileText, Tile3D, TileMenu (tile type IDs are canon data).
- fo3_physics (new src/character_controller.rs): bhkCharacterController.
- fo3_gamebryo_core (new src/mobile_object.rs): MobileObject.
- fo3_save (new src/load_save_accessors.rs): SaveGameManager, BGSLoadFormBuffer, SeenData.
- fo3_combat (append to src/ai_process.rs): Actor, MiddleLowProcess (the module already owns the actor/process accessor family).
- fo3_navigation (new src/path_handler.rs): DetailedActorPathHandler.
- fo3_bsa (new src/archive_accessors.rs): ArchiveFile, CompressedArchiveFile, AudioLoadTask.

## Stages
- [x] Inputs read (ACC-1 status, RA-ACC-1 status, CLASSID report + classid.tsv ACC-1 rows, PREP report)
- [x] Canonical ledger field-5 recheck per candidate row (all 39 未実装)
- [x] Own exe sweep (39/39 byte-exact)
- [x] PROBABLE confirmations executed (5 confirmed, 1 failed → excluded)
- [x] Worktree HEAD 9c12fe2 + clean tree verified; tree grep per owner (all absent except TesForm)
- [x] Implementation + tests (38 rows)
- [x] Commit(s) + record immediately
- [x] Scoped cargo test per touched crate + totals recorded

## COMMIT (recorded immediately after committing, Improvement #19)
COMMITTED: **7cf4d1ebcb17a4e60336390aa4382ad137bb7b93** on port/s2-w31 (parent 9c12fe2). 16 files changed, 798 insertions, 0 deletions. Tree clean after commit. Local only, no push.
Files: new modules crates/fo3_esm/src/form_accessors.rs, crates/fo3_ui/src/tile_accessors.rs, crates/fo3_physics/src/character_controller.rs, crates/fo3_gamebryo_core/src/mobile_object.rs, crates/fo3_save/src/load_save_accessors.rs, crates/fo3_navigation/src/path_handler.rs, crates/fo3_bsa/src/archive_accessors.rs; appends to crates/fo3_esm/src/form_runtime.rs (TesForm::form_type_value) and crates/fo3_combat/src/ai_process.rs (ActorState, MiddleLowProcessState); +1 `pub mod` line in the lib.rs of fo3_esm, fo3_ui, fo3_physics, fo3_gamebryo_core, fo3_save, fo3_navigation, fo3_bsa (fo3_combat's ai_process module already existed).
Pre-commit process check (Window 19): one cargo.exe (PID 3384, started 15:34:06, `cargo test -p fo3_esm` with NO filter argument — not any command of this lane, whose runs all carried filters and had all completed with results; a second cargo + rustc pair seen at 15:37 had finished by commit time) — no cargo/rustc of this lane was running against w31 at commit time, and the commit changed no working-tree files.

## Scoped test results (CARGO_TARGET_DIR=A:\tmp\s2t-w31, CARGO_BUILD_JOBS=3, all on PC)
- fo3_esm `cargo test -p fo3_esm form_accessors`: 8 passed, 0 failed
- fo3_ui `cargo test -p fo3_ui tile_accessors`: 1 passed, 0 failed
- fo3_physics `cargo test -p fo3_physics character_controller_constant`: 1 passed, 0 failed
- fo3_gamebryo_core `cargo test -p fo3_gamebryo_core mobile_object`: 1 passed, 0 failed
- fo3_save `cargo test -p fo3_save load_save_accessors`: 3 passed, 0 failed
- fo3_combat `cargo test -p fo3_combat ai_process`: 11 passed (9 pre-existing ACC-2 + 2 new), 0 failed; `acc1r` filter: 2 passed
- fo3_navigation `cargo test -p fo3_navigation path_handler`: 1 passed, 0 failed
- fo3_bsa `cargo test -p fo3_bsa archive_accessors`: 3 passed, 0 failed
New tests total: 20 passed, 0 failed. No ledger rows flipped by this lane.

## Implemented rows (38)
Format: ledger line · VA · exe skeleton (own sweep) · owner · port accessor.
### fo3_esm (22)
- S001 16 · 0x004017d0 · movzx eax, byte [ecx+0x4] · TESForm · TesForm::form_type_value -> i32 (existing TesForm in form_runtime.rs)
- S001 26 · 0x004018a0 · lea eax,[ecx+0x88] · AlchemyItem · AlchemyItemState::field_0x88_ref -> &i32
- S001 166 · 0x00405e40 · lea eax,[ecx+0x6c] · TESObjectTREE (PROBABLE, confirmed) · TesObjectTreeState::field_0x6c_ref -> &f32
- S004 301 · 0x004ae330 · mov al,[ecx+0x48] · TESGrass · TesGrassState::field_0x48 -> u8
- S004 302 · 0x004ae340 · mov al,[ecx+0x49] · TESGrass · TesGrassState::field_0x49 -> u8
- S004 303 · 0x004ae350 · mov al,[ecx+0x4a] · TESGrass · TesGrassState::field_0x4a -> u8
- S004 306 · 0x004ae3a0 · mov ax,[ecx+0x4c] · TESGrass · TesGrassState::field_0x4c -> i16
- S004 309 · 0x004ae3e0 · fld [ecx+0x54] · TESGrass · TesGrassState::field_0x54 -> f32
- S004 310 · 0x004ae3f0 · fld [ecx+0x58] · TESGrass · TesGrassState::field_0x58 -> f32
- S004 311 · 0x004ae400 · fld [ecx+0x5c] · TESGrass · TesGrassState::field_0x5c -> f32
- S004 312 · 0x004ae410 · fld [ecx+0x60] · TESGrass · TesGrassState::field_0x60 -> f32
- S004 385 · 0x004b1c70 · lea eax,[ecx+0xbc] · TESObjectLIGH · TesObjectLighState::field_0xbc_ref -> &[u8; 4]
- S004 537 · 0x004ba420 · mov eax,1024 · TESTexture1024 · TesTexture1024State::constant_int_1024 -> i32
- S004 553 · 0x004bafb0 · fld [ecx+0x6c] · TESObjectTREE · TesObjectTreeState::field_0x6c -> f32
- S004 555 · 0x004bafd0 · fld [ecx+0x70] · TESObjectTREE · TesObjectTreeState::field_0x70 -> f32
- S004 557 · 0x004baff0 · fld [ecx+0x74] · TESObjectTREE · TesObjectTreeState::field_0x74 -> f32
- S004 559 · 0x004bb010 · fld [ecx+0x78] · TESObjectTREE · TesObjectTreeState::field_0x78 -> f32
- S004 561 · 0x004bb030 · fld [ecx+0x7c] · TESObjectTREE · TesObjectTreeState::field_0x7c -> f32
- S004 563 · 0x004bb050 · fild dword [ecx+0x80] · TESObjectTREE · TesObjectTreeState::field_0x80 -> f64
- S007 19 · 0x005010d0 · fld [ecx+0xc8] · TESWorldSpace (PROBABLE, confirmed) · TesWorldSpaceState::field_0xc8 -> f32
- S007 20 · 0x005010e0 · fld [ecx+0xcc] · TESWorldSpace (PROBABLE, confirmed) · TesWorldSpaceState::field_0xcc -> f32
- S015 520 · 0x006b75e0 · fld1 ret 12 · MagicTarget · MagicTargetState::constant_float_one(3 i32 args) -> f32
### fo3_ui (4)
- S007 611 · 0x0051e120 · mov eax,901 · TileRect · TileRectState::constant_int_901 -> i32
- S008 683 · 0x0053dd00 · mov eax,905 · TileMenu · TileMenuState::constant_int_905 -> i32
- S024 306 · 0x00bf1a00 · mov eax,903 · TileText · TileTextState::constant_int_903 -> i32
- S024 309 · 0x00bf1b50 · mov eax,904 · Tile3D · Tile3DState::constant_int_904 -> i32
### fo3_physics (1)
- S015 48 · 0x006a30c0 · mov eax,192 · bhkCharacterController · BhkCharacterControllerState::constant_int_192 -> i32
### fo3_gamebryo_core (1)
- S015 229 · 0x006a8d60 · fld [ecx+0x28] ret 4 · MobileObject · MobileObjectState::field_0x28(f32 arg) -> f32
### fo3_save (3)
- S016 320 · 0x006d4180 · mov eax,21 · SaveGameManager · SaveGameManagerState::save_version -> i32
- S017 4 · 0x006e04b0 · mov al,[ecx+0x1c] · BGSLoadFormBuffer · BgsLoadFormBufferState::field_0x1c -> i8
- S017 215 · 0x006f0570 · mov ax,32 ret 4 · SeenData · SeenDataState::constant_short_32(1 i32 arg) -> i16
### fo3_combat (3)
- S017 493 · 0x006f7f20 · mov eax,[ecx+0x13c] · Actor · ActorState::field_0x13c -> i32
- G022 125 · 0x007eb080 · mov eax,[ecx+0xb0] · MiddleLowProcess (PROBABLE, confirmed) · MiddleLowProcessState::field_0xb0 -> i32
- G022 126 · 0x007eb090 · mov eax,[ecx+0xb4] · MiddleLowProcess · MiddleLowProcessState::field_0xb4 -> i32
### fo3_navigation (1)
- G022 22 · 0x007e1280 · mov al,[ecx+0xde] · DetailedActorPathHandler · DetailedActorPathHandlerState::field_0xde -> i8
### fo3_bsa (3)
- S023 150 · 0x00bc8610 · mov eax,[ecx+0x154] · ArchiveFile (PROBABLE, confirmed) · ArchiveFileState::field_0x154 -> i32
- S023 152 · 0x00bc8640 · mov eax,[ecx+0x168] · CompressedArchiveFile · CompressedArchiveFileState::field_0x168 -> i32
- S023 389 · 0x00bd09b0 · mov al,2 · AudioLoadTask · AudioLoadTaskState::constant_byte_2 -> i8
(Count check: fo3_esm 22 listed above incl. S001/S007/S015 rows — recount: S001 3 + S004 16 + S007 2 + S015 1 = 22; total = 22+4+1+1+3+3+1+3 = 38 ✓)

## Excluded rows (1 of the 39 candidates, + 9 out-of-scope)
- S016 14 · 0x006c0eb0 · mov al,3 · PROBABLE confirmation FAILED (see PROBABLE confirmations section): the returns-3 slot is not introduced at the BSTask/IOTask level (BSTask<_J> vtable 5 entries, IOTask 8, QueuedFileEntry slot 11 holds a different function); LipTask/RadioConvTask slot-11 identity is indistinguishable from an ICF fold of two overrides. No grounded single owner — excluded, never guessed.
- Out of scope (CLASSID UNIDENTIFIED, remain excluded): S004:579, S004:580, S007:32, S016:230, S017:364, G022:221, G022:265, S024:149, S024:170.

## Ledger defects found
None new. (S016:320's identity is implemented per the CLASSID settlement as a SaveGameManager method; the ledger row itself was already binary-correct as a constant 21 — the ownership framing lives in the decomp caller context, a repair-pass matter already on record.)
