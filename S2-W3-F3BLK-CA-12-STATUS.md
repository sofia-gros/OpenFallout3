# S2-W3-F3BLK-CA-12 status — f3blk_00ca0000 frontier, twelfth slice (ledger-S026)

- Lane start: 2026-12-05 08:22 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, HEAD verified 5094afb1c6c0c29f9934c82e29153ab326f57509 (CA-11's commit) before coding, tree clean. HEAD had NOT advanced past 5094afb — proceeded.
- Prior slices: CA-11 + RA-CA-10 read. Slices 1–11 implemented 275 rows (0x00ca0030–0x00ca66f0). Canon machinery reused UNCHANGED: 12-byte Setting (vtable 0x00db3a94, value-bits union, name pointer), ensure singleton (401 buckets), Register via vtable +4, pointer-identity keying, verbatim duplicate log, atexit destructor thunks.
- CA-11 stride-interruption finding honoured: object VAs below were read from each initializer's push AND its atexit thunk (`mov ecx,<obj>; jmp 0x00403170`), never computed by stride. (In this slice the pushed objects happen to continue at 0x00f5f028 + 12·k with no further interruption — verified individually for all 25 + frontier.)
- EVIDENCE BASIS: REAL-EXE VAs — binary arbitrates. VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches RA-CA-10 record). Scripts/output in step2-scratch-f3blk-ca-12/exe_check12.py / exe_check12_out.txt.

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Next 25 rows in address order after CA-11's last row (0x00ca66f0), from audit/chunks/ledger-S026.tsv. ALL 25 verdicts are 関数がない未実装; none 合格, none 現代化層. Explicit check: 0x00ca74f0 is 現代化層 and lies OUTSIDE this slice's range (0x00ca6750–0x00ca7050) — permanently excluded, untouched. Binary check this lane: all 25 initializers identical 28-instruction shape (one distinct normalized signature across all 25 + frontier; ensure call 0x00403080; Register via vtable+4 edx; atexit 0x00c00d1f) — 25/25; all 25 thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching the initializer push — 25/25; all 25 objects vtable 0x00db3a94 — 25/25. No row stopped.

| VA | object | name | value bits | thunk | verdict |
|---|---|---|---|---|---|
| 0x00ca6750 | 0x00f5f028 | fAVDDefaultBodyPartCondition | 0x42c80000 (100.0) | 0x00d8bc90 | 関数がない未実装 |
| 0x00ca67b0 | 0x00f5f034 | fAVDHealRateEndurance6Bonus | 0x3f800000 (1.0) | 0x00d8bca0 | 関数がない未実装 |
| 0x00ca6810 | 0x00f5f040 | fAVDHealRateEndurance7Bonus | 0x3f800000 (1.0) | 0x00d8bcb0 | 関数がない未実装 |
| 0x00ca6870 | 0x00f5f04c | fAVDHealRateEndurance8Bonus | 0x3f800000 (1.0) | 0x00d8bcc0 | 関数がない未実装 |
| 0x00ca68d0 | 0x00f5f058 | fAVDHealRateEndurance9Bonus | 0x40000000 (2.0) | 0x00d8bcd0 | 関数がない未実装 |
| 0x00ca6930 | 0x00f5f064 | fAVDHealRateEndurance10Bonus | 0x40000000 (2.0) | 0x00d8bce0 | 関数がない未実装 |
| 0x00ca6990 | 0x00f5f070 | fAVDCritLuckBase | 0x00000000 (0.0) | 0x00d8bcf0 | 関数がない未実装 |
| 0x00ca69f0 | 0x00f5f07c | fAVDCritLuckMult | 0x3f800000 (1.0) | 0x00d8bd00 | 関数がない未実装 |
| 0x00ca6a50 | 0x00f5f088 | fAVDMeleeDamageStrengthOffset | 0xc0c00000 (−6.0) | 0x00d8bd10 | 関数がない未実装 |
| 0x00ca6ab0 | 0x00f5f094 | fAVDMeleeDamageStrengthMult | 0x3f800000 (1.0) | 0x00d8bd20 | 関数がない未実装 |
| 0x00ca6b10 | 0x00f5f0a0 | fAVDSkillLuckBonusMult | 0x3f000000 (0.5) | 0x00d8bd30 | 関数がない未実装 |
| 0x00ca6b70 | 0x00f5f0ac | fAVDSkillBarterBase | 0x40400000 (3.0) | 0x00d8bd40 | 関数がない未実装 |
| 0x00ca6bd0 | 0x00f5f0b8 | fAVDSkillBigGunsBase | 0x00000000 (0.0) | 0x00d8bd50 | 関数がない未実装 |
| 0x00ca6c30 | 0x00f5f0c4 | fAVDSkillEnergyWeaponsBase | 0x00000000 (0.0) | 0x00d8bd60 | 関数がない未実装 |
| 0x00ca6c90 | 0x00f5f0d0 | fAVDSkillExplosivesBase | 0x40400000 (3.0) | 0x00d8bd70 | 関数がない未実装 |
| 0x00ca6cf0 | 0x00f5f0dc | fAVDSkillLockpickBase | 0x40400000 (3.0) | 0x00d8bd80 | 関数がない未実装 |
| 0x00ca6d50 | 0x00f5f0e8 | fAVDSkillMedicineBase | 0x40800000 (4.0) | 0x00d8bd90 | 関数がない未実装 |
| 0x00ca6db0 | 0x00f5f0f4 | fAVDSkillMeleeWeaponsBase | 0x41400000 (12.0) | 0x00d8bda0 | 関数がない未実装 |
| 0x00ca6e10 | 0x00f5f100 | fAVDSkillRepairBase | 0x40400000 (3.0) | 0x00d8bdb0 | 関数がない未実装 |
| 0x00ca6e70 | 0x00f5f10c | fAVDSkillScienceBase | 0x40800000 (4.0) | 0x00d8bdc0 | 関数がない未実装 |
| 0x00ca6ed0 | 0x00f5f118 | fAVDSkillSmallGunsBase | 0x40e00000 (7.0) | 0x00d8bdd0 | 関数がない未実装 |
| 0x00ca6f30 | 0x00f5f124 | fAVDSkillSneakBase | 0x40800000 (4.0) | 0x00d8bde0 | 関数がない未実装 |
| 0x00ca6f90 | 0x00f5f130 | fAVDSkillSpeechBase | 0x40800000 (4.0) | 0x00d8bdf0 | 関数がない未実装 |
| 0x00ca6ff0 | 0x00f5f13c | fAVDSkillUnarmedBase | 0x41700000 (15.0) | 0x00d8be00 | 関数がない未実装 |
| 0x00ca7050 | 0x00f5f148 | fAVDSkillPrimaryBonusMult | 0x40000000 (2.0) | 0x00d8be10 | 関数がない未実装 |

Notes:
- f-vs-i: ALL 25 rows are f-prefixed with f32-sensible bits (incl. one negative float −6.0 and three exact 0.0). No i-prefixed rows in this slice.
- Canon spelling preserved verbatim from .rdata: the HealRate bonus series starts at Endurance**6**Bonus in this range (no 1–5 rows here); "fAVDSkillBigGunsBase" / "fAVDSkillEnergyWeaponsBase" spellings as read, NOT normalized.
- Exclusions: 0x00ca74f0 (現代化層, outside range, permanently excluded); rows ≥ 0x00ca70b0 beyond slice. Rows stopped: NONE.
- Next frontier row (verified in exe this lane, NOT implemented): 0x00ca70b0 fAVDTagSkillBonus, object 0x00f5f154, bits 0x41200000 (10.0), thunk 0x00d8be20.

## Implementation

- Extended crates/fo3_ui/src/setting_collection.rs in the established style: TWELFTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 275→300 / 11→12 blocks; lib.rs exports TWELFTH_BLOCK_SETTINGS. Unit tests in the established style: twelfth_block_settings_carry_measured_names_and_value_bits (f32 reads 100.0/1.0/2.0/0.0/−6.0/0.5/3.0/12.0/7.0/15.0) and register_inserts_each_twelfth_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 300 with twelfth-block lookup.
- No decompiler identifiers in new code/comments (whole-file grep over the new setting_collection.rs: ZERO hits).
- Pre-commit hardening (BATCH-NEXT16 rule): PC process check immediately before committing returned NO_CARGO_RUNNING — no batch build on w05; committed into a non-building tree.
- COMMIT (PC, local only, no push): **81238ee50cb93005709349b121558bf6726da867** on port/s2-w05, stacked on 5094afb. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 288 insertions, 5 deletions). Transferred-file SHA-256 verified on PC before commit (setting_collection.rs c3a783c2…, lib.rs 9b9251ee…).
- VM VERIFICATION of 81238ee (fresh git archive, zip SHA-256 bbc1a3fc4d79b5f6b9a4779cdd3689e674e3bac5e9003cee44c87f1f0a86f9b4 verified after transfer; flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir): FULL fo3_ui suite `cargo test -p fo3_ui` **PASS — 65 passed, 0 failed** (62 unit tests incl. the 2 new twelfth-block tests and the 300-count aggregate test, + 1 golden_formulas + 2 golden_real_data + 0 doc-tests; baseline at 5094afb was 63/0, +2 as expected). `cargo check -p fo3_ui` PASS — fo3_ui zero warnings; warning baseline = the same 2 pre-existing fo3_esm warnings as slices 1–11.
- Ledger rows flipped: NONE (per brief). Next frontier row: 0x00ca70b0 (fAVDTagSkillBonus).
- Rows stopped: NONE. All 25 candidate rows implemented.
- Lane DONE 2026-12-05 ~08:5x JST.
