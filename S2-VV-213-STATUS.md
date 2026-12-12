# S2-VV-213-STATUS — 004fc020 D5/D6 符号性修正 (VV-213)

- 開始: 2026-12-08 16:39 JST
- 対象: f3blk_004e0000_o2.cpp 行30156〜31578 (1423行) / 後継クレート vv-213/crate (ベース = vv-204/crate の m09.rs::set_3d 最終形)
- バイナリ md5: 自分で確認済 cca1519163124089e768cfe336c416a5 (work/p3/Fallout3.exe) — 指示値と一致
- 正典切り出し: 自分の sed 30156,31578 = 1423行、vv-204/canon と完全一致 (diff 確認済)

## 仕様の自己検証 (RA-210 の主張を鵜呑みにせず再確認)
- D5 警告段: 正典本文1228行 `FUN_007650b0() <= 1`、7650b0 宣言は本文1200行 `int FUN_007650b0();` → 符号付き。バイナリ 0x4fc118 call 0x7650b0 → 0x4fc11d `cmp $0x1,%eax` → 0x4fc120 `jg` (符号付き) を自前 objdump で確認。
- D5 後始末段: 正典本文1373行 `proc->level <= 1`、Process::level は本文784行 `int level;` → 符号付き。バイナリ 0x4fc6bb `cmpl $0x1,0x28(%ecx)` → 0x4fc6bf `jg` を確認。
- D6 特殊段: 正典本文1330行 `GetLevelX() <= 1 && GetProcess()`、GetLevelX は本文1176行 `unsigned int GetLevelX()` → 符号なし。バイナリ 0x4fc53c `cmpl $0x1,0x28(%ecx)` → 0x4fc540 `ja` (符号なし) を確認。

## 同関数内の符号性依存比較の全数確認
- 関数範囲 0x4fc020〜0x4fc8ba の順序比較ジャンプは4件のみ (自前 disassembly vv-213/dis_set3d.txt):
  1. 0x4fc120 jg (符号付き) — D5 警告段
  2. 0x4fc540 ja (符号なし) — D6
  3. 0x4fc69b jle (符号付き) — グローバルカウンタ 0x107b174 と 0 の比較 (`> 0` で 726d90 呼出)。最終形は `global_count: i32` の `> 0` で符号付き一致済み → 修正不要
  4. 0x4fc6bf jg (符号付き) — D5 後始末段
- 残りの比較は全て等値 (je/jne)、null/フラグの test、型バイト cmpb (0x25/0x1c 等) で符号性に依存しない。浮動小数比較は modifier の 0.0 等値判定のみで符号性無関係。
- 結論: D5/D6 以外に符号性の取り違えは残っていない。

## 修正内容 (vv-213/crate/src/m09.rs)
- D5: `process_level: Option<u32>` → `Option<i32>` (m02.rs と同形)。警告段・アクター後始末段の両 `level <= 1` が符号付き比較になる。他は無変更。
- D6: `level_x: i32` → `level_x: u32`。特殊段の `s.level_x <= 1` が符号なし比較になる。他は無変更。
- 冒頭ドックコメントに符号性の根拠を追記。
- vv-204 最終形との diff は上記2型＋ドック注記のみ (実測 diff で確認)。関数本体ロジックは1行も変わっていないため、RA-210 裏付け合格項目 (D1〜D4、末尾 0x1c の無条件 deref 等) は構造的に保存されている。
- 追加テスト: tests/t11.rs を新設 (3件、下記)。

## テスト実測 (flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後 target 削除済)
- 修正形: 全 122 件合格 (既存 t01〜t10 = 7+8+8+9+16+15+14+14+16+12 = 119 件 + 新規 t11 = 3 件)。ログ vv-213/test_fixed.log。
- 新規 t11 の内訳: warn_stage_negative_process_level_is_signed (process_level=Some(-1) で警告+clear 群が発火、Some(2) では不発)、actor_cleanup_negative_process_level_is_signed (Some(-1) で proc_clear_high 発火)、special_level_x_all_ones_is_unsigned (level_x=u32::MAX + has_process で remove_extra10 を出し proc_clear808 を出さない、level_x=1 では proc_clear808)。
- mutant (符号性だけを旧形に戻した複製: 両 level 比較を `(level as u32) <= 1`、level_x 比較を `(level_x as i32) <= 1` に改変): t11 の3件が全て FAILED、既存119件は全合格のまま → 弁別性確認。ログ vv-213/test_mutant.log / test_mutant_full.log。mutant 複製と target は削除済。
- 備考: 初回実行は cargo が PATH 外で失敗 (env: 'cargo': No such file or directory)。rustup toolchain の実パス (/home/hatch/.rustup/toolchains/1.99.1-.../bin) を PATH に足して再実行し上記結果を得た。実行リスク停止はなし。

## 完了
- 2026-12-08 完了。再照合は別 RA レーンの担当。

- 台帳フリップなし、PC 未接触、鍵素材未接触。
