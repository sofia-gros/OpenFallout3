# S2-WV-B32-STATUS (wave-B-32, canon src/f3staging/f3blk_00780000_o2.cpp, ledger-S019)

- (2026-12-07 09:31) レーン開始（WV-B31 から継続、下書き専任）。候補リストはブリーフ記載の step2-wave-plan/ ではなく step2-scratch-recount/wave-B-32.tsv に存在（実測）。候補 128 行（VA 付き 126＋データ差異 2: S019:428/429）。
- (2026-12-07 09:40) 既着地照合を完了。候補 128 行は **全件既着地** であり、本レーンの確定対象は **0 件**。
  - 関数行 126 件: **NEXTWAVE-B130** の DRAFTED 集合と完全一致（候補 VA 126 件全件が step2-scratch-nextwave-b130/ROWS.md で DRAFTED、台帳行番号も全件一致を機械照合）。B130 はクローン直接着地: commit **136de42**（vm-drafts/b130、fo3_gamebryo_core の blk78_values/goals/loops/calls 4 モジュール）、テスト 1,022/0（blk78 フィルタ 9/0）。STEP2-STATUS 2026-12-07 00:49 ロールアップで「+126 着地」として下書き累計に算入済み。B130 内訳は 実装 126／部分 0 のため、候補内に部分版はなし。
  - 本レーンで実測再確認: 候補 VA のうち 122 件は VA 文字列で配置済みツリーに存在。残り 4 件（00798410/00798440/007989c0/007989f0）は VA サフィックス付き記述名で存在を確認（elapsed_lt_798410／elapsed_ge_798440／two-state predicate 本体 blk78_values.rs:180-181）→ 126/126 着地確認（step2-scratch-wv-b32/tree_check.txt）。
  - データ行 2 件: **DATALAYOUT-S3-DRAFT** が転記＆diff-clean 済み（S019:428 combat actions 27 records／S019:429 state handlers 93 ptrs、commit c505c77＋76e2dfc、step2-scratch-datalayout-s3-draft/work）。
  - 重複下書きの注記: HELD 区分の自明 5 行（007995a0/007995b0/00798580/00799400/007961c0）は B130 が理由明記で下書きし算入済み。007995b0 等は ident146 系／wv-a レーンの drafted.tsv にも現れるが、着地・算入されているのは B130 版。
  - landed_va_from_scratch_tsv.tsv は証拠として使用していない（ブリーフ指示どおり）。
- 件数検算: 候補 128 ＝ 既着地 128 ＋ 対象 0／対象 0 ＝ 下書き 0 ＋ named hold 0。差異なし。
- 本レーンの下書き・FIN 配置・スコープテストは対象 0 のため実施なし。配置先クローン vm-drafts/wv-b32 は未変更（HEAD da77641、clean を最終確認）。
- 詳細: step2-scratch-wv-b32/targets.tsv（全 128 行の処置＋証拠欄）。
