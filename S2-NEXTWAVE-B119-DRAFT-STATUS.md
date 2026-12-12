# S2-NEXTWAVE-B119-DRAFT STATUS
- 開始 2026-12-06 16:46 JST / 完了 17:15 JST / VMのみ / PC接続なし（ゲーム中につきPC全面禁止を遵守）
- 抽出: typefamily.tsv bundle=B119 直接集合 = 336行 (全て ledger-S022, canon src/f3staging/f3blk_00ba0000_o2.cpp)
- family内訳: HAND 335 / ACC-LOADRET 1 / GEN-CLEAR行: なし
- HELD印: 3行 (00ba1490, 00ba14a0, 00bb45c0) — いずれも自明なgetterのため理由を明記して下書きに含めた（1490: node->unk70取得のみ、14a0: offset 0xc0 の u16 取得のみ、45c0: フィールド m の取得のみ）
- クローン作成直後の exec 結果に実行リスク通知が付いたため、条項どおりクローン (vm-drafts/b119, branch nextwave-b119-draft, identity設定済み) 内では編集・ビルド・gitを一切行わず、scratch内の独立クレートで完走した。コミットなし（フォールバック）。統合はコーディネーターのフィニッシャー管轄。配置対応表: step2-scratch-nextwave-b119/PLACEMENT.md（配置先 fo3_bsa）
- scratch: step2-scratch-nextwave-b119/ (rows.json / traces.txt / sizes.json / extract_rows.py / EXPECTATIONS.md / per_row.md / impl_list.json / crate/)
- テスト期待値はトレースからのみ先に算出 (EXPECTATIONS.md) してから実装

## 行別内訳 (336行)
- 実装: 170行 (impl_list.json / per_row.md に全件列挙)
- 内訳例: deflateビット処理 (ba0640 data_type判定, ba06d0/ba0750 flush, ba07d0 stored block, ba08d0 符号生成), 汎用 copy/fill/backward-copy/swap 群, Vec push-back/resize/insert パターン, Reader群 (ba92a0/ba92d0/ba9300/ba9380/ba9330/ba9460), 文字列 append/assign/concat, 数値 (lerp, normalize, dot+acos clamp, colour pack), ctor/dtor 群
- 未特定callee・定数は発明せず名前つきシーム（クロージャ引数）として分離
- 部分: 0行
- 保留 (named-hold): 166行 (per_row.md に行別理由)
- 大規模本体 (deflate圧縮本体 ba0230 4528字, bacd10 9688字 等): 未モデル化callee/内部状態が多くシームだけの合成は偽スタブになるため
- 署名のみで本体トレース無し: 実装根拠なしのため
- アロケータ/ロケール/文字列内部状態が本体中心のもの: 同上

## テスト実測
- 1回目: flock総所要1375秒 (他レーン競合で長時間待機), コンパイルエラー2件 (lifetime不足 checked_index / append_str_3700) — 実装側の誤りとして修正しSTATUSに開示
- 2回目: flock総所要77秒 (cargo check --tests + cargo test を単一取得内で連続実行, CARGO_BUILD_JOBS=2, プライベートCARGO_TARGET_DIRは実行後削除済み, cargo 1.99.1)
- 結果: cargo check 成功 (warning 1件: level_index の初期代入未読 — トレースの `index=0` 初期化を残したための無害warning), cargo test = 17件実行 / 17 passed / 0 failed (0件実行ではないことを出力で確認)
- 命名規則grep: 自分の.rs に対し FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_ パターン = 0件を確認
- 台帳TSVの書き換え・flip: なし / push: なし
