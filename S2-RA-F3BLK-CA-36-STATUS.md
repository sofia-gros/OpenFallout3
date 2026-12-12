# S2-RA-F3BLK-CA-36 — Independent re-audit, slice 36 (F3BLK-CA)

- Lane: S2-RA-F3BLK-CA-36, VM, READ-ONLY (no ledger/code edits) — DONE 2026-12-05
- Implementation audited: slice 36 @ 9aff7a586f300a624cc5a787f9a81fbc2ad2a6e8, PC A:\Project\openfo3-s2-w05, branch port/s2-w05, parent 4cf346b (CA-35) — PC HEAD/parent/tree-clean verified via git log/status/rev-parse.
- Evidence: VM exe MD5 cca1519163124089e768cfe336c416a5 — VERIFIED this lane (matches expected).
- Scratch: ~/workspace/openfallout3/step2-scratch-ra-ca36/ (ra_audit36.py, ra_rows.json, ra_audit_out.txt, ra_compare36.py, ra_compare_out.txt, sc/lib base+new .bin from PC `git show`).

## VERDICT: PASS 25/25, FAIL 0

Per-row (name byte-exact from .rdata incl. exe casing; bits; object VA from BOTH initializer push AND thunk `mov ecx` — thunk_ok=True for all 25; vtable 0x00db3a94 for all 25; all 25 initializers share ONE identical normalized instruction signature):

| # | VA | name | bits | type (from exe) | verdict |
|---|---|---|---|---|---|
| 1 | 0x00cb4a00 | fCombatUnarmedCritDamageMult | 0x3f000000 | f32 | PASS |
| 2 | 0x00cb4a60 | fAIExplosiveWeaponDamageMult | 0x3f800000 | f32 | PASS |
| 3 | 0x00cb4ac0 | fAIExplosiveWeaponRangeMult | 0x3f800000 | f32 | PASS |
| 4 | 0x00cb4b20 | fDamageArmConditionMult | 0x3f4ccccd | f32 | PASS |
| 5 | 0x00cb4b80 | fDamageArmConditionBase | 0x3e4ccccd | f32 | PASS |
| 6 | 0x00cb4be0 | iMinClipSizeToAddReloadDelay | 0x00000002 | i32 (=2) | PASS |
| 7 | 0x00cb4c40 | fUnarmedNPCDPSMult | 0x3fc8f5c3 | f32 | PASS |
| 8 | 0x00cb4ca0 | fUnarmedCreatureDPSMult | 0x3f800000 | f32 | PASS |
| 9 | 0x00cb4d00 | fUnarmedDamageMult | 0x3f000000 | f32 | PASS |
| 10 | 0x00cb4d60 | fVATSDamageToWeaponMult | 0x40000000 | f32 | PASS |
| 11 | 0x00cb4dc0 | fDamageToWeaponGunMult | 0x3c23d70a | f32 | PASS |
| 12 | 0x00cb4e20 | fDamageToWeaponEnergyMult | 0x3c23d70a | f32 | PASS |
| 13 | 0x00cb4e80 | fDamageToWeaponLauncherMult | 0x3c23d70a | f32 | PASS |
| 14 | 0x00cb4ee0 | fDamageToWeaponMeleeMult | 0x3c23d70a | f32 | PASS |
| 15 | 0x00cb4f40 | fArmorRatingMax | 0x3f800000 | f32 | PASS |
| 16 | 0x00cb4fa0 | fArmorRatingBase | 0x3eb33333 | f32 | PASS |
| 17 | 0x00cb5000 | fArmorRatingMult | 0x3f800000 | f32 | PASS |
| 18 | 0x00cb5060 | fArmorRatingConditionBase | 0x00000000 | f32 | PASS |
| 19 | 0x00cb50c0 | fArmorRatingConditionMult | 0x3f800000 | f32 | PASS |
| 20 | 0x00cb5120 | fKnockdownBaseHealthThreshold | 0x42960000 | f32 | PASS |
| 21 | 0x00cb5180 | fKnockdownCurrentHealthThreshold | 0x41c80000 | f32 | PASS |
| 22 | 0x00cb51e0 | fPerkSneakAttackMeleeNoviceMult | 0x40800000 | f32 | PASS |
| 23 | 0x00cb5240 | fPerkSneakAttackMarksmanNoviceMult | 0x40c00000 | f32 | PASS |
| 24 | 0x00cb52a0 | fPerkSneakAttackMeleeApprenticeMult | 0x40c00000 | f32 | PASS |
| 25 | 0x00cb5300 | fPerkSneakAttackMarksmanApprenticeMult | 0x41000000 | f32 | PASS |

Object VAs (exe, both sources agree): 0x00f60d28, d34, d40, d4c, d58, d64, d70, d7c, d88, d94, da0, dac, db8, dc4, dd0, ddc, de8, df4, e00, e0c, e18, e24, e30, e3c, e48 (rows 1–25). Thunks 0x00d8e210–0x00d8e390 step 0x10, each `mov ecx,<obj>; jmp 0x00403170`.

## Aggregate / structural verdicts — ALL PASS
- Type split CONFIRMED from exe: 24 f32 + 1 i32 (row 6 only); no string rows. Code test mirrors it: 24 value_as_f32 + 1 value_as_i32 (=2) reads in the block-36 bits test; i-row never read as f32.
- Collection: buckets dword @0x00f4d614 = 401 re-read; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] → Register = slot +4 = 0x00402ef0 confirmed.
- 0x53-gate per row: first name bytes 0x66 ('f') ×24, 0x69 ('i') ×1 — never 0x53, gate branch never taken for all 25 rows. Prior seam equivalence judgments (TLS heap-context, atexit→LIFO, alloc-failure expect, destructor vtable shell = S001 現代化層) stay NON-BLOCKING on the same basis.
- Aggregate: 900 entries; first 875 an EXACT prefix of the CA-35 (4cf346b) array; 900 distinct; tail = the 25 block-36 initializer fns in exe VA order.
- Header counts 875→900 / blocks 35→36 present; aggregate test asserts registered_count() == 900.
- Block-36 tests' expected (name,bits) table: 25/25 matches exe; register/lookup test present.
- Diff shape: exactly 300 added / 5 removed lines across setting_collection.rs + lib.rs (matches record); lib.rs adds only the THIRTY_SIXTH_BLOCK_SETTINGS export.
- Naming grep on added lines: ZERO hits (no FUN_/DAT_/Cls_/GlobalObjectO2, no canon addresses).
- Ledger cross-check: ledger-S026.tsv lines 878–902 = VAs 0x00cb4a00–0x00cb5300 with object DATs matching exe object VAs row-for-row.

## Frontier spot-check — CONFIRMED (not implemented)
fPerkSneakAttackMeleeJourneymanMult: obj 0x00f60e54, bits 0x40c00000 (f32 6.0), thunk 0x00d8e3a0 — all verified in exe. Note: the initializer's function entry is 0x00cb5360 (ledger line 903); the brief's 0x00cb5380 is an interior point of the same function (the `push 0xf60e54 / call edx` site) and yields identical row data. Name and SNEAK_ATTACK_MELEE_JOURNEYMAN static absent from committed code — NOT implemented, as claimed.

## Notes
- No flagged tool results encountered; no deviations. Read-only throughout.
