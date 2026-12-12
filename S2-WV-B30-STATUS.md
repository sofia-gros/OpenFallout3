# S2-WV-B30 — STATUS（下書き専任レーン、wave-B-30）

対象 canon: f3blk_007e0000_o2.cpp（ledger-G022）。候補リスト: step2-scratch-recount/wave-B-30.tsv（163行、全件 VA あり）。
配置先: vm-drafts/wv-b30（branch wv-b30、HEAD da77641、clean・identity 設定済み、着手時確認済み）。
配置先クレート: crates/fo3_combat（隣接ブロック 007c の WV-B13 前例）、モジュール名前空間 wv_b30。

## 既着地照合（実測）
- 照合ソース: 全 step2-scratch-*/drafted.tsv、全 vm-drafts クローン git log、STEP2-STATUS／S2-*-STATUS の着地記録、NEXTWAVE-B117 の ROWTABLE.md 行別判定＋FIN 記録。landed_va_from_scratch_tsv.tsv は証拠として不採用（親指示）。
- 既着地: **161行**
  - NEXTWAVE-B117「実装」157行 — FIN 着地済み（vm-drafts/b117、コミット 2f999c1、fo3_gamebryo_core の b117/ モジュール群、+158 算入を STEP2-STATUS で確認）。
  - 00ec1570: WV-M47 が下書き＋FIN 配置（コミット 32f8de1、wv_m47）。
  - 007f1410: MECH-ID16 下書き（578f7f8）、ident-wave1 統合ブランチ（ef1002b）へ統合・算入済み。
  - 007f9320／007f9940: MECH-ID7 下書き（6eff097）、ident-wave1 統合・算入済み。
- **算入済み部分版の記録（下書き前に記載）**: 007f35e0 は B117 が「部分」として下書きし +158 の内数として算入済み（確定フィールド格納のみ＋シーム分離、delete 2件・確保・target ハンドル読出しは未実装）。本波で正典どおりの完全形に置き換える。
- GEN-F4-1B が保持とした 007e1060 等は B117 実装に含まれるため既着地側で処理済み（F4-1B 自体は未着地）。
- 確定対象: **2行** = 007f35e0（完全再下書き）＋ 00ec0280（named hold 予定）。
  - 00ec0280: 正典ファイル内では @fnv マーカーのみ（F3 本体は別行 007fa0a0 に存在）。この VA に対応する F3 本体は存在しないため named hold（B117 裁定と同一、ツイン束縛を特定済み）。
- 検算: 候補 163 = 既着地 161 + 対象 2。

## 進捗
- [x] 既着地照合・対象確定（2行）
- [x] 正典本文回収（007f35e0、bodies/ に抽出済み）
- [x] 下書き: wv_b30::m01（construct_targeting_procedure、トレーステスト1件）
- [x] スコープテスト（スクラッチ）: cargo test 1 passed / 0 failed
- [x] FIN配置: コミット **ec5794c**（vm-drafts/wv-b30、branch wv-b30）— crates/fo3_combat/src/wv_b30/{mod.rs,m01.rs} をスクラッチとバイト同一配置（cmp 確認）、lib.rs に `pub mod wv_b30;` 追加、テストは crates/fo3_combat/tests/wv_b30_trace_tests.rs（use パスのみ書換え）。調整コミットなし。git add はファイル名明示。
- [x] スコープテスト（配置先）: `cargo test -p fo3_combat`（flock・CARGO_BUILD_JOBS=2・private target）= **153 passed / 0 failed**（149 lib + 3 + 1 trace + 0 doc）。
- [x] 命名 grep: 配置コード＋テストに対し FUN_／DAT_／Cls_ および文字形プレースホルダ（小文字・英字続き含む広域パターン）で **0件**。
- [x] 後片付け: private target 2件（スクラッチ／FIN）削除済み、クローン clean 確認。

## 波の完了（2026-12-07）
- 対象2行の処置: 下書き着地 1行（007f35e0 完全再下書き）＋ named hold 1行（00ec0280、named_holds.tsv に理由記録）。
- 件数検算: 候補 163 = 既着地 161 + 対象 2 ／ 対象 2 = 下書き 1 + named hold 1。二式とも一致、差異なし。
- 注記: 007f35e0 は B117 部分版として既に下書き累計へ算入済みの行の完全化であり、新規の累計増分としてはコーディネーター裁定待ち（本レーンは flip しない）。
