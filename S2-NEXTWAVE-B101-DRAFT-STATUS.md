# S2-NEXTWAVE-B101-DRAFT STATUS (最終)
- 完了: 2026-12-06 JST / VM only (PC禁止、PC接続なし) / RA呼ばない・PASS自己認証しない
- 抽出: typefamily.tsv bundle=B101 直接抽出 = 121行 (全て ledger-G031.tsv, canon src/f3staging/f3blk_00a40000_o2.cpp, family HAND 117 / ACC-LOADRET 3 / NOOP-RET 1, GEN-CLEAR 0, verdict 全て「関数がない未実装」)。台帳トレース 121/121 件を scratch (rows.json / rows_full.json / traces.txt) に保存
- 内訳: 実装 113 / 部分着地 8 / 保留 0
- HELD 5件 (00a45ec0 純算術, 00a45ff0 getter, 00a4c6e0 恒等, 00a523f0 +0x20, 00a58170 空関数): 本体自明のため下書きに含めた (named-hold にしない)
- 部分着地 8件: 00a476e0 (fileVersion<5 変換部未モデル化), 00a47ca0 (local fixup 書換部モデル簡略), 00a48970 (要素内詳細はシーム), 00a49730 (分岐条件近似), 00a4bd40 (型別詳細はシーム), 00a5d9c0 (辺の双子張替詳細はモデル追加で表現), 00a5e720 (候補列挙の詳細はシーム), 00a5f4b0 (マージ/葉処理はシーム、再帰は深さ32で打切り追加あり)
- 配置: fo3_physics クレートに b101_model/b101_sweep/b101_pack/b101_reader/b101_reader2/b101_xml/b101_xml2/b101_xml3/b101_coll/b101_coll2/b101_coll3/b101_coll4 + b101_tests (全ファイル400行以下)。未モデル化 callee・アドレス定数は名前つきシーム (クロージャ引数/シーム値) として分離
- テスト実測: cargo check -p fo3_physics --tests = exit 0 (同一 flock 内で連続実行)。cargo test -p fo3_physics --lib b101_tests: "running 21 tests" を出力で確認し 21 passed / 0 failed (test4.log)。途中 1 件はテスト側リテラル誤り (XML エスケープ期待値) を修正して再実行で全通過
- flock 待ち時間実測: run2 = 71.37s, run3 = 174.74s, run4 = 48.06s (check 専用 run = 414.9s)。初回 run は計測なし (全体 504.03s)
- 警告: b101_* ファイルに起因する警告 0 件 (check ログ内の警告は全て既存ファイル由来)
- コミット: 8d1f7d0 (branch nextwave-b101-draft, vm-drafts/b101, push していない)。フォールバック不発動 (クローン直後の exec に実行リスク通知なし)
- CARGO_TARGET_DIR (scratch 内) は実行後削除済み

## 行別表
| 台帳行 | VA | 状態 |
|---|---|---|
| ledger-G031.tsv:152 | 00a450c0 | 実装 |
| ledger-G031.tsv:153 | 00a45470 | 実装 |
| ledger-G031.tsv:155 | 00a45930 | 実装 |
| ledger-G031.tsv:156 | 00a45950 | 実装 |
| ledger-G031.tsv:157 | 00a45c30 | 実装 |
| ledger-G031.tsv:159 | 00a45d00 | 実装 |
| ledger-G031.tsv:160 | 00a45d60 | 実装 |
| ledger-G031.tsv:162 | 00a45e90 | 実装 |
| ledger-G031.tsv:163 | 00a45ec0 | 実装 (HELD→下書き: 本体自明) |
| ledger-G031.tsv:164 | 00a45ef0 | 実装 |
| ledger-G031.tsv:165 | 00a45f20 | 実装 |
| ledger-G031.tsv:166 | 00a45f70 | 実装 |
| ledger-G031.tsv:167 | 00a45ff0 | 実装 (HELD→下書き: 本体自明) |
| ledger-G031.tsv:168 | 00a46000 | 実装 |
| ledger-G031.tsv:169 | 00a46010 | 実装 |
| ledger-G031.tsv:170 | 00a46060 | 実装 |
| ledger-G031.tsv:171 | 00a460a0 | 実装 |
| ledger-G031.tsv:172 | 00a460c0 | 実装 |
| ledger-G031.tsv:173 | 00a461a0 | 実装 |
| ledger-G031.tsv:174 | 00a461c0 | 実装 |
| ledger-G031.tsv:175 | 00a461e0 | 実装 |
| ledger-G031.tsv:176 | 00a46420 | 実装 |
| ledger-G031.tsv:177 | 00a46520 | 実装 |
| ledger-G031.tsv:178 | 00a46620 | 実装 |
| ledger-G031.tsv:179 | 00a46670 | 実装 |
| ledger-G031.tsv:180 | 00a466b0 | 実装 |
| ledger-G031.tsv:181 | 00a46850 | 実装 |
| ledger-G031.tsv:182 | 00a46950 | 実装 |
| ledger-G031.tsv:183 | 00a46b50 | 実装 |
| ledger-G031.tsv:185 | 00a46f50 | 実装 |
| ledger-G031.tsv:186 | 00a47170 | 実装 |
| ledger-G031.tsv:187 | 00a471c0 | 実装 |
| ledger-G031.tsv:190 | 00a47470 | 実装 |
| ledger-G031.tsv:191 | 00a476e0 | 部分着地 (巨大本体のため骨格+シーム) |
| ledger-G031.tsv:192 | 00a47c20 | 実装 |
| ledger-G031.tsv:193 | 00a47ca0 | 部分着地 (巨大本体のため骨格+シーム) |
| ledger-G031.tsv:195 | 00a47e60 | 実装 |
| ledger-G031.tsv:199 | 00a47f80 | 実装 |
| ledger-G031.tsv:200 | 00a47fc0 | 実装 |
| ledger-G031.tsv:201 | 00a48010 | 実装 |
| ledger-G031.tsv:204 | 00a48200 | 実装 |
| ledger-G031.tsv:205 | 00a48260 | 実装 |
| ledger-G031.tsv:209 | 00a483b0 | 実装 |
| ledger-G031.tsv:210 | 00a483d0 | 実装 |
| ledger-G031.tsv:212 | 00a484b0 | 実装 |
| ledger-G031.tsv:213 | 00a48530 | 実装 |
| ledger-G031.tsv:214 | 00a48550 | 実装 |
| ledger-G031.tsv:215 | 00a485f0 | 実装 |
| ledger-G031.tsv:216 | 00a486b0 | 実装 |
| ledger-G031.tsv:218 | 00a48780 | 実装 |
| ledger-G031.tsv:219 | 00a48890 | 実装 |
| ledger-G031.tsv:220 | 00a48970 | 部分着地 (巨大本体のため骨格+シーム) |
| ledger-G031.tsv:221 | 00a49480 | 実装 |
| ledger-G031.tsv:222 | 00a494d0 | 実装 |
| ledger-G031.tsv:226 | 00a49610 | 実装 |
| ledger-G031.tsv:227 | 00a49670 | 実装 |
| ledger-G031.tsv:228 | 00a49730 | 部分着地 (巨大本体のため骨格+シーム) |
| ledger-G031.tsv:230 | 00a498a0 | 実装 |
| ledger-G031.tsv:232 | 00a49920 | 実装 |
| ledger-G031.tsv:233 | 00a49950 | 実装 |
| ledger-G031.tsv:234 | 00a49aa0 | 実装 |
| ledger-G031.tsv:240 | 00a4a360 | 実装 |
| ledger-G031.tsv:244 | 00a4a9c0 | 実装 |
| ledger-G031.tsv:245 | 00a4aa20 | 実装 |
| ledger-G031.tsv:247 | 00a4ae40 | 実装 |
| ledger-G031.tsv:248 | 00a4aeb0 | 実装 |
| ledger-G031.tsv:249 | 00a4b160 | 実装 |
| ledger-G031.tsv:250 | 00a4b730 | 実装 |
| ledger-G031.tsv:251 | 00a4b7a0 | 実装 |
| ledger-G031.tsv:252 | 00a4b800 | 実装 |
| ledger-G031.tsv:253 | 00a4b860 | 実装 |
| ledger-G031.tsv:254 | 00a4b870 | 実装 |
| ledger-G031.tsv:255 | 00a4b880 | 実装 |
| ledger-G031.tsv:256 | 00a4b900 | 実装 |
| ledger-G031.tsv:258 | 00a4b980 | 実装 |
| ledger-G031.tsv:259 | 00a4ba40 | 実装 |
| ledger-G031.tsv:260 | 00a4bac0 | 実装 |
| ledger-G031.tsv:261 | 00a4bd40 | 部分着地 (巨大本体のため骨格+シーム) |
| ledger-G031.tsv:262 | 00a4c480 | 実装 |
| ledger-G031.tsv:263 | 00a4c650 | 実装 |
| ledger-G031.tsv:264 | 00a4c6e0 | 実装 (HELD→下書き: 本体自明) |
| ledger-G031.tsv:269 | 00a4d550 | 実装 |
| ledger-G031.tsv:270 | 00a4def0 | 実装 |
| ledger-G031.tsv:272 | 00a4e1b0 | 実装 |
| ledger-G031.tsv:273 | 00a4e1f0 | 実装 |
| ledger-G031.tsv:274 | 00a4e240 | 実装 |
| ledger-G031.tsv:275 | 00a4e360 | 実装 |
| ledger-G031.tsv:276 | 00a4e3c0 | 実装 |
| ledger-G031.tsv:289 | 00a50a80 | 実装 |
| ledger-G031.tsv:290 | 00a50bd0 | 実装 |
| ledger-G031.tsv:294 | 00a523f0 | 実装 (HELD→下書き: 本体自明) |
| ledger-G031.tsv:296 | 00a530e0 | 実装 |
| ledger-G031.tsv:301 | 00a546b0 | 実装 |
| ledger-G031.tsv:306 | 00a558b0 | 実装 |
| ledger-G031.tsv:313 | 00a56770 | 実装 |
| ledger-G031.tsv:314 | 00a56780 | 実装 |
| ledger-G031.tsv:315 | 00a567d0 | 実装 |
| ledger-G031.tsv:317 | 00a568d0 | 実装 |
| ledger-G031.tsv:318 | 00a56910 | 実装 |
| ledger-G031.tsv:319 | 00a56a00 | 実装 |
| ledger-G031.tsv:320 | 00a56a40 | 実装 |
| ledger-G031.tsv:321 | 00a56a80 | 実装 |
| ledger-G031.tsv:322 | 00a56ba0 | 実装 |
| ledger-G031.tsv:326 | 00a56fa0 | 実装 |
| ledger-G031.tsv:330 | 00a58130 | 実装 |
| ledger-G031.tsv:331 | 00a58170 | 実装 (HELD→下書き: 本体自明) |
| ledger-G031.tsv:334 | 00a58840 | 実装 |
| ledger-G031.tsv:337 | 00a58b30 | 実装 |
| ledger-G031.tsv:346 | 00a59d00 | 実装 |
| ledger-G031.tsv:348 | 00a5a1f0 | 実装 |
| ledger-G031.tsv:354 | 00a5d5d0 | 実装 |
| ledger-G031.tsv:355 | 00a5d780 | 実装 |
| ledger-G031.tsv:356 | 00a5d870 | 実装 |
| ledger-G031.tsv:358 | 00a5d9c0 | 部分着地 (巨大本体のため骨格+シーム) |
| ledger-G031.tsv:359 | 00a5de20 | 実装 |
| ledger-G031.tsv:360 | 00a5dfc0 | 実装 |
| ledger-G031.tsv:361 | 00a5e110 | 実装 |
| ledger-G031.tsv:362 | 00a5e290 | 実装 |
| ledger-G031.tsv:363 | 00a5e610 | 実装 |
| ledger-G031.tsv:364 | 00a5e720 | 部分着地 (巨大本体のため骨格+シーム) |
| ledger-G031.tsv:366 | 00a5f4b0 | 部分着地 (巨大本体のため骨格+シーム) |
