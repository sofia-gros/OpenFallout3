# S2-RA-F3BLK-CA-35 — Independent re-audit STATUS

Lane: S2-RA-F3BLK-CA-35 (VM, READ-ONLY — no ledger/code edits)
Started: 2026-12-05 11:49 JST. Finished: 2026-12-05 ~11:55 JST.
Scope: 25 Setting-initializer rows, ledger-S026.tsv lines 853–877, VAs 0x00cb40a0–0x00cb49a0
Implementation under audit: slice 35 @ 4cf346b1180f76325cfe716c87839822608888b7, PC worktree A:\Project\openfo3-s2-w05, branch port/s2-w05, stacked on CA-34 @ 9eea69e (PC git log verified: 4cf346b → 9eea69e → f19f8c3, stat 2 files / 300 ins / 5 del)

## VERDICT: PASS 25/25, FAIL 0

## Stage log (all done)
- [x] EXE MD5: cca1519163124089e768cfe336c416a5 == expected PASS
- [x] Record S2-W3-F3BLK-CA-35-STATUS.md read; ledger lines 853–877 all 関数がない未実装, VAs/objects match
- [x] Independent exe extraction (own script step2-scratch-ra-ca35/ra_audit35.py): all 25 + frontier share ONE identical 28-instruction normalized signature (26/26); every thunk = mov ecx,<obj>; jmp 0x00403170 with obj == initializer push (thunk_ok 25/25 + frontier); every object vtable 0x00db3a94 (26/26); buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] → Register = slot+4 = 0x00402ef0 confirmed
- [x] 0x53-gate per row: first name bytes are 0x66 ('f') ×20, 0x69 ('i') ×2, 0x73 ('s') ×3 — never 0x53, gate branch never taken for all 25 rows. Seams (TLS heap-context, atexit→LIFO, alloc-failure expect, destructor vtable shell S001 現代化層) remain NON-BLOCKING on the settled CA-chain basis.
- [x] Committed code via PC git show (scp'd blobs, SHA-256 recorded in ra_compare run): per-row (name, bits) code vs exe 25/25 PASS (ra_compare35.py: RESULT ALL PASS)
- [x] Aggregate: 875 entries, first 850 EXACT prefix of CA-34 array, 875 distinct, tail = 25 block-35 initializer fns in exe VA order PASS
- [x] Header counts 850→875 / blocks 34→35 (header lines cite 875 件 / 35 ブロック) PASS; aggregate test asserts registered_count 875
- [x] Block-35 tests: expected (name,bits) table 25/25 matches exe; typed reads — i32 probes iBloodSplatterMaxCount=10 and iWeaponCriticalHitDropChance=100 present; 3 string statics NOT read as f32/i32 (bits-only) PASS; register/lookup test exists
- [x] Naming grep on commit's 300 added lines: ZERO hits for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address pattern 0x00xxxxxx PASS
- [x] Frontier spot-check: 0x00cb4a00 fCombatUnarmedCritDamageMult, obj 0x00f60d28, bits 0x3f000000, thunk 0x00d8e210 — all confirmed in exe; name/static NOT in committed code → NOT implemented PASS

## Per-row verdict table (exe evidence = code evidence, all PASS)
| # | VA | object | name (exe byte-exact) | bits | type | verdict |
|---|---|---|---|---|---|---|
| 1 | 0x00cb40a0 | 0x00f60bfc | fBloodSplatterMaxSize | 0x3e000000 | f32 | PASS |
| 2 | 0x00cb4100 | 0x00f60c08 | fBloodSplatterMinOpacity | 0x3dcccccd | f32 | PASS |
| 3 | 0x00cb4160 | 0x00f60c14 | fBloodSplatterMaxOpacity | 0x3f800000 | f32 | PASS |
| 4 | 0x00cb41c0 | 0x00f60c20 | fBloodSplatterMinOpacity2 | 0x3dcccccd | f32 | PASS |
| 5 | 0x00cb4220 | 0x00f60c2c | fBloodSplatterMaxOpacity2 | 0x3f800000 | f32 | PASS |
| 6 | 0x00cb4280 | 0x00f60c38 | fBloodSplatterOpacityChance | 0x3f4ccccd | f32 | PASS |
| 7 | 0x00cb42e0 | 0x00f60c44 | fBloodSplatterFlareOffsetScale | 0x3edc28f6 | f32 | PASS |
| 8 | 0x00cb4340 | 0x00f60c50 | fBloodSplatterFlareSize | 0x3d851eb8 | f32 | PASS |
| 9 | 0x00cb43a0 | 0x00f60c5c | fBloodSplatterFlareMult | 0x3f800000 | f32 | PASS |
| 10 | 0x00cb4400 | 0x00f60c68 | iBloodSplatterMaxCount | 0x0000000a (=10) | i32 | PASS |
| 11 | 0x00cb4460 | 0x00f60c74 | sBloodSplatterAlpha01OPTFilename | 0x00dee058 → "Textures\Gore\ScreenBloodAlpha01OPT.dds" | str ptr | PASS |
| 12 | 0x00cb44c0 | 0x00f60c80 | sBloodSplatterColor01OPTFilename | 0x00dee0a4 → "Textures\Gore\ScreenBloodColor01OPT.dds" | str ptr | PASS |
| 13 | 0x00cb4520 | 0x00f60c8c | sBloodSplatterFlare01Filename | 0x00dee0f0 → "Textures\Effects\FXBloodFlare.dds" | str ptr | PASS |
| 14 | 0x00cb4580 | 0x00f60c98 | fBloodSplatterCountBase | 0x40000000 | f32 | PASS |
| 15 | 0x00cb45e0 | 0x00f60ca4 | fBloodSplatterCountDamageBase | 0x00000000 | f32 | PASS |
| 16 | 0x00cb4640 | 0x00f60cb0 | fBloodSplatterCountDamageMult | 0x3dcccccd | f32 | PASS |
| 17 | 0x00cb46a0 | 0x00f60cbc | fBloodSplatterCountRandomMargin | 0x3f800000 | f32 | PASS |
| 18 | 0x00cb4700 | 0x00f60cc8 | fCombatEnvironmentBloodChance | 0x3f400000 | f32 | PASS |
| 19 | 0x00cb4760 | 0x00f60cd4 | fCombatSneakAttackBonusMult | 0x40400000 | f32 | PASS |
| 20 | 0x00cb47c0 | 0x00f60ce0 | fCombatDamageBonusSneakingMult | 0x3f800000 | f32 | PASS |
| 21 | 0x00cb4820 | 0x00f60cec | fCombatDamageBonusMeleeSneakingMult | 0x40a00000 | f32 | PASS |
| 22 | 0x00cb4880 | 0x00f60cf8 | fMinimumFatigue | 0xc1c80000 | f32 | PASS |
| 23 | 0x00cb48e0 | 0x00f60d04 | iWeaponCriticalHitDropChance | 0x00000064 (=100) | i32 | PASS |
| 24 | 0x00cb4940 | 0x00f60d10 | fCombatPlayerLimbDamageMult | 0x3f000000 | f32 | PASS |
| 25 | 0x00cb49a0 | 0x00f60d1c | fCombatDismemberedLimbVelocity | 0x41200000 | f32 | PASS |

Type split CONFIRMED from exe (name prefix + value interpretation): 20 f32 + 2 i32 (#10=10, #23=100) + 3 string-pointer (#11–13; value slot content IS the pointer bits, port stores exactly those bits — element-faithful per RA-CA-31/32; pointed strings verified byte-exact at targets).

Scratch: ~/workspace/openfallout3/step2-scratch-ra-ca35/ (ra_audit35.py, ra_rows.json, ra_audit_out.txt, ra_compare35.py, ra_compare_out.txt, sc/lib new+base blobs). No ledger or code edits made. No flagged tool results.
