# S2-RA-GEN-ACC-4 — Independent re-audit of GEN-ACC-4 (ACC-4)

Scope: 49 candidate rows — 38 implemented, 11 excluded (G020:375 PROBABLE-failed + 10 CLASSID UNIDENTIFIED). Subject commit 2062aec803fe3837475e97f42797c72d52d0bb17 on port/s2-w31, stacked on 7cf4d1e. Evidence basis: real exe VAs (VM copy Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 — re-verified this lane).
Method: own disassembly sweep of all 49 bodies (scratch sweep.py), own RTTI COL/vtable reconstruction (scratch vt.py: 2,572 TDs, 3,376 COLs — counts reproduce CLASSID exactly), own call-site scan for G020:60, per-file git show fetch of the commit, SIG cross-check against precheck record. READ-ONLY: no code/ledger edits.

## Stages
- [x] Stage 0: records read (IMPL-STATUS, CLASSID-REPORT + classid.tsv ACC-4 rows, PREP), diff fetched (8 files, +657/−2 — re-verified by own git diff --stat)
- [x] Stage 1: disassembly sweep 49/49 — every implemented body matches the port element-for-element (load kind, offset, width, ret = plain `ret` everywhere, no ret imm16 in this slice)
- [x] Stage 2: owner attribution re-verification (own vtable reconstruction, all rows)
- [x] Stage 3: exclusions (G020:375 + 10 UNIDENTIFIED)
- [x] Stage 4: placement/typing judgements
- [x] Stage 5: tests derivation check
- [x] Stage 6: diff confinement + naming grep
- [x] Stage 7: verdicts written

## Stage 1 — body sweep (own capstone disassembly, scratch/sweep_out.txt)
All 38 implemented bodies re-derived from exe bytes; each matches the port:
- 21 menu/tile constants: exe immediates 902, 1059, 1016, 1051, 1054, 1060, 1003, 1056, 1053, 1026, 1048, 1057, 1008, 1047, 1009, 1055, 1004, 1002, 1027, 1007, 1014 — port returns each exactly (menu_accessors.rs, one per class).
- Bounds: 0x0046c1d0 mov eax,30; 0x0046c650 mov eax,24; 0x0046c660 mov eax,36 — port exact.
- S013:528/529: fild dword [0x00f4cc50] / [0x00f4cc4c]; globals read from exe data myself: [0x00f4cc4c]=640 (width), [0x00f4cc50]=480 (height) — port defaults 640/480 and `as f32` conversion match.
- Loads: [ecx+0x9] mov al (PerkEntry), [ecx+0x1b4] mov eax (TESNPC), [ecx+0x118] mov eax (Projectile), fld [ecx+0x20] (PC f32), mov al [ecx+0x644], mov eax [ecx+0x8fc]/[0x918]/[0x690]/[0x694]/[0x150], lea [ecx+0x7b4], lea [ecx−0x100] (bytes 8d 81 00 ff ff ff, disp −256) — port offsets/widths/channels all exact. SIG typings cross-checked per row (ledger SIGs): int→i32, unsigned int→u32, char→i8, unsigned char→u8, float→f32, int*→&i32 — all match the port.

## Stage 2 — owner attribution (own RTTI/vtable reconstruction, scratch/vt_out.txt + presences.json)
Every IDENTIFIED row's presence reproduces the CLASSID record exactly (class, COL offset, slot): TileImage slot 3; all 20 menus slot 13 on their own named vtables; BSOcclusionPlane slot 36 col 0 (second presence BSPortal slot 36 = derived, ancestry-related); BSMultiBoundAABB slots 43/44; BGSEntryPointPerkEntry slot 1; TESActorBase slot 9 col_offset 256; TESNPC slot 98 col 0; PlayerCharacter primary (col 0) slots 280/264/252/203/205/310 and col_offset-128 subobject slot 13 (G020:382).
- G011:140 CONFIRMED, owner correction CORRECT: BSMultiBoundShape's own vtable (0xe8a594) slot 43 = 0x00c001e0 (generic stub; slot 44 also stub) — not introduced at Shape level. BSMultiBoundAABB primary slot 43 = 0x0046c650, slot 44 = 0x0046c660 (the IDENTIFIED 36 row); OBB inherits both (its CHD bases: OBB→AABB→Shape, verified from CHD); Sphere/Capsule slot 43 = 0x00802330 (different override); bhkLiquidAction slot 42 is an unrelated fold. Port owner BSMultiBoundAABB = correct.
- S009:362 CONFIRMED Projectile: Projectile primary vtable (0xe1c8d4) slot 90 = 0x00550740, neighbours 0x004e6bc0/0x00794c40/0x004e7ff0/0x004e8010 exactly as recorded; inherited at slot 90 by Beam/Flame/Grenade/Missile. Other presences are folds: HighProcess/MiddleHighProcess primary slot 83, TESCreature col_offset-48 subobject slot 22. Projectile CHD bases (MobileObject/TESObjectREFR/TESForm/…) are disjoint from the process line. Port owner Projectile = correct.
- G020:60 CONFIRMED PlayerCharacter: own E8 scan finds exactly 33 direct call sites; the 6 sites inside the 0x0077b3a0 function (0x77ba7e, 0x77baab, 0x77bd43, 0x77be2f, 0x77bede, 0x77c430) are each immediately preceded by `mov ecx, edi`/`mov ecx, ebp` (the caller frame's this registers), and the player-named sites 0x775926/0x7759be pass ecx = ebx (0x775924 `mov ecx, ebx`). Matches the recorded confirmation outcome.

## Stage 3 — exclusions
- G020:375 EXCLUSION JUSTIFIED (own slot-neighbour re-run): presences = TESCreature primary slot 98 (neighbours 0x54e910/0x54e920/0x54e900/0x550350 — form-file functions), HighProcess + MiddleHighProcess primary slot 305 (neighbours 0x7594e0/0x759690/0x73b5b0/0x754580 — process functions incl. the IDENTIFIED 0x0073b5b0), and PlayerCharacter ONLY in a col_offset-140 subobject vtable (0xe18080, slot 2; neighbours 0x76c860/0x70c900/0x52a5e0/0x76cec0 — the MagicTarget subobject at offset 140 per PlayerCharacter CHD, not the player getter cluster). PlayerCharacter is genuinely not singled out; three native presences stand equal. Exclusion stands.
- 10 UNIDENTIFIED — all JUSTIFIED: my own vtable reconstruction finds NO vtable presence for any of 0x004750a0, 0x004750b0, 0x005429f0, 0x0054b770, 0x0054b780, 0x0054bd60, 0x0054bef0, 0x0055c780, 0x0061e7a0, 0x0076be70 (and likewise none for the two free fild rows and G020:60, which were identified by M2/M4 instead). Bodies re-swept and match the CLASSID parameters; each row's stated blocker (no vtable entry, stand-in/untraceable call sites) is consistent with the binary evidence. No grounded owner exists for any of the 10.

## Stage 4 — placement/typing judgements
- CharGenMenu 1048 as u32: CORRECT — its ledger SIG is `unsigned int` (the only unsigned menu SIG; all other menus are `int` → i32 in the port, verified per-row).
- TESActorBase lea −0x100: CORRECT — exe bytes 8d 81 00 ff ff ff = lea eax,[ecx−0x100]; the method sits on the subobject at +0x100 (COL offset 256, slot 9) and returns the enclosing base address. Port models the member at offset 0x100 and `enclosing_base_ref` subtracts 0x100 from the member address — arithmetic and direction exact.
- BGSEntryPointPerkEntry i8: CORRECT — body is `mov al,[ecx+0x9]`, SIG `char` (signed); port stores/returns i8. NON-BLOCKING seam: the exe leaves the upper bits of eax undefined (plain mov al, no extension); the port returns the stored i8 value, which is the slice's established convention for mov-al rows and preserves the byte's signed interpretation.
- PlayerCharacterState layout arithmetic re-added by hand: pads land every field exactly on its exe offset (0x20/0x150/0x644/0x690/0x694/0x7b4/0x8fc/0x918), size 0x91c. ProjectileState pad 280 = 0x118, size 0x11c. TesNpcState pad 436 = 0x1b4. All exact.

## Stage 5 — tests (8 new)
All expected values derive from canon, not from implementation output: menu test asserts the 21 exe immediates; display test asserts f32 bit patterns of the exe-data initials (640.0 = 0x44200000, 480.0 = 0x43f00000 — both correct); bound test asserts 30/24/36; the five field tests assert canon offsets (offset_of) plus round-trips of arbitrary stored values (incl. 0xDEADBEEF proving u32 range for TESNPC/Projectile, −5/127 proving i8 for PerkEntry, pointer-identity for the TESActorBase enclosing address and the PC lea field). No test merely echoes a getter's own constant from the code under test beyond the canon constants themselves.

## Stage 6 — diff confinement + naming
Own `git diff 7cf4d1e..2062aec --stat`: exactly 8 files, 657 insertions, 2 deletions (the 2 deletions are trailing-whitespace on the two lib.rs mod lines). All changes inside the slice's modules: new menu_accessors.rs / display_accessors.rs / bound_accessors.rs; appends only (pure additions at EOF) to mobile_object.rs, form_accessors.rs, ai_process.rs; mod declarations in the two lib.rs files. Nothing outside the slice.
Naming grep over all added code incl. tests: no FUN_/DAT_/Cls_/GlobalObjectO2, no canon VA addresses. Hex literals present are only field offsets (layout data), struct sizes, and test value/bit-pattern constants — canon DATA values (menu IDs 902…1060, type names) reproduce the exe/RTTI bytes exactly.

## NON-BLOCKING seams (judged, do not block)
1. S013 rows are free functions in the original; the port exposes them as methods on a ScreenDimensionsState struct holding both globals. Placement/modelling seam only — values, conversion (fild = int32→float) and defaults are exact.
2. BGSEntryPointPerkEntry mov-al upper-bit semantics (Stage 4) — byte value and signedness exact; undefined upper bits have no port counterpart by design.
3. TESActorBaseState is sized 0x100 with its zero-sized member at offset 0x100 (one past the last proven byte); the enclosing-address arithmetic it exists to express is exact and test-proven.

## Verdicts
- Implemented rows (38/38): PASS — every element (body, parameter, owner, typing, placement, test) verified against the real exe.
  G011:130, G011:140, G011:141, S009:136, S009:359, S009:362, S009:469, S013:528, S013:529, S014:56/107/110/132/135/181/195/201/235/247/274/314/340/349/380, G015:16/79/111/156/185/204, G020:60/205/371/373/377/379/380/382.
- Exclusions (11/11): JUSTIFIED — G020:375 (confirmation genuinely inconclusive on my own re-run) + the 10 CLASSID UNIDENTIFIED (no vtable presence, no grounded owner).
- Overall: GEN-ACC-4 implementation at 2062aec is element-exact. No FAILs, no blockers. The impl lane's note about the classid evidence text for S009:362 mentioning a [ecx−0x100] body is itself correct — that displacement belongs to adjacent row S009:359; 362's binary body is mov eax,[ecx+0x118], which is what the port implements (a CLASSID evidence-text defect, not an implementation defect; no ledger edited by this lane).
