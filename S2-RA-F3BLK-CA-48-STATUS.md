# S2-RA-F3BLK-CA-48 status — independent re-audit of CA-48 (25 Setting initializers)

- Lane: S2-RA-F3BLK-CA-48, read-only audit, NO ledger/code edits, NO flips. Done 2026-12-05.
- Target commit VERIFIED on PC A:\Project\openfo3-s2-w05: HEAD = 785349e6d6e785075e28117beba43afa3d00a581, parent 3b3ce99995d80cd7698a02025876be5c1f341346 (CA-47), tree clean, diff vs parent = 2 files (lib.rs, setting_collection.rs), 300 insertions / 5 deletions. Removed lines = only the lib.rs export line, the two header-count doc lines, [fn(); 1175], and registered_count 1175 — all replaced by their 1,200/48-block versions.
- Exe: VM copy playercam-work/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 VERIFIED.
- Scratch: step2-scratch-ra-ca48/ (audit.py/audit_out.txt, exe_rows.json, verify_code.py/verify_out.txt, pc/ fetched commit files via git show over ssh stdout, LF, no CRs).

## VERDICT: PASS — 25/25 rows

Per-row (ledger line, true VA, chain VA = +0x20, object [push before call edx], thunk [push before call 0xc00d1f = atexit], name byte-exact from exe .rdata via object name-pointer, bits from object +4; ALL rows: vtable 0x00db3a94, thunk disasm = `mov ecx, <obj>` / `jmp 0x00403170` thunk_ok=True — i.e. push-VA and thunk-VA agree on every row, 28-insn initializer, ONE distinct normalized signature across all 25, calls = [0x00403080, edx (collection vtable+4), 0x00c00d1f], instruction at chain VA = `mov dword ptr [esp+0xc], 0` on all 25):

| line | true VA | object | thunk | name | bits | verdict |
|---|---|---|---|---|---|---|
| 1178 | 0x00cbbad0 | 0x00f61b80 | 0x00d8f4d0 | fSplashScale1 | 0x3f800000 | PASS |
| 1179 | 0x00cbbb30 | 0x00f61b8c | 0x00d8f4e0 | fSplashScale2 | 0x3f400000 | PASS |
| 1180 | 0x00cbbb90 | 0x00f61b98 | 0x00d8f4f0 | fSplashScale3 | 0x3ecccccd | PASS |
| 1181 | 0x00cbbbf0 | 0x00f61ba4 | 0x00d8f500 | fGrabMaxWeightWalking | 0x42c80000 | PASS |
| 1182 | 0x00cbbc50 | 0x00f61bb0 | 0x00d8f510 | fGrabMaxWeightRunning | 0x42480000 | PASS |
| 1183 | 0x00cbbcb0 | 0x00f61bbc | 0x00d8f520 | fHostileActorInteriorDistance | 0x44fa0000 | PASS |
| 1184 | 0x00cbbd10 | 0x00f61bc8 | 0x00d8f530 | fHostileActorExteriorDistance | 0x453b8000 | PASS |
| 1185 | 0x00cbbd70 | 0x00f61bd4 | 0x00d8f540 | fDifficultyMinValue | 0xc0000000 | PASS |
| 1186 | 0x00cbbdd0 | 0x00f61be0 | 0x00d8f550 | fDifficultyMaxValue | 0x40000000 | PASS |
| 1187 | 0x00cbbe30 | 0x00f61bec | 0x00d8f560 | fDifficultyDefaultValue | 0x00000000 | PASS |
| 1188 | 0x00cbbe90 | 0x00f61bf8 | 0x00d8f570 | fDifficultyDamageMultiplier | 0x41200000 | PASS |
| 1189 | 0x00cbbef0 | 0x00f61c04 | 0x00d8f580 | fClothingJewelryBase | 0x40a00000 | PASS |
| 1190 | 0x00cbbf50 | 0x00f61c10 | 0x00d8f590 | fClothingJewelryScale | 0x3d4ccccd | PASS |
| 1191 | 0x00cbbfb0 | 0x00f61c1c | 0x00d8f5a0 | fClothingBase | 0x00000000 | PASS |
| 1192 | 0x00cbc010 | 0x00f61c28 | 0x00d8f5b0 | fClothingClassScale | 0x40000000 | PASS |
| 1193 | 0x00cbc070 | 0x00f61c34 | 0x00d8f5c0 | fClothingArmorScale | 0x3e800000 | PASS |
| 1194 | 0x00cbc0d0 | 0x00f61c40 | 0x00d8f5d0 | fClothingArmorBase | 0x00000000 | PASS |
| 1195 | 0x00cbc130 | 0x00f61c4c | 0x00d8f5e0 | iMapMarkerRevealDistance | 0x000003e8 | PASS |
| 1196 | 0x00cbc190 | 0x00f61c58 | 0x00d8f5f0 | iMapMarkerVisibleDistance | 0x00004e20 | PASS |
| 1197 | 0x00cbc1f0 | 0x00f61c64 | 0x00d8f600 | fLowLevelNPCBaseHealthMult | 0x3e800000 | PASS |
| 1198 | 0x00cbc250 | 0x00f61c70 | 0x00d8f610 | iLowLevelNPCMaxLevel | 0x00000003 | PASS |
| 1199 | 0x00cbc2b0 | 0x00f61c7c | 0x00d8f620 | iNPCBasePerLevelHealthMult | 0x00000004 | PASS |
| 1200 | 0x00cbc310 | 0x00f61c88 | 0x00d8f630 | fNPCAttributeHealthMult | 0x3f000000 | PASS |
| 1201 | 0x00cbc370 | 0x00f61c94 | 0x00d8f640 | fPlayerHealthHeartbeatSlow | 0x3e4ccccd | PASS |
| 1202 | 0x00cbc3d0 | 0x00f61ca0 | 0x00d8f650 | fPlayerHealthHeartbeatFast | 0x3dcccccd | PASS |

- Type split COUNTED FROM EXE independently: 21 f32 (first byte 'f'=0x66) / 4 i32 ('i'=0x69) / 0 string-pointer — matches lane claim exactly.
- i32 rows VERIFIED in detail (lines 1195/1196/1198/1199): object+4 dwords are 0x000003e8 (1000), 0x00004e20 (20000), 0x00000003 (3), 0x00000004 (4) — small integers, exactly the i32 readings the lane records; read as f32 they would be subnormal ~1e-42 nonsense, so the i32 interpretation is the exe's own. The committed code stores these exact bit patterns.
- Zero-bits f32 rows VERIFIED (lines 1187/1191/1194): fDifficultyDefaultValue, fClothingBase, fClothingArmorBase all have object+4 = 0x00000000 = f32 0.0 with 'f'-prefixed names — genuine f32 zeros, not i32/string rows.
- Aggregate: static GameSetting decl scan of committed files — CA-47 file = 1,175 entries; CA-48 file = 1,200; first 1,175 are an EXACT prefix; 1,200 distinct names; tail 25 == exe rows above, in VA order. Counts in code: header 1,200 / 48 blocks, [fn(); 1200] with exactly 1,200 entries, registered_count()==1200 asserted, block-48 test expected table 25/25 == exe, both new forty-eighth-block tests present. lib.rs exports FORTY_EIGHTH_BLOCK_SETTINGS. (Fetched blob SHA-256 23107f85… differs from the lane's working-tree hash b9f602f1… — line-ending representation only, same pattern as RA-CA-45/46/47; all parsed content verified identical.)
- Shared seams re-verified (equivalence-judged NON-BLOCKING per chain precedent): buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0], +4 = Register 0x00402ef0 (the edx call target in every initializer).
- 0x53-gate JUDGED EXPLICITLY for this slice: destructor 0x00403170 disasm re-read — at 0x004031ce `cmp byte ptr [esi], 0x53` ('S' uppercase) gates the string-free call 0x0086ba60, where esi = the object's name pointer (loaded from [esi+8] at 0x004031bf), so the compared byte is the FIRST BYTE OF THE NAME STRING. This slice's name first bytes are only {0x66 'f', 0x69 'i'} — NO row has a name beginning with byte 0x53, so the cleanup branch is never taken for these 25 objects. Gate claim holds.
- Naming grep on the 300 added diff lines: ZERO hits for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns (0x00…… / 0x0………) — clean.
- Frontier for CA-49 CONFIRMED in exe: line 1203 true VA 0x00cbc430 (chain 0x00cbc450), fPainDelay, object 0x00f61cac, bits 0x3fc00000, thunk 0x00d8f660, vtable 0x00db3a94 — matches the brief and the lane's recorded frontier; not implemented in this commit.
- No discrepancies found anywhere; lane's candidate table, type split, counts, and test expectation all reproduce independently. (Tests themselves were the implementation lane's run — 137/0 on PC — not re-run by this read-only audit; all static/exe evidence behind them verified.)
