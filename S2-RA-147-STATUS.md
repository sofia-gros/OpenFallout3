# S2-RA-147-STATUS — 独立再照合 RA-147（f3blk_006e0000_o2.cpp、VV-136 match 前半250行）

## 最終結果（2026-12-08 完了）

- 判定済み: **250 / 250 行**
- **PASS: 208 行**
- **MISMATCH: 42 行**
- 成果物: `~/workspace/openfallout3/ra-147/verdicts.tsv`（全250行: VA／判定／根拠）
- 判定データ: `~/workspace/openfallout3/ra-147/verdicts_data.json`
- テストログ: `~/workspace/openfallout3/ra-147/test-logs/*.log`（対象12クレート全て緑、計313件 passed / 0 failed。テストの緑は判定根拠にしていない）

## MISMATCH 42行（VA: 要点）

- 006e02f0: 第2ループの Lookup が found=FUN_004e8880(0,0,0) の計算結果を取るが下書き seam は index/found を渡さない
- 006e0960: Buffer 構築・FUN_006e0650 呼出・data=0 の副作用が欠落しタプル返しのみ（状態フィールド返し）
- 006e0b40: record=FUN_006e0960(actor) の生成呼出が無く record=1 定数で代用
- 006e0e30: 格納先エントリ/index が sink.store に渡らない（引数欠落）
- 006e0f50: q=FUN_006e0960(form) 生成呼出が queued 供給値に置換、anim 呼出へ q を渡さない
- 006e1360: kind は byte 内2ビットフィールドだが下書きは別 u8 フィールドへ格納（格納幅相違）
- 006e1590: ReadFileData 読込（入力消費）が無く size を引数供給
- 006e1970: 正典は this を返すが下書きは input 自身を返す
- 006e23e0: flag06 の再読込が無く入口 bool を使い回し
- 006e2840: float→double 昇格除算が f32 除算、結果の格納先 unk10 へ書かず戻り値化
- 006e28b0: step/h/daysPassed の double 演算が全て f32 演算
- 006e2a90: Input.value は float のに下書きは Option<i32> から f64 化（入力の型相違）
- 006e2b00: value*24.0 と floor が double のに下書きは f32
- 006e2c90: 書式定数 "%02d.%02d.%02d" と整形呼出が無く部品タプル返しのみ
- 006e32a0: owner->FUN_00501cc0() の2回評価が単一 bool に集約
- 006e33e0: 容量拡張 FUN_006e2f60 呼出が無く PendingAppend の push/pop で代用、型も u16 化
- 006e3520: 冒頭ロック FUN_00409a80 と Release が欠落、有効分岐の追加条件も相違
- 006e39c0: リスト走査と Clear の順序相違、clear/resize 1件欠落、大域代入・wasEnabled 復元欠落
- 006e40b0: mode2 で (float) 丸めを先行する正典に対し下書きは u32 から直接 f64 化
- 006e4430: 最終呼出条件から FUN_0061ac60(0x3e9,0) 項と定数 0x3e9 が欠落
- 006e4510: 末尾 return DAT_0108c988->FUN_007a9280(...) の呼出が無く供給フィールドで代用
- 006e46e0: node 検査/handle/loader の引数がプレースホルダ化（pos ゼロ化、定数1欠落）
- 006e4f40: 結果ポインタを大域へ代入する正典に対し下書きは bool 返しで同一性喪失
- 006e5130: 0x84 の SetCursorVisible 条件の畳み込み相違、0x47 で lParam ポインタ先でなく値自体を抽出
- 006e5520: error_box の署名に本文 a0/題名 a1 が無く seam へ渡らない
- 006e5ae0: 大域 DAT_00f72684 への実代入が log 記録のみで区間中の呼出が観測できない
- 006e5bd0: DAT_0116fd48 の消去（false 化）が欠落
- 006e6190: visible フラグの保存・復元ステップ欠落、カメラ解放イベント順序も相違
- 006e7200: InterlockedDecrement の実体への書き戻しが無く局所コピーの減算のみ
- 006e7db0: atol（前方一致）対 Rust parse（全体一致）、外装セル 2048.0 の double 加算が f32
- 006e80e0: rot を大域 DAT_0108ec68 でなく [0,0,0] 固定
- 006e9720: 大域 DAT_0107a304=0 代入欠落、worker1/worker2 初期化リスト構築が未表現
- 006e9ba0: 大域代入4件（DAT_011735f0=0.0f 等）が flow イベント列に欠落
- 006eab10: scene 分岐の scene->resource / scene->retained 代入欠落
- 006eb1a0: FUN_00438510 の other 引数へ 0 を渡し DAT_0107a0e4 引数欠落、rate 換算が double 除算でなく f32
- 006eb5e0: 補助シーン部の呼出順序が逆（call_b02b90 が SetCullMode(true) より前）
- 006ec680: 冒頭 reset ブロック（DAT_010904f8→FUN_0084c170/FUN_0061dd50(3)）欠落
- 006edbe0: a0f3/a0f5/a0f6 の2回目の再読込が無く単一 FrameIn スナップショットで代用
- 006ee300: 後半全体（メッセージループ＋終了列）が欠落し前半で Continue 返却
- 006ef5a0: aspect/outHeight 計算と *pHeight 書き戻し欠落、PixelData* 返却が bool 化
- 006f0600: コンストラクタの owned=0 代入に相当する要素が戻りタプルに無い
- 006f0930: count 取得呼出 buffer->FUN_006e08a0() が無く count を引数供給

## 検証方法メモ

- 正典テキスト（f3blk_006e0000_o2.cpp）とバイナリ（Fallout3.exe、md5 cca1519163124089e768cfe336c416a5 一致確認済）から独立に要素トレース。if 範囲は括弧対応を機械確認し根拠に明記。
- 定数は .rdata/.data を LE デコードして機械比較（例: DAT_00f4cc4c/50 = 640/480、DAT_00e27ed4 = 4）。
- 型・精度は正典の型宣言と併せて裏付け（例: DAT_01090ba4 は float 宣言、DAT_00db8c48 は double 宣言）。
- 台帳フリップ・コード修正は一切なし（再照合のみ）。
