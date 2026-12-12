# S2-W3-F3BLK-CA-40 status — f3blk frontier, fortieth slice (ledger-S026)

- Lane start: 2026-12-05 13:07 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-39 commit 39b7d08ca72ac147ed16dec88ed8ca2f1a7ff71e (expected HEAD).
- Scope: next 25 initializer rows in VA order starting at exe frontier chain VA 0x00cb6ff0 (true entry 0x00cb6fd0) fPerkHeavyArmorJourneymanDamageMult, target crates/fo3_ui/src/setting_collection.rs (new block FORTIETH_BLOCK_SETTINGS), header counts 975→1,000, blocks 39→40, +2 tests. Expected ledger-S026 lines 978–1002.
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5 — to verify this lane). Scripts/output: step2-scratch-ca40/.
- EXPECTED test result (stated BEFORE running): full fo3_ui suite 121 passed / 0 failed (CA-39 baseline 119/0 + 2 new tests).
- Stages: [ ] base verify [ ] exe audit + candidate table [ ] generate [ ] aggregate verify [ ] VM tests [ ] PC transfer + commit
- Base VERIFIED: PC HEAD == 39b7d08ca72ac147ed16dec88ed8ca2f1a7ff71e, branch port/s2-w05, tree clean (via ssh-pc.sh at lane start). Exe MD5 cca1519163124089e768cfe336c416a5 VERIFIED this lane.
- VA CONVENTION OBSERVATION (this span): ledger FUN VAs = TRUE entries; chain working VA = true entry + 0x20 — HOLDS uniformly on all 25 rows (ledger 978–1002, exeVA == ledgerVA, offset 0) and the frontier row. Strides uniform this span: initializer VA stride 0x60, object stride 0xc, thunk stride 0x10 — NO interleaved non-Setting helper functions found; row identity still pinned by object VA from BOTH initializer push and thunk mov ecx (all thunk_ok=True), never by stride alone.
- Exe audit summary: all 25 initializers share ONE identical 28-instruction normalized signature; all objects vtable 0x00db3a94; buckets dword @0x00f4d614 = 401 re-read; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] (+4 = Register 0x00402ef0). No modernization-layer forwarding-thunk row, no string-pointer rows, no row stopped.
- Type per row from exe: 22 f32 rows + THREE i32 rows (#4 iHorseTurnDegreesPerSecond=45, #5 iHorseTurnDegreesRampUpPerSecond=80, #8 iFallLegDamageChance=50).
- 0x53-gate: every name starts 'f' (0x66) or 'i' (0x69) — gate branch never taken for all 25 rows.
- Generation base: step2-scratch-ca39/tree_new, whose two target files' SHA-256 (setting_collection.rs 25745c2b…, lib.rs b0a4f955…) match EXACTLY the hashes CA-39 recorded as committed for 39b7d08 — byte-identical to w05 HEAD.
- AGGREGATE VERIFICATION (before testing): first 975 entries EXACT prefix of the CA-39 array (static-decl scan 927→952, prefix exact, 952 distinct in that scan; initializer list declared 1000); tail = the 25 new block-40 rows matching exe (name+bits) in exe VA order; added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits.
- VM VERIFICATION: flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir step2-scratch-ca40/target: FULL fo3_ui suite PASS — **121 passed, 0 failed** (118 unit incl. 2 new fortieth-block tests and 1000-count aggregate, +1 golden_formulas +2 golden_real_data +0 doc-tests; CA-39 baseline 119/0, +2 as expected — expectation stated BEFORE running).
- PC TRANSFER + COMMIT: PC process list checked immediately before transfer (no cargo/rustc running). Both files scp'd with options inline+quoted; PC-side SHA-256 verified equal to VM-side (setting_collection.rs 54cd4bdf740586861f9e8b19ef9bb908a73d8b5e5c5d2a762b906471918c27eb, lib.rs fe3824b3a863b3e0ff14af40ef2bf51d1032443044b77a84d4b12674fc5e4026). PC git diff = exactly this slice (2 files, 300 insertions, 5 deletions). COMMITTED locally on port/s2-w05: **0ad48697fbaa0012b08f67a3f2fd5630918fd8d1**. No push.
- Next frontier row: chain VA 0x00cb7950 (true entry 0x00cb7930, = ledger line 1003 VA) fBarterHaggleCurve, object 0x00f6134c, bits 0x3f800000 (f32 1.0), thunk 0x00d8e9e0 — exe-verified this lane AND cross-checked against ledger line 1003 (VA matches), NOT implemented.
- Ledger rows flipped: NONE (per brief).
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [x] VM tests [x] PC transfer + commit — DONE.

## Pre-code candidate table (ledger-S026 lines 978–1002, all verdicts read this lane) + per-row exe evidence (audit.py, this lane; object VA from BOTH initializer push AND thunk mov ecx — all thunk_ok=True; VA shown = chain convention = true entry + 0x20; ledger VA = true entry)

| # | ledger line | VA (chain) | object | name (exe byte-exact) | value bits | thunk | ledger verdict | tree grep |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 978 | 0x00cb6ff0 | 0x00f61220 | fPerkHeavyArmorJourneymanDamageMult | 0x3f000000 (f32 0.5) | 0x00d8e850 | 関数がない未実装 | absent |
| 2 | 979 | 0x00cb7050 | 0x00f6122c | fPerkLightArmorJourneymanDamageMult | 0x3f000000 (f32 0.5) | 0x00d8e860 | 関数がない未実装 | absent |
| 3 | 980 | 0x00cb70b0 | 0x00f61238 | fPerkJumpFatigueExpertMult | 0x3f000000 (f32 0.5) | 0x00d8e870 | 関数がない未実装 | absent |
| 4 | 981 | 0x00cb7110 | 0x00f61244 | iHorseTurnDegreesPerSecond | 0x0000002d (i32 45) | 0x00d8e880 | 関数がない未実装 | absent |
| 5 | 982 | 0x00cb7170 | 0x00f61250 | iHorseTurnDegreesRampUpPerSecond | 0x00000050 (i32 80) | 0x00d8e890 | 関数がない未実装 | absent |
| 6 | 983 | 0x00cb71d0 | 0x00f6125c | fMinDistanceUseHorse | 0x461c4000 (f32 10000.0) | 0x00d8e8a0 | 関数がない未実装 | absent |
| 7 | 984 | 0x00cb7230 | 0x00f61268 | fFallLegDamageMult | 0x3f000000 (f32 0.5) | 0x00d8e8b0 | 関数がない未実装 | absent |
| 8 | 985 | 0x00cb7290 | 0x00f61274 | iFallLegDamageChance | 0x00000032 (i32 50) | 0x00d8e8c0 | 関数がない未実装 | absent |
| 9 | 986 | 0x00cb72f0 | 0x00f61280 | fFatigueReturnBase | 0x3f800000 (f32 1.0) | 0x00d8e8d0 | 関数がない未実装 | absent |
| 10 | 987 | 0x00cb7350 | 0x00f6128c | fFatigueReturnMult | 0x00000000 (f32 0.0) | 0x00d8e8e0 | 関数がない未実装 | absent |
| 11 | 988 | 0x00cb73b0 | 0x00f61298 | fActorStrengthEncumbranceMult | 0x40a00000 (f32 5.0) | 0x00d8e8f0 | 関数がない未実装 | absent |
| 12 | 989 | 0x00cb7410 | 0x00f612a4 | fActorSwimBreathBase | 0x41200000 (f32 10.0) | 0x00d8e900 | 関数がない未実装 | absent |
| 13 | 990 | 0x00cb7470 | 0x00f612b0 | fActorSwimBreathMult | 0x3f000000 (f32 0.5) | 0x00d8e910 | 関数がない未実装 | absent |
| 14 | 991 | 0x00cb74d0 | 0x00f612bc | fActorSwimBreathDamage | 0x3e4ccccd (f32 0.20000000298023224) | 0x00d8e920 | 関数がない未実装 | absent |
| 15 | 992 | 0x00cb7530 | 0x00f612c8 | fBarterBuyBase | 0x3fc00000 (f32 1.5) | 0x00d8e930 | 関数がない未実装 | absent |
| 16 | 993 | 0x00cb7590 | 0x00f612d4 | fBarterSellBase | 0x3f000000 (f32 0.5) | 0x00d8e940 | 関数がない未実装 | absent |
| 17 | 994 | 0x00cb75f0 | 0x00f612e0 | fBarterBuyMult | 0xbf000000 (f32 -0.5) | 0x00d8e950 | 関数がない未実装 | absent |
| 18 | 995 | 0x00cb7650 | 0x00f612ec | fBarterSellMult | 0x3f000000 (f32 0.5) | 0x00d8e960 | 関数がない未実装 | absent |
| 19 | 996 | 0x00cb76b0 | 0x00f612f8 | fItemConditionValueMult | 0x3d0183f9 (f32 0.031619999557733536) | 0x00d8e970 | 関数がない未実装 | absent |
| 20 | 997 | 0x00cb7710 | 0x00f61304 | fItemConditionValueExp | 0x3fc00000 (f32 1.5) | 0x00d8e980 | 関数がない未実装 | absent |
| 21 | 998 | 0x00cb7770 | 0x00f61310 | fItemConditionValueBase | 0x3e800000 (f32 0.25) | 0x00d8e990 | 関数がない未実装 | absent |
| 22 | 999 | 0x00cb77d0 | 0x00f6131c | fBarterDispBase | 0x3fc00000 (f32 1.5) | 0x00d8e9a0 | 関数がない未実装 | absent |
| 23 | 1000 | 0x00cb7830 | 0x00f61328 | fBarterHaggleDispMult | 0x3f000000 (f32 0.5) | 0x00d8e9b0 | 関数がない未実装 | absent |
| 24 | 1001 | 0x00cb7890 | 0x00f61334 | fBarterHaggleBase | 0x3f0ccccd (f32 0.550000011920929) | 0x00d8e9c0 | 関数がない未実装 | absent |
| 25 | 1002 | 0x00cb78f0 | 0x00f61340 | fBarterHaggleMax | 0x42200000 (f32 40.0) | 0x00d8e9d0 | 関数がない未実装 | absent |
