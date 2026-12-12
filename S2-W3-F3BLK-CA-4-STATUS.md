# S2-W3-F3BLK-CA-4 status — f3blk_00ca0000 frontier, fourth slice (ledger-S026)

- Lane start: 2026-12-05 07:15 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, tree CLEAN, HEAD b4992d7c707afe3a2df775b4d06988ee29d3dc3a — exactly brief's stated base (slice 3 final). Proceeding.
- Prior slices read: CA-1, CA-2, CA-3. Slices 1–3 implemented 75 rows (0x00ca0030–0x00ca1bf0); slices 1–2 flipped 合格, slice 3 in RA/CK chain. Canon machinery reused UNCHANGED: 12-byte Setting (vtable 0x00db3a94, value-bits union, name pointer), ensure singleton (401 buckets), Register via vtable +4, pointer-identity keying, verbatim duplicate log, atexit destructor thunks.
- EVIDENCE BASIS: REAL-EXE VAs — binary arbitrates. Reads from VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (capstone + .data/.rdata; script/output in step2-scratch-f3blk-ca-4/exe_check4.py / exe_check4_out.txt).

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Next 25 rows in address order starting at 0x00ca1c50, from audit/chunks/ledger-S026.tsv. ALL 25 verdicts are 未実装 (関数がない未実装); none 合格, none 現代化層 (only 現代化層 row 0x00ca74f0 far outside range). Binary check: all 25 initializers identical 28-instruction shape (ensure call 0x00403080; Register via vtable+4 edx; atexit 0x00c00d1f) — 25/25; all 25 thunks = mov ecx,<obj>; jmp 0x00403170 — 25/25; all 25 objects vtable 0x00db3a94 — 25/25. No row stopped.

| VA | object | name | value bits | verdict |
|---|---|---|---|---|
| 0x00ca1c50 | 0x00f5e688 | iChanceFleeDialog | 0x00000019 (i32 25) | 未実装 |
| 0x00ca1cb0 | 0x00f5e694 | fPickPocketActorSkillBase | 0x00000000 (0.0) | 未実装 |
| 0x00ca1d10 | 0x00f5e6a0 | fPickPocketActorSkillMult | 0x3f800000 (1.0) | 未実装 |
| 0x00ca1d70 | 0x00f5e6ac | fPickPocketTargetSkillBase | 0x00000000 (0.0) | 未実装 |
| 0x00ca1dd0 | 0x00f5e6b8 | fPickPocketTargetSkillMult | 0xbf800000 (-1.0) | 未実装 |
| 0x00ca1e30 | 0x00f5e6c4 | fPickPocketAmountBase | 0x00000000 (0.0) | 未実装 |
| 0x00ca1e90 | 0x00f5e6d0 | fPickPocketAmountMult | 0xc0400000 (-3.0) | 未実装 |
| 0x00ca1ef0 | 0x00f5e6dc | fAIEnergyLevelBase | 0x00000000 (0.0) | 未実装 |
| 0x00ca1f50 | 0x00f5e6e8 | fAIEngergyLevelMult | 0x3f800000 (1.0) | 未実装 |
| 0x00ca1fb0 | 0x00f5e6f4 | fAIMaxWanderTime | 0x42c80000 (100.0) | 未実装 |
| 0x00ca2010 | 0x00f5e700 | fAIIdleWaitTime | 0x3f800000 (1.0) | 未実装 |
| 0x00ca2070 | 0x00f5e70c | fPickPocketMinChance | 0x40a00000 (5.0) | 未実装 |
| 0x00ca20d0 | 0x00f5e718 | fPickPocketMaxChance | 0x42960000 (75.0) | 未実装 |
| 0x00ca2130 | 0x00f5e724 | fPickNumBase | 0x3f800000 (1.0) | 未実装 |
| 0x00ca2190 | 0x00f5e730 | fPickNumMult | 0x3dcccccd (0.1) | 未実装 |
| 0x00ca21f0 | 0x00f5e73c | fPickSpring1 | 0x40a00000 (5.0) | 未実装 |
| 0x00ca2250 | 0x00f5e748 | fPickSpring2 | 0x40800000 (4.0) | 未実装 |
| 0x00ca22b0 | 0x00f5e754 | fPickSpring3 | 0x40400000 (3.0) | 未実装 |
| 0x00ca2310 | 0x00f5e760 | fPickSpring4 | 0x40000000 (2.0) | 未実装 |
| 0x00ca2370 | 0x00f5e76c | fPickSpring5 | 0x3f800000 (1.0) | 未実装 |
| 0x00ca23d0 | 0x00f5e778 | fPickLevelBase | 0x00000000 (0.0) | 未実装 |
| 0x00ca2430 | 0x00f5e784 | fPickLevelMult | 0x00000000 (0.0) | 未実装 |
| 0x00ca2490 | 0x00f5e790 | fLockSkillMult | 0x3f800000 (1.0) | 未実装 |
| 0x00ca24f0 | 0x00f5e79c | fLockLevelBase | 0x00000000 (0.0) | 未実装 |
| 0x00ca2550 | 0x00f5e7a8 | fLockLevelMult | 0xbf800000 (-1.0) | 未実装 |

Notes:
- Exact exe spelling preserved: `fAIEngergyLevelMult` — exe .rdata spells "Engergy" (not "Energy"); copied byte-for-byte.
- f-vs-i: only 0x00ca1c50 is i-prefixed (i32 25); other 24 are f-prefixed with f32-sensible bits.
- Destructor cleanup gate (first byte 'S'): all names begin 'i'/'f', never taken.
- Exclusions: 0x00ca74f0 (現代化層, outside range); rows ≥ 0x00ca25b0 beyond slice. Rows stopped: NONE.

## Implementation

- Extended `crates/fo3_ui/src/setting_collection.rs` following slices 1–3 exactly: 25 new statics + `FOURTH_BLOCK_SETTINGS` array + 25 `initialize_setting_*` functions (address order, VAs in doc comments), reusing existing ensure/Register/Remove/exit-cleanup machinery — no collaborator changes. Header doc updated 75→100 settings (4 blocks). `crates/fo3_ui/src/lib.rs`: `FOURTH_BLOCK_SETTINGS` added to the `pub use setting_collection::{…}` list (only lib.rs change).
- Tests (established style): new `fourth_block_settings_carry_measured_names_and_value_bits` (per-object name/bits for all 25 + asserts: i32 25; f32 -3.0 / 100.0 / 75.0 / 0.1 / 5.0 / 1.0 / -1.0), new `register_inserts_each_fourth_block_setting_once_and_lookup_finds_it` (local collection, 25 → remove all → 0), and the global initializer test extended to all 100 initializers (count 100, cleanup → 0, lookup of FOURTH_BLOCK_SETTINGS[24] added).
- Staging: files SHA-256 verified on PC before copy-in (setting_collection.rs 6e3a0167…, lib.rs 15f93a03…). Committed blobs = VM originals' git blob hashes (setting_collection.rs 4b480fc1320458afc180ff13f2ccf31bc2bb27ed, lib.rs ebffb1838a49ca327739d0a74c042fc994906586). Commit-diff naming grep (FUN_/DAT_/Cls_/GlobalObjectO2): 0 matches. Worktree clean after commit.
- COMMIT: **113e7781e59804b844baa33f5259bce1fc198db2** on port/s2-w05 (stacked on b4992d7; local only, NO push).
- VM VERIFICATION of 113e778 (fresh git archive, tar SHA-256 f504c4ce07816fbbe66cf5e93c10737ee0daebdb59ef3d393643563c33db4005 verified after transfer; extracted files identical to VM originals modulo CRLF; flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1): `cargo check -p fo3_ui` **PASS** — fo3_ui zero warnings; warning baseline = the same 2 pre-existing fo3_esm warnings as slices 1–3. Scoped `cargo test -p fo3_ui setting_collection`: **13 passed, 0 failed** (33 filtered out; slice 3 had 11, +2 new tests).
- Rows implemented: **25** (0x00ca1c50–0x00ca2550, all 未実装 at candidate time). Rows stopped: none. Rows excluded: 0x00ca74f0 (現代化層, outside range), all rows ≥ 0x00ca25b0 (beyond slice). Ledger rows NOT flipped by this lane (coordinator verification queue).
- Lane DONE 2026-12-05 ~07:30 JST.
