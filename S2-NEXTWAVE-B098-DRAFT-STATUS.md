# S2-NEXTWAVE-B098-DRAFT STATUS (最終)
- 完了: 2026-12-06 / VM only (PC接続なし、PCビルド/テストなし)
- 抽出根拠: typefamily.tsv の bundle=B098 集合から直接抽出 = 110行 (全て ledger-G028.tsv, canon src/f3staging/f3blk_00980000_o2.cpp)。GEN-CLEAR=0件。HELD=1件。
- フォールバック: クローン直後の実行結果に実行リスク通知が付いたため条項に従いクローン内作業 (編集/ビルド/git) を一切行わず、scratch 独立クレートで完走。コミットなし (統合はコーディネーターのフィニッシャー担当)。配置対応表: step2-scratch-nextwave-b098/PLACEMENT.md (配置先は fo3_physics 想定)
- 抽出物: step2-scratch-nextwave-b098/rows.json, rows_full.json, traces.txt (台帳トレース全件、合計91,864字)
- 内訳: 実装 54行 / 部分着地 (seam分離) 55行 / 保留 (named-hold) 1行
  - 保留: 009814b0 (ledger-G028.tsv:204, HELD印) — アロケータ生成系で先行方式どおり下書きせず記録のみ
  - 部分着地理由 (共通): ワールド/所有者状態・未モデル化 callee・グローバルテーブルに本体が依存し、値を発明せず入口+seam骨格のみ配置。個別には partial.rs の各関数と traces.txt 参照
  - 注記: 0099d6a0/0099e410 の行列適用は inv_inertia 対角 seam として分離 (vecmath::apply_impulse)。0099fea0 のテーブルは引数 seam。00990a90 は C 整数昇格に基づき int 引き算として写した。
- テスト実測: cargo check --tests 成功 (同一 flock 取得内で cargo test 連続実行、CARGO_BUILD_JOBS=2、プライベート CARGO_TARGET_DIR は実行後削除)。最終実行出力で "19 passed; 0 failed" を直接確認 (フィルタなし全件実行、途中 1件は期待値算術ミスを修正して再実行し全通過)
- 警告数: 0 (cargo check の warning カウント 0)
- 触ったファイル: step2-scratch-nextwave-b098/crate/{Cargo.toml, src/lib.rs, src/vecmath.rs, src/dispatch.rs, src/partial.rs, tests/tests.rs}, PLACEMENT.md, rows/traces 抽出物, 本 STATUS。クローン b098 は作成のみで内部未編集。

## 行別表
| VA | ledger | 状態 |
|---|---|---|
| 00981190 | ledger-G028.tsv:201 | 実装 |
| 009811d0 | ledger-G028.tsv:202 | 部分着地 (seam) |
| 00981430 | ledger-G028.tsv:203 | 実装 |
| 009814b0 | ledger-G028.tsv:204 | 保留 (named-hold) |
| 00981680 | ledger-G028.tsv:205 | 実装 |
| 00981750 | ledger-G028.tsv:209 | 実装 |
| 009817a0 | ledger-G028.tsv:210 | 部分着地 (seam) |
| 00981d00 | ledger-G028.tsv:213 | 部分着地 (seam) |
| 00981db0 | ledger-G028.tsv:214 | 部分着地 (seam) |
| 00982160 | ledger-G028.tsv:215 | 部分着地 (seam) |
| 00982c20 | ledger-G028.tsv:217 | 部分着地 (seam) |
| 00982c80 | ledger-G028.tsv:218 | 部分着地 (seam) |
| 009830d0 | ledger-G028.tsv:222 | 部分着地 (seam) |
| 009843e0 | ledger-G028.tsv:226 | 実装 |
| 009844e0 | ledger-G028.tsv:227 | 実装 |
| 009845e0 | ledger-G028.tsv:228 | 部分着地 (seam) |
| 00985e20 | ledger-G028.tsv:234 | 実装 |
| 00985ef0 | ledger-G028.tsv:235 | 部分着地 (seam) |
| 009866a0 | ledger-G028.tsv:238 | 部分着地 (seam) |
| 009869e0 | ledger-G028.tsv:239 | 部分着地 (seam) |
| 00986d30 | ledger-G028.tsv:245 | 実装 |
| 00986db0 | ledger-G028.tsv:246 | 部分着地 (seam) |
| 009874f0 | ledger-G028.tsv:247 | 部分着地 (seam) |
| 009877d0 | ledger-G028.tsv:248 | 部分着地 (seam) |
| 00987940 | ledger-G028.tsv:249 | 部分着地 (seam) |
| 00987b00 | ledger-G028.tsv:250 | 部分着地 (seam) |
| 00987bc0 | ledger-G028.tsv:251 | 実装 |
| 00988020 | ledger-G028.tsv:254 | 部分着地 (seam) |
| 009880d0 | ledger-G028.tsv:255 | 実装 |
| 00988230 | ledger-G028.tsv:256 | 実装 |
| 009882e0 | ledger-G028.tsv:257 | 実装 |
| 00988390 | ledger-G028.tsv:258 | 実装 |
| 00988580 | ledger-G028.tsv:259 | 実装 |
| 00988630 | ledger-G028.tsv:260 | 実装 |
| 009886e0 | ledger-G028.tsv:261 | 実装 |
| 00988790 | ledger-G028.tsv:262 | 実装 |
| 00988840 | ledger-G028.tsv:263 | 実装 |
| 009888f0 | ledger-G028.tsv:264 | 実装 |
| 009889a0 | ledger-G028.tsv:265 | 実装 |
| 00988a50 | ledger-G028.tsv:266 | 実装 |
| 00988b00 | ledger-G028.tsv:267 | 実装 |
| 00988c60 | ledger-G028.tsv:268 | 実装 |
| 00988d10 | ledger-G028.tsv:269 | 実装 |
| 00988dc0 | ledger-G028.tsv:270 | 部分着地 (seam) |
| 00988e70 | ledger-G028.tsv:271 | 部分着地 (seam) |
| 00988f20 | ledger-G028.tsv:272 | 部分着地 (seam) |
| 009890d0 | ledger-G028.tsv:273 | 部分着地 (seam) |
| 00989280 | ledger-G028.tsv:274 | 部分着地 (seam) |
| 00989340 | ledger-G028.tsv:275 | 部分着地 (seam) |
| 009893f0 | ledger-G028.tsv:276 | 部分着地 (seam) |
| 00989550 | ledger-G028.tsv:277 | 実装 |
| 00989600 | ledger-G028.tsv:278 | 部分着地 (seam) |
| 009896b0 | ledger-G028.tsv:279 | 実装 |
| 0098a4b0 | ledger-G028.tsv:300 | 部分着地 (seam) |
| 0098ab20 | ledger-G028.tsv:303 | 部分着地 (seam) |
| 0098c2b0 | ledger-G028.tsv:323 | 実装 |
| 0098c9b0 | ledger-G028.tsv:325 | 部分着地 (seam) |
| 0098caa0 | ledger-G028.tsv:326 | 実装 |
| 0098cf90 | ledger-G028.tsv:327 | 部分着地 (seam) |
| 0098d4e0 | ledger-G028.tsv:328 | 部分着地 (seam) |
| 0098d5c0 | ledger-G028.tsv:329 | 部分着地 (seam) |
| 0098d900 | ledger-G028.tsv:330 | 部分着地 (seam) |
| 0098d9e0 | ledger-G028.tsv:332 | 部分着地 (seam) |
| 0098fce0 | ledger-G028.tsv:333 | 部分着地 (seam) |
| 00990930 | ledger-G028.tsv:336 | 部分着地 (seam) |
| 00990a90 | ledger-G028.tsv:337 | 実装 |
| 00990c60 | ledger-G028.tsv:338 | 部分着地 (seam) |
| 00990de0 | ledger-G028.tsv:339 | 実装 |
| 00991450 | ledger-G028.tsv:341 | 部分着地 (seam) |
| 00991820 | ledger-G028.tsv:342 | 部分着地 (seam) |
| 00991ad0 | ledger-G028.tsv:344 | 部分着地 (seam) |
| 00991b60 | ledger-G028.tsv:345 | 部分着地 (seam) |
| 00992dc0 | ledger-G028.tsv:347 | 部分着地 (seam) |
| 00996ad0 | ledger-G028.tsv:349 | 部分着地 (seam) |
| 00997830 | ledger-G028.tsv:352 | 部分着地 (seam) |
| 00997b90 | ledger-G028.tsv:353 | 部分着地 (seam) |
| 00998a30 | ledger-G028.tsv:360 | 部分着地 (seam) |
| 00998d40 | ledger-G028.tsv:361 | 部分着地 (seam) |
| 00998e30 | ledger-G028.tsv:362 | 部分着地 (seam) |
| 0099a2d0 | ledger-G028.tsv:363 | 部分着地 (seam) |
| 0099d2a0 | ledger-G028.tsv:365 | 部分着地 (seam) |
| 0099d4a0 | ledger-G028.tsv:371 | 実装 |
| 0099d650 | ledger-G028.tsv:372 | 実装 |
| 0099d6a0 | ledger-G028.tsv:373 | 実装 |
| 0099d7d0 | ledger-G028.tsv:374 | 実装 |
| 0099d830 | ledger-G028.tsv:375 | 実装 |
| 0099d8c0 | ledger-G028.tsv:376 | 実装 |
| 0099d910 | ledger-G028.tsv:377 | 実装 |
| 0099d9c0 | ledger-G028.tsv:379 | 実装 |
| 0099da40 | ledger-G028.tsv:380 | 実装 |
| 0099daa0 | ledger-G028.tsv:381 | 実装 |
| 0099db60 | ledger-G028.tsv:383 | 実装 |
| 0099dc20 | ledger-G028.tsv:384 | 実装 |
| 0099dca0 | ledger-G028.tsv:385 | 実装 |
| 0099dd30 | ledger-G028.tsv:386 | 実装 |
| 0099dd80 | ledger-G028.tsv:387 | 実装 |
| 0099e1b0 | ledger-G028.tsv:389 | 実装 |
| 0099e210 | ledger-G028.tsv:390 | 実装 |
| 0099e370 | ledger-G028.tsv:391 | 実装 |
| 0099e3c0 | ledger-G028.tsv:392 | 実装 |
| 0099e410 | ledger-G028.tsv:393 | 実装 |
| 0099e5a0 | ledger-G028.tsv:395 | 実装 |
| 0099e630 | ledger-G028.tsv:396 | 実装 |
| 0099e680 | ledger-G028.tsv:397 | 実装 |
| 0099ebd0 | ledger-G028.tsv:404 | 部分着地 (seam) |
| 0099f1c0 | ledger-G028.tsv:409 | 部分着地 (seam) |
| 0099f4c0 | ledger-G028.tsv:410 | 部分着地 (seam) |
| 0099f850 | ledger-G028.tsv:415 | 部分着地 (seam) |
| 0099fd60 | ledger-G028.tsv:417 | 部分着地 (seam) |
| 0099fea0 | ledger-G028.tsv:418 | 実装 |
