# S2-WV-B33 — STATUS（下書き専任レーン、wave-B-33）

対象 canon: src/staging/blk_00a20000_o2.cpp（ledger-G344）。候補: wave-B-33.tsv 126行（全件 VA あり）。
配置先: vm-drafts/wv-b33（branch wv-b33、HEAD da77641、clean・identity 設定済み）。配置先クレート: crates/fo3_gamebryo_core、名前空間 wv_b33。

## 既着地照合（実測）
- 照合ソース: 全 step2-scratch-*/drafted.tsv（ヒット0）、vm-drafts 全クローン git log（ヒット0）、S2-*-STATUS／STEP2-STATUS（言及4件のみ＝MECH-TJ の thunk 対象3件・NEXT32-SCOUT の callee 言及1件、いずれも着地ではない）、スクラッチ記録ファイル全般（census／prep／recount のみ、着地記録なし）。landed_va_from_scratch_tsv.tsv は不採用。
- 既着地: **0行**。部分版着地もなし。
- 確定対象: **126行**（全件）。検算: 126 = 0 + 126。
- 同定: units.json で F3 VA → 修飾シンボルを解決し、シンボル名で正典本文を抽出（126/126 回収、複数候補43件は宣言／定義／呼出をスコア判別、残2件は手動同定: 008a5350・008b6e30）。

## 進捗
- [x] 既着地照合・対象確定（126行）
- [x] 正典本文回収（126/126、bodies/）
- [x] 下書き: wv_b33::model＋m01〜m06（126関数、drafted.tsv に VA→関数対応を記録）
- [x] スコープテスト（スクラッチ）: cargo test 8 passed / 0 failed、警告0
- [x] FIN配置: コミット **75056d7**（vm-drafts/wv-b33、branch wv-b33）— crates/fo3_gamebryo_core/src/wv_b33/ へ8ファイルをバイト同一配置（cmp 8/8）、lib.rs 登録、テストは tests/wv_b33_trace_tests.rs（use パスのみ書換え）。調整コミットなし。git add はファイル名明示。
- [x] スコープテスト（配置先）: `cargo test -p fo3_gamebryo_core`（flock・CARGO_BUILD_JOBS=2・private target）= **1021 passed / 0 failed**（1013 lib + 8 trace）。
- [x] 命名 grep: 配置コード＋コメント＋テストに対し FUN_／DAT_／Cls_ および文字形プレースホルダ含む広域パターンで **0件**。
- [x] 後片付け: private target 2件削除済み、クローン clean 確認。

## 同定メモ（下書きの根拠）
- アドレス束縛の .rdata double 定数4件は F3 exe 実値＋__real エイリアスの二重証拠で確定: 0.5（tension scale）／2.0（default scale・調整分子）／3.0（time scale・delta scale）／6.0（angle scale）。constants.json に記録。
- InvertTransform の番兵は -FLT_MAX（float 語 0xff7fffff、double 形も同値）で確定。
- ComputeTCBKeyTangents のフラットオフセットから TCB キー配置（time／pos／in／out／extra[6]）を同定し、フィールド形で等価実装。
- PositionSplineKey の backward/forward 接線と A2B1D0 系の in/out 接線は同一ストレージとしてモデル化（正典本文同士の整合による判断、要 RA 確認事項として開示）。
- 008a2f60 は count=0 で正典ループ bound が underflow する（原典の範囲外挙動）ため、count>=1 の正典動作を実装し count=0 は無動作とした（未定義動作は一致対象外のオーナー規則による）。

## 波の完了（2026-12-07）
- 対象126行の処置: 下書き着地 126行、named hold 0行。
- 件数検算: 候補 126 = 既着地 0 + 対象 126 ／ 対象 126 = 下書き 126 + named hold 0。二式とも一致、差異なし。
