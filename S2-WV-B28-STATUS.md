# S2-WV-B28 — STATUS（下書き専任レーン、wave-B-28）

対象 canon: f3blk_00700000_o2.cpp（ledger-G018）。候補リスト: step2-scratch-recount/wave-B-28.tsv（172行）。
配置先: vm-drafts/wv-b28（branch wv-b28、HEAD da77641、clean・identity 設定済み、着手時確認済み）。

## 既着地照合（全クローン走査の完全形、実測）
- 候補: **172行** = 関数VA 169件 + VA無しデータ行 3件（台帳 G018 行194〜196、データ差異）
- 照合ソース: 全 step2-scratch-*/drafted.tsv（ヒット0）、全 step2-scratch-*/implemented*.json（ヒット0）、vm-drafts 全クローンの git log（VAヒット0）、STEP2-STATUS／S2-*-STATUS の着地記録（B106 の行別表が全169件をカバー）。landed_va_from_scratch_tsv.tsv は証拠として不採用（親指示）。
- 既着地: **76** — NEXTWAVE-B106 が全169件を下書き済み（クローン vm-drafts/b106、コミット 4acbf30、fo3_combat の nw_b106_* モジュール、テスト252通過を STATUS で確認）。そのうち行別表で「実装」= 76件を既着地として除外。
- 先行部分実装: **93**（B106 行別表で「部分着地」）— 本波で完全な下書きに置き換える対象（親指示により許可、算入はコーディネーター裁定）。
- データ行 3件: 値がバイナリ .rdata にのみ存在し正典テキストでは extern 宣言のみ（locomotion style 表／animation-group record 表／limb-bone 配列）。関数本文が存在しないため named hold 処置とする。
- 確定対象: **96行**（部分置き換え93 + データ行3）。検算: 172 = 76 + 96。

## 進捗
- [x] 既着地照合・対象確定（96行）
- [x] 正典本文回収（93件全件、bodies/ に抽出済み）
- [x] 下書き完了: 93関数（m01〜m08、配置名前空間 wv_b28 で作成、パス書換え不要）
- [x] named hold: 3件（データ行 DATA-194/195/196、.rdata のみ存在し正典テキストは extern 宣言のみ）
- [x] 命名規則確認: FUN_/DAT_/Cls_ および fun/flag+hex 形の識別子を全件改名し grep 0 を確認（コーディネーター是正指示 2026-12-07 09:25 対応済み）
- [x] FIN配置: vm-drafts/wv-b28 の crates/fo3_combat/src/wv_b28/ へバイト同一コピー（cmp 全件一致）。配置コミット **a932313**、調整コミット（テストのパス書換え wv_b28_draft::→fo3_combat::）**415cdd8**
- [x] スコープテスト（fo3_combat、1回）: **174 passed / 0 failed**（lib 149 + golden 3 + wv_b28 トレース 22）
- [x] 後片付け: private target 2件削除、クローン clean 確認済み

## 最終検算（Window 134）
- 候補 172 = 既着地 76 + 対象 96 ✓
- 対象 96 = 下書き 93 + named hold 3 ✓
