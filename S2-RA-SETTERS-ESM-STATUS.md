# S2-RA-SETTERS-ESM-STATUS — independent re-audit, GEN-SETTERS esm slice (22 rows)

Lane: S2-RA-SETTERS-ESM (VM-side, read-only, NO code/ledger changes)
Commit: 17e097c41916c0c27dd3b6a094e6d68d240af833 on port/s2-w52 (A:\Project\openfo3-s2-w52), file crates/fo3_esm/src/form_accessors.rs only (+418/-6)
Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 VERIFIED
Scratch: ~/workspace/openfallout3/step2-scratch-ra-setters-esm/ (audit.py, disasm22.json, diff.txt, before.rs, after.rs)
Method: own capstone disassembly of all 22 canon bodies in the real exe (arg slot, field offset, width, imm/source, ret imm, E and-branch); port fetched fresh via git show (parent d7a884d for before-state); owner check = impl lane's RTTI/CHD record (family206_final.json) cross-checked per row + raw spot-verification of the method (vtable-slot dword -> COL -> TD name, CHD defining owner = common base) on TESGrass/TESObjectTREE/BSTempEffect/MagicHitEffect.

## VERDICT: 22/22 PASS, 0 FAIL

| row | VA | canon (own disasm) | port | verdict |
|---|---|---|---|---|
| S004:124 BGSMovableStatic | 004a56f0 | mov dword [ecx+0x50],0; ret | BgsMovableStaticState::set_field_0x50_to_zero, i32@0x50 | PASS |
| S004:308 TESGrass | 004ae3d0 | mov eax,[esp+4]; mov [ecx+0x50],eax; ret 4 | set_field_0x50(i32)@0x50 | PASS |
| S004:314 TESGrass | 004ae430 | cmp byte [esp+4],0; je->and [ecx+0x64],0xfe; or [ecx+0x64],1; ret 4 | set_field_0x64_bit_0(bool): \|=0x01 / &=!0x01 | PASS |
| S004:316 TESGrass | 004ae460 | same shape, or 2 / and 0xfd | bit_1: \|=0x02 / &=!0x02 | PASS |
| S004:318 TESGrass | 004ae490 | same shape, or 4 / and 0xfb | bit_2: \|=0x04 / &=!0x04 | PASS |
| S004:471 TESObjectCLOT | 004b65d0 | mov dword [ecx+0x54],3; ret | TesObjectClotState::set_field_0x54_to_3, i32@0x54 | PASS |
| S004:554 TESObjectTREE | 004bafc0 | fld [esp+4]; fstp [ecx+0x6c]; ret 4 | set_field_0x6c(f32) | PASS |
| S004:556 | 004bafe0 | fld/fstp [ecx+0x70] | set_field_0x70(f32) | PASS |
| S004:558 | 004bb000 | fld/fstp [ecx+0x74] | set_field_0x74(f32) | PASS |
| S004:560 | 004bb020 | fld/fstp [ecx+0x78] | set_field_0x78(f32) | PASS |
| S004:562 | 004bb040 | fld/fstp [ecx+0x7c] | set_field_0x7c(f32) | PASS |
| S004:565 | 004bb090 | fld/fstp [ecx+0x84] | set_field_0x84(f32) (new field) | PASS |
| S004:566 | 004bb0b0 | fld/fstp [ecx+0x88] | set_field_0x88(f32) (new field) | PASS |
| S009:85 BGSHeadPart | 00544670 | mov byte [ecx+0x44],0; ret | BgsHeadPartState::set_field_0x44_to_zero, u8@0x44 | PASS |
| S009:338 TESCreature | 0054e900 | mov eax,[esp+4]; mov [ecx+0x140],eax; ret 4 | set_field_0x140(i32) | PASS |
| S009:340 TESCreature | 0054e920 | same, [ecx+0x144] | set_field_0x144(i32) | PASS |
| S009:363 TESCreature | 00550750 | same, [ecx+0x118] | set_field_0x118(i32) | PASS |
| S009:366 TESEyes | 00550ec0 | mov byte [ecx+0x30],0; ret | TesEyesState::set_field_0x30_to_zero, u8@0x30 | PASS |
| S009:399 TESHair | 005522b0 | mov byte [ecx+0x48],0; ret | TesHairState::set_field_0x48_to_zero, u8@0x48 | PASS |
| S009:470 TESNPC | 00555590 | mov eax,[esp+4]; mov [ecx+0x1b4],eax; ret 4 | TesNpcState::set_field_0x1b4(i32) stored `as u32` into pre-existing u32 field — bit-identical dword store | PASS |
| S012:312 BSTempEffect | 005af390 | mov byte [ecx+0x14],1; ret | BsTempEffectState::set_field_0x14_to_one, u8@0x14 | PASS |
| S015:128 MagicHitEffect | 006b1a70 | mov dword [ecx+0x1c],0; ret | MagicHitEffectState::set_field_0x1c_to_zero, i32@0x1c | PASS |

Owner identity: all 22 rows' defining_owner_candidates in the binary-derived RTTI/CHD record are exactly the single claimed owner (incl. the two multi-vtable rows: BSTempEffect = common base of 6 vtable classes; MagicHitEffect = base of MagicModelHitEffect). No row's owner diverges.

## Size-assert verdicts
- TesGrassState 0x64 -> 0x68: PASS. Pre-existing fields all preserved (0x48/0x49/0x4a u8, 0x4c i16, 0x54/0x58/0x5c/0x60 f32); _pad_0x4e shrinks 6->2 inserting i32@0x50 (ends exactly 0x54); new u8@0x64. Binary layout evidence: TESGrass ctor @0x4aeaa0 writes dword [esi+0x50]=0 (0x4aeb22) and byte [esi+0x64]=0 (0x4aeb25); member-teardown @0x4ae240 calls a member dtor on lea ecx,[esi+0x68] (0x4ae24e) — the next member begins at 0x68, so 0x68 (aligned end of field 0x64) is exactly the canon boundary. 
- TesObjectTreeState 0x84 -> 0x8c: PASS (proven-extent convention, see note). Pre-existing fields preserved (pad 108, f32@0x6c-0x7c, i32@0x80); appends only f32@0x84, f32@0x88 (end 0x8c). Binary evidence: TESObjectTREE ctor @0x4bb0xx writes [esi+0x6c..0x7c] floats, [esi+0x80]=0x80, fld1 -> [esi+0x84] and [esi+0x88] (0x4bb1b1/0x4bb1b7). NOTE: the same ctor also writes [esi+0x8c]/[esi+0x90], so canon's full object is >=0x94 — 0x8c is NOT canon's full size; it is the port's proven-field extent, exactly as the pre-existing 0x84 was (and as TesNpcState 0x1b8 etc. elsewhere in the file). The growth is consistent with that convention and with all proven offsets; no regression, no false full-size claim in code.
- BsTempEffectState unit struct -> field-carrying struct: PASS with note. New field u8@0x14 exact (canon ctor @0x5af350 writes byte [esi+0x14]=0 at 0x5af371, fields 0x8 f32 / 0xc dword / 0x10 f32 / 0x14 byte; scalar-deleting dtor @0x5af560 frees push 0x18 — canon full size 0x18). Port struct is pad[20]+u8 = size 0x15, align 1 — proven extent only, no size assert added/changed for it, and constant_short_12(&self)->12 is unchanged (its test's receiver updated unit-value -> ::default(), semantically identical). Only use is inside form_accessors.rs, as the impl record states.

## Naming grep (whole diff)
0 matches for FUN_ / DAT_ / Cls_ / GlobalObjectO2; no canon VAs in code/comments/tests (hex literals present are only field offsets, bit masks, and test values).

## Tripwire
CONFIRMED: diff adds exactly 11 new test fns (gen_setters_tests: one per struct — bgsheadpart, bgsmovablestatic, bstempeffect, magichiteffect, tescreature, teseyes, tesgrass, teshairstate, tesnpc, tesobjectclot, tesobjecttree), 366 + 11 = 377, matching the impl record's fo3_esm 366 -> 377. Tests are discriminating (sentinel -987654321 / -5.25 with bits 0xc0a80000, offset_of! per field, E-flag set+clear round-trips starting from 0).

## Coverage
Script-assisted full-element comparison 22/22 rows (own capstone run, disasm22.json). No code or ledger changes made.
