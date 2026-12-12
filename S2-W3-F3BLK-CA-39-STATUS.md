# S2-W3-F3BLK-CA-39 status — f3blk frontier, thirty-ninth slice (ledger-S026)

- Lane start: 2026-12-05 13:05 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-38 commit f182295623ea7269dd827e061f4090ee17992bc4 (expected HEAD).
- Scope: next 25 initializer rows in VA order starting at exe frontier chain VA 0x00cb6690 (true entry 0x00cb6670) fMoveSwimWalkAthleticsMult, target crates/fo3_ui/src/setting_collection.rs (new block THIRTY_NINTH_BLOCK_SETTINGS), header counts 950→975, blocks 38→39, +2 tests. Expected ledger-S026 lines 953–977.
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5 — VERIFIED this lane). Scripts/output: step2-scratch-ca39/.
- EXPECTED test result (stated BEFORE running): full fo3_ui suite 119 passed / 0 failed (CA-38 baseline 117/0 + 2 new tests).
- Stages: [ ] base verify [ ] exe audit + candidate table [ ] generate [ ] aggregate verify [ ] VM tests [ ] PC transfer + commit
- Base VERIFIED: PC HEAD == f182295623ea7269dd827e061f4090ee17992bc4, branch port/s2-w05, tree clean (via ssh-pc.sh at lane start). Exe MD5 verified this lane.
- VA CONVENTION OBSERVATION (this span): ledger FUN VAs = TRUE entries; chain working VA = true entry + 0x20 — HOLDS uniformly on all 25 rows (ledger 953–977) and the frontier row. Strides uniform this span: initializer VA stride 0x60, object stride 0xc, thunk stride 0x10 — NO interleaved non-Setting helper functions found (unlike CA-38's line-933 break); row identity still pinned by object VA from BOTH initializer push and thunk mov ecx (all thunk_ok=True), never by stride alone.
- Exe audit summary: all 25 initializers share ONE identical 28-instruction normalized signature; all objects vtable 0x00db3a94; buckets dword @0x00f4d614 = 401 re-read; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] (+4 = Register 0x00402ef0). No modernization-layer forwarding-thunk row, no string-pointer rows, no row stopped.
- Type per row from exe: 23 f32 rows + TWO i32 rows (#18 iPerkHeavyArmorJumpSum=35, #19 iPerkHeavyArmorSinkSum=35).
- 0x53-gate: every name starts 'f' (0x66) or 'i' (0x69) — gate branch never taken for all 25 rows.
- Generation base: step2-scratch-ca38/tree_new, whose two target files' SHA-256 (setting_collection.rs ec5fa311…, lib.rs e80d277b…) match EXACTLY the hashes CA-38 recorded as ready-to-commit for f182295 — byte-identical to w05 HEAD.
- AGGREGATE VERIFICATION (before testing): first 950 entries EXACT prefix of the CA-38 array; 975 distinct names; tail = the 25 new block-39 rows matching exe (name+bits) in exe VA order; initializer list = 975 entries; added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits.
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [ ] VM tests [ ] PC transfer + commit

## Pre-code candidate table (ledger-S026 lines 953–977, all verdicts read this lane) + per-row exe evidence (audit.py, this lane; object VA from BOTH initializer push AND thunk mov ecx — all thunk_ok=True; VA = chain convention = true entry + 0x20)

| # | ledger line | VA (chain) | object | name (exe byte-exact) | value bits | thunk | ledger verdict | tree grep |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 953 | 0x00cb6690 | 0x00f610f4 | fMoveSwimWalkAthleticsMult | 0x3ca3d70a (f32 0.019999999552965164) | 0x00d8e6c0 | 関数がない未実装 | absent |
| 2 | 954 | 0x00cb66f0 | 0x00f61100 | fMoveSwimRunBase | 0x3f000000 (f32 0.5) | 0x00d8e6d0 | 関数がない未実装 | absent |
| 3 | 955 | 0x00cb6750 | 0x00f6110c | fMoveSwimRunAthleticsMult | 0x3dcccccd (f32 0.10000000149011612) | 0x00d8e6e0 | 関数がない未実装 | absent |
| 4 | 956 | 0x00cb67b0 | 0x00f61118 | fMoveMinFlySpeed | 0x40a00000 (f32 5.0) | 0x00d8e6f0 | 関数がない未実装 | absent |
| 5 | 957 | 0x00cb6810 | 0x00f61124 | fMoveMaxFlySpeed | 0x43960000 (f32 300.0) | 0x00d8e700 | 関数がない未実装 | absent |
| 6 | 958 | 0x00cb6870 | 0x00f61130 | fJumpFallHeightMin | 0x43800000 (f32 256.0) | 0x00d8e710 | 関数がない未実装 | absent |
| 7 | 959 | 0x00cb68d0 | 0x00f6113c | fJumpFallHeightExponent | 0x40000000 (f32 2.0) | 0x00d8e720 | 関数がない未実装 | absent |
| 8 | 960 | 0x00cb6930 | 0x00f61148 | fJumpFallHeightMult | 0x3ccccccd (f32 0.02500000037252903) | 0x00d8e730 | 関数がない未実装 | absent |
| 9 | 961 | 0x00cb6990 | 0x00f61154 | fJumpFallVelocityMin | 0x44160000 (f32 600.0) | 0x00d8e740 | 関数がない未実装 | absent |
| 10 | 962 | 0x00cb69f0 | 0x00f61160 | fJumpFallSkillBase | 0x3fa00000 (f32 1.25) | 0x00d8e750 | 関数がない未実装 | absent |
| 11 | 963 | 0x00cb6a50 | 0x00f6116c | fJumpFallSkillMult | 0xbc23d70a (f32 -0.009999999776482582) | 0x00d8e760 | 関数がない未実装 | absent |
| 12 | 964 | 0x00cb6ab0 | 0x00f61178 | fJumpFallRiderMult | 0x00000000 (f32 0.0) | 0x00d8e770 | 関数がない未実装 | absent |
| 13 | 965 | 0x00cb6b10 | 0x00f61184 | fJumpHeightMin | 0x42800000 (f32 64.0) | 0x00d8e780 | 関数がない未実装 | absent |
| 14 | 966 | 0x00cb6b70 | 0x00f61190 | fJumpSwimmingMult | 0x40000000 (f32 2.0) | 0x00d8e790 | 関数がない未実装 | absent |
| 15 | 967 | 0x00cb6bd0 | 0x00f6119c | fJumpDoubleMult | 0x3f000000 (f32 0.5) | 0x00d8e7a0 | 関数がない未実装 | absent |
| 16 | 968 | 0x00cb6c30 | 0x00f611a8 | fJumpMoveBase | 0x00000000 (f32 0.0) | 0x00d8e7b0 | 関数がない未実装 | absent |
| 17 | 969 | 0x00cb6c90 | 0x00f611b4 | fJumpMoveMult | 0x3e99999a (f32 0.30000001192092896) | 0x00d8e7c0 | 関数がない未実装 | absent |
| 18 | 970 | 0x00cb6cf0 | 0x00f611c0 | iPerkHeavyArmorJumpSum | 0x00000023 (i32 35) | 0x00d8e7d0 | 関数がない未実装 | absent |
| 19 | 971 | 0x00cb6d50 | 0x00f611cc | iPerkHeavyArmorSinkSum | 0x00000023 (i32 35) | 0x00d8e7e0 | 関数がない未実装 | absent |
| 20 | 972 | 0x00cb6db0 | 0x00f611d8 | fPerkHeavyArmorSinkGravityMult | 0x41700000 (f32 15.0) | 0x00d8e7f0 | 関数がない未実装 | absent |
| 21 | 973 | 0x00cb6e10 | 0x00f611e4 | fPerkHeavyArmorExpertSpeedMult | 0x3f000000 (f32 0.5) | 0x00d8e800 | 関数がない未実装 | absent |
| 22 | 974 | 0x00cb6e70 | 0x00f611f0 | fPerkHeavyArmorMasterSpeedMult | 0x00000000 (f32 0.0) | 0x00d8e810 | 関数がない未実装 | absent |
| 23 | 975 | 0x00cb6ed0 | 0x00f611fc | fPerkLightArmorExpertSpeedMult | 0x00000000 (f32 0.0) | 0x00d8e820 | 関数がない未実装 | absent |
| 24 | 976 | 0x00cb6f30 | 0x00f61208 | fPerkLightArmorNoviceDamageMult | 0x3fc00000 (f32 1.5) | 0x00d8e830 | 関数がない未実装 | absent |
| 25 | 977 | 0x00cb6f90 | 0x00f61214 | fPerkHeavyArmorNoviceDamageMult | 0x3fc00000 (f32 1.5) | 0x00d8e840 | 関数がない未実装 | absent |
- VM VERIFICATION: flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir step2-scratch-ca39/target: FULL fo3_ui suite PASS — **119 passed, 0 failed** (116 unit incl. 2 new thirty-ninth-block tests and 975-count aggregate, +1 golden_formulas +2 golden_real_data +0 doc-tests; CA-38 baseline 117/0, +2 as expected — expectation stated BEFORE running).
- PC TRANSFER + COMMIT: PC process list checked immediately before transfer (no cargo/rustc running). Both files scp'd with options inline+quoted; PC-side SHA-256 verified equal to VM-side (setting_collection.rs 25745c2bfaceded35ac1c73f15784561e50a7f8878b3df46016e6d47a7c961f6, lib.rs b0a4f955de5d9517fe7c6547bc4dcd979f615f5eae950bed802e14893817156a). PC git diff = exactly this slice (2 files, 300 insertions, 5 deletions). COMMITTED locally on port/s2-w05: **39b7d08ca72ac147ed16dec88ed8ca2f1a7ff71e**. No push.
- Next frontier row: chain VA 0x00cb6ff0 (true entry 0x00cb6fd0, = ledger line 978 VA) fPerkHeavyArmorJourneymanDamageMult, object 0x00f61220, bits 0x3f000000 (f32 0.5), thunk 0x00d8e850 — exe-verified this lane AND cross-checked against ledger line 978 (VA/object/thunk all match), NOT implemented.
- Ledger rows flipped: NONE (per brief).
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [x] VM tests [x] PC transfer + commit — DONE.
