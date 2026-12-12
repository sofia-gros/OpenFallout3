# S2-NEXTWAVE-B124-FIN — STATUS（最終）

- レーン: B124 統合フィニッシャー（FIN2 標準形式、VM のみ、PC 全面禁止＝ゲーム中、PC アクセスなし）
- 事前承認: git／ビルド／テストはオーナー事前承認済み（2026-11-26 恒常＋2026-12-06「すすめてていいよ」）。停止せず完遂。
- 運用: 下書き最大化モード。flip なし、台帳 TSV 書き換えなし。
- 対象: B124-DRAFT 実装 74 行分（named-hold 284 行は統合対象外・統合していない）
- scratch: ~/workspace/openfallout3/step2-scratch-nextwave-b124/
- 作業クローン: ~/workspace/openfallout3/vm-drafts/b124（branch nextwave-b124-draft、base da77641、push なし＝ローカルコミットのみ）

## 命名規則チェック
- scratch の .rs 全体（src＋tests）を `FUN_|DAT_|Cls_|GlobalObjectO2|fun_|dat_` で grep → **0 件**（grep exit 1＝無一致）。記述的英語名の偶然一致もなし。

## 配置（PLACEMENT.md 準拠＋調整の全件）
- 配置先決定: PLACEMENT 指定の `crates/fo3_game` は BASE に存在しないため、PLACEMENT の但し書きと先行 FIN（B125/B127）前例により `crates/fo3_gamebryo_core` へ配置。
- geom.rs（398行）→ crates/fo3_gamebryo_core/src/b124_block46/geom.rs — バイト同一（cmp／sha256 一致: 95cce8b4…）
- mat.rs（203行）→ …/b124_block46/mat.rs — 配置時はバイト同一（f933946e…）、後に下記パス調整のみ
- text.rs（157行）→ …/b124_block46/text.rs — バイト同一（b1c21c03…）
- walk.rs（235行）→ …/b124_block46/walk.rs — 配置時はバイト同一（893a860c…）、後に下記パス調整のみ
- 新規 mod.rs（4行）: `pub mod geom; pub mod mat; pub mod text; pub mod walk;`（PLACEMENT どおり）
- lib.rs 登録: crates/fo3_gamebryo_core/src/lib.rs 末尾に `pub mod b124_block46;` 追加
- テスト: scratch tests/trace_expectations.rs（282行）→ crates/fo3_gamebryo_core/tests/b124_trace_expectations.rs
- 調整の全件（意味変更なし、最小限）:
  1. テスト冒頭の use 4行: `use b124_draft::{geom,mat,text,walk}::*;` → `use fo3_gamebryo_core::b124_block46::{geom,mat,text,walk}::*;`（配置先クレート／モジュールパスへの読み替え）
  2. mat.rs 4箇所＋walk.rs 2箇所: `crate::geom::` → `crate::b124_block46::geom::`（scratch ではクレートルート直下だった geom の配置先パスへの読み替え。対象シンボル Point3／HAVOK_SCALE は同一）
  - それ以外の本文変更なし。

## コミット（配置先行）
- c020413「B124 draft integration: b124_block46 geom/mat/text/walk (74 rows)」— 配置＋lib 登録＋テスト移植をテスト実行前にコミット
- 394134b「B124: fix crate path …」— 上記調整2のパス読み替え（6行）

## テスト実測（flock 単一取得内 check→test 連続、--offline 必須遵守、CARGO_BUILD_JOBS=2、プライベート CARGO_TARGET_DIR は実行後削除済み）
- 実行範囲: `cargo check --offline --tests -p fo3_gamebryo_core` → `cargo test --offline -p fo3_gamebryo_core --test b124_trace_expectations`
- 結果: **check 成功（CHECK_EXIT=0）／test 23 件実行・23 passed / 0 failed（TEST_EXIT=0）** — scratch 実測 23/0 と一致。テストが実際に実行されたことを出力（running 23 tests、全件 ok）で確認。
- flock 待ち時間: 1回目取得 ≈848 秒（取得後に cargo の PATH 未設定で 127 となり即終了＝環境要因、コード起因ではない。その後ツールチェーンパスを明示して再実行）。2回目取得待ち 1,581 秒（START→ACQUIRED 実測）、取得後の check 25.06s＋test ビルド 20.39s＋test 本体 0.00s、総経過 1,627 秒。
- ログ: ~/workspace/openfallout3/b124-check2.log（最終回）

## 完了サマリ
- 着地行数: 本体 74 行分（geom 398＋mat 203＋text 157＋walk 235 行のモジュール群）＋テスト 282 行
- 最終コミット: 394134b（配置 c020413 の後継）
- 台帳 flip・TSV 書き換え: なし
