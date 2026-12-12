# S2-MECH-SCRIPTCTX-DRAFT STATUS — FINISHER-READY
Lane: S2-MECH-SCRIPTCTX-DRAFT (VM-only draft, SCRIPTCTX 48 rows)
Done: 2026-12-06. Workdir: step2-scratch-mech-scriptctx-draft/work, branch `scriptctx-draft`,
local commit 428fa55 (no push). PC untouched.
Flag note: one tool result (ledger scan) was execution-risk flagged; recorded, continued per
owner pre-authorization for this project's own output (AGENTS.md 2026-11-26).
Toolchain note: an early background test delivery was spurious (cargo not on PATH); tests were
re-run for real with the workspace toolchain (1.99.1) — results below are the real run.

## Verification (own disassembly, exe MD5 cca1519163124089e768cfe336c416a5 = census)
- Census "SCRIPTCTX / ScriptContext" label is WRONG vs binary: all 48 rows are form-class
  "differs" compare methods: RTDynamicCast (callee 0xc0050a) of the argument to a per-row type
  descriptor; null -> true; then base-compare (usually 0x454550) and/or per-row field compares;
  true = differs. Census skeleton was the prologue only; tails are bespoke per row.
  Full CFG listings: step2-scratch-mech-scriptctx-draft/listings.txt, cfg.json.
- Helpers verified per call site from binary: 0x49fa20 = count of nodes with item!=0;
  0x544690 = chain contains item; 0x645c20 = node empty (item==0 && next==0);
  0x454550 = base compare (modelled as seam predicate).
- Trace notes from binary: 004a5a30 base arg view +0x14 only; field compares are the
  ledger's ASYMMETRIC pair (this byte +0x54 vs other +0x68, this dword +0x50 vs other
  +0x64). 005438a0 & 00515d40 float tail = symmetric != (fucompp + test ah,0x44 + jp;
  NaN -> differs/true). 005a2ed0 tail inverted (sete) — as the ledger already recorded.
  CORRECTION (fix round S2-MECH-SCRIPTCTX-FIX, 2026-12-06): an earlier version of this
  section claimed the draft had corrected the ledger on 004a5a30 offsets and on the float
  tails ("other > this" only, NaN -> false). Those claims were WRONG and are withdrawn:
  independent re-audit (S2-RA-SCRIPTCTX) plus re-disassembly show the ledger traces were
  correct in both cases and the draft code/tests were wrong; the draft code and tests
  have been fixed to the ledger/binary semantics. The 005a2ed0 sete inversion was never
  a ledger correction either — ledger-S012 already recorded it; the label is corrected.

## Result: 48/48 rows implemented, 0 held
Files: crates/fo3_script/src/form_compare.rs (24 rows + FormObject/CompareSeams model),
form_compare_more.rs (24 rows), form_compare_tests.rs + form_compare_more_tests.rs, lib.rs mods.
Model: byte-image object + type-descriptor chain (dynamic cast), intrusive-list chains as
item vectors, seams for base compare (0x454550), sub-object compares, name-string compare.
004a4060 wires its base call to the in-family TESObjectMISC row (004b9d50) directly.
Tests: `cargo test -p fo3_script form_compare` (flock, jobs=2, private target dir):
28 passed / 0 failed (42 other crate tests filtered out). Expected values are independent
literals from the binary. Warnings in touched files: 0 (2 pre-existing fo3_esm warnings
elsewhere in the workspace, untouched).
FIX ROUND (S2-MECH-SCRIPTCTX-FIX, commit 408c694 on this branch): the three RA-FAIL rows
(004a5a30, 005438a0, 00515d40) were fixed in code + tests as described in the CORRECTION
note above; re-run after the fix: form_compare scope 28 passed / 0 failed, full fo3_script
crate 70 passed / 0 failed, warnings in touched files still 0. See
S2-MECH-SCRIPTCTX-FIX-STATUS.md for mutation evidence.

## Per-row outcome (all implemented; TD = target type descriptor from binary)
30-cluster: 004a37e0 BGSAddonNode f4979c (base,d50,d54,memcmp 58/4) · 004a4060
BGSConstructibleObject f4d664 (misc-chain,d a8,ac) · 004a5a30 BGSMovableStatic f4d750
(base, asymmetric byte t54/o68, dword t50/o64) · 004a5d30 BGSPlaceableWater f4d77c (base,memcmp 48/8) · 004ab850
TESEffectShader f46980 (base,comp 14c/158/164,memcmp 18/0x134) · 004addb0 TESFurniture
f4e4b8 (base,d84) · 004b39c0 TESObjectACTI f496c0 (d74,d78,vtbl140,d80,base-last) ·
004b4380 TESObjectANIO f49824 (base,d38) · 004b4590 TESObjectARMA f4e8b4 (base,memcmp
178/4) · 004b4ea0 TESObjectARMO f46b3c (base,memcmp 178/4) · 004b5f00 TESObjectBOOK
f4e950 (base,memcmp c0/2) · 004b7450 TESObjectCONT f4e984 (base,byte94,d8c,d90) ·
004b81d0 TESObjectDOOR f49650 (base,d78,7c,80,byte84,list88 count+membership) ·
004bf9d0 BGSEncounterZone f47af0 (base,memcmp 18/8) · 004c35a0 TESImageSpace f47b68
(base,memcmp 18/0x98) · 004d2b40 TESLandTexture f49498 (base,memcmp 1c/3,byte1f,d18,
list20 pairwise) · 005062c0 BGSAcousticSpace f47b48 (base,d30,34,38) · 005063f0
BGSCameraPath f50750 (base,comp18,byte28,list20 empty-aware walk) · 005077c0
BGSCameraShot f498f8 (base,memcmp 38/0x28) · 00509890 BGSImpactDataSet f498bc
(base,memcmp 1c/0x30) · 0050c0c0 BGSRadiationStage f4977c (base,memcmp 18/8) ·
00515d40 TESGlobal f46e20 (base,byte20,float symmetric !=, NaN differs) · 00543cf0
BGSEntryPointFunctionDataActivateChoice f5a974 (name+4,comp8,word5c) · 00544740
BGSHeadPart f4992c (base,byte44,list48 membership) · 00548c90 BGSRagdoll f49760
(base,d13c,comp 40/90/d0/f4/118,d140) · 0054d370 TESClass f494d0 (base,memcmp 44/0x1c) ·
005510b0 TESEyes f496dc (base,byte30 bits0-2) · 00552490 TESHair f49914 (base,byte48) ·
00552710 TESIdleForm f49cf4 (base,comp30,bytes38/39/3a,word3c,byte3e) · 005a2ed0
ActorValueInfo f5d238 (base,comp3c inverted)
18-cluster: 004a74e0 BGSStaticCollection f4d7f0 (base only) · 004ad690 TESFlora f4da90
(base only, arg view +0xc) · 004af140 TESLevCharacter f4e53c (base only) · 004af600
TESLevCreature f4d5cc (base only) · 004afa00 TESLevItem f4a644 (base only) · 004afe10
TESLevSpell f4af34 (base only) · 004b66c0 TESObjectCLOT f4a700 (base only) · 004b9d50
TESObjectMISC f4966c (base only) · 004ba350 TESObjectSTAT f49688 (base only) · 004ffd60
TESImageSpaceModifiableCountForm<4> f49db0 (dwords 4..0x10 x4, no base) · 0050af70
BGSMenuIcon f49964 (base only) · 0050bad0 BGSMusicType f47b10 (base only) · 00541590
TESSound f46060 (words 50..5a,d48,bytes45/44/46,words4c/4e/5a,d5c/60/64,base-last) ·
005438a0 BGSEntryPointFunctionDataOneValue f5a944 (float symmetric !=, NaN differs) · 00543b10
BGSEntryPointFunctionDataLeveledList f5a910 (d4) · 00545040 BGSIdleMarker f5a9c4
(base only) · 0054a1c0 BGSVoiceType f496a4 (byte18,base-last) · 005aae40
TESPatrolPackageData f66a18 (bytes 4,5, no base)
