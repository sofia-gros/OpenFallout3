# S2-VV-175-STATUS — 00438510 修正レーン（RA-184 差異3点）

開始: 2026-12-08 13:14 JST
バイナリ md5 自分で確認: cca1519163124089e768cfe336c416a5 ✓
正典: f3blk_00420000_o2.cpp 本体 行33936–34029 を自分で再読し裏付け。
バイナリ: objdump 0x438510–0x438ad6 を vv-175/scratch/objdump.txt に保存し自分で確認。

## 自分で裏付けた差異3点
1. unk00 最終値0: 正典 初期化子 unk00(0x00db8d18) の後 本体 memset(this,0,0xc4)。
   バイナリ 0x43853f vtable格納 → 0x4385b2 push 0xc4 → 0x4385be memset呼出。以後 +0 書込なし。
2. コピー先: 正典 `DAT_01067b2c = DAT_0106cc2c`（本体相対34行目）。
   バイナリ 0x43870a flds 0x106cc2c → 0x43871a fstps 0x1067b2c。
3. guard2順序: 正典では cd30<=1 判定が guard2 ブロック内。
   バイナリ cmp 0x4387c8 → tag復元 0x4387d9 (mov %ebp,0x298(%edi)) → jle 0x4387df。
   すなわち 条件評価→復元→分岐。

## 進捗
- [x] RA-184/VV-171 記録確認（主張として扱い上記で裏付け）
- [x] vv-175/crate 作成（vv-171 後継コピー、元ツリー無編集、パッケージ名 vv175_438510）
- [x] 差異3点の修正＋弁別テスト
- [x] 旧形ミュータントで弁別失敗確認
- [x] cargo test 実測、target 削除済み（vv-175/target と scratch/target-mutant）

## 修正内容（vv-175/crate/src/lib.rs、差異3点のみ。他の一致項目は不変更）
1. memset 実形化: 退避・復元を廃し `m = Manager::default()` で全体ゼロ化。
   unk00 の最終値は 0（正典 行33937–33940 相当／バイナリ 0x43853f→0x4385be）。
2. コピー先: Globals の誤フィールド d_2c2c を d_7b2c へ置換し `g.d_7b2c = g.s_cc2c;`
   （正典 `DAT_01067b2c = DAT_0106cc2c`／バイナリ 0x43870a→0x43871a）。位置は従来どおり
   2c28 格納の後・2c24 格納の前（順序不変更）。
3. guard2 順序: `let skip_small = g.cd30 <= 1;` を tag=0x12 の間に評価し
   （評価時点で `eval_cd30:tag=<現在tag>` をログ記録）、その後に tag 復元、
   評価済み条件で分岐（バイナリ cmp 0x4387c8→復元 0x4387d9→jle 0x4387df の順）。

## テスト期待値の是正について
- tests.rs の field_initial_values の unk00 期待値を VTABLE_TOKEN から 0 へ是正した。
  これは実装に合わせた書き換えではなく、正典側（初期化子の後に全面 memset が来て
  最終値は 0）・バイナリ実形に合わせた是正である。
- global_copies 系テストは copy_destination_is_7b2c_field と改名し、従来の全コピー
  検証に s_cc2c=42.5 → d_7b2c の検証を追加した。

## テスト実測（flock -w 1800、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR、実ログ確認）
- 修正形: 13件全合格（scratch/test_new.log）。内訳は従来11件＋新規弁別2件
  （unk00_final_value_is_zero、cd30_evaluated_before_guard2_restore）。
  差異2の弁別は copy_destination_is_7b2c_field が担う。
- 弁別性（scratch/mutant に旧形3点を同時復元）: 9合格・4失敗（scratch/test_mutant.log）。
  失敗は cd30_evaluated_before_guard2_restore（差異3）、copy_destination_is_7b2c_field
  （差異2）、unk00_final_value_is_zero と field_initial_values（差異1）で、
  差異3点それぞれに対応するテストが旧形で失敗することを確認した。

## 完了
台帳フリップなし。PC 未接触。再照合は別 RA レーンの担当。
