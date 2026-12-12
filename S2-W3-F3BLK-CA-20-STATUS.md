# S2-W3-F3BLK-CA-20 status — f3blk_00ca0000 frontier, twentieth slice (ledger-S026)

- Lane start: 2026-12-05 09:17 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, HEAD 8a9579fbf (CA-19) per brief — to be verified on PC before commit. Prior slices 1–19 implemented 475 rows.
- EVIDENCE BASIS: REAL-EXE VAs — binary arbitrates. VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief). Scripts/output in step2-scratch-f3blk-ca-20/exe_check20.py / exe_check20_out.txt.

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Candidates in VA order starting at 0x00cab400 from audit/chunks/ledger-S026.tsv, next 25 rows. Binary check this lane: all 25 initializers + frontier share ONE identical 28-instruction normalized signature (ensure call 0x00403080; Register via vtable+4 edx; atexit 0x00c00d1f) — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching the initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. Object VAs read from each initializer's push AND its atexit thunk, never stride-computed. No row stopped.

| VA | object | name | value bits | thunk | verdict |
|---|---|---|---|---|---|
| 0x00cab400 | 0x00f5fa68 | fCombatMusicUpdateTime | 0x3f800000 (1.0) | 0x00d8c910 | 関数がない未実装 |
| 0x00cab460 | 0x00f5fa74 | fCombatMusicStopTime | 0x40a00000 (5.0) | 0x00d8c920 | 関数がない未実装 |
| 0x00cab4c0 | 0x00f5fa80 | fCombatMusicNearCombatInnerRadius | 0x451c4000 (2500.0) | 0x00d8c930 | 関数がない未実装 |
| 0x00cab520 | 0x00f5fa8c | fCombatMusicNearCombatOuterRadius | 0x455ac000 (3500.0) | 0x00d8c940 | 関数がない未実装 |
| 0x00cab580 | 0x00f5fa98 | fCombatMusicPlayerTargetedThreatRatio | 0x40000000 (2.0) | 0x00d8c950 | 関数がない未実装 |
| 0x00cab5e0 | 0x00f5faa4 | fCombatMusicGroupThreatRatioTimer | 0x3f800000 (1.0) | 0x00d8c960 | 関数がない未実装 |
| 0x00cab640 | 0x00f5fab0 | fCombatMusicGroupThreatRatioMin | 0x3f000000 (0.5) | 0x00d8c970 | 関数がない未実装 |
| 0x00cab6a0 | 0x00f5fabc | fCombatMusicGroupThreatRatioMax | 0x40000000 (2.0) | 0x00d8c980 | 関数がない未実装 |
| 0x00cab700 | 0x00f5fac8 | fCombatMusicPlayerNearStrengthMult | 0x3f800000 (1.0) | 0x00d8c990 | 関数がない未実装 |
| 0x00cab760 | 0x00f5fad4 | fCombatMusicPlayerCombatStrengthCap | 0x4708b800 (35000.0) | 0x00d8c9a0 | 関数がない未実装 |
| 0x00cab7c0 | 0x00f5fae0 | fCombatClusterUpdateTime | 0x3f800000 (1.0) | 0x00d8c9b0 | 関数がない未実装 |
| 0x00cab820 | 0x00f5faec | fCombatYieldTime | 0x41200000 (10.0) | 0x00d8c9c0 | 関数がない未実装 |
| 0x00cab880 | 0x00f5faf8 | fCombatYieldRetryTime | 0x44160000 (600.0) | 0x00d8c9d0 | 関数がない未実装 |
| 0x00cab8e0 | 0x00f5fb04 | fCombatStrengthUpdateTime | 0x3f800000 (1.0) | 0x00d8c9e0 | 関数がない未実装 |
| 0x00cab940 | 0x00f5fb10 | fCombatThreatRatioUpdateTime | 0x40a00000 (5.0) | 0x00d8c9f0 | 関数がない未実装 |
| 0x00cab9a0 | 0x00f5fb1c | fCombatGroupCombatStrengthUpdateTime | 0x40000000 (2.0) | 0x00d8ca00 | 関数がない未実装 |
| 0x00caba00 | 0x00f5fb28 | fCombatConfidenceModifierMin | 0xbf000000 (-0.5) | 0x00d8ca10 | 関数がない未実装 |
| 0x00caba60 | 0x00f5fb34 | fCombatConfidenceModifierMax | 0x3f000000 (0.5) | 0x00d8ca20 | 関数がない未実装 |
| 0x00cabac0 | 0x00f5fb40 | fCombatLowTargetHitPercent | 0x3f000000 (0.5) | 0x00d8ca30 | 関数がない未実装 |
| 0x00cabb20 | 0x00f5fb4c | fCombatLowFleeingTargetHitPercent | 0x3e800000 (0.25) | 0x00d8ca40 | 関数がない未実装 |
| 0x00cabb80 | 0x00f5fb58 | fCombatLowMaxAttackDistance | 0x45000000 (2048.0) | 0x00d8ca50 | 関数がない未実装 |
| 0x00cabbe0 | 0x00f5fb64 | fAIPowerAttackCreatureChance | 0x42960000 (75.0) | 0x00d8ca60 | 関数がない未実装 |
| 0x00cabc40 | 0x00f5fb70 | fAIPowerAttackNPCChance | 0x41a00000 (20.0) | 0x00d8ca70 | 関数がない未実装 |
| 0x00cabca0 | 0x00f5fb7c | fAIPowerAttackRecoilBonus | 0x41200000 (10.0) | 0x00d8ca80 | 関数がない未実装 |
| 0x00cabd00 | 0x00f5fb88 | fAIPowerAttackKnockdownBonus | 0x41700000 (15.0) | 0x00d8ca90 | 関数がない未実装 |

Notes:
- f-vs-i: ALL 25 rows are f-prefixed f32. One negative value: fCombatConfidenceModifierMin -0.5 (bits 0xbf000000). No i32 rows.
- Canon spelling preserved verbatim from .rdata (all names read byte-exact from the exe this lane).
- Rows stopped: NONE.
- Next frontier row (verified in exe this lane, NOT implemented): 0x00cabd60 fAIPowerAttackFatigueBase, object 0x00f5fb94, bits 0x41700000 (15.0), thunk 0x00d8caa0.

## Implementation

- COMMIT (recorded immediately per Improvement #19): **6751532523ab459f31ca02b0b9084f773c974bd8** on port/s2-w05, stacked on 8a9579f. Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 291 insertions, 5 deletions). Implemented rows: the 25 listed above (0x00cab400–0x00cabd00 in VA order). Post-commit tree verified clean, HEAD = 6751532.
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: TWENTIETH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 475→500 / 19→20 blocks; lib.rs exports TWENTIETH_BLOCK_SETTINGS. Unit tests in the established style: twentieth_block_settings_carry_measured_names_and_value_bits (f32 reads 1.0/5.0/2500.0/3500.0/2.0/0.5/35000.0/10.0/600.0/-0.5/0.25/2048.0/75.0/20.0/15.0) and register_inserts_each_twentieth_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 500 with twentieth-block lookup.
- No decompiler identifiers in new code/comments (whole-file grep for FUN_/DAT_ over the new setting_collection.rs: ZERO hits).
- Transferred-file SHA-256 verified on PC before commit (setting_collection.rs e0050a79…, lib.rs b838ec9b… — both matched the VM-side hashes).
- Pre-commit PC process check: NO cargo.exe/rustc.exe processes running at all (tasklist: no matching tasks) — nothing against w05; HEAD still 8a9579f with only the 2 intended files modified immediately before committing.
- VM VERIFICATION (before transfer, per brief): tree = CA-19's verified archive tree with the 2 new files overlaid (hash-verified), flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite `cargo test -p fo3_ui` **PASS — 81 passed, 0 failed** (78 unit tests incl. the 2 new twentieth-block tests and the 500-count aggregate test, + 1 golden_formulas + 2 golden_real_data + 0 doc-tests; baseline at 8a9579f was 79/0, +2 as expected). `cargo check -p fo3_ui` PASS — fo3_ui zero warnings; warning baseline = the same 2 pre-existing fo3_esm warnings as slices 1–19.
- Ledger rows flipped: NONE (per brief). Next frontier row: 0x00cabd60 (fAIPowerAttackFatigueBase, object 0x00f5fb94, bits 0x41700000 f32 15.0, thunk 0x00d8caa0 — exe-verified this lane, NOT implemented).
- Rows stopped: NONE. All 25 candidate rows implemented.
- Lane DONE 2026-12-05 ~09:45 JST.
