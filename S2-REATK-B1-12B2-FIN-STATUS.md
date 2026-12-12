# S2-REATK-B1-12B2-FIN STATUS — 完了

対象: f3blk_00500000_o2.cpp 5行 (00515270, 00513ee0, 00510230, 00511420, 005133f0)
配置先: crates/fo3_script (PLACEMENT.md 指定)
クローン: ~/workspace/openfallout3/vm-drafts/reatk-b1-500000b2 (BASE da77641, branch reatk-b1-500000b2)

## マーカー
- [x] クローン確認 (HEAD da77641 / clean / branch reatk-b1-500000b2)
- [x] PLACEMENT.md / MAPPING.md / drafted.tsv 読了
- [x] 配置完了
- [x] コミット完了 (配置コミット / 調整コミット分離)
- [x] テスト結果: 全 green

## 配置ファイルとバイト同一検証
- crate/src/eval_e.rs -> crates/fo3_script/src/eval_e.rs
  sha256 4cac65e1460bc09328c1910e9591a07db1813ecc51203080f180b7358b7ac05c (両側一致, cmp 一致)
- crate/tests/band.rs -> crates/fo3_script/tests/band.rs
  配置時点 sha256 3c39a93779bd8abb8b43af816209b651ff7b10a0a797194691f4bd71ad01d732 (両側一致, cmp 一致)
- lib.rs に `pub mod eval_e;` 登録 (配置コミットに含む)

## コミット
- 配置コミット: eef6719 "S2-REATK-B1-12B2: place eval_e draft ... into fo3_script"
- 調整コミット: 145e3f4 "S2-REATK-B1-12B2 adjustment: rewrite band.rs import reatk_b1_500000b2 -> fo3_script per PLACEMENT.md"
  - 調整内容 (PLACEMENT.md 事前記載の書き換え、全て開示): band.rs 1行目 `use reatk_b1_500000b2::eval_e::*;` -> `use fo3_script::eval_e::*;` のみ。これ以外の書き換えなし。eval_e.rs 自体は無変更 (crate:: 参照なし)。
- origin へ push していない (ローカルコミットのみ)。ツリー clean。

## 命名 grep
配置ファイル全体 (eval_e.rs + band.rs) で FUN_/DAT_/Cls_/GlobalObjectO2 および fun_/dat_ (大文字小文字不問) = 0件。偶然一致の判断対象なし。

## テスト (試行1回目で green、再取得なし)
- ログ: ~/workspace/openfallout3/S2-REATK-B1-12B2-FIN-test.log
- flock: requested 2026-12-06 16:34:50 UTC / acquired 2026-12-06 16:34:50 UTC (待ち 0秒)
- コマンド: flock 内で cargo check --offline --tests -p fo3_script && cargo test --offline -p fo3_script (CARGO_BUILD_JOBS=2)
- Cargo.lock: クローンに無かったため兄弟クローン reatk-b1-680000d の生成済み Cargo.lock を一時コピーし、使用後に削除済み (Window 118 標準手順)
- プライベート CARGO_TARGET_DIR: クローン配下 .target-fin を使用し、使用後に削除済み
- 結果 (ログの test result: 行からのみ採用):
  - lib ユニットテスト: 42 passed / 0 failed
  - tests/band.rs (本レーン分): 19 passed / 0 failed
  - Doc-tests: 0 passed / 0 failed
  - fo3_script 合計: 61 passed / 0 failed。本レーン分内訳: 19 passed / 0 failed (スクラッチ側実測 19/0 と一致)

## 試行記録
- 試行1: 成功。失敗なし。再取得 0 回。

## 検証フェーズへの申し送り (下書きレーン引き継ぎ、そのまま記録・配置時に未修正)
- 00515270 の actor 無条件参照と 00511420 AsType の base 無条件参照は原典 UB のため未再現 (記録のみ)
- 00510230 のログ書式文字列グローバルは未同定シーム (プレースホルダ使用)
- 00513ee0 の f32 角度定数 1.5707963705062866 はシーム経由で原典どおりに再現
- 下書きレーン再取得内訳: 型エラー再取得0回、テスト期待値起因の再取得なし (導出表はオフセット算術を要素サイズ明記で再計算し自己検証済み)
