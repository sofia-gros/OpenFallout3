# S2-RA-F3BLK-CA-46 status — independent re-audit of CA-46 (25 Setting initializers)

- Lane: S2-RA-F3BLK-CA-46, read-only audit, NO ledger/code edits, NO flips. Done 2026-12-05.
- Target commit VERIFIED on PC A:\Project\openfo3-s2-w05: HEAD = 70a71c5bb0f4ec9c18923c735abe979388a857cc, parent 382927e32ff9886e49e8fab94f97b3bfabd496f8 (CA-45), tree clean, diff vs parent = 2 files (lib.rs, setting_collection.rs), 300 insertions / 5 deletions. Removed lines = only the lib.rs export line, the two header-count doc lines, [fn(); 1125], and registered_count 1125 — all replaced by their 1,150/46-block versions.
- Exe: VM copy playercam-work/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 VERIFIED.
- Scratch: step2-scratch-ra-ca46/ (audit.py/audit_out.txt, exe_rows.json, verify_code.py/verify_out.txt, pc/ fetched commit files via git show over ssh stdout, LF, no CRs).

## VERDICT: PASS — 25/25 rows

Per-row (ledger line, true VA, chain VA = +0x20, object [push before call edx], thunk [push before call 0xc00d1f = atexit], name byte-exact from exe .rdata via object name-pointer, bits from object +4; ALL rows: vtable 0x00db3a94, thunk disasm = `mov ecx, <obj>` / `jmp 0x00403170` thunk_ok=True — i.e. push-VA and thunk-VA agree on every row, 28-insn initializer, ONE distinct normalized signature across all 25, calls = [0x00403080, edx (collection vtable+4), 0x00c00d1f], instruction at chain VA = `mov dword ptr [esp+0xc], 0` on all 25):

| line | true VA | object | thunk | name | bits | verdict |
|---|---|---|---|---|---|---|
| 1128 | 0x00cba810 | 0x00f61928 | 0x00d8f1b0 | fRepairSkillMax | 0x41100000 | PASS |
| 1129 | 0x00cba870 | 0x00f61934 | 0x00d8f1c0 | fItemRepairCostMult | 0x3f800000 | PASS |
| 1130 | 0x00cba8d0 | 0x00f61940 | 0x00d8f1d0 | fRechargeGoldMult | 0x40000000 | PASS |
| 1131 | 0x00cba930 | 0x00f6194c | 0x00d8f1e0 | fPotionMortPestleMult | 0x3e800000 | PASS |
| 1132 | 0x00cba990 | 0x00f61958 | 0x00d8f1f0 | fPotionT1MagMult | 0x40200000 | PASS |
| 1133 | 0x00cba9f0 | 0x00f61964 | 0x00d8f200 | fPotionT1RetMagMult | 0x3ba3d70a | PASS |
| 1134 | 0x00cbaa50 | 0x00f61970 | 0x00d8f210 | fPotionT1RetDurMult | 0x3b449ba6 | PASS |
| 1135 | 0x00cbaab0 | 0x00f6197c | 0x00d8f220 | fPotionT1CalMagMult | 0x3b656042 | PASS |
| 1136 | 0x00cbab10 | 0x00f61988 | 0x00d8f230 | fPotionT1CalDurMult | 0x3b23d70a | PASS |
| 1137 | 0x00cbab70 | 0x00f61994 | 0x00d8f240 | fPotionT1AleMagMult | 0xbc23d70a | PASS |
| 1138 | 0x00cbabd0 | 0x00f619a0 | 0x00d8f250 | fPotionT1AleDurMult | 0xbc23d70a | PASS |
| 1139 | 0x00cbac30 | 0x00f619ac | 0x00d8f260 | fPotionT2RetDurMult | 0x3b656042 | PASS |
| 1140 | 0x00cbac90 | 0x00f619b8 | 0x00d8f270 | fPotionT2CalDurMult | 0x3b23d70a | PASS |
| 1141 | 0x00cbacf0 | 0x00f619c4 | 0x00d8f280 | fPotionT2AleDurMult | 0xbca3d70a | PASS |
| 1142 | 0x00cbad50 | 0x00f619d0 | 0x00d8f290 | fPotionT3RetMagMult | 0x3ba3d70a | PASS |
| 1143 | 0x00cbadb0 | 0x00f619dc | 0x00d8f2a0 | fPotionT3CalMagMult | 0x3b449ba6 | PASS |
| 1144 | 0x00cbae10 | 0x00f619e8 | 0x00d8f2b0 | fPotionT3AleMagMult | 0xbc23d70a | PASS |
| 1145 | 0x00cbae70 | 0x00f619f4 | 0x00d8f2c0 | fPotionGoldValueMult | 0x3f800000 | PASS |
| 1146 | 0x00cbaed0 | 0x00f61a00 | 0x00d8f2d0 | fDetectionNightEyeBonus | 0x40400000 | PASS |
| 1147 | 0x00cbaf30 | 0x00f61a0c | 0x00d8f2e0 | fTorchEvaluationTimer | 0x40a00000 | PASS |
| 1148 | 0x00cbaf90 | 0x00f61a18 | 0x00d8f2f0 | fEnchantmentPointsMult | 0x3ecccccd | PASS |
| 1149 | 0x00cbaff0 | 0x00f61a24 | 0x00d8f300 | fEnchantmentEffectPointsMult | 0x3ecccccd | PASS |
| 1150 | 0x00cbb050 | 0x00f61a30 | 0x00d8f310 | iPCStartSpellSkillLevel | 0x0000001e | PASS |
| 1151 | 0x00cbb0b0 | 0x00f61a3c | 0x00d8f320 | fBuoyancyStone | 0xbf400000 | PASS |
| 1152 | 0x00cbb110 | 0x00f61a48 | 0x00d8f330 | fBuoyancySodaCan | 0x3f400000 | PASS |

- Type split COUNTED FROM EXE independently: 24 f32 (first byte 'f'=0x66) / 1 i32 ('i'=0x69, iPCStartSpellSkillLevel) / 0 string-pointer — matches lane claim exactly.
- Aggregate: static GameSetting decl scan of committed files — CA-45 file = 1,125 entries; CA-46 file = 1,150; first 1,125 are an EXACT prefix; 1,150 distinct names; tail 25 == exe rows above, in VA order. Counts in code: header 1,150 / 46 blocks, [fn(); 1150] with exactly 1,150 entries, registered_count()==1150 asserted, block-46 test expected table 25/25 == exe. lib.rs exports FORTY_SIXTH_BLOCK_SETTINGS. (Fetched blob SHA-256 0a851da5… differs from the lane's working-tree hash ccaba9ec… — line-ending representation only, same pattern as RA-CA-45; all parsed content verified identical.)
- settings.rs overlap CONFIRMED: in the committed settings.rs, fRepairSkillMax (9.0), fEnchantmentPointsMult (0.4000000059604645) and fEnchantmentEffectPointsMult (0.4000000059604645) appear ONLY as entries of `STATIC_FLOAT_DEFAULTS: &[(&str, f32)]` (UiSettings value-default table, untouched by this commit; values are the f32 renderings of bits 0x41100000 / 0x3ecccccd) — NOT Setting initializers. The initializer implementations are the new setting_collection.rs rows (REPAIR_SKILL_MAX, ENCHANTMENT_POINTS_MULT, ENCHANTMENT_EFFECT_POINTS_MULT), same precedent as CA-45 fRepairSkillBase. Correct ones implemented.
- Shared seams re-verified (equivalence-judged NON-BLOCKING per chain precedent): buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0], +4 = Register 0x00402ef0 (the edx call target in every initializer).
- 0x53-gate RE-VERIFIED for this slice: destructor 0x00403170 disasm re-read — at 0x004031ce `cmp byte ptr [esi], 0x53` ('S') gates the string-free call 0x0086ba60. This slice's name first bytes are only {'f','i'} — NO name starts with 0x53, so the cleanup branch is never taken for these 25 objects; gate claim holds.
- Naming grep on the 300 added diff lines: ZERO hits for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns (0x00…… / 0x0………) — clean.
- Frontier for CA-47 CONFIRMED in exe: line 1153 true VA 0x00cbb170 (chain 0x00cbb190), fBuoyancyBottle, object 0x00f61a54, bits 0x3f400000, thunk 0x00d8f340, vtable 0x00db3a94 — matches the brief and the lane's recorded frontier; not implemented in this commit.
- No discrepancies found anywhere; lane's candidate table, counts, and test expectation all reproduce independently. (Tests themselves were the implementation lane's run — 133/0 on PC — not re-run by this read-only audit; all static/exe evidence behind them verified.)
