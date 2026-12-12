# S2-W3-F3BLK-CA-45 status — f3blk frontier, forty-fifth slice (ledger-S026)

- Lane start: 2026-12-05 13:35 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-44 commit 60fc8223f9cb6f21586870f3ba63ae0b3642d3e4 (expected HEAD).
- Scope: next 25 initializer rows in VA order starting at exe frontier chain VA 0x00cb9ed0 (true entry 0x00cb9eb0) fPersuasionMinDispostion, target crates/fo3_ui/src/setting_collection.rs (new block FORTY_FIFTH_BLOCK_SETTINGS), header counts 1,100→1,125, blocks 44→45, +2 tests. Ledger-S026 lines 1103–1127.
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5 VERIFIED this lane).
- EXPECTED test result (stated BEFORE running): full fo3_ui suite 131 passed / 0 failed (CA-44 baseline 129/0 + 2 new tests).
- Base VERIFIED: PC HEAD == 60fc8223f9cb6f21586870f3ba63ae0b3642d3e4, branch port/s2-w05, tree clean (via ssh-pc.sh at lane start).
- Generation base: step2-scratch-ca44/tree_new copied to step2-scratch-ca45/tree_new; its two target files' SHA-256 (setting_collection.rs 8e92e147…, lib.rs bef65a67…) match EXACTLY the hashes CA-44 recorded as committed for 60fc822 — byte-identical to w05 HEAD.
- NOTE: object VA and thunk VA are extracted from the disassembly AT each ledger VA (initializer push + thunk mov ecx), never from ledger prose labels or stride (ledger label errors were caught at lines 1056 and 1098 this way — the EXE governs).
- AGGREGATE VERIFICATION (before testing): first 1,100 entries EXACT prefix of the CA-44 array (static-decl scan 1052→1077, prefix exact, 1077 distinct); tail = the 25 new block-45 rows matching exe (name+bits) in exe VA order; added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits; file diff vs CA-44 = 4 changed lines (header counts, [fn(); 1100→1125], registered_count 1100→1125) + pure additions; lib.rs diff = FORTY_FIFTH_BLOCK_SETTINGS export only.
- VM VERIFICATION: flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir step2-scratch-ca45/target: FULL fo3_ui suite PASS — **131 passed, 0 failed** (128 unit incl. 2 new forty-fifth-block tests and 1125-count aggregate, +1 golden_formulas +2 golden_real_data +0 doc-tests; CA-44 baseline 129/0, +2 as expected — expectation stated BEFORE running).
- PC TRANSFER + COMMIT: PC process check immediately before transfer/commit found only a cargo `test -p fo3_esm` from another lane (PID 30364, not w05's fo3_ui work; w05 tree stayed clean apart from this slice). Both files scp'd with options inline+quoted; PC-side SHA-256 verified equal to VM-side (setting_collection.rs 772ae51906899e2eab5265f92c0d04814300d286cceac96c2cc17c8313dcc7b8, lib.rs 71477df0f6f0953999c603eddd610627510406abf62dc6d01df9f118b591a854). PC git diff = exactly this slice (2 files, 300 insertions, 5 deletions). COMMITTED locally on port/s2-w05: **382927e32ff9886e49e8fab94f97b3bfabd496f8**. No push.
- Rows committed (ledger-S026 lines 1103–1127): fPersuasionMinDispostion, fPersuasionMaxDisposition, fPersuasionBaseValueShape, fPersuasionBaseValueMinDispostion, fPersuasionBaseValueMaxDisposition, fPersuasionAccuracyMinDispostion, fPersuasionAccuracyMaxDisposition, fPersuasionAccuracyMinSelect, fPersuasionAccuracyMaxSelect, fPersuasionBaseValueMinSelect, fPersuasionBaseValueMaxSelect, fPersuasionMinSelect, fPersuasionMaxSelect, iPersuasionBribeScale, iPersuasionBribeRefuse, iPersuasionBribeCrime, iPersuasionDemandScale, iPersuasionDemandRefuse, fPersuasionMaxInput, fPersuasionMinInput, fPersuasionMinPercentCircle, fRepairMin, fRepairMax, fRepairScavengeMult, fRepairSkillBase.
- Next frontier row (for CA-46): chain VA 0x00cba830 (true entry 0x00cba810, = ledger line 1128 VA) fRepairSkillMax, object 0x00f61928, bits 0x41100000 (f32 9.0), thunk 0x00d8f1b0 — exe-verified this lane AND cross-checked against ledger line 1128 (VA matches), NOT implemented.
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [x] VM tests [x] PC transfer + commit — DONE.
- Ledger rows flipped: NONE (per brief).

## Pre-code candidate table (ledger-S026 lines 1103–1127, all verdicts read this lane) + per-row exe evidence (audit.py, this lane; object VA from BOTH initializer push AND thunk mov ecx — all thunk_ok=True; VA shown = chain convention = true entry + 0x20; ledger VA = true entry) + per-row tree grep in crates/fo3_ui/src of the CA-44 tree

| # | ledger line | VA (chain) | object | name (exe byte-exact) | value bits | thunk | ledger verdict | tree grep |
|---|---|---|---|---|---|---|---|---|
| 1 | 1103 | 0x00cb9ed0 | 0x00f617fc | fPersuasionMinDispostion | 0x40a00000 (f32 5.0) | 0x00d8f020 | 関数がない未実装 | absent |
| 2 | 1104 | 0x00cb9f30 | 0x00f61808 | fPersuasionMaxDisposition | 0x42480000 (f32 50.0) | 0x00d8f030 | 関数がない未実装 | absent |
| 3 | 1105 | 0x00cb9f90 | 0x00f61814 | fPersuasionBaseValueShape | 0x41680000 (f32 14.5) | 0x00d8f040 | 関数がない未実装 | absent |
| 4 | 1106 | 0x00cb9ff0 | 0x00f61820 | fPersuasionBaseValueMinDispostion | 0x3ecccccd (f32 0.4) | 0x00d8f050 | 関数がない未実装 | absent |
| 5 | 1107 | 0x00cba050 | 0x00f6182c | fPersuasionBaseValueMaxDisposition | 0x40a00000 (f32 5.0) | 0x00d8f060 | 関数がない未実装 | absent |
| 6 | 1108 | 0x00cba0b0 | 0x00f61838 | fPersuasionAccuracyMinDispostion | 0x3d4ccccd (f32 0.05) | 0x00d8f070 | 関数がない未実装 | absent |
| 7 | 1109 | 0x00cba110 | 0x00f61844 | fPersuasionAccuracyMaxDisposition | 0x3f800000 (f32 1.0) | 0x00d8f080 | 関数がない未実装 | absent |
| 8 | 1110 | 0x00cba170 | 0x00f61850 | fPersuasionAccuracyMinSelect | 0x00000000 (f32 0.0) | 0x00d8f090 | 関数がない未実装 | absent |
| 9 | 1111 | 0x00cba1d0 | 0x00f6185c | fPersuasionAccuracyMaxSelect | 0x42c80000 (f32 100.0) | 0x00d8f0a0 | 関数がない未実装 | absent |
| 10 | 1112 | 0x00cba230 | 0x00f61868 | fPersuasionBaseValueMinSelect | 0x00000000 (f32 0.0) | 0x00d8f0b0 | 関数がない未実装 | absent |
| 11 | 1113 | 0x00cba290 | 0x00f61874 | fPersuasionBaseValueMaxSelect | 0x42c80000 (f32 100.0) | 0x00d8f0c0 | 関数がない未実装 | absent |
| 12 | 1114 | 0x00cba2f0 | 0x00f61880 | fPersuasionMinSelect | 0x00000000 (f32 0.0) | 0x00d8f0d0 | 関数がない未実装 | absent |
| 13 | 1115 | 0x00cba350 | 0x00f6188c | fPersuasionMaxSelect | 0x42c80000 (f32 100.0) | 0x00d8f0e0 | 関数がない未実装 | absent |
| 14 | 1116 | 0x00cba3b0 | 0x00f61898 | iPersuasionBribeScale | 0x00000005 (i32 5) | 0x00d8f0f0 | 関数がない未実装 | absent |
| 15 | 1117 | 0x00cba410 | 0x00f618a4 | iPersuasionBribeRefuse | 0x0000003c (i32 60) | 0x00d8f100 | 関数がない未実装 | absent |
| 16 | 1118 | 0x00cba470 | 0x00f618b0 | iPersuasionBribeCrime | 0x0000005a (i32 90) | 0x00d8f110 | 関数がない未実装 | absent |
| 17 | 1119 | 0x00cba4d0 | 0x00f618bc | iPersuasionDemandScale | 0x00000005 (i32 5) | 0x00d8f120 | 関数がない未実装 | absent |
| 18 | 1120 | 0x00cba530 | 0x00f618c8 | iPersuasionDemandRefuse | 0x0000004b (i32 75) | 0x00d8f130 | 関数がない未実装 | absent |
| 19 | 1121 | 0x00cba590 | 0x00f618d4 | fPersuasionMaxInput | 0x42c80000 (f32 100.0) | 0x00d8f140 | 関数がない未実装 | absent |
| 20 | 1122 | 0x00cba5f0 | 0x00f618e0 | fPersuasionMinInput | 0x00000000 (f32 0.0) | 0x00d8f150 | 関数がない未実装 | absent |
| 21 | 1123 | 0x00cba650 | 0x00f618ec | fPersuasionMinPercentCircle | 0x41c80000 (f32 25.0) | 0x00d8f160 | 関数がない未実装 | absent |
| 22 | 1124 | 0x00cba6b0 | 0x00f618f8 | fRepairMin | 0x3f000000 (f32 0.5) | 0x00d8f170 | 関数がない未実装 | absent |
| 23 | 1125 | 0x00cba710 | 0x00f61904 | fRepairMax | 0x40000000 (f32 2.0) | 0x00d8f180 | 関数がない未実装 | absent |
| 24 | 1126 | 0x00cba770 | 0x00f61910 | fRepairScavengeMult | 0x3d4ccccd (f32 0.05) | 0x00d8f190 | 関数がない未実装 | absent |
| 25 | 1127 | 0x00cba7d0 | 0x00f6191c | fRepairSkillBase | 0x40800000 (f32 4.0) | 0x00d8f1a0 | 関数がない未実装 | settings.rs:75 default-value table entry only (UiSettings STATIC_FLOAT_DEFAULTS) — not a Setting initializer; initializer absent |

- Exe audit summary: all 25 initializers share ONE identical 28-instruction normalized signature; all objects vtable 0x00db3a94; buckets dword @0x00f4d614 = 401 re-read; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] (+4 = Register 0x00402ef0). No modernization-layer forwarding-thunk row, no string-pointer rows, no row stopped. Row 1 matches CA-44's recorded frontier exactly (fPersuasionMinDispostion, object 0x00f617fc, bits 0x40a00000, thunk 0x00d8f020). The exe's own misspelling "Dispostion" is kept byte-exact on rows 1, 4, 6.
- Type split COUNTED FROM THE EXE by this lane: 20 f32 rows + 5 i32 rows + 0 string rows (first name byte 0x66='f' → f32, 0x69='i' → i32; no 0x53-gate string rows).
- VA CONVENTION: ledger FUN VAs = TRUE entries; chain working VA = true entry + 0x20 — HOLDS on all 25 rows (exeVA == ledgerVA). Strides uniform: initializer 0x60, object 0xc, thunk 0x10; identity pinned by object VA from both push and mov ecx, never stride alone. No ledger prose label error found in this slice.
