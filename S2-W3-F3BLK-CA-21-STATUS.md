# S2-W3-F3BLK-CA-21 status — f3blk_00ca0000 frontier, twenty-first slice (ledger-S026)

- Lane start: 2026-12-05 09:23 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, HEAD 675153252 (CA-20) per brief — to be verified on PC before commit. Prior slices 1–20 implemented 500 rows.
- EVIDENCE BASIS: REAL-EXE VAs — binary arbitrates. VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief). Scripts/output in step2-scratch-f3blk-ca-21/exe_check21.py / exe_check21_out.txt.

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Candidates in VA order starting at 0x00cabd60 from audit/chunks/ledger-S026.tsv, next 25 rows. Binary check this lane: all 25 initializers + frontier share ONE identical 28-instruction normalized signature (ensure call 0x00403080; Register via vtable+4 edx; atexit 0x00c00d1f) — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching the initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. Object VAs read from each initializer's push AND its atexit thunk, never stride-computed. No row stopped.

| VA | object | name | value bits | thunk | verdict |
|---|---|---|---|---|---|
| 0x00cabd60 | 0x00f5fb94 | fAIPowerAttackFatigueBase | 0x41700000 (15.0) | 0x00d8caa0 | 関数がない未実装 |
| 0x00cabdc0 | 0x00f5fba0 | fAIPowerAttackFatigueMult | 0xc1700000 (-15.0) | 0x00d8cab0 | 関数がない未実装 |
| 0x00cabe20 | 0x00f5fbac | fDamageWeaponMult | 0x3f800000 (1.0) | 0x00d8cac0 | 関数がない未実装 |
| 0x00cabe80 | 0x00f5fbb8 | fDamageSkillBase | 0x3e4ccccd (0.2) | 0x00d8cad0 | 関数がない未実装 |
| 0x00cabee0 | 0x00f5fbc4 | fDamageSkillMult | 0x3fe66666 (1.8) | 0x00d8cae0 | 関数がない未実装 |
| 0x00cabf40 | 0x00f5fbd0 | fDamageGunWeapCondBase | 0x00000000 (0.0) | 0x00d8caf0 | 関数がない未実装 |
| 0x00cabfa0 | 0x00f5fbdc | fDamageGunWeapCondMult | 0x3f800000 (1.0) | 0x00d8cb00 | 関数がない未実装 |
| 0x00cac000 | 0x00f5fbe8 | fDamageMeleeWeapCondBase | 0x00000000 (0.0) | 0x00d8cb10 | 関数がない未実装 |
| 0x00cac060 | 0x00f5fbf4 | fDamageMeleeWeapCondMult | 0x3f800000 (1.0) | 0x00d8cb20 | 関数がない未実装 |
| 0x00cac0c0 | 0x00f5fc00 | fDamageStrengthBase | 0x3f000000 (0.5) | 0x00d8cb30 | 関数がない未実装 |
| 0x00cac120 | 0x00f5fc0c | fDamageStrengthMult | 0x3f800000 (1.0) | 0x00d8cb40 | 関数がない未実装 |
| 0x00cac180 | 0x00f5fc18 | fDamageToArmorPercentage | 0x3f000000 (0.5) | 0x00d8cb50 | 関数がない未実装 |
| 0x00cac1e0 | 0x00f5fc24 | fDamagePowerAttackBonus | 0x40400000 (3.0) | 0x00d8cb60 | 関数がない未実装 |
| 0x00cac240 | 0x00f5fc30 | fDamagePowerAttackStandBonus | 0x40800000 (4.0) | 0x00d8cb70 | 関数がない未実装 |
| 0x00cac2a0 | 0x00f5fc3c | fDamagePowerAttackSideBonus | 0x40400000 (3.0) | 0x00d8cb80 | 関数がない未実装 |
| 0x00cac300 | 0x00f5fc48 | fDamagePowerAttackBackBonus | 0x40400000 (3.0) | 0x00d8cb90 | 関数がない未実装 |
| 0x00cac360 | 0x00f5fc54 | fDamagePowerAttackForwardBonus | 0x40400000 (3.0) | 0x00d8cba0 | 関数がない未実装 |
| 0x00cac3c0 | 0x00f5fc60 | fDamageSneakAttackMult | 0x40800000 (4.0) | 0x00d8cbb0 | 関数がない未実装 |
| 0x00cac420 | 0x00f5fc6c | fAutoAimMaxDistance | 0x44800000 (1024.0) | 0x00d8cbc0 | 関数がない未実装 |
| 0x00cac480 | 0x00f5fc78 | fAutoAimScreenPercentage | 0x40400000 (3.0) | 0x00d8cbd0 | 関数がない未実装 |
| 0x00cac4e0 | 0x00f5fc84 | fAutoAimMaxDegrees | 0x41200000 (10.0) | 0x00d8cbe0 | 関数がない未実装 |
| 0x00cac540 | 0x00f5fc90 | fAutoAimMaxDegrees3rdPerson | 0x41200000 (10.0) | 0x00d8cbf0 | 関数がない未実装 |
| 0x00cac5a0 | 0x00f5fc9c | fAutoAimMaxDegreesVATS | 0x41700000 (15.0) | 0x00d8cc00 | 関数がない未実装 |
| 0x00cac600 | 0x00f5fca8 | fAutoAimMaxDegreesMelee | 0x42b40000 (90.0) | 0x00d8cc10 | 関数がない未実装 |
| 0x00cac660 | 0x00f5fcb4 | fAutoAimMaxDegreesMiss | 0x40400000 (3.0) | 0x00d8cc20 | 関数がない未実装 |

Notes:
- f-vs-i: ALL 25 rows are f-prefixed f32. One negative value: fAIPowerAttackFatigueMult -15.0 (bits 0xc1700000). Two zero values (fDamageGunWeapCondBase, fDamageMeleeWeapCondBase). No i32 rows.
- Canon spelling preserved verbatim from .rdata (all names read byte-exact from the exe this lane; "Weap" abbreviations are the exe's own).
- Rows stopped: NONE.
- Next frontier row (verified in exe this lane, NOT implemented): 0x00cac6c0 fAutoAimMeleeChaseMult, object 0x00f5fcc0, bits 0x3f800000 (1.0), thunk 0x00d8cc30.

## Implementation

- COMMIT (recorded immediately per Improvement #19): **dff295c5f55bf242f6ee63b67f6d76ebeecb3d8d** on port/s2-w05, stacked on 6751532. Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 290 insertions, 5 deletions). Implemented rows: the 25 listed above (0x00cabd60–0x00cac660 in VA order). Post-commit tree verified clean, HEAD = dff295c.
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: TWENTY_FIRST_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 500→525 / 20→21 blocks; lib.rs exports TWENTY_FIRST_BLOCK_SETTINGS. Unit tests in the established style: twenty_first_block_settings_carry_measured_names_and_value_bits (f32 reads 15.0/-15.0/1.0/0.2/1.8/0.0/0.5/3.0/4.0/1024.0/10.0/90.0) and register_inserts_each_twenty_first_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 525 with twenty-first-block lookup.
- No decompiler identifiers in new code/comments (whole-file grep for FUN_/DAT_ over the new setting_collection.rs: ZERO hits).
- Transferred-file SHA-256 verified on PC before commit (setting_collection.rs 35dd3f78…, lib.rs 66238945… — both matched the VM-side hashes).
- Pre-commit PC process check: one cargo.exe (PID 16284) running `cargo test -p fo3_esm`, but its child test binary runs from A:\tmp\s2t-snap-w01\ (a batch-lane snapshot tree) — NO cargo/rustc against the w05 worktree; HEAD still 6751532 with only the 2 intended files modified immediately before committing.
- VM VERIFICATION (before transfer, per brief): tree = CA-20's verified archive tree with the 2 new files overlaid (hash-verified, diff shows only those 2 files differ), flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite `cargo test -p fo3_ui` **PASS — 83 passed, 0 failed** (80 unit tests incl. the 2 new twenty-first-block tests and the 525-count aggregate test, + 1 golden_formulas + 2 golden_real_data + 0 doc-tests; baseline at 6751532 was 81/0, +2 as expected). `cargo check -p fo3_ui` PASS — fo3_ui zero warnings; warning baseline = the same 2 pre-existing fo3_esm warnings as slices 1–20.
- Ledger rows flipped: NONE (per brief). Next frontier row: 0x00cac6c0 (fAutoAimMeleeChaseMult, object 0x00f5fcc0, bits 0x3f800000 f32 1.0, thunk 0x00d8cc30 — exe-verified this lane, NOT implemented).
- Rows stopped: NONE. All 25 candidate rows implemented.
- Lane DONE 2026-12-05 ~09:50 JST.
