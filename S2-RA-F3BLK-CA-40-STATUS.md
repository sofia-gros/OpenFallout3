# S2-RA-F3BLK-CA-40 — Independent element re-audit, F3BLK-CA slice 40 (25 rows)

Lane: S2-RA-F3BLK-CA-40 (VM, read-only). No ledger/code edits, no flips.
Subject commit: 0ad48697fbaa0012b08f67a3f2fd5630918fd8d1 on PC A:\Project\openfo3-s2-w05 (branch port/s2-w05), stacked on 39b7d08 (CA-39).
Exe: ~/workspace/openfallout3/playercam-work/Fallout3.exe — MD5 cca1519163124089e768cfe336c416a5 VERIFIED (matches required).
Evidence: step2-scratch-ra-ca40/audit_ra.py + audit_out.txt (independent re-derivation), compare.py + compare_out.txt (committed-code comparison via PC git show), sc_40.rs / sc_39.rs / diff_sc.txt / diff_lib.txt.
Note: SHA of ssh-piped git-show text is not used as evidence (task: do not trust ASCII-staged copies for hashing); all comparisons are parsed name/bits/order, which are encoding-robust.

## Shared elements — CONFIRMED from exe
- All 25 objects: vtable 0x00db3a94.
- All 25 initializers: ONE distinct normalized signature, 28 instructions each.
- Object VA dual-source per row: initializer push == atexit thunk `mov ecx, obj` + `jmp 0x403170` — thunk_ok=True for all 25.
- 0x53-gate: every name first byte 0x66 ('f') or 0x69 ('i'), never 0x53 — gate never taken, all 25 rows.
- Collection buckets dword @0x00f4d614 = 401; committed SETTING_COLLECTION_BUCKET_COUNT = 401.
- Collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0]; +4 = Register 0x00402ef0. Pointer-identity keying stands (prior seam basis, non-blocking).

## Per-row verdicts (exe-derived chain VA / obj / thunk / bits vs committed name+bits)
All rows PASS on every element (name byte-exact from .rdata, value bits, obj VA dual-source, vtable, 28-insn signature, 0x53-gate):
1. PASS fPerkHeavyArmorJourneymanDamageMult — chain 0x00cb6ff0, obj 0x00f61220, thunk 0x00d8e850, 0x3f000000
2. PASS fPerkLightArmorJourneymanDamageMult — 0x00cb7050, 0x00f6122c, 0x00d8e860, 0x3f000000
3. PASS fPerkJumpFatigueExpertMult — 0x00cb70b0, 0x00f61238, 0x00d8e870, 0x3f000000
4. PASS iHorseTurnDegreesPerSecond — 0x00cb7110, 0x00f61244, 0x00d8e880, 0x0000002d (i32 45)
5. PASS iHorseTurnDegreesRampUpPerSecond — 0x00cb7170, 0x00f61250, 0x00d8e890, 0x00000050 (i32 80)
6. PASS fMinDistanceUseHorse — 0x00cb71d0, 0x00f6125c, 0x00d8e8a0, 0x461c4000
7. PASS fFallLegDamageMult — 0x00cb7230, 0x00f61268, 0x00d8e8b0, 0x3f000000
8. PASS iFallLegDamageChance — 0x00cb7290, 0x00f61274, 0x00d8e8c0, 0x00000032 (i32 50)
9. PASS fFatigueReturnBase — 0x00cb72f0, 0x00f61280, 0x00d8e8d0, 0x3f800000
10. PASS fFatigueReturnMult — 0x00cb7350, 0x00f6128c, 0x00d8e8e0, 0x00000000
11. PASS fActorStrengthEncumbranceMult — 0x00cb73b0, 0x00f61298, 0x00d8e8f0, 0x40a00000
12. PASS fActorSwimBreathBase — 0x00cb7410, 0x00f612a4, 0x00d8e900, 0x41200000
13. PASS fActorSwimBreathMult — 0x00cb7470, 0x00f612b0, 0x00d8e910, 0x3f000000
14. PASS fActorSwimBreathDamage — 0x00cb74d0, 0x00f612bc, 0x00d8e920, 0x3e4ccccd
15. PASS fBarterBuyBase — 0x00cb7530, 0x00f612c8, 0x00d8e930, 0x3fc00000
16. PASS fBarterSellBase — 0x00cb7590, 0x00f612d4, 0x00d8e940, 0x3f000000
17. PASS fBarterBuyMult — 0x00cb75f0, 0x00f612e0, 0x00d8e950, 0xbf000000
18. PASS fBarterSellMult — 0x00cb7650, 0x00f612ec, 0x00d8e960, 0x3f000000
19. PASS fItemConditionValueMult — 0x00cb76b0, 0x00f612f8, 0x00d8e970, 0x3d0183f9
20. PASS fItemConditionValueExp — 0x00cb7710, 0x00f61304, 0x00d8e980, 0x3fc00000
21. PASS fItemConditionValueBase — 0x00cb7770, 0x00f61310, 0x00d8e990, 0x3e800000
22. PASS fBarterDispBase — 0x00cb77d0, 0x00f6131c, 0x00d8e9a0, 0x3fc00000
23. PASS fBarterHaggleDispMult — 0x00cb7830, 0x00f61328, 0x00d8e9b0, 0x3f000000
24. PASS fBarterHaggleBase — 0x00cb7890, 0x00f61334, 0x00d8e9c0, 0x3f0ccccd
25. PASS fBarterHaggleMax — 0x00cb78f0, 0x00f61340, 0x00d8e9d0, 0x42200000

## Explicit statements
- TYPE SPLIT: CONFIRMED 22 f32 + 3 i32. i32 rows exactly #4 iHorseTurnDegreesPerSecond=45, #5 iHorseTurnDegreesRampUpPerSecond=80, #8 iFallLegDamageChance=50. Block-40 tests use value_as_f32 ×22 and value_as_i32 ×3 for exactly those rows (counted in committed test fn).
- AGGREGATE/PREFIX: CONFIRMED. Static decls 975 (CA-39) → 1,000 (CA-40); first 975 decls (ident+bits+name) EXACT prefix of CA-39 array; aggregate initializer array [fn(); 1000] with first 975 EXACT prefix of CA-39's [fn(); 975], 1,000 distinct, tail = the 25 block-40 initializers in exe order; FORTIETH_BLOCK_SETTINGS order = tail decl order. Header counts 975→1,000 / 39→40 blocks CONFIRMED; lib.rs adds FORTIETH_BLOCK_SETTINGS export.
- VA-CONVENTION: CONFIRMED from binary. Ledger FUN VAs (978–1002) = true entries (offset 0 for all 25), chain VA = entry +0x20 uniformly; strides uniform on this span (initializer 0x60, object 0xc, thunk 0x10), no interleaved helpers. Row identity pinned by dual-source obj VA, not stride.
- FRONTIER: CONFIRMED ABSENT. fBarterHaggleCurve (ledger 1003, true entry 0x00cb7930, chain 0x00cb7950, obj 0x00f6134c, bits 0x3f800000, thunk 0x00d8e9e0 — all re-derived from exe this lane) does NOT appear in committed code (name and BARTER_HAGGLE_CURVE ident both absent).
- NAMING GREP: added lines (300 across both files) — ZERO FUN_/DAT_/Cls_/GlobalObjectO2, ZERO canon-address patterns.

## Overall verdict: PASS — 25/25 rows, all elements.
No ledger edits, no code edits, no flips made by this lane.
