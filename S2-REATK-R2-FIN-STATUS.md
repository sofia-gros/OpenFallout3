# S2-REATK-R2-FIN STATUS (VM only, FIN3)

事前承認: ワークツリーでの git/ビルド/テスト/ファイル配置はオーナー恒常承認済み (2026-11-26 + 2026-12-06 11:48)。停止せず完遂する。

## 事前確認 (2026-12-06)
- PLACEMENT.md / MAPPING.md 読了。配置先 fo3_gamebryo_core はクローン vm-drafts/reatk-r2/crates/fo3_gamebryo_core に実在 (同種モジュール bs_scrap_array_dtors.rs 等あり)。lib.rs の登録形式は末尾の `pub mod ...;` 群。
- クローン: 既存 (R2 レーン作成)。branch reatk-r2-se、git identity 設定済み (sofia-gros <sofiagros4@gmail.com>)、作業ツリー clean、HEAD da77641 (VM draft base)。
- 対象クレートに tests/ ディレクトリは無し → tests/reatk_r2_tests.rs として新規作成する。
- 005fc120 の far_distance は PLACEMENT 明記どおり seam のまま配置 (値を発明しない)。

## 命名 grep (統合前)
- scratch の配置対象 .rs (src 4件 + tests 1件) に対し FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_ を grep: **0件** (grep exit 1 = 無一致)。VA 数字列は doc 記載のみで識別子として不使用 (R2 STATUS 記録と一致)。

## 調整の全件開示
- モジュール4件: scratch から PLACEMENT 例示名でコピーし **cmp でバイト同一を確認** (reatk_r2_memmove.rs / reatk_r2_blk_a.rs / reatk_r2_blk_a2.rs / reatk_r2_blk_e.rs)。内容変更なし。far_distance は seam のまま。
  - sha256 (scratch 原本): memmove 8fd459cd… / blk_a 60770fc9… / blk_a2 7d83c0ec… / blk_e de888136…
- テスト: tests/reatk_r2_tests.rs として配置。差分は use パス4行のみ (diff 実測): `reatk_r2_drafts::blk_a` → `fo3_gamebryo_core::reatk_r2_blk_a`、blk_a2 → reatk_r2_blk_a2、blk_e → reatk_r2_blk_e、memmove_family → reatk_r2_memmove。それ以外バイト同一。
- lib.rs: 末尾に `pub mod reatk_r2_memmove; / reatk_r2_blk_a; / reatk_r2_blk_a2; / reatk_r2_blk_e;` の4行を追加 (既存の登録形式に合わせた)。配置後の全ファイル ≤400行 (lib.rs 332行)。

## テスト実測 (reatk-r2-fin-scratch/test.log の出力行根拠)
- 実行: 単一 flock 取得内、`cargo check --offline --tests -p fo3_gamebryo_core && cargo test --offline -p fo3_gamebryo_core`、CARGO_BUILD_JOBS=2、プライベート CARGO_TARGET_DIR (使用後削除済み)。
- flock 待ち: ロックは即時取得 (コマンド開始からコンパイル開始まで体感遅延なし)。全体所要 91秒はコールドコンパイル込み。個別の待ち秒数は計測器を挟んでいないため、待ち時間は「即時 (91秒の総所要に埋没する水準)」と記録する。
- check: 成功 (exit 0)。reatk モジュール由来の warning なし (既存 warning は他モジュールの unused import/variable)。
- test: lib 単体 "running 1013 tests" → "1013 passed; 0 failed" / 統合テスト (tests/reatk_r2_tests.rs) "running 16 tests" → "16 passed; 0 failed" / doc 等 "running 0 tests"。**クレート総数 1029件全合格、うち R2 分は16件** (ad370, ad440, af350, memmove, b90b0, b9270, bafb0, bb620, bb6f0, bb800, bba50, bc940, bf390, eacb0, eb_ctor_family, fc120 — ログの test 名で全件確認)。

## 段階マーカー
- [x] 配置完了
- [x] コミット完了: **239363c** (branch reatk-r2-se, ローカルのみ・push なし) "REATK-R2: place 23-row redrafts (f3blk_005a/005e) into fo3_gamebryo_core" — 6 files, 941 insertions
- [x] テスト完了: 全1029件合格 (R2 分16件含む)、check 成功
