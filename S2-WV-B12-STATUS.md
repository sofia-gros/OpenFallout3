# S2-WV-B12 STATUS
- Lane WV-B12 (draft-only), canon f3blk_00760000_o2.cpp, candidates wave-B-12.tsv 360 rows
- Started 2026-12-07 07:57 JST
- Confirmed numbers at start: drafted 24,112 / remaining 5,795 / passed 7,054 (flip frozen; this lane does not flip)
- Step 1 (landed reconciliation): DONE
  - Sources grepped: all step2-scratch-*/drafted.tsv (100 files), vm-drafts/b123 git log (FIN commit d883e5f), STEP2-STATUS.md landing records, B123 row_table/implemented.txt/holds.json
  - Note: step2-scratch-recount/landed_va_from_scratch_tsv.tsv was NOT used as landed evidence — it matches any VA appearing in any scratch .tsv (including hold lists), so it falsely marks all 360 candidates as landed
  - Candidates 360 / already landed 154 / targets 206 (saved: step2-scratch-wv-b12/targets.tsv, landed.tsv)
  - The 206 targets are exactly the B123 named-hold set. B123's hold reason was blanket (unmodeled object graph); on re-reading canon bodies, many are small and draftable in the same seam style B123 itself used for its 149 — this lane re-attempts them body by body
- Step 2 (drafting): in progress. Canon spans extracted to step2-scratch-wv-b12/canon/<va>.cpp (206 files, sizes in sizes.json)
  - Drafted so far: 64 functions in crate/src/batch1..7.rs, scratch cargo test 46 passed / 0 failed
  - Remaining targets will be drafted in further batches; anything not faithfully draftable gets a per-row named hold with body-based reason

## 進捗 (2026-12-07 途中経過)
- 下書き済み: 120 関数超（batch1〜19、スクラッチクレート内テスト 74 passed / 0 failed）
- named hold 候補: 0076f560（キャラモデル構築の巨大関数、C文字列経路操作+多数生成が絡み下書き保留を検討中）
- 残り対象: 約86行

## 着地 (2026-12-07 FIN)
- 対象 206 行すべて下書き完了（batch1〜45、named hold 0 件）。0076f560 は全文精読の結果、下書き可能と判断し batch45 で下書きした（当初の hold 候補は撤回）。
- スクラッチクレート内テスト: 104 passed / 0 failed。
- FIN 配置: vm-drafts/wv-b12 の crates/fo3_gamebryo_core/src/ へ wv_b12_batch1〜45.rs をバイト同一コピー（cmp で 45/45 一致を確認）し lib.rs に pub mod を追加。
- コミット: 7071b8a（配置）+ 07d6257（調整: 配置先モジュール名に合わせた相互参照パスの修正、スクラッチ側も同名化してバイト同一を維持）。
- スコープテスト（配置先クレート fo3_gamebryo_core 全テスト、flock 形式、private target 使用）: 1117 passed / 0 failed（EXIT=0、ログ step2-scratch-wv-b12/scoped-test.log）。private target は削除済み。
- 備考: 初回のスコープテストは配置先モジュール名と食い違う相互参照パス（crate::batch20 / crate::batch3）でコンパイルエラー 2 件 → 一括修正して再実行で合格。再実行の完了通知が SIGTERM で届いたため、結果を鵜呑みにせずログ出力付きで再検証し上記の実測を得た。
- 逆コンパイル由来識別子は下書きコード・コメントに含めていない（記述名のみ、doc コメントに VA 番号のみ）。
- 正典の未定義動作として記録した箇所: 0076de90（子が null で中間値が未初期化の分岐）、0076b660（負の丸めインデックス）、0076ffd0（クリア直後の volatile 再読）、007708e0（null パッケージ参照）、007619e0／007641c0（ループ末尾の null 参照）、00772750（バックスラッシュ無し経路）。いずれも再現せずコメントに記録。
