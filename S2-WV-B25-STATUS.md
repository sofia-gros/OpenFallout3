# S2-WV-B25-STATUS — wave-B-25（canon f3blk_00400000_o2.cpp）

レーン: WV-B25（下書き専任、前波 WV-B12 と同一レーン・同一役割）
日時: 2026-12-07

## 既着地照合の結果（下書き開始前に実施・記録）

- 候補: 196 行（`step2-scratch-recount/wave-B-25.tsv`、全行 ledger-S001、canon `src/f3staging/f3blk_00400000_o2.cpp`）
- 照合方法:
  1. 全 `step2-scratch-*/drafted.tsv` をフィールド完全一致で走査 → 該当 0 件。
  2. `STEP2-STATUS.md` および全 `S2-*-STATUS.md` をトークン完全一致で走査 → 候補 196 行全件が `S2-NEXTWAVE-B107-DRAFT-STATUS.md` に出現。
  3. vm-drafts 全クローンの着地コードを確認 → **vm-drafts/b107 コミット da85654**「STEP2 B107 draft integration: nw_b107_01..10 into fo3_esm (196 rows: impl 110 / partial 86), tests 16/16」に候補 196 行全件の着地を確認（`crates/fo3_esm/src/nw_b107_*.rs` 内の行マーカーを全件抽出し、候補との差分 = 0 件。B107 側は追加で callee 0041eda0 も下書きしており着地集合は 197 VA）。
- 判定: **候補 196 行は全件、先行レーン S2-NEXTWAVE-B107 の版（実装 110 ＋ 部分着地 86）が既に算入・着地済み**（重複行・事前裁定ルールに該当）。STEP2-STATUS の 2026-12-06 記録でも B107 196 行は統合バンドルとして計数され、FIN2 フィニッシャーにより上記コミットで着地完了している。
- なお `step2-scratch-recount/landed_va_from_scratch_tsv.tsv` は着地証拠として採用していない（前波 WV-B12 の知見どおり、hold 中の VA まで着地と誤判定するため）。今回は drafted.tsv／STATUS／着地コード実物の3系統で独立に確認した。

## 件数（実測）

- 候補 196 ＝ 既着地 196 ＋ 対象 0 ✓（差異なし）
- 対象 0 ＝ 下書き 0 ＋ named hold 0 ✓（差異なし）
- 本波の下書き: 0 件（対象が存在しないため）。FIN 配置: 実施せず（配置先クローン `vm-drafts/wv-b25` は HEAD da77641・clean のまま未変更であることを確認済み）。スコープテスト: 配置物がないため実施せず。
- 波の完了定義（Window 133）: 対象全行の処置をもって完了。本波は対象 0 行であり、全候補が既着地として処置確定したため完了。

## 備考

- B107 の部分着地 86 行は「中核計算＋named seam」の形で既にロールアップ算入済みであり、本レーンの照合規則（既着地は除外）に従い再下書き対象には含めていない。部分着地の格上げ（full 化）が必要かどうかはコーディネーターの裁定事項として申し送る。
- 照合の作業ファイル: `step2-scratch-wv-b25/`（candidates.txt、b107_landed_vas.txt、not_in_b107.txt（空）、recon_tsv.json、recon_status.json）。
