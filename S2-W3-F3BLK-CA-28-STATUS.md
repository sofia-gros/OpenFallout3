# S2-W3-F3BLK-CA-28 status — f3blk_00ca0000 frontier, twenty-eighth slice (ledger-S026)

- Lane start: 2026-12-05 10:46 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-27 commit 8a3acd97352f06e6a3acd27f8b6cca21b321b18e (verified: PC HEAD == 8a3acd9, tree clean — git status --porcelain empty). Prior slices 1-27 implemented 675 rows.
- Scope: next 25 initializer rows in VA order starting at exe-verified frontier 0x00caff00, target crates/fo3_ui/src/setting_collection.rs (new block TWENTY_EIGHTH_BLOCK_SETTINGS), header counts 675→700, blocks 27→28, +2 tests.
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief, re-verified this lane). Scripts/output: step2-scratch-ca28/audit.py / audit_out.txt / exe_rows.json.
- EXPECTED test result (stated BEFORE running): full fo3_ui suite 97 passed / 0 failed (CA-27 baseline 95/0 + 2 new tests).
- Stage: candidate enumeration + exe audit in progress (pre-code).

## Pre-code candidate table (ledger-S026 lines 678–702, all verdicts read this lane)

| # | VA | ledger verdict | tree grep (setting_collection.rs @ 8a3acd9) |
|---|---|---|---|
| 1 | 0x00caff00 | 関数がない未実装 | absent |
| 2 | 0x00caff60 | 関数がない未実装 | absent |
| 3 | 0x00caffc0 | 関数がない未実装 | absent |
| 4 | 0x00cb0020 | 関数がない未実装 | absent |
| 5 | 0x00cb0080 | 関数がない未実装 | absent |
| 6 | 0x00cb00e0 | 関数がない未実装 | absent |
| 7 | 0x00cb0140 | 関数がない未実装 | absent |
| 8 | 0x00cb01a0 | 関数がない未実装 | absent |
| 9 | 0x00cb0200 | 関数がない未実装 | absent |
| 10 | 0x00cb0260 | 関数がない未実装 | absent |
| 11 | 0x00cb02c0 | 関数がない未実装 | absent |
| 12 | 0x00cb0320 | 関数がない未実装 | absent |
| 13 | 0x00cb0380 | 関数がない未実装 | absent |
| 14 | 0x00cb03e0 | 関数がない未実装 | absent |
| 15 | 0x00cb0440 | 関数がない未実装 | absent |
| 16 | 0x00cb04a0 | 関数がない未実装 | absent |
| 17 | 0x00cb0500 | 関数がない未実装 | absent |
| 18 | 0x00cb0560 | 関数がない未実装 | absent |
| 19 | 0x00cb05c0 | 関数がない未実装 | absent |
| 20 | 0x00cb0620 | 関数がない未実装 | absent |
| 21 | 0x00cb0680 | 関数がない未実装 | absent |
| 22 | 0x00cb06e0 | 関数がない未実装 | absent |
| 23 | 0x00cb0740 | 関数がない未実装 | absent |
| 24 | 0x00cb07a0 | 関数がない未実装 | absent |
| 25 | 0x00cb0800 | 関数がない未実装 | absent |

- Next frontier candidate (ledger line 703, NOT in slice): 0x00cb0860, 関数がない未実装.

## Per-row exe evidence (audit.py, this lane; object VA from BOTH initializer push AND thunk mov ecx — all thunk_ok=True)

| # | VA | object | name (exe byte-exact) | value bits | thunk | ledger verdict | tree grep |
|---|---|---|---|---|---|---|---|
| 1 | 0x00caff00 | 0x00f603c8 | fGunSpreadCondMult | 0xbf800000 (f32 -1) | 0x00d8d590 | 関数がない未実装 | absent |
| 2 | 0x00caff60 | 0x00f603d4 | fGunSpreadSkillBase | 0x3f800000 (f32 1) | 0x00d8d5a0 | 関数がない未実装 | absent |
| 3 | 0x00caffc0 | 0x00f603e0 | fGunSpreadSkillMult | 0xbc23d70a (f32 -0.01) | 0x00d8d5b0 | 関数がない未実装 | absent |
| 4 | 0x00cb0020 | 0x00f603ec | fGunSpreadArmBase | 0x3f800000 (f32 1) | 0x00d8d5c0 | 関数がない未実装 | absent |
| 5 | 0x00cb0080 | 0x00f603f8 | fGunSpreadArmMult | 0xbf800000 (f32 -1) | 0x00d8d5d0 | 関数がない未実装 | absent |
| 6 | 0x00cb00e0 | 0x00f60404 | fGunSpreadNPCArmBase | 0x3f000000 (f32 0.5) | 0x00d8d5e0 | 関数がない未実装 | absent |
| 7 | 0x00cb0140 | 0x00f60410 | fGunSpreadNPCArmMult | 0x3f800000 (f32 1) | 0x00d8d5f0 | 関数がない未実装 | absent |
| 8 | 0x00cb01a0 | 0x00f6041c | fGunSpreadHeadBase | 0x3f800000 (f32 1) | 0x00d8d600 | 関数がない未実装 | absent |
| 9 | 0x00cb0200 | 0x00f60428 | fGunSpreadHeadMult | 0xbf800000 (f32 -1) | 0x00d8d610 | 関数がない未実装 | absent |
| 10 | 0x00cb0260 | 0x00f60434 | fGunSpreadDriftBase | 0x00000000 (f32 0) | 0x00d8d620 | 関数がない未実装 | absent |
| 11 | 0x00cb02c0 | 0x00f60440 | fGunSpreadDriftMult | 0x3dcccccd (f32 0.1) | 0x00d8d630 | 関数がない未実装 | absent |
| 12 | 0x00cb0320 | 0x00f6044c | fGunSpreadIronSightsBase | 0x3f800000 (f32 1) | 0x00d8d640 | 関数がない未実装 | absent |
| 13 | 0x00cb0380 | 0x00f60458 | fGunSpreadIronSightsMult | 0xbf266666 (f32 -0.65) | 0x00d8d650 | 関数がない未実装 | absent |
| 14 | 0x00cb03e0 | 0x00f60464 | fGunSpreadCrouchBase | 0x3f800000 (f32 1) | 0x00d8d660 | 関数がない未実装 | absent |
| 15 | 0x00cb0440 | 0x00f60470 | fGunSpreadCrouchMult | 0xbecccccd (f32 -0.4) | 0x00d8d670 | 関数がない未実装 | absent |
| 16 | 0x00cb04a0 | 0x00f6047c | fGunSpreadWalkBase | 0x3f800000 (f32 1) | 0x00d8d680 | 関数がない未実装 | absent |
| 17 | 0x00cb0500 | 0x00f60488 | fGunSpreadWalkMult | 0x00000000 (f32 0) | 0x00d8d690 | 関数がない未実装 | absent |
| 18 | 0x00cb0560 | 0x00f60494 | fGunSpreadRunBase | 0x3f800000 (f32 1) | 0x00d8d6a0 | 関数がない未実装 | absent |
| 19 | 0x00cb05c0 | 0x00f604a0 | fGunSpreadRunMult | 0x3f800000 (f32 1) | 0x00d8d6b0 | 関数がない未実装 | absent |
| 20 | 0x00cb0620 | 0x00f604ac | fGunShellRotateSpeed | 0x43960000 (f32 300) | 0x00d8d6c0 | 関数がない未実装 | absent |
| 21 | 0x00cb0680 | 0x00f604b8 | fGunShellEjectSpeed | 0x42c80000 (f32 100) | 0x00d8d6d0 | 関数がない未実装 | absent |
| 22 | 0x00cb06e0 | 0x00f604c4 | fGunShellLifetime | 0x40a00000 (f32 5) | 0x00d8d6e0 | 関数がない未実装 | absent |
| 23 | 0x00cb0740 | 0x00f604d0 | fGunShellDirectionRandomize | 0x3dcccccd (f32 0.1) | 0x00d8d6f0 | 関数がない未実装 | absent |
| 24 | 0x00cb07a0 | 0x00f604dc | fGunShellRotateRandomize | 0x3dcccccd (f32 0.1) | 0x00d8d700 | 関数がない未実装 | absent |
| 25 | 0x00cb0800 | 0x00f604e8 | fGunShellCameraDistance | 0x44000000 (f32 512) | 0x00d8d710 | 関数がない未実装 | absent |

- Exe audit summary: all 25 initializers + frontier share ONE identical 28-instruction normalized signature — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. Object VAs read from each initializer's push AND its thunk, never stride-computed. No modernization-layer forwarding thunk in this span. No row stopped. Type per row from exe: ALL 25 rows f32 (every name starts 'f', first byte 0x66; no i32 rows in this slice). 0x53-gate: all names start 'f' (0x66) — gate branch never taken for all 25 rows. Header row verified against real exe: 0x00caff00 fGunSpreadCondMult, object 0x00f603c8, bits 0xbf800000 (f32 -1.0), thunk 0x00d8d590 — EXACT match to brief.
- Next frontier row (verified in exe, NOT implemented): 0x00cb0860 fGunDecalCameraDistance, object 0x00f604f4, bits 0x45000000 (f32 2048.0), thunk 0x00d8d720.
- Landed tree: PC git archive of 8a3acd9, tar SHA-256 0f992aeb17083e9a9d3fedd8a6d922751a43fd9513c6b89f29c83958b744b5b8 (== RA-CA-27's recorded hash for 8a3acd9; == PC certutil hash), 10,455,040 B; extraction via tarfile next/extractfile with length checks; raw setting_collection.rs 5642d5d4… / lib.rs 211eea66… = CA-27 recorded post-commit hashes. Every candidate name grepped in landed setting_collection.rs: ALL ABSENT. All ledger verdicts 関数がない未実装.
- Stage: generation done (diff shape identical to CA-27: 299 insertions / 4 deletions in setting_collection.rs normalized + lib.rs export line; added lines contain no decompiler identifiers and no canon addresses — only 0x0000_0000 value-bit patterns). VM test next — expectation stated above: 97 passed / 0 failed.

- VM VERIFICATION (before transfer): flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite PASS — **97 passed, 0 failed** (94 unit incl. 2 new twenty-eighth-block tests and 700-count aggregate, +1 golden_formulas +2 golden_real_data +0 doc-tests; baseline CA-27 was 95/0, +2 as expected — expectation stated above BEFORE running).
- Stage: transfer to PC + commit done.

## Implementation

- COMMIT (recorded immediately per Improvement #19): **2696c7b940561deee831155536fe7b7413c43788** on port/s2-w05, stacked on 8a3acd9 (CA-27). Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 300 insertions, 5 deletions — identical shape to CA-27). Post-commit tree verified clean, HEAD = 2696c7b.
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: TWENTY_EIGHTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 675→700 / 27→28 blocks; lib.rs exports TWENTY_EIGHTH_BLOCK_SETTINGS. New-block code/comments carry NO decompiler identifiers and NO canon addresses (added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2: ZERO hits; only hex literals are value-bit patterns). Unit tests in established style: twenty_eighth_block_settings_carry_measured_names_and_value_bits (25 f32 reads incl. -1.0/1.0/-0.01/0.5/0.0/0.1/-0.65/-0.4/300.0/100.0/5.0/512.0) and register_inserts_each_twenty_eighth_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 700 with twenty-eighth-block lookup.
- Implemented rows (25, VA order 0x00caff00–0x00cb0800): fGunSpreadCondMult, fGunSpreadSkillBase, fGunSpreadSkillMult, fGunSpreadArmBase, fGunSpreadArmMult, fGunSpreadNPCArmBase, fGunSpreadNPCArmMult, fGunSpreadHeadBase, fGunSpreadHeadMult, fGunSpreadDriftBase, fGunSpreadDriftMult, fGunSpreadIronSightsBase, fGunSpreadIronSightsMult, fGunSpreadCrouchBase, fGunSpreadCrouchMult, fGunSpreadWalkBase, fGunSpreadWalkMult, fGunSpreadRunBase, fGunSpreadRunMult, fGunShellRotateSpeed, fGunShellEjectSpeed, fGunShellLifetime, fGunShellDirectionRandomize, fGunShellRotateRandomize, fGunShellCameraDistance.
- Transferred-file SHA-256 verified on PC before commit (raw CRLF bytes: setting_collection.rs 31e386b2…, lib.rs 669a555e… — both matched VM-side hashes, re-verified in-place in the worktree after copy).
- Pre-commit PC process check (Window 19): NO cargo.exe/rustc.exe processes running on the PC at all — no conflict.
- Ledger rows flipped: NONE (per brief). Rows stopped: NONE. All 25 candidate rows implemented.
- Next frontier row: 0x00cb0860 (fGunDecalCameraDistance, object 0x00f604f4, bits 0x45000000 f32 2048.0, thunk 0x00d8d720 — exe-verified this lane, NOT implemented).
- Lane DONE 2026-12-05 ~10:58 JST.
