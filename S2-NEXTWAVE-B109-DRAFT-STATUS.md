# S2-NEXTWAVE-B109-DRAFT STATUS（完了）

- 開始: 2026-12-06 16:39 JST / 完了: 2026-12-06 17:2x JST
- モード: **scratch フォールバック**（クローン作成直後の exec 結果に実行リスク通知が付いたため、条項に従いクローン `vm-drafts/b109` 内作業は一切行わず、scratch 内の独立クレートで下書き＋テストまで完走。統合はコーディネーターのフィニッシャー管轄。コミットなし——フォールバック時は本体完成をもって完了）
- PC 使用: なし（VM のみ）

## 対象と抽出根拠
- typefamily.tsv の bundle=B109 集合から直接抽出 = **223 行**（全て ledger-G347.tsv、`src/staging/blk_00c40000_od.cpp`）。GEN-CLEAR 印の行は集合内に無し。HELD 6 行。
- 抽出物: `step2-scratch-nextwave-b109/rows.json` / `rows.tsv` / `traces.txt`（223 行全件に台帳トレースあり）
- トレース不足分の回収: 行 497（正典行 4205-4217）、行 502（正典行 9937-9993）を f3_decomp 同ファイルから回収して下書きに反映。

## 内訳
- 実装: **209 行**
- 部分着地: **9 行**（467, 476, 511, 513, 520, 539, 574, 604, 670——いずれも未モデル化 callee／ヒープ／ロックを名前つきシーム化し、本体の計算トレース構造は保持）
- 保留 (named-hold): **5 行**（460, 620, 638, 639, 682 = HELD）
- HELD の行 648 は自明な 4 フィールド setter（callee 無し）のため、先行レーンの前例に従い下書きに含めた。
- 行別表: `step2-scratch-nextwave-b109/ROWS.md`
- 配置対応表: `step2-scratch-nextwave-b109/PLACEMENT.md`
- 成果物: `step2-scratch-nextwave-b109/crate/`（src 6 ファイル＋tests 5 ファイル、計 4,144 行）

## テスト実測
- 期待値は実装前にトレースだけから tests/ へ先行作成（m01〜m05）。
- 実行確認方法: `cargo test` の出力で各テストファイルの running 件数と個別 ok を目視確認（フィルタなし）。
- 結果: **32 passed / 0 failed**（m01: 5, m02: 9, m03: 8, m04: 6, m05: 4）
- 初回失敗: コンパイルエラー 2 ラウンド（テスト側クロージャ引数数・型の不一致、いずれもテスト側を修正）＋テスト 1 件失敗（decision_tree_walk: テストデータのノード種別をボリューム添字と取り違えたテスト側バグ、本体は無修正）。その後全通過。
- cargo check --tests と cargo test は同一 flock 取得内で連続実行。

## flock 待ち時間
- 1 回目: ロック取得自体は即時（"LOCKED" が先行出力）。ただし cargo の初回フルビルドが長く全体で約 1,432 秒（23.9 分、他レーンのコンパイルと競合した模様）。
- 2 回目以降: 壁時計 78 秒 / 13 秒 / 12 秒 / 24 秒（いずれもロック待ちは体感即時、内訳はビルド＋テスト実行時間を含む）。

## 命名 grep
- 自分の .rs ファイル（src＋tests）を `FUN_|DAT_|Cls_|GlobalObjectO2|fun_|dat_` で grep し **0 件** を確認。

## 警告数
- `cargo check --tests` の warning 行数: 9 行（lib 5 件＋テスト側 unused_mut 等。エラーなし）

## その他
- プライベート CARGO_TARGET_DIR（scratch 内）は実行後削除済み。
- step-1 台帳 TSV の書き換え・flip はしていない。PC への接続はしていない。
