# S2-REATK-B1-12B-FIN STATUS

対象: f3blk_00500000 body_lines 151–250 の58行、下書きモジュール10本を crates/fo3_script へ統合配置。
スクラッチ正本: ~/workspace/openfallout3/step2-scratch-reatk-b1-500000b/ (PLACEMENT.md/MAPPING.md/drafted.tsv)
配置先: ~/workspace/openfallout3/vm-drafts/reatk-b1-500000b (branch reatk-b1-500000b, BASE da77641, tree clean を開始時に確認)

## マーカー
- [x] 開始確認: git status clean / HEAD da77641 / branch reatk-b1-500000b
- [x] 配置完了: モジュール10本＋tests/band.rs をバイト同一で配置、sha256 全件一致（検証ログは試行記録参照）
- [x] コミット完了: 配置コミット e224a1a（バイト同一11ファイル）／調整コミット fe6d0bc（lib.rs 登録＋テスト import 書き換え reatk_b1_500000b→fo3_script 8箇所）
- [x] 命名 grep: 配置ファイル全体で FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_ は 0件（偶然一致の判断対象なし）
- [x] テスト結果: GREEN（試行1回目）。対象クレート fo3_script 総計 60 passed / 0 failed（内訳: 既存ユニット 42、本レーン帯テスト band.rs 18、doc等 0）。ログ行からのみ採用: ~/workspace/openfallout3/S2-REATK-B1-12B-FIN-test.log の `test result:` 3行。
- [x] 後片付け: 一時コピーした Cargo.lock（兄弟クローン reatk-b1-e0000f から、Window 118 標準手順）とプライベート CARGO_TARGET_DIR (.target-fin) を削除済み。git status clean。

## 配置時書き換え（PLACEMENT.md 事前記載分、調整コミットとして分離・開示）
- PLACEMENT.md 記載: 統合時に `crate::<module>::*` → `fo3_script::<module>::*` のパス書き換え。スクラッチ src 内に `crate::` 参照は無し（grep 0件）。
- テストファイル crate/tests/band.rs は `use reatk_b1_500000b::<module>::*`（8箇所）を参照するため、統合先では `fo3_script::` へ書き換えが必要。これを調整コミットで実施する。
- lib.rs へのモジュール登録（pub mod 10本）も調整コミットに含める。
- world 系モジュールの他クレート移設候補（PLACEMENT.md の FIN 判断事項）: world_a/world_b/world_c も PLACEMENT の第一候補どおり fo3_script に配置する（シーム自己完結で移設はパス書き換えのみ、という記載に基づく判断）。

## 検証フェーズへの申し送り（下書きレーン引き継ぎ、そのまま記録）
- 00515680 と 0050ecf0 は原典が結果を初期化しないためそのまま再現。
- 00501730 の末尾ループは回収本文で位置ハンドルが進まない（UB領域）ため単一パスでモデル化。
- 00516af0 の found 変数書き込みは double の下位4バイト再解釈をそのまま再現。
- シーム・UB・近似の全件は MAPPING.md に記録。
- 下書きレーン再取得内訳: 型エラー再取得0回。テスト期待値起因の再取得1件——00516af0 のサイズ書戻し値で導出表の算術ミス（17−6=11 としたが正典のポインタ算術では 17−4=13）。実装は正典一致のまま、導出表と期待値を修正して green になった訂正済みの形が配置対象。

## 試行記録
- 配置: スクラッチ crate/src の10モジュール＋crate/tests/band.rs を crates/fo3_script/src/ および crates/fo3_script/tests/ へコピー。sha256 全11ファイル一致（ALL_BYTE_IDENTICAL、cmp スポットチェック eval_a.rs も一致）。
  - eval_a 0f6510e5…, eval_b ea6e8dfe…, eval_c f205ea9c…, eval_d 44b6617d…, save_load 8bbcec9c…, loaders 6cbe6d65…, world_a 65179574…, world_b b4dc69df…, world_c fbb7f6ca…, compiler da9b1a97…, tests/band.rs ec543c72…（完全なハッシュは配置時ログで検証済み）
- 配置コミット: e224a1a（バイト同一11ファイルのみ）
- 調整コミット: fe6d0bc（lib.rs へ pub mod 10本登録＋コメント1行、tests/band.rs の import 書き換え8箇所 reatk_b1_500000b→fo3_script）。モジュール本体への書き換えは無し（src 内 `crate::` 参照 0件のため PLACEMENT のパス書き換えはテスト側のみ発生）。
- flock: 要求 2026-12-06T16:31:40+00:00 / 取得 同時刻（待ち 0秒）。記録: ~/workspace/openfallout3/S2-REATK-B1-12B-FIN-flock.log
- テスト試行1回目: 成功。`cargo check --offline --tests -p fo3_script && cargo test --offline -p fo3_script`（CARGO_BUILD_JOBS=2、プライベート target 使用）。失敗試行なし、再取得なし。
- Cargo.lock: 配置先に無かったため兄弟クローン reatk-b1-e0000f の生成済み Cargo.lock を一時コピーし、使用後に削除済み。
