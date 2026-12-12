# S2-WV-B03 STATUS — 下書き専任レーン WV-B03（f3blk_00bc0000 波）

開始: 2026-12-07 07:56 JST〜。役割固定: 下書きのみ（flip しない）。

## 既着地照合（実測、2026-12-07）
- 候補: step2-scratch-recount/wave-B-03.tsv = **505行**（全て ledger-S023.tsv、canon src/f3staging/f3blk_00bc0000_o2.cpp、VA重複なし）。
- 既着地照合方法: 全 step2-scratch-*/drafted.tsv の VA 集合（3,596 VA）、STEP2-STATUS.md の着地記録、各先行レーン STATUS の実装 VA リスト、vm-drafts/b137 のコミット 3a807c9。
- 既着地 = **95行**:
  - B137 レーン実装 72行（step2-scratch-nextwave-b137/make_holds.py の impl 集合＝コミット 3a807c9 の b137_inits/loops/values 26+13+33 関数と一致。WV-A の既着地8行 00bc8600・00bcf720-770・00bd8200 はこの72行に含まれる）。
  - REATK-R1 実装 23行（S2-REATK-R1-STATUS.md 明記 VA リスト、step2-scratch-reatk-r1 で 23/23 下書き済み）。
  - STEP2-STATUS.md で言及のみの行（00bc95f0/00bc97a0/00bcb240/00bcb7c0 等）は「対象外・未着地」と明記されているため既着地に数えない。
- **確定対象: 410行** → step2-scratch-wv-b03/targets.tsv に保存。既着地の内訳は step2-scratch-wv-b03/landed.tsv。

## 進捗
- 照合完了、対象確定（上記）。正典本文は自前で f3_decomp から対象407件を抽出（step2-scratch-wv-b03/bodies/）。本文が canon ファイル内に無い行: 00bc8650・00bd78b0（B137 も同じ2行を本文なしと記録）、0108ec68 はデータ行。
- 第1弾下書き完了: **65行**（events 8／rng 3／small_a 20／small_b 25／audio_scope 9）。未移植 callee・大域値・CRT/Win32 呼び出しは名前付き seam（クロージャ引数）として分離し、本体トレースは正典どおり。スクラッチクレート検証: **28 passed / 0 failed**。
- 第2弾〜第5弾完了: 累計 **137行** 下書き済み（batch2 37／batch3 19／batch4 6／batch5 10 を追加）。スクラッチ検証: **53 passed / 0 failed**。
- named hold（現時点）: 00bd00f0（本体が bool 戻り値の return 文なしで終わる＝戻り値未定義、再現せず保留）。
- 第6弾下書き中。
- 第6〜10弾まで完了: 累計下書き 241 件（batch6: 19、batch7: 40、batch8: 16、batch9: 14、batch10: 15 を追加）。スクラッチテスト 78 passed / 0 failed。残り 169 件。
- 00bd1f10 の条件反転（経過>1000で削除が正典）を batch7 で修正済み。
- 本文なし対象は 00bc8650・00bd78b0・0108ec68（データ行）の3件のみと再確認。
- 第11〜14弾完了: 累計下書き 285 件（batch11: 10、batch12: 10、batch13: 15、batch14: 11 を追加）。スクラッチテスト 96 passed / 0 failed。
- 残り 126 件は全件 holds.tsv に理由付きで記録（122 件は B137 レーン分類の理由、4 件は個別理由: 00bd00f0 戻り値未定義、00bc8650・00bd78b0 正典本文なし、0108ec68 データ行）。
- 禁止識別子（FUN_/DAT_/Cls_/f3m_）の混入チェック: crate/src 全ファイルで 0 件。
- FIN配置済み: vm-drafts/wv-b03 の crates/fo3_gamebryo_core/src へ scratch とバイト同一で 20 モジュールをコピーし lib.rs に登録。コミット 4b169d4。
- スコープテスト実行中（fo3_gamebryo_core 全テスト、private target はクローン内 .wv-b03-target）。
- スコープテスト結果: fo3_gamebryo_core 全テスト 1109 passed / 0 failed（配置した 96 件の新規テストを含む）。private target（.wv-b03-target）とスクラッチ crate の target は削除済み。
- 最終集計: 候補 505 / 既着地 95 / 確定対象 410 / 下書き完了 285 / named hold 126（理由は step2-scratch-wv-b03/holds.tsv）。台帳 flip は行っていない（算入はコーディネーターのロールアップ）。
