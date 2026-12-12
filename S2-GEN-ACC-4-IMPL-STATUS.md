# S2-GEN-ACC-4-IMPL STATUS
Lane: S2-GEN-ACC-4-IMPL (ACC-4, 49 rows: f3blk_00620000 15 + f3blk_00760000 10 + f3blk_00540000 10 + f3blk_00640000 6 + f3blk_00460000 5 + f3blk_00600000 3)
Worktree: A:\Project\openfo3-s2-w31, branch port/s2-w31, expected HEAD 7cf4d1ebcb17a4e60336390aa4382ad137bb7b93 (GEN-ACC-1R cap) — verification in progress
Exe: VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 must be cca1519163124089e768cfe336c416a5 — verification in progress
Scratch: ~/workspace/openfallout3/step2-scratch-gen-acc-4/
CLASSID (step2-scratch-classid-acc/classid.tsv): IDENTIFIED 35 / PROBABLE 4 / UNIDENTIFIED 10.

## Pre-coding verification (all done before any code was written)
- Exe MD5 re-verified: cca1519163124089e768cfe336c416a5 OK.
- Canonical ledger recheck (audit/chunks/ledger-*.tsv, VA-keyed, field 5 = verdict): ALL 49 candidates are 関数がない未実装, port_location -. None already-合格. Full SIGs + bodies saved in scratch precheck.json.
- Own exe sweep (scratch precheck.py, capstone on exe bytes): all 49 bodies re-derived; every skeleton+parameter matches prep/classid exactly. Screen globals read from exe data: [0x00f4cc50] init 480, [0x00f4cc4c] init 640.
- Worktree: HEAD 7cf4d1ebcb17a4e60336390aa4382ad137bb7b93 verified on port/s2-w31, tree clean (git status --porcelain empty).
- Tree grep (git grep on w31): no landed PlayerCharacterState / BSMultiBound* / TESNPC / TESActorBase / ProjectileState types (hits were unrelated mentions in actor_base_data.rs, rtti_objects.rs, fo3_nif blocks, fo3_render scene files — no accessor State structs). All owners below are new minimal State structs, except appends to existing modules (fo3_esm::form_accessors, fo3_gamebryo_core::mobile_object, fo3_combat::ai_process) following ACC-1R/ACC-2 conventions.

## PROBABLE confirmations (executed this lane; scratch confirm2/3/4.py, binary-first)
- G011:140 (0x0046c650, returns 24) → CONFIRMED with corrected owner BSMultiBoundAABB. The specified step (find the BSMultiBoundShape vtable, check whether the slot is introduced there) was executed: BSMultiBoundShape's own vtable (0xe8a594) holds the generic stub 0x00c001e0 at slot 43 — the slot is NOT introduced at Shape level. It is introduced at BSMultiBoundAABB (primary vtable slot 43; slot 44 is the IDENTIFIED AABB returns-36 row; OBB derives from AABB per CHD, so its slot-43 presence is inheritance; Sphere/Capsule carry a different override 0x00802330 at slot 43; the bhkLiquidAction presence is an unrelated fold). Owner = BSMultiBoundAABB on direct M1 evidence, not a guess.
- S009:362 (0x00550740, mov eax,[ecx+0x118], SIG unsigned int) → CONFIRMED Projectile. Projectile's own primary vtable defines it at slot 90 with projectile-family neighbours (0x004e6bc0/0x00794c40/0x004e7ff0/0x004e8010), inherited unchanged by Beam/Flame/Grenade/Missile at slot 90. The specified sub-step: the process classes share NO base with the Projectile line (CHD: Projectile ← MobileObject/TESObjectREFR/TESForm; HighProcess ← BaseProcess only — disjoint), so the High/MiddleHighProcess slot-83 presence is an identical-body fold, as is the TESCreature base-subobject (col_offset 48) presence. Unique primary-vtable defining owner = Projectile (ACC-1R S023:150 reasoning).
- G020:60 (0x00765430, fld [ecx+0x20]) → CONFIRMED PlayerCharacter. Specified step executed: 33 direct call sites scanned in the exe; the 6 sites inside the player-centric function at 0x0077b3a0+ (0x77ba7e, 0x77baab, 0x77bd43, 0x77be2f, 0x77bede, 0x77c430) all pass ecx = the caller frame's this register (edi/ebp), and the PlayerCharacter-named caller sites (0x775926, 0x7759be) pass ecx = ebx (the player object) — the expected outcome (player object / its method frame), matching the classid M2+M3 evidence.
- G020:375 (0x0077b320, mov eax,[ecx+0x140]) → CONFIRMATION INCONCLUSIVE → EXCLUDED. Specified step (slot-neighbour comparison in PlayerCharacter vs MiddleHighProcess vtables) executed: PlayerCharacter's only presence is a base-subobject vtable (col_offset 140, slot 2; neighbours 0x0076c860/0x0070c900/0x0052a5e0/0x0076cec0 — a small interface subobject, not the player getter cluster), while TESCreature (primary slot 98, neighbours all 0x54xxxx form-file functions) and MiddleHighProcess/HighProcess (primary slot 305, neighbours process functions incl. the IDENTIFIED 0x0073b5b0) hold equally native primary-vtable presences. The step does not single out PlayerCharacter; per the ACC-1R S016:14 precedent the row is excluded, never guessed.

## Crate homes (owner-type ownership; ACC-1R/ACC-2 repr(C) State convention for new types)
- fo3_ui (new src/menu_accessors.rs): TileImage + 20 menu classes (menu/tile ID constants, 21 rows). (new src/display_accessors.rs): the two screen-dimension globals (fild rows).
- fo3_gamebryo_core (new src/bound_accessors.rs): BSOcclusionPlane, BSMultiBoundAABB. (append to src/mobile_object.rs): Projectile.
- fo3_esm (append to src/form_accessors.rs): BGSEntryPointPerkEntry, TESNPC, TESActorBase.
- fo3_combat (append to src/ai_process.rs): PlayerCharacter (8 rows: G020:60 + 205/371/373/377/379/380/382).

## Candidate list (BEFORE coding) — 49 rows
Field-5 verdicts: all 49 = 関数がない未実装 (see above). Tree grep: all owners absent as accessor types (see above).

### IDENTIFIED (35)
- G011:130 0x0046c1d0 mov eax,30 — BSOcclusionPlane
- G011:141 0x0046c660 mov eax,36 — BSMultiBoundAABB
- S009:136 0x005464b0 mov al,[ecx+0x9] — BGSEntryPointPerkEntry
- S009:359 0x00550400 lea eax,[ecx-0x100] — TESActorBase
- S009:469 0x00555580 mov eax,[ecx+0x1b4] — TESNPC
- S013:528 0x0061a660 fild [abs 0x00f4cc50] — free fn, screen height (init 480)
- S013:529 0x0061a670 fild [abs 0x00f4cc4c] — free fn, screen width (init 640)
- S014:56 0x00625c10 mov eax,902 — TileImage; S014:107 0x0062cca0 1059 TutorialMenu; S014:110 0x0062cd10 1016 QuantityMenu; S014:132 0x0062dda0 1051 TextEditMenu; S014:135 0x0062e030 1054 SurgeryMenu; S014:181 0x00630c80 1060 SPECIALBookMenu; S014:195 0x006312a0 1003 StatsMenu; S014:201 0x00631590 1056 VATSMenu; S014:235 0x00633e80 1053 BarterMenu; S014:247 0x00634e20 1026 BookMenu; S014:274 0x00636500 1048 CharGenMenu; S014:314 0x006390d0 1057 ComputersMenu; S014:340 0x0063b010 1008 ContainerMenu; S014:349 0x0063c080 1047 CreditsMenu; S014:380 0x0063e320 1009 DialogMenu
- G015:16 0x00641f70 1055 HackingMenu; G015:79 0x00649be0 1004 HUDMainMenu; G015:111 0x006538e0 1002 InventoryMenu; G015:156 0x00656b50 1027 LevelUpMenu; G015:185 0x00658560 1007 LoadingMenu; G015:204 0x0065a140 1014 LockPickMenu
- G020:205 0x0076d2c0 mov al,[ecx+0x644] — PlayerCharacter; G020:371 0x0077b2e0 mov eax,[ecx+0x8fc]; G020:373 0x0077b300 [ecx+0x918]; G020:377 0x0077b340 [ecx+0x690]; G020:379 0x0077b360 [ecx+0x694]; G020:380 0x0077b370 lea [ecx+0x7b4]; G020:382 0x0077b390 [ecx+0x150] — all PlayerCharacter

### PROBABLE (4) — confirmation step must run first
- G011:140 0x0046c650 mov eax,24 — BSMultiBoundShape (common base of AABB/OBB). Confirm: find BSMultiBoundShape vtable/COL, check slot introduced there.
- S009:362 0x00550740 mov eax,[ecx-0x100+0x118]=[ecx+0x18 eff.] (prep param [ecx+0x118]) — Projectile family. Confirm: identify base subobject at +0x100 in Projectile layout; check process classes share that base.
- G020:60 0x00765430 fld [ecx+0x20] — PlayerCharacter family. Confirm: trace ecx at FUN_0077b3a0 sites (expected: player object or direct member).
- G020:375 0x0077b320 mov eax,[ecx+0x140] — PlayerCharacter. Confirm: slot-neighbour comparison in PlayerCharacter vs MiddleHighProcess vtables.

### UNIDENTIFIED (10) — excluded with CLASSID reasons
- G011:244 0x004750a0 mov ax,[ecx+0x0]; G011:245 0x004750b0 mov ax,[ecx+0x2]; S009:40 0x005429f0 lea [ecx+0x34]; S009:262 0x0054b770 mov ax,[ecx+0x10]; S009:263 0x0054b780 movzx [esp+0x4]; S009:281 0x0054bd60 mov al,[ecx+0x28]; S009:289 0x0054bef0 movzx [ecx+0x10]; S009:534 0x0055c780 movzx [ecx+0x60]; S013:640 0x0061e7a0 mov al,[ecx+0x21]; G020:171 0x0076be70 lea [ecx+0x70c]. All: no vtable entry, call sites stand-in only / untraceable ecx, neighbours disagree, decomp owner stand-in.

## Stages
- [x] Inputs read (PREP-REPORT slice plan, CLASSID-REPORT + classid.tsv ACC-4 rows, ACC-1R + ACC-2 status conventions)
- [x] Canonical ledger field-5 recheck + SIG extraction per candidate (all 49 未実装)
- [x] Own exe sweep (49/49 byte-exact vs classid/prep)
- [x] PROBABLE confirmations (3 confirmed — one with corrected owner — 1 inconclusive → excluded)
- [x] Worktree HEAD 7cf4d1e + clean tree verified; tree grep per owner (all absent)
- [x] Implementation + tests (38 rows: 35 IDENTIFIED + 3 PROBABLE-confirmed; 11 excluded)
- [x] Scoped cargo tests per touched crate
- [x] Commit + record immediately

## COMMIT (recorded immediately after committing)
COMMITTED: **2062aec803fe3837475e97f42797c72d52d0bb17** on port/s2-w31 (parent 7cf4d1e). 8 files changed, 657 insertions, 2 deletions. Tree clean after commit. Local only, no push.
Files: new crates/fo3_ui/src/menu_accessors.rs, crates/fo3_ui/src/display_accessors.rs, crates/fo3_gamebryo_core/src/bound_accessors.rs; appends to crates/fo3_esm/src/form_accessors.rs (BgsEntryPointPerkEntryState, TesNpcState, TesActorBaseState+member), crates/fo3_gamebryo_core/src/mobile_object.rs (ProjectileState), crates/fo3_combat/src/ai_process.rs (PlayerCharacterState); +mod lines in fo3_ui/src/lib.rs (+2) and fo3_gamebryo_core/src/lib.rs (+1). New-file SHA-256 verified on PC after scp (menu 34f70607…, display 1418f270…, bound 08f7b979…).
Pre-commit process check: one cargo.exe (PID 17888, `cargo test -p fo3_gamebryo_core extra_data`, target A:\tmp\cargo-w34-gbgc — another lane's w34 worktree, NOT w31) plus its rustc children were running; no cargo/rustc of this lane or against w31 was running at commit time.

## Scoped test results (CARGO_TARGET_DIR=A:\tmp\s2t-w31, CARGO_BUILD_JOBS=3, all on PC)
- fo3_ui `cargo test -p fo3_ui menu_accessors`: 1 passed, 0 failed
- fo3_ui `cargo test -p fo3_ui display_accessors`: 1 passed, 0 failed
- fo3_gamebryo_core `cargo test -p fo3_gamebryo_core bound_accessors`: 1 passed, 0 failed
- fo3_gamebryo_core `cargo test -p fo3_gamebryo_core acc4` (Projectile): 1 passed, 0 failed
- fo3_esm `cargo test -p fo3_esm acc4`: 3 passed, 0 failed; regression `form_accessors`: 11 passed (8 pre-existing + 3 new), 0 failed
- fo3_combat `cargo test -p fo3_combat acc4`: 2 passed, 0 failed; regression `ai_process`: 13 passed (11 pre-existing + 2 new), 0 failed
New tests total: 8 passed, 0 failed. No ledger rows flipped by this lane.

## Implemented rows (38)
Format: ledger line · VA · exe skeleton (own sweep) · owner · port accessor.
### fo3_ui menu_accessors (21 constant_int rows)
- S014 56 · 0x00625c10 · mov eax,902 · TileImage · TileImageState::constant_int_902 -> i32
- S014 107 · 0x0062cca0 · mov eax,1059 · TutorialMenu · TutorialMenuState::constant_int_1059 -> i32
- S014 110 · 0x0062cd10 · mov eax,1016 · QuantityMenu · QuantityMenuState::constant_int_1016 -> i32
- S014 132 · 0x0062dda0 · mov eax,1051 · TextEditMenu · TextEditMenuState::constant_int_1051 -> i32
- S014 135 · 0x0062e030 · mov eax,1054 · SurgeryMenu · SurgeryMenuState::constant_int_1054 -> i32
- S014 181 · 0x00630c80 · mov eax,1060 · SPECIALBookMenu · SpecialBookMenuState::constant_int_1060 -> i32
- S014 195 · 0x006312a0 · mov eax,1003 · StatsMenu · StatsMenuState::constant_int_1003 -> i32
- S014 201 · 0x00631590 · mov eax,1056 · VATSMenu · VatsMenuState::constant_int_1056 -> i32
- S014 235 · 0x00633e80 · mov eax,1053 · BarterMenu · BarterMenuState::constant_int_1053 -> i32
- S014 247 · 0x00634e20 · mov eax,1026 · BookMenu · BookMenuState::constant_int_1026 -> i32
- S014 274 · 0x00636500 · mov eax,1048 · CharGenMenu · CharGenMenuState::constant_int_1048 -> u32 (SIG unsigned int)
- S014 314 · 0x006390d0 · mov eax,1057 · ComputersMenu · ComputersMenuState::constant_int_1057 -> i32
- S014 340 · 0x0063b010 · mov eax,1008 · ContainerMenu · ContainerMenuState::constant_int_1008 -> i32
- S014 349 · 0x0063c080 · mov eax,1047 · CreditsMenu · CreditsMenuState::constant_int_1047 -> i32
- S014 380 · 0x0063e320 · mov eax,1009 · DialogMenu · DialogMenuState::constant_int_1009 -> i32
- G015 16 · 0x00641f70 · mov eax,1055 · HackingMenu · HackingMenuState::constant_int_1055 -> i32
- G015 79 · 0x00649be0 · mov eax,1004 · HUDMainMenu · HudMainMenuState::constant_int_1004 -> i32
- G015 111 · 0x006538e0 · mov eax,1002 · InventoryMenu · InventoryMenuState::constant_int_1002 -> i32
- G015 156 · 0x00656b50 · mov eax,1027 · LevelUpMenu · LevelUpMenuState::constant_int_1027 -> i32
- G015 185 · 0x00658560 · mov eax,1007 · LoadingMenu · LoadingMenuState::constant_int_1007 -> i32
- G015 204 · 0x0065a140 · mov eax,1014 · LockPickMenu · LockPickMenuState::constant_int_1014 -> i32
### fo3_ui display_accessors (2)
- S013 528 · 0x0061a660 · fild dword [0x00f4cc50] (init 480) · free fn (screen height) · ScreenDimensionsState::height_as_float -> f32 (default 480)
- S013 529 · 0x0061a670 · fild dword [0x00f4cc4c] (init 640) · free fn (screen width) · ScreenDimensionsState::width_as_float -> f32 (default 640)
### fo3_gamebryo_core (4)
- G011 130 · 0x0046c1d0 · mov eax,30 · BSOcclusionPlane · BsOcclusionPlaneState::constant_int_30 -> i32 (bound_accessors.rs)
- G011 140 · 0x0046c650 · mov eax,24 · BSMultiBoundAABB (PROBABLE, confirmed with corrected owner — see confirmations) · BsMultiBoundAabbState::constant_int_24 -> i32
- G011 141 · 0x0046c660 · mov eax,36 · BSMultiBoundAABB · BsMultiBoundAabbState::constant_int_36 -> i32
- S009 362 · 0x00550740 · mov eax,[ecx+0x118] · Projectile (PROBABLE, confirmed) · ProjectileState::field_0x118 -> u32 (mobile_object.rs)
### fo3_esm form_accessors (3)
- S009 136 · 0x005464b0 · mov al,[ecx+0x9] · BGSEntryPointPerkEntry · BgsEntryPointPerkEntryState::field_0x9 -> i8 (SIG char)
- S009 359 · 0x00550400 · lea eax,[ecx-0x100] · TESActorBase · TesActorBaseMemberState::enclosing_base_ref -> &TesActorBaseState (member at 0x100)
- S009 469 · 0x00555580 · mov eax,[ecx+0x1b4] · TESNPC · TesNpcState::field_0x1b4 -> u32 (SIG unsigned int)
### fo3_combat ai_process (8, all PlayerCharacter)
- G020 60 · 0x00765430 · fld [ecx+0x20] (PROBABLE, confirmed) · PlayerCharacterState::field_0x20 -> f32
- G020 205 · 0x0076d2c0 · mov al,[ecx+0x644] · field_0x644 -> u8
- G020 371 · 0x0077b2e0 · mov eax,[ecx+0x8fc] · field_0x8fc -> i32
- G020 373 · 0x0077b300 · mov eax,[ecx+0x918] · field_0x918 -> i32
- G020 377 · 0x0077b340 · mov eax,[ecx+0x690] · field_0x690 -> i32
- G020 379 · 0x0077b360 · mov eax,[ecx+0x694] · field_0x694 -> i32
- G020 380 · 0x0077b370 · lea eax,[ecx+0x7b4] · field_0x7b4_ref -> &i32
- G020 382 · 0x0077b390 · mov eax,[ecx+0x150] · field_0x150 -> i32
(Count check: menu/tile constants = S014 15 + G015 6 = 21; total = 21+2+4+3+8 = 38 ✓)

## Excluded rows (11)
- G020 375 · 0x0077b320 · mov eax,[ecx+0x140] · PROBABLE confirmation INCONCLUSIVE (see confirmations section): PlayerCharacter presence is subobject-only; TESCreature and MiddleHighProcess primary-vtable presences are equally strong. Excluded, never guessed.
- UNIDENTIFIED (10, CLASSID reasons: no vtable entry; call sites stand-in only / untraceable ecx; neighbours disagree; decomp owner stand-in): G011:244 0x004750a0, G011:245 0x004750b0, S009:40 0x005429f0, S009:262 0x0054b770, S009:263 0x0054b780, S009:281 0x0054bd60, S009:289 0x0054bef0, S009:534 0x0055c780, S013:640 0x0061e7a0, G020:171 0x0076be70.

## Ledger defects found
None new. (Note for RA: the classid evidence text for S009:362 mentions a [ecx-0x100] body — that displacement belongs to the adjacent row S009:359; S009:362's binary body is mov eax,[ecx+0x118], which is what the port implements. The classid identity/confirmation for 362 were nevertheless executable and are recorded above.)
