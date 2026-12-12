# S2-CENSUS 状態（処置マスタ構築）

## 2026-12-07 09:48 開始
- 対象: 台帳全435ファイル／作業行 29,907（未実装28,710＋中身が違う911＋データ差異286）。
- 台帳総行数は実測 81,427（現代化層 51,123 を含む）。マスタの母集団定義と 29,907 との差異は SUMMARY に明記する。
- 証拠に landed_va_from_scratch_tsv.tsv は使わない。

## 2026-12-07 スナップショット生成完了
- 母集団 30,082行（台帳81,427 − 現代化層51,107 − 移植側のみ238）。29,907 との差異 +175 は SUMMARY に説明（再分類241行 − unexplained gap 66行の算術観察を含む）。
- 処置別: drafted 21,871／partial 275／named_hold 6,791／unprocessed 1,145（合計30,082 ✓）。
- 成果物: step2-census/CENSUS-MASTER.tsv、step2-census/CENSUS-SUMMARY.md、step2-census/unprocessed.tsv（1,145行・473ファイル）、生成スクリプト step2-census/build_census.py。
- 証拠階層は SUMMARY に明記。landed_va_from_scratch_tsv.tsv は不使用。
- 台帳修復パス対象: 66行 gap／008fc6d0 トレース切断／00abbc00 re-key／G312 行数不一致／SPLIT-FOLDED fold先が現代化層の83行／verdict空11行・NOT-YET-READ 4行。
- 最終確定は下書き完了時に build_census.py を再実行して行う。
