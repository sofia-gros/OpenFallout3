# S2-WV-B29-STATUS (wave-B-29, canon f3blk_00900000_o2.cpp)

- (2026-12-07 09:20) 既着地照合を完了。候補 165 行は **全件既着地** であり、本レーンの確定対象は **0 件**。
  - 証拠: バンドル B105 が同一候補集合（165 行・全件 ledger-G025・同一 canon ファイル）を下書き済み（S2-NEXTWAVE-B105-DRAFT-STATUS: 実装 141 ＋ 部分 19 ＋ HELD 自明 5、テスト 123/0）。
  - **B105-FIN 統合完了が STEP2-STATUS.md（2026-12-06 20:22）に記録済み**: commit **0e14117**（vm-drafts/b105）、fo3_gamebryo_core／fo3_physics へ 17 ファイル配置、対象 165 行全件着地、テスト全体 1,179/0（B105 分 123/0）、ロールアップ **+165 算入済み**。
  - 本レーンで実測再確認: 候補 VA 165 件すべてが vm-drafts/b105 の配置済みツリー（fo3_physics/src/*.rs, fo3_gamebryo_core/src/*.rs）に存在することを grep で確認（165/165）。step2-scratch-nextwave-b105/drafted.txt には VA 文字列で 162 件（残り 00914b20・00919380・0091fe80 は配置済みツリー側で存在を確認済み）。
  - 重複行の記録（下書き前の事前記録）: 00902500・0090c750・0090c760・0090efc0 の 4 行は wv-a レーンも先行して下書きしているが、着地・算入されているのは B105 版である。
  - landed_va_from_scratch_tsv.tsv は照合証拠として使用していない（ブリーフ指示どおり）。
- 件数: 候補 165 ＝ 既着地 165 ＋ 対象 0／対象 0 ＝ 下書き 0 ＋ named hold 0。
- 本レーンの下書き・FIN 配置・スコープテストは対象 0 のため実施なし。配置先クローン vm-drafts/wv-b29 は未変更（clean のまま）。
- 詳細: step2-scratch-wv-b29/targets.tsv（全行 LANDED＋証拠欄）。
