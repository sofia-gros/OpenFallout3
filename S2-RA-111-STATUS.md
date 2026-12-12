# S2-RA-111 状態 (2026-12-08 作業中)

- 対象: VV-103 新規実装60行 (正典 f3blk_00580000_o2.cpp) の独立再照合。判定者≠実装者。
- 正典要素トレース: 60行全行分を ra-111/canon/ へ抽出し自分の目で読了。
- 機械語裏付け: FUN_00c010d0 = _strrchr (units.json symbols で確認) → 0058c660 の rfind は正。
  00581aa0 比較関数は [2]=size 優先・[1]=distanceSquared 次位 (正典本文で確認)。実生産者 va_00581aa0_compare が clone 内 b118_formulas_c.rs に存在。
  除数: DAT_00dc2d10=__real@4024000000000000 (10.0), DAT_00dc2e00=10000.0, DAT_00db7de8=0.5 (units.json)。
  色成分 c/255.0 の double→float と f32 除算は c=0..255 全域で一致を数値検証済み (差なし)。
- テスト: 実行中 (下記に結果を追記)。
- 判定: verdicts.tsv 参照。MISMATCH 8行 / PASS 52行 / 保留 0 (暫定)。
- テスト自己実行: flock 取得を3回試行 (各 -w 1800)、全て他レーン (vv-100 の5件直列バッチ、ra-109 等) のロック占有でタイムアウトし cargo は未起動 (exit=1 は flock のタイムアウト)。自分の手でのテスト実行は未達。判定は要素トレースのみに基づく (テスト全緑は一致の証拠ではないため判定には使用していない)。VV-103 申告の 193+3 passed は実装者記録として未検証のまま扱う。
- 最終判定: PASS 52 / MISMATCH 8 / 保留 0。詳細は ra-111/verdicts.tsv。
- MISMATCH: 00581bf0 (qsort比較キーの誤記・生産者未結線), 0058ae00 (slot37呼出回数), 0058ff50 (フォールバック時 loader 引数が 2), 00591330 (texturePath の反復跨ぎ保持なし・texture初期値・末尾2呼出欠落・FUN_00470bc0 を 0 で代替・SetTexture の null 時欠落), 005923f0 (faceModel 前回値なし・形状名イベント誤表記・texRef 無し・プロパティ0/マテリアル分岐の未使用フィールド・追加パーツの終了条件と2呼出欠落), 0059a2d0 (notify の受け手), 0059ace0 (selective の残数カウント), 0059f650 (height の型 i32≠float)。
- 作業完了 (2026-12-08)。
