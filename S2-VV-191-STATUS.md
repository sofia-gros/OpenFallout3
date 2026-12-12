# S2-VV-191 STATUS (f3blk_004e0000_o2.cpp mismatch Q2)

- 開始: 2026-12-08 16:05 JST
- 担当: VV-189 mismatch 293行を VA 昇順に並べた第2四半期 = 73行 (VA 004e7e00..004ebd80)。リスト: vv-191/my_rows.tsv / vv-191/my_vas.txt
- バイナリ md5 自認: cca1519163124089e768cfe336c416a5 (playercam-work/Fallout3.exe) ✓ 一致
- 進捗: 対象確定済。裏付け・修正中。
- バイナリ裏付けメモ:
  - 004e7e00: 逆アセンブル確認。和は fstps で f32 に格納されてから倍精度 sqrt 呼出 (0xbff9a0) へ渡る → ((f32和 as f64).sqrt()) as f32 が正典形。
  - 004e9520: VV-189 の「++ 3回」は誤り。バイナリ実体では別カウンタ 4 個 (0x10f3174 / 0x10f3258 / 0x10f3264 / 0x10f32ac) への +1 が関数内にインライン展開される。正典本文の ctor 連鎖 (bhkShape / bhkSphereRepShape / bhkConvexShape / 自身) とも一致。4カウンタで修正。
  - 大域文字列 (DAT は文字列へのポインタ、.rdata/.data を LE デコードで裏付け): DAT_00f5aca0→"Idle"、DAT_00f5ace8→"SpecialIdle"、DAT_00f5b024→"Unequip"。下書きの仮置き "Open"/"Close" は誤り。

## Stage: all 73 rows edited (2026-12-08)
- e0000d finished: load_sequences (004ea1a0) — read_count/get_version/read_entry/mgr_count seams; copy_ref_with_extras and set_scale tests updated.
- e0000e finished: reset_sequences (004eaeb0) and reset_sequences_v2 (004e9c50) converted to seam structs (SeqSeams/Seq2Seams). Canon bodies read in full for both: Get3D evaluated twice, GetControllers at each canon site, "Unequip" (DAT_00f5b024, binary-decoded) compared with _stricmp semantics inside the body; Idle/SpecialIdle likewise binary-decoded globals.
- unbucket finished: pick_filter_8bc0 (resolve/type_check/is_on seams); save_write count_a4e0/write_a5c0/count_ab00/write_ab90/read_acb0 — lookup seam called with the id at the canon position; IsRelevant/type-chain/kind-of as seams; read_acb0 evaluation order fixed (GetWorldObject call BEFORE SetFlag(false) clear), verified against canon text at f3blk line 16008.
- Cargo located: /home/hatch/workspace/rust/rustup/toolchains/1.95.0-x86_64-unknown-linux-gnu/bin/cargo (not on PATH).

## Stage: complete (2026-12-08)
- All 73 assigned rows fixed in the successor copy (vv-191/crate/). Holds: 0. "Draft was actually correct": 0.
- VV-189 claim correction: 004e9520 — claim said 3 counter increments; binary shows 4 distinct counters (0x10f3174, 0x10f3258, 0x10f3264, 0x10f32ac). Draft was still wrong; fixed with 4.
- 004e7e00 (distance): trace-form-only fix. Binary: sum stored to f32 before double sqrt; proven numerically identical to f32 sqrt (double-rounding argument + 40M-sample brute force), so no numeric discriminating test exists; the test asserts exact equality with the double-path value.
- Tests (fixed form), cargo test --offline -p fo3_gamebryo_core per tree, flock + CARGO_BUILD_JOBS=2 + dedicated target dirs (deleted after): e0000a 1048, e0000 1044, e0000b 1104, e0000c 1148, e0000d 1106, e0000e 1174, unbucket 1044 — total 7,668 passed, 0 failed.
- Mutants (scratch copies only, never in the deliverable tree; scratch deleted after):
  - Tree-level (original draft src + updated tests): updated test files fail to compile against the snapshot API in 6 trees (e0000: 12 errors, e0000a: 3, e0000b: 36, e0000c: 2, e0000d: 9, e0000e: 3); libraries themselves compile. Unbucket tree-level mutant is not meaningful (tests are in-file and revert with the source) — covered by behavioral mutants instead.
  - Behavioral (fixed code with one behavior reverted): read_acb0 flag-clear/world-call order swap -> tacb0 FAIL; pick_filter_8bc0 type-check result ignored -> t8bc0 FAIL; count_ab00 lookup hoisted before the id==0 gate -> tab00 FAIL; reset_sequences Get3D cached to a single call -> 5 t02 tests FAIL; sphere_shape_new 4th counter increment dropped -> e9520_sphere FAIL.
- Cargo used: /home/hatch/workspace/rust/rustup/toolchains/1.95.0-x86_64-unknown-linux-gnu/bin/cargo (not on PATH).
