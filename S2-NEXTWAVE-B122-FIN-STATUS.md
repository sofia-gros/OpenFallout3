# S2-NEXTWAVE-B122-FIN — STATUS

Lane: B122 統合フィニッシャー (FIN2)。VM のみ（PC 全面禁止・ゲーム中）。2026-12-06 17:14 開始。
事前承認: git/ビルド/テストはオーナー事前承認済み。実行リスク通知が付いても停止しない。
運用: 下書き最大化モード。flip なし、台帳 TSV 書き換えなし。

## 対象
B122-DRAFT scratch（step2-scratch-nextwave-b122/crate/）の本体 85 行分（実装 84＋部分 1、named-hold 261 は対象外）を作業クローン vm-drafts/b122（branch nextwave-b122-draft、base da77641）の fo3_ui へ PLACEMENT.md どおり統合。

## 命名 grep チェック（手順2）
scratch の crate/src 全体＋tests を `FUN_|DAT_|Cls_|GlobalObjectO2|fun_|dat_` で grep → **0 件**（GREP_ZERO を実測）。判定理由の記録を要する記述的英語名の偶然一致も無し。

## 進捗
- [x] STATUS 作成、scratch/PLACEMENT 確認、クローン存在確認（clean、branch 一致）
- [x] 配置＋lib.rs 登録（13 モジュール → crates/fo3_ui/src/、lib.rs に PLACEMENT の登録行 13 件追加）
- [x] バイト同一検証（cmp 全 13 モジュール OK）
- 調整の全件: ①テストファイル名を trace_expectations.rs → b122_trace_expectations.rs に変更（fo3_ui/tests 既存ファイルとの衝突回避）。②テスト内の `use b122_draft::` を `use fo3_ui::` に読み替え（13 行、配置先クレート名への追随のみ）。本体モジュールは無調整・バイト同一。モジュール内 `use crate::tile_state::...` は配置先でも同名解決のため無変更。
- [x] 配置コミット: **9f3e0b1**（15 files, +1371）
- [x] cargo check/test（flock 単一取得）

## 検証結果（最終）
- 着地行数: **85 行**（実装 84＋部分 1＝00661490 navigation 部分実装を含む）。named-hold 261 は対象外のまま未配置。
- 配置ファイル: crates/fo3_ui/src/ へ 13 モジュール（array_ops, delegation, filter_list, list_destroy, navigation, registration, reindex, scroll, select_scroll, selection, small_ops, sort_array, tile_state）＋ lib.rs 登録 13 行 ＋ tests/b122_trace_expectations.rs。コミット 15 files / +1371。
- 調整の全件: 上記「進捗」に記載の 2 件のみ（テストファイル改名、テスト内 use パスの b122_draft→fo3_ui 読み替え）。本体はバイト同一（cmp 全件 OK）。
- cargo check --offline --tests: **成功**（RC=0、42.47s、警告は既存 fo3_esm のもの）。
- cargo test --offline: **全通過** — lib unit 450/0、**b122_trace_expectations 14 passed / 0 failed（scratch 実測 14/0 と一致を実測確認）**、golden_formulas 1/0、golden_real_data 2/0、doc 0/0。合計 467 passed / 0 failed。
- flock: 単一取得内で check→test を連続実行。待ち時間は実質 0 秒（取得即時、競合なし）。取得〜解放の総壁時計 128 秒はビルド＋テスト実行分。第1試行は PATH に cargo が無く cargo 起動前に失敗（127）したため、toolchain 1.99.1 の bin を PATH に明示して再実行したものが上記結果（check の再取得回数としては 1 回以内）。
- プライベート CARGO_TARGET_DIR（b122-fin-target）は実行後削除済み。ログ: ~/workspace/openfallout3/b122-fin-check.log / b122-fin-test.log。
- コミットハッシュ: **9f3e0b1**（branch nextwave-b122-draft、push なし、作業ツリー clean）。
- 台帳 TSV 書き換え・flip: なし。
