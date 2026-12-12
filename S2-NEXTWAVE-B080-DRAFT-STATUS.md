# S2-NEXTWAVE-B080-DRAFT STATUS (完了)

- 対象: B080 = ledger-G032.tsv 53行 (typefamily.tsv bundle=B080 集合から直接抽出、原典ファイル単位の拡張なし)
- GEN-CLEAR 行: なし (全行 HAND / held 空)
- 抽出: step2-scratch-nextwave-b080/{extract_rows.py, rows.json, traces.txt}
- 配置: vm-drafts/b080 (branch nextwave-b080-draft) / crates/fo3_physics/src/b080_{core,render_cmd,display,drawers,constraints,curves,solver}.rs + lib.rs 登録
- コミット: aa5d83e (ローカルのみ、push なし)
- テスト: cargo check --tests 通過後、スコープ済み cargo test -p fo3_physics b080 = 25 passed / 0 failed (実出力確認済み)。触ったファイルの警告 0。target dir は削除済み。
- 検証 (RA/PASS判定) は後段フェーズ。本レーンは下書きのみ。

## 行別表 (ledger-G032.tsv 行番号)

実装 (中核計算を着地): 3, 4, 5, 24, 25, 26, 27, 31, 85, 88, 89, 98, 102, 107, 109, 111, 114, 115, 119, 120, 121, 122, 123, 124, 126, 132, 134, 147, 157, 158, 160, 161, 165, 180, 181, 182, 183, 194, 198, 206, 212, 214, 220, 224, 226

部分 (中核計算 + 名前つきシーム): 118 (チェーン描画: リスナ/変換シーム), 144 (チェーンソルバ: スキーマ生成シーム), 169 (スロット破棄: 仮想表再代入/解放シーム), 177 (点-パス設定: 曲線シーム), 178 (点-パス構築: 曲線+拘束生成シーム), 204 (質量行列: 合成段シーム), 209 (行列スイープ: 要素処理シーム), 222 (三角形テスト: 重心/述語シーム)

保留: なし
