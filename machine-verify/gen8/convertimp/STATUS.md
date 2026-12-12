# convertimp レーン STATUS（2026-12-10 完了）

担当: gen8 全数生成の convert 段失敗 1,774 行の分類と解消。
成果物レポート: ../CONVERT-IMPROVE-REPORT.md

## 結果（実測）
- 分類: 17 クラスに全件分類（本番 results.jsonl の理由文字列＋AST ダンプで裏取り）。
- ベースライン再現（PC）: 1,773/1,774 が理由まで一致。例外 00c7d3b0 は
  未パッチ単独実行でも通過する環境依存行。
- 薄規則 R1〜R13 を作業コピーに実装 → パッチ
  patches/adapter_convert_rules.patch（467 行）。
- パッチ後（PC 全数再計測）: **1,070/1,774（60.3%）が convert を通過**
  （パッチ純効果 1,069 行）。全行の convert 到達は 1,318 → 2,388 行（13.7%）。
- 回帰: 本番 ok 標本 150 行で変換タプル 150/150 完全一致。
- 残件 704 行の第一障害: delete 452 / brace init 135 / 依存型値初期化 37 /
  asm 26 / throw 21 / binop token 20 / while 条件宣言 4 / その他 9。
  いずれもアダプタ規則ではなく下流モデル（emit ノード・init-list 表現等）
  の追加が前提。

## 状態
- gen8 の live ツリーは未編集。PC のスケジュールタスク openfo3-convertimp
  は削除済み。PC 側成果物は A:\Project\openfo3-gen8\machine-verify\gen8\convertimp\。
- レーン作業は完了。残件はモデル側の判断待ち（レポートに内訳と要件を記載）。
