# RA-217 独立再照合 — f3blk_004e0000_o2.cpp 行 004fc020 (m09::set_3d)、VV-213 の D5/D6 符号性修正
開始: 2026-12-08 16:48 JST / 完了: 同日
判定者: RA-217（実装者 VV-213・指摘者 RA-210 と独立。全記録を主張として扱い、正典＋バイナリで自己裏付け）

## 判定: PASS
VV-213 の符号性修正（process_level: Option<u32>→Option<i32>、level_x: i32→u32）は正典・バイナリの両方と一致。D5/D6 以外の符号性取り違えは関数内に残っていない。RA-210 合格項目（D1〜D4、末尾 0x1c 無条件 deref）は最終形に保存されている。

## 1. バイナリ同定
- 自分で md5sum: cca1519163124089e768cfe336c416a5 = 期待値と一致（work/p3/Fallout3.exe）。
- 正典: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp、関数 f3m_4fc020 はファイル行30156〜31578（1423行）。プリアンブル（Process/Ref 定義含む）も精読。

## 2. 符号性の自己裏付け（正典宣言型 ＋ バイナリ比較命令）
### D5 process_level = 符号付き（最終形 Option<i32> で一致）
- 警告段: 正典本文行31383 `GetProcess() && FUN_007650b0() <= 1`（キャストなし）。被呼出の宣言は行31355 `int FUN_007650b0();`、実体は f3blk_00760000_o2.cpp 行9655 `int O_7650b0::FUN_007650b0() { if (p) return p->v; return -1; }`、v は In_7650b0 の +0x28 の int → 符号付き、欠落時 -1。
- バイナリ警告段: 0x4fc118 call 0x7650b0 → 0x4fc11d `cmp $1,%eax` → 0x4fc120 `jg`（符号付き）。自分で objdump 確認。
- 後始末段: 正典行31528 `proc->level <= 1`、Process::level は行30939 `int level;`（オフセット +0x28）→ 符号付き。
- バイナリ後始末段: 0x4fc6bb `cmpl $1,0x28(%ecx)` → 0x4fc6bf `jg`（符号付き）。
### D6 level_x = 符号なし（最終形 u32 で一致）
- 正典行31485 `GetLevelX() <= 1 && GetProcess()`。GetLevelX は行31331 `unsigned int GetLevelX() { return process ? (unsigned int)process->level : 0; }` → 符号なし比較。
- バイナリ: 0x4fc535 で process ポインタ (+0x60) を ecx へ、null test 後 0x4fc53c `cmpl $1,0x28(%ecx)` → 0x4fc540 `ja`（符号なし）で RemoveExtra10 側へ。フィールド直接比較（getter の inline 展開）であり、比較順（level 判定→process 再 test→Clear808 vtable+0x808 呼出）も最終形の `level_x <= 1 && has_process` と一致。

## 3. 全数確認の再数え（自分で再実施）
- 範囲 0x4fc020〜0x4fc8ba の条件ジャンプ全104件を機械抽出: je 71 / jne 28 / jnp 1 / 順序比較は **4件のみ** — VV-213 の主張と一致。
  1. 0x4fc120 jg（符号付き）= D5 警告段 → i32 で一致
  2. 0x4fc540 ja（符号なし）= D6 → u32 で一致
  3. 0x4fc69b jle（符号付き）: 0x4fc695 `cmp %esi(=0),0x107b174`、DAT_0107b174 は正典行31110 `extern int` → 最終形 `global_count: i32` の `> 0` で既に一致（修正不要の主張も正しい）
  4. 0x4fc6bf jg（符号付き）= D5 後始末段 → i32 で一致
- その他の符号性依存命令も洗った: idiv/div/sar/setcc/cdq/cwde は 0件。shr 6件は全て flags ビット抽出（>>0xe/0x11/0x5/0x4/0x2、正典の `(flags>>N)&1`、u32 で一致）。jnp 1件は modifier の浮動小数 0.0 比較（NaN 順序なし）で整数符号性と無関係。残りは全て等値/null/test/cmpb（0x25/0x1c）で符号性非依存。
- 結論: D5/D6 以外に符号性の取り違えは残っていない。

## 4. diff 主張の自己確認
- 自分で `diff -r vv-204/crate vv-213/crate`: 差分は src/m09.rs のみ — (a) ドックコメント6行追記、(b) `process_level: Option<u32>→Option<i32>`、(c) `level_x: i32→u32`。加えて tests/t11.rs の新規追加のみ。本体ロジック無変更の主張は正しい。
- 保存の要素確認（最終形 m09.rs を直接読解）: D1 queue_detach/detach_child 分岐 ✓ / D2 fade_node と fade_flag17 の分離（cleaned = fade_node && fade_flag17、fade_assign_null は fade_node のみで発火）✓ / D3 radio 段 `!loading && !replacement && radio && radio_cell` ✓ / D4 存在条件（早期 0x25 return は has_3d+replacement+has_base、detach ガードは temporary+has_base、repl_assign_ref は has_base のみ、repl attach は has_3d+old_has_parent）✓ / 末尾 0x1c は `!replacement && base_type == 0x1c` で has_base ガードなし＝無条件 deref の保存 ✓（バイナリ 0x4fc88e〜891 にも null test なし、自分で確認）。

## 5. テスト再実行（実測、flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後 target 削除済）
- 修正形: **全122件合格**（t01〜t10 = 7+8+8+9+16+15+14+14+16+12 = 119 ＋ t11 = 3）。ログ ra-217/test_fixed_mine.log。VV-213 の主張と一致。
- 自前 mutant（ra-217 スクラッチコピーのみ、両 level 比較を `(level as u32) <= 1`、level_x 比較を `(level_x as i32) <= 1` に巻き戻し）: **t11 の3件のみ FAILED**（warn_stage_negative_process_level_is_signed / actor_cleanup_negative_process_level_is_signed / special_level_x_all_ones_is_unsigned）、既存119件は全合格 → 弁別性を自分でも確認。ログ ra-217/test_mutant_mine.log。mutant と target は削除済。
- 判定根拠は上記 2〜4 の要素トレースであり、テスト全緑は補助証拠にすぎない。

## 訂正事項
- なし。RA-210／VV-213 の根拠記述に誤りは見つからなかった（VV-213 のドックコメント「negative level counts as high」「all-ones counts as a large level」も正典・バイナリと整合）。

- 台帳フリップなし、PC 未接触、鍵素材未接触、/tmp 未使用。
