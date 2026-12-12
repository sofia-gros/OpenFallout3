# S2-W3-F3BLK-CA-13 status — f3blk_00ca0000 frontier, thirteenth slice (ledger-S026)

- Lane start: 2026-12-05 08:3x JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, HEAD verified 81238ee50cb93005709349b121558bf6726da867 (CA-12's commit) before coding, tree clean. HEAD had NOT advanced past 81238ee — proceeded.
- Prior slices: CA-12 + RA-CA-11 read. Slices 1–12 implemented 300 rows (0x00ca0030–0x00ca7050). Canon machinery reused UNCHANGED: 12-byte Setting (vtable 0x00db3a94, value-bits union, name pointer), ensure singleton (401 buckets), Register via vtable +4, pointer-identity keying, verbatim duplicate log, atexit destructor thunks.
- Object VAs read from each initializer's push AND its atexit thunk, never stride (CA-11 interruption rule). **Second stride interruption found in THIS slice**: rows 0–6 objects run 0x00f5f154 + 12·k (→0x00f5f19c), but row 7 (0x00ca7500) pushes **0x00f5f288** (delta 0xec, not 0xc — the stride-assumed 0x00f5f1a8 is NOT this row's object); rows 7–24 resume 12-byte stride from 0x00f5f288 (→0x00f5f354), frontier row continues at 0x00f5f360. All verified individually from pushes/thunks.
- EVIDENCE BASIS: REAL-EXE VAs — binary arbitrates. VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches CA-12 record). Scripts/output in step2-scratch-f3blk-ca-13/exe_check13.py / exe_check13_out.txt.

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Candidates in VA order starting at 0x00ca70b0 from audit/chunks/ledger-S026.tsv, SKIPPING 0x00ca74f0 (現代化層 — permanently excluded), taking the next 25 open rows (26 ledger VA slots). Binary check this lane: all 25 initializers + frontier share ONE identical 28-instruction normalized signature (ensure call 0x00403080; Register via vtable+4 edx; atexit 0x00c00d1f) — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching the initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. Skipped row 0x00ca74f0 re-read in exe this lane: `mov ecx,0x01073230; jmp 0x008a8440` forwarding thunk (現代化層), NOT a Setting initializer — untouched. No row stopped.

| VA | object | name | value bits | thunk | verdict |
|---|---|---|---|---|---|
| 0x00ca70b0 | 0x00f5f154 | fAVDTagSkillBonus | 0x41200000 (10.0) | 0x00d8be20 | 関数がない未実装 |
| 0x00ca7110 | 0x00f5f160 | fAVDPoisonResistEnduranceMult | 0x40a00000 (5.0) | 0x00d8be30 | 関数がない未実装 |
| 0x00ca7170 | 0x00f5f16c | fAVDPoisonResistEnduranceOffset | 0xbf800000 (−1.0) | 0x00d8be40 | 関数がない未実装 |
| 0x00ca71d0 | 0x00f5f178 | fAVDRadResistEnduranceMult | 0x40000000 (2.0) | 0x00d8be50 | 関数がない未実装 |
| 0x00ca7230 | 0x00f5f184 | fAVDRadResistEnduranceOffset | 0xbf800000 (−1.0) | 0x00d8be60 | 関数がない未実装 |
| 0x00ca7290 | 0x00f5f190 | fAVDUnarmedDamageMult | 0x3e19999a (0.15) | 0x00d8be70 | 関数がない未実装 |
| 0x00ca72f0 | 0x00f5f19c | fAVDUnarmedDamageBase | 0x40000000 (2.0) | 0x00d8be80 | 関数がない未実装 |
| **0x00ca74f0** | — | — (forwarding thunk `mov ecx,0x01073230; jmp 0x008a8440`) | — | — | **現代化層 — SKIPPED, permanently excluded, untouched** |
| 0x00ca7500 | 0x00f5f288 | fAIMeleeWeaponMult | 0x40000000 (2.0) | 0x00d8be90 | 関数がない未実装 |
| 0x00ca7560 | 0x00f5f294 | fAIMeleeArmorMult | 0x3f800000 (1.0) | 0x00d8bea0 | 関数がない未実装 |
| 0x00ca75c0 | 0x00f5f2a0 | fAIMeleeHandMult | 0x3fa66666 (1.3) | 0x00d8beb0 | 関数がない未実装 |
| 0x00ca7620 | 0x00f5f2ac | fAIRangedWeaponMult | 0x40a00000 (5.0) | 0x00d8bec0 | 関数がない未実装 |
| 0x00ca7680 | 0x00f5f2b8 | fAIMagicSpellMult | 0x40400000 (3.0) | 0x00d8bed0 | 関数がない未実装 |
| 0x00ca76e0 | 0x00f5f2c4 | fAIRangMagicSpellMult | 0x40a00000 (5.0) | 0x00d8bee0 | 関数がない未実装 |
| 0x00ca7740 | 0x00f5f2d0 | fAIFleeHealthMult | 0x41a00000 (20.0) | 0x00d8bef0 | 関数がない未実装 |
| 0x00ca77a0 | 0x00f5f2dc | fAIFleeConfBase | 0x42200000 (40.0) | 0x00d8bf00 | 関数がない未実装 |
| 0x00ca7800 | 0x00f5f2e8 | fAIFleeConfMult | 0xbf000000 (−0.5) | 0x00d8bf10 | 関数がない未実装 |
| 0x00ca7860 | 0x00f5f2f4 | iAIFleeMaxHitCount | 0x00000003 (i32 3) | 0x00d8bf20 | 関数がない未実装 |
| 0x00ca78c0 | 0x00f5f300 | fAIFleeSuccessTimeout | 0x42f00000 (120.0) | 0x00d8bf30 | 関数がない未実装 |
| 0x00ca7920 | 0x00f5f30c | fAIDodgeFavorLeftRightMult | 0x40000000 (2.0) | 0x00d8bf40 | 関数がない未実装 |
| 0x00ca7980 | 0x00f5f318 | fAIDodgeDecisionBase | 0x41200000 (10.0) | 0x00d8bf50 | 関数がない未実装 |
| 0x00ca79e0 | 0x00f5f324 | fAIDodgeWalkChance | 0x42960000 (75.0) | 0x00d8bf60 | 関数がない未実装 |
| 0x00ca7a40 | 0x00f5f330 | fAIDodgeVerticalRangedAttackMult | 0x3dcccccd (0.1) | 0x00d8bf70 | 関数がない未実装 |
| 0x00ca7aa0 | 0x00f5f33c | fDetectionEventExpireTime | 0x41200000 (10.0) | 0x00d8bf80 | 関数がない未実装 |
| 0x00ca7b00 | 0x00f5f348 | fAIFaceTargetAnimationAngle | 0x420c0000 (35.0) | 0x00d8bf90 | 関数がない未実装 |
| 0x00ca7b60 | 0x00f5f354 | fPlayerTargetCombatDistance | 0x453b8000 (3000.0) | 0x00d8bfa0 | 関数がない未実装 |

Notes:
- f-vs-i: 24 f-prefixed rows + ONE i-prefixed row (iAIFleeMaxHitCount, i32 3). Negative floats: −1.0 ×2, −0.5 ×1.
- Canon spelling preserved verbatim from .rdata: "fAIRangMagicSpellMult" (canon writes "Rang", NOT "Range") — NOT normalized.
- Exclusions: 0x00ca74f0 (現代化層, permanently excluded, NOT counted in the 325 total); rows ≥ 0x00ca7bc0 beyond slice. Rows stopped: NONE.
- Next frontier row (verified in exe this lane, NOT implemented): 0x00ca7bc0 iCombatTargetPlayerSoftCap, object 0x00f5f360, bits 0x0000000f (i32 15), thunk 0x00d8bfb0.

## Implementation

- COMMIT (recorded immediately per Improvement #19): **3461ff13abe6d5aa6dafece05a27cb7d170f24a1** on port/s2-w05, stacked on 81238ee. Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 293 insertions, 5 deletions). Implemented rows: the 25 listed in the candidate table above (0x00ca70b0–0x00ca7b60 in VA order, skipping 0x00ca74f0 現代化層).
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: THIRTEENTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 300→325 / 12→13 blocks; lib.rs exports THIRTEENTH_BLOCK_SETTINGS. Unit tests in the established style: thirteenth_block_settings_carry_measured_names_and_value_bits (f32 reads 10.0/5.0/−1.0/2.0/0.15/1.0/1.3/3.0/20.0/40.0/−0.5/120.0/75.0/0.1/35.0/3000.0; i32 read iAIFleeMaxHitCount = 3) and register_inserts_each_thirteenth_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 325 with thirteenth-block lookup. The skipped row 0x00ca74f0 is NOT counted in the 325.
- No decompiler identifiers in new code/comments (whole-file grep over the new setting_collection.rs: ZERO hits).
- Transferred-file SHA-256 verified on PC before commit (setting_collection.rs 85414b22…, lib.rs 0200d82b…).
- Pre-commit hardening: PC process check found a running cargo (PID 22012, `cargo test -p fo3_esm`, worktree not identifiable from its command line) — WAITED until it finished (~2.5 min of polling), re-checked NO_CARGO_RUNNING immediately before committing, and confirmed w05 HEAD still 81238ee with only the 2 intended files modified.
- VM VERIFICATION (before commit, per brief): fresh git archive of 81238ee from PC (zip SHA-256 bbc1a3fc4d79b5f6b9a4779cdd3689e674e3bac5e9003cee44c87f1f0a86f9b4 — identical to CA-12's recorded archive hash), the 2 new files overlaid (hash-verified identical to the PC copies), flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite `cargo test -p fo3_ui` **PASS — 67 passed, 0 failed** (64 unit tests incl. the 2 new thirteenth-block tests and the 325-count aggregate test, + 1 golden_formulas + 2 golden_real_data + 0 doc-tests; baseline at 81238ee was 65/0, +2 as expected). `cargo check -p fo3_ui` PASS — fo3_ui zero warnings; warning baseline = the same 2 pre-existing fo3_esm warnings as slices 1–12.
- Ledger rows flipped: NONE (per brief). Next frontier row: 0x00ca7bc0 (iCombatTargetPlayerSoftCap, object 0x00f5f360, bits 0x0000000f i32 15, thunk 0x00d8bfb0 — exe-verified this lane, NOT implemented).
- Rows stopped: NONE. All 25 candidate rows implemented; 0x00ca74f0 skipped as 現代化層 per brief (verified in exe: forwarding thunk, not a Setting initializer).
- Lane DONE 2026-12-05 ~09:0x JST.
