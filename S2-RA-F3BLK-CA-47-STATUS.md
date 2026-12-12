# S2-RA-F3BLK-CA-47 status — independent re-audit of CA-47 (25 Setting initializers)

- Lane: S2-RA-F3BLK-CA-47, read-only audit, NO ledger/code edits, NO flips. Done 2026-12-05.
- Target commit VERIFIED on PC A:\Project\openfo3-s2-w05: HEAD = 3b3ce99995d80cd7698a02025876be5c1f341346, parent 70a71c5bb0f4ec9c18923c735abe979388a857cc (CA-46), tree clean, diff vs parent = 2 files (lib.rs, setting_collection.rs), 300 insertions / 5 deletions. Removed lines = only the lib.rs export line, the two header-count doc lines, [fn(); 1150], and registered_count 1150 — all replaced by their 1,175/47-block versions.
- Exe: VM copy playercam-work/Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 VERIFIED.
- Scratch: step2-scratch-ra-ca47/ (audit.py/audit_out.txt, exe_rows.json, verify_code.py/verify_out.txt, pc/ fetched commit files via git show over ssh stdout, LF, no CRs).

## VERDICT: PASS — 25/25 rows

Per-row (ledger line, true VA, chain VA = +0x20, object [push before call edx], thunk [push before call 0xc00d1f = atexit], name byte-exact from exe .rdata via object name-pointer, bits from object +4; ALL rows: vtable 0x00db3a94, thunk disasm = `mov ecx, <obj>` / `jmp 0x00403170` thunk_ok=True — i.e. push-VA and thunk-VA agree on every row, 28-insn initializer, ONE distinct normalized signature across all 25, calls = [0x00403080, edx (collection vtable+4), 0x00c00d1f], instruction at chain VA = `mov dword ptr [esp+0xc], 0` on all 25):

| line | true VA | object | thunk | name | bits | verdict |
|---|---|---|---|---|---|---|
| 1153 | 0x00cbb170 | 0x00f61a54 | 0x00d8f340 | fBuoyancyBottle | 0x3f400000 | PASS |
| 1154 | 0x00cbb1d0 | 0x00f61a60 | 0x00d8f350 | fBuoyancyCloth | 0x3f400000 | PASS |
| 1155 | 0x00cbb230 | 0x00f61a6c | 0x00d8f360 | fBuoyancyDirt | 0x3e800000 | PASS |
| 1156 | 0x00cbb290 | 0x00f61a78 | 0x00d8f370 | fBuoyancyGlass | 0xbe4ccccd | PASS |
| 1157 | 0x00cbb2f0 | 0x00f61a84 | 0x00d8f380 | fBuoyancyGrass | 0x3e800000 | PASS |
| 1158 | 0x00cbb350 | 0x00f61a90 | 0x00d8f390 | fBuoyancyMetal | 0xbf800000 | PASS |
| 1159 | 0x00cbb3b0 | 0x00f61a9c | 0x00d8f3a0 | fBuoyancyOrganic | 0x3f400000 | PASS |
| 1160 | 0x00cbb410 | 0x00f61aa8 | 0x00d8f3b0 | fBuoyancySkin | 0x3f400000 | PASS |
| 1161 | 0x00cbb470 | 0x00f61ab4 | 0x00d8f3c0 | fBuoyancyWater | 0x00000000 | PASS |
| 1162 | 0x00cbb4d0 | 0x00f61ac0 | 0x00d8f3d0 | fBuoyancyWood | 0x3f800000 | PASS |
| 1163 | 0x00cbb530 | 0x00f61acc | 0x00d8f3e0 | fBuoyancyMultBody | 0x3f800000 | PASS |
| 1164 | 0x00cbb590 | 0x00f61ad8 | 0x00d8f3f0 | fBuoyancyMultExtremity | 0xbe99999a | PASS |
| 1165 | 0x00cbb5f0 | 0x00f61ae4 | 0x00d8f400 | fSubmergedMaxSpeed | 0x40000000 | PASS |
| 1166 | 0x00cbb650 | 0x00f61af0 | 0x00d8f410 | fSubmergedLODDistance | 0x43c00000 | PASS |
| 1167 | 0x00cbb6b0 | 0x00f61afc | 0x00d8f420 | fSubmergedMaxWaterDistance | 0x42400000 | PASS |
| 1168 | 0x00cbb710 | 0x00f61b08 | 0x00d8f430 | fSubmergedLinearDampingH | 0x40000000 | PASS |
| 1169 | 0x00cbb770 | 0x00f61b14 | 0x00d8f440 | fSubmergedLinearDampingV | 0x40800000 | PASS |
| 1170 | 0x00cbb7d0 | 0x00f61b20 | 0x00d8f450 | fSubmergedAngularDamping | 0x3f400000 | PASS |
| 1171 | 0x00cbb830 | 0x00f61b2c | 0x00d8f460 | fSplashSoundHeavy | 0x42480000 | PASS |
| 1172 | 0x00cbb890 | 0x00f61b38 | 0x00d8f470 | fSplashSoundMedium | 0x41c80000 | PASS |
| 1173 | 0x00cbb8f0 | 0x00f61b44 | 0x00d8f480 | fSplashSoundLight | 0x40a00000 | PASS |
| 1174 | 0x00cbb950 | 0x00f61b50 | 0x00d8f490 | fSplashSoundTimer | 0x3e800000 | PASS |
| 1175 | 0x00cbb9b0 | 0x00f61b5c | 0x00d8f4a0 | fSplashSoundVelocityMult | 0x3d4ccccd | PASS |
| 1176 | 0x00cbba10 | 0x00f61b68 | 0x00d8f4b0 | fSplashSoundOutMult | 0x3f000000 | PASS |
| 1177 | 0x00cbba70 | 0x00f61b74 | 0x00d8f4c0 | sSplashParticles | 0x00defd04 (string ptr) | PASS |

- Type split COUNTED FROM EXE independently: 24 f32 (first byte 'f'=0x66) / 0 i32 / 1 string-pointer ('s'=0x73, sSplashParticles) — matches lane claim exactly.
- String row 1177 VERIFIED in detail: object 0x00f61b74 raw dwords = [vtable 0x00db3a94, value slot 0x00defd04, name ptr 0x00defd1c → "sSplashParticles"]. Following the value-slot pointer 0x00defd04 into .rdata reads exactly 23 bytes `Effects\waterSplash.NIF` (hex 45 66 66 65 63 74 73 5c 77 61 74 65 72 53 70 6c 61 73 68 2e 4e 49 46 — single backslash 0x5c, casing as shown) + NUL. The port stores the pointer bits exactly: `static SPLASH_PARTICLES: GameSetting = GameSetting::new(0x00de_fd04, "sSplashParticles")` with a value_bits assertion 0x00de_fd04 — CA-31/32 model holds; the string content is a separate .rdata datum, not stored as row content.
- Aggregate: static GameSetting decl scan of committed files — CA-46 file = 1,150 entries; CA-47 file = 1,175; first 1,150 are an EXACT prefix; 1,175 distinct names; tail 25 == exe rows above, in VA order. Counts in code: header 1,175 / 47 blocks, [fn(); 1175] with exactly 1,175 entries, registered_count()==1175 asserted, block-47 test expected table 25/25 == exe, both new forty-seventh-block tests present. lib.rs exports FORTY_SEVENTH_BLOCK_SETTINGS. (Fetched blob SHA-256 00586368… differs from the lane's working-tree hash b7e03da0… — line-ending representation only, same pattern as RA-CA-45/46; all parsed content verified identical.)
- Shared seams re-verified (equivalence-judged NON-BLOCKING per chain precedent): buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0], +4 = Register 0x00402ef0 (the edx call target in every initializer).
- 0x53-gate JUDGED EXPLICITLY for this slice: destructor 0x00403170 disasm re-read — at 0x004031ce `cmp byte ptr [esi], 0x53` ('S' uppercase) gates the string-free call 0x0086ba60, where esi = the object's name pointer (loaded from [esi+8] at 0x004031bf), so the compared byte is the FIRST BYTE OF THE NAME STRING. This slice's name first bytes are only {0x66 'f', 0x73 's'} — read directly for sSplashParticles: its name-pointer target at 0x00defd1c begins with byte 0x73 ('s' lowercase), NOT 0x53. NO row in this slice has a name beginning with byte 0x53, so the cleanup branch is never taken for these 25 objects — including the 's'-named string-pointer row. Gate claim holds; the lowercase-'s' string-pointer row does NOT take the gate, exactly as the canon model predicts.
- Naming grep on the 300 added diff lines: ZERO hits for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns (0x00…… / 0x0………) — clean.
- Frontier for CA-48 CONFIRMED in exe: line 1178 true VA 0x00cbbad0 (chain 0x00cbbaf0), fSplashScale1, object 0x00f61b80, bits 0x3f800000, thunk 0x00d8f4d0, vtable 0x00db3a94 — matches the brief and the lane's recorded frontier; not implemented in this commit.
- No discrepancies found anywhere; lane's candidate table, type split, counts, and test expectation all reproduce independently. (Tests themselves were the implementation lane's run — 135/0 on PC — not re-run by this read-only audit; all static/exe evidence behind them verified.)
