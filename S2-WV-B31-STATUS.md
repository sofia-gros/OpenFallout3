# S2-WV-B31-STATUS (wave-B-31, canon src/staging/blk_00c80000_o2.cpp)

- (2026-12-07 09:20) レーン開始。RULES.md 読了。候補 148 行（VA 付き 141＋VA なし 7）。
  - VA なし行の同定（ledger-G348 行番号→名称）: 360=データ差異 collision-layer pair masks、361=データ差異 3-int entry table、362=データ差異 per-layer scale table、363=データ差異 filter layer/part string tables、370=AttachEmissiveMaterial、371=cls::Initialize (00c81600系)、373=SetTreeValue。
- (2026-12-07 09:35) 既着地照合を完了。候補 148 行は **全件既着地** であり、本レーンの確定対象は **0 件**。
  - 関数行 144 件: **NEXTWAVE-B104** が同一台帳 G348 の 144 行を下書き済み（143 実装＋1 部分、S2-NEXTWAVE-B104-DRAFT-STATUS の行別表で候補の関数行 144 件全件をカバー）。**B104-FIN 統合完了**: commit **7d62304**（vm-drafts/b104、fo3_physics へ b104_* 12 ファイル配置、テスト B104 分 63/0・クレート合計 106/0）。STEP2-STATUS（2026-12-06 19:54 ロールアップ）に B104 144 行として算入済み。
  - 本レーンで実測再確認: 候補 VA 141 件すべてが vm-drafts/b104 の配置済みツリー（crates/fo3_physics/src/b104_*.rs）に f_<va> として存在（141/141、step2-scratch-wv-b31/tree_check.txt）。VA なし関数行 370/371/373 も B104 が同定した f_00c811f0／f_00c81600／f_00c81db0 として同ツリーに存在を確認。
  - データ行 4 件: **DATALAYOUT-S3-DRAFT** が処置済み（commit c505c77＋修正 76e2dfc、step2-scratch-datalayout-s3-draft/work の canon_data_tables.rs 群、要素センサスで転記分 diff 0）。
    - 361/362/363: 転記＆diff-clean（361 は G024:235 と同一物理テーブル 0xf7a030、362 は layer scale 32 対＋speed 32、363 は filter layer 44 枠／part 32 枠）。
    - 360: 3 マスクの初期イメージを転記済み。ランタイム初期化による充填（第3テーブルの [9]=3 等）はコード側として先行レーンが named hold 済み（データとしての処置は完了）。
  - **部分版の事前記録（下書き前記録の規則）**: 008fc6d0（G348:124）は B104 で「部分」着地——台帳トレース自体が case 2 の途中で切断されており、記録済み case 1/2 のみ下書き・他型は 0 返し。トレース欠落が原因であり本波で完全化はできないため、既着地（部分）として除外しここに明示する。00887da0（G348:16）は HELD 区分行を B104 が自明な定数 0 本体として下書き済み。
  - landed_va_from_scratch_tsv.tsv は照合証拠として使用していない（ブリーフ指示どおり）。vm-drafts 全クローン git log の c80000 言及コミットは 0 件（B104 はコミット題名に含まないため、行別表＋配置ツリー実測で確認）。
- 件数検算: 候補 148 ＝ 既着地 148 ＋ 対象 0／対象 0 ＝ 下書き 0 ＋ named hold 0。差異なし。
- 本レーンの下書き・FIN 配置・スコープテストは対象 0 のため実施なし。配置先クローン vm-drafts/wv-b31 は未変更（HEAD da77641、clean を最終確認）。
- 詳細: step2-scratch-wv-b31/targets.tsv（全 148 行の処置＋証拠欄）。
