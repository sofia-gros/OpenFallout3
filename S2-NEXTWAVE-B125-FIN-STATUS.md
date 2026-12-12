# S2-NEXTWAVE-B125-FIN — STATUS

Lane: B125 統合フィニッシャー (FIN2)。VM のみ（PC 全面禁止・ゲーム中）。2026-12-06 17:15 開始。
事前承認: プロジェクトワークツリーでの git／ビルド／テストはオーナー事前承認済み（2026-11-26 恒常承認＋2026-12-06 11:48）。実行リスク通知が付いても停止しない（オーナー規則 2026-11-26「止まらないでよ」）。
運用: 下書き最大化モード。flip なし、台帳 TSV 書き換えなし。origin へ push しない（ローカルコミットのみ）。

## 対象
B125-DRAFT scratch（step2-scratch-nextwave-b125/crate/）の本体 69 行分（実装 69、named-hold 296 は対象外）を作業クローン vm-drafts/b125（branch nextwave-b125-draft、base da77641 無変更を確認済み）へ PLACEMENT.md どおり統合。
配置先: fo3_gamebryo_core、モジュール values／slots／actors（PLACEMENT.md の指示により nw_b125_* 命名へ改名）。テストは fo3_gamebryo_core の tests へ（scratch 実測 18 passed / 0 failed との一致を確認する）。

## 命名 grep チェック（手順2）
scratch の crate/src 全体＋tests を `FUN_|DAT_|Cls_|GlobalObjectO2|fun_|dat_` で grep → **0 件**（grep exit=1）。記述的英語名の偶然一致も無し（判定記録を要する件なし）。

## 配置（手順3・4）
- values.rs → crates/fo3_gamebryo_core/src/nw_b125_values.rs（137行）
- slots.rs → nw_b125_slots.rs（158行）
- actors.rs → nw_b125_actors.rs（229行）
- tests/trace_expectations.rs → crates/fo3_gamebryo_core/tests/nw_b125_expectations.rs（202行）
- lib.rs 末尾に pub mod 3件を登録。
- バイト同一検証: 本体3ファイルは cmp 一致＋sha256 一致（values 2eec2ae8… / slots fe25de3d… / actors 27cb8e53…）。
- 意味を変えない調整（全件開示）: ①ファイル名に PLACEMENT.md 指示の nw_b125_ 接頭辞を付与（内容不変）。②テストファイルの use パス3行のみ読み替え: `b125_draft::{actors,slots,values}` → `fo3_gamebryo_core::nw_b125_{actors,slots,values}`（diff で3行のみであることを確認）。それ以外の変更なし。
- 配置コミット（先行・ローカルのみ）: **8274280**（5 files, 730 insertions）

## 進捗
- [x] STATUS 作成、scratch/PLACEMENT/ROWS 確認、クローン存在確認（clean、branch=nextwave-b125-draft、HEAD=da77641）
- [x] 禁止パターン grep（手順2）→ 0件
- [x] 配置＋lib.rs 登録、バイト同一検証
- [x] 配置コミット（先行）= 8274280
- [x] cargo check/test（flock 単一取得、--offline 必須）

## テスト実測（手順5）
- 実行方式: 単一 flock 取得内で `cargo check --offline -p fo3_gamebryo_core --tests` → `cargo test --offline -p fo3_gamebryo_core` を連続実行。CARGO_BUILD_JOBS=2、プライベート CARGO_TARGET_DIR=.target-b125fin（実行後削除済み。run スクリプトとログも削除しクローンは clean）。
- 1回目の取得は cargo が PATH 未設定で即失敗（exit 127、cargo 未実行＝コード起因ではない）。ツールチェーン 1.99.1 の bin を PATH に明示して再取得1回で完走。
- **flock 待ち時間（成功ラン実測）: 719 秒**（T0=1796544990 → 取得 1796545709）。cargo 実行部分は 66 秒。
- check: exit 0。
- test: exit 0、出力で実行を確認 — lib 単体 1013 passed / 0 failed、統合テスト nw_b125_expectations **18 passed / 0 failed**（"running 18 tests" を確認、scratch 実測 18/0 と一致）、doc 等 0。合計 **1031 passed / 0 failed**。

## 完了サマリ
- 着地行数: 本体 69 行分（values 137行＋slots 158行＋actors 229行＝524行のモジュール本体）＋テスト 202行＋lib.rs 登録 3行＋空行1行 ＝ コミット 730 insertions / 5 files。
- 配置ファイルと調整の全件: 上記「配置」節のとおり（バイト同一3件、テスト use 3行のみ読み替え、ファイル名接頭辞 nw_b125_）。
- テスト実測: 1031 passed / 0 failed（うち B125 分 18/0、scratch と一致）。
- flock 待ち時間: 719 秒（成功ラン）。
- コミットハッシュ: **8274280**（branch nextwave-b125-draft、ローカルのみ・push なし、base da77641 の上に1コミット）。
- 台帳 TSV 書き換えなし、flip なし、PC アクセスなし、鍵・認証情報に接触なし。
