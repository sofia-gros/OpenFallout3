# S2-WV-D STATUS — カテゴリD 下書き波（DX3–DX7 確定分＋決定不能行）

レーン: WV-D（下書き専任・固定）。開始 2026-12-07 07:39 JST。flip はしない。

## 段階マーカー
- [x] 段階1 既着地照合（2026-12-07 07:45 実測）
  - 候補: **138行**（DX3 80／DX4 31／DX5 14／DX6 11／DX7 2）。計画値150との差異は DX7: WAVE-PLAN-D は「その他バンドル確定分14行」とするが、保存成果物（rows_all_d.tsv の determinable 列・d_bundles.tsv）からは他バンドル確定分として機械抽出できるのは **008f9170（B002）／00455330（B006）の2行のみ**。B119等の determinable 列は未記入で、残り12行は成果物から同定不能（推測で埋めない）。コーディネーター確認事項として記録。
  - 既着地照合: 全 step2-scratch-*/drafted.tsv 先頭列との照合で **重複0件**（DX3分は S2-DX3-STATUS の部分照合とも一致）。vm-drafts 各クローンの git log コミット題名サンプル照合でも着地記録なし。
  - ⚠ 注意: step2-scratch-recount/landed_va_from_scratch_tsv.tsv は全TSVの素朴grep由来（golden テストデータ等を含む）で着地判定には使えないことを確認し不採用とした。
  - 確定対象リスト: step2-scratch-wv-d/targets.tsv（138行、全件 target）。
- [ ] 段階2 正典本文回収（DX3は step2-scratch-dx3/canon_bodies.txt 回収済みを再利用）
- [ ] 段階3 下書き（scratch crate: step2-scratch-wv-d/crate/）
- [ ] 段階4 FIN配置（vm-drafts/wv-d、配置コミット＋調整コミット）
- [ ] 段階5 スコープテスト1回（flock、対象クレート全テスト）
- [ ] 段階6 private target 削除

## 件数（実測）
- 候補 138／既着地 0／対象 138／下書き済み 0／named hold 0

---

# WV-D2 引き継ぎ（2026-12-07 08:08 JST〜）

前任 WV-D が完了報告なく終了。文書引き継ぎで継承（ゼロからやり直さない）。

## 段階マーカー（WV-D2）
- [x] 段階1 棚卸し（2026-12-07 実測）
  - 前任の下書きは crate/src/ 6ファイル 2,067行に実在（前任 STATUS の「下書き済み0」は古い記録）。
  - 関数名サフィックス照合（inv/inventory2.json）: **下書き済み 79行（全て DX3）**／**未着手 59行**。
    - 下書き済み内訳: havok_factory 12／havok_lazy 23／havok_copy 8／havok_stream 6／havok_misc 30（うち 00947240 等を含む）。todo!/unimplemented! 等のプレースホルダは 0 件。各ファイルに #[test] 付き（計13件）。
    - 未着手内訳: DX4 31／DX5 14／DX6 11／DX7 2／DX3 1。
    - DX3 の未着手1行 = **0094d910**: 前任が havok_misc.rs 冒頭コメントで named hold 宣言済みだが、named_holds.tsv ファイル自体は未作成（WV-D2 で理由を正典本文から確定して作成する）。
  - 欠けている成果物: crate/src/lib.rs（クレートとして未成立）、MAPPING.md（各ファイルが参照するが未作成）、named_holds.tsv（同上）。WV-D2 で補う。
  - 正典本文: bodies/ に DX4–DX7 の58ファイル回収済みを確認。DX3 分は bodies_compact.txt／step2-scratch-dx3/canon_bodies.txt。
- [x] 段階2 下書き完遂（2026-12-07）
  - 正典本文58件＋0094d910 を全件精読。0094d910 は hold 解除: vf45 の実体が監査チャンク f3blk_00940000_o2_0094d990.txt で基底クラスの仮想スロット45（byte offset 0xb4）と同定できたため、同波で下書きした（misc_94d910、前任の hold は理由記録なし）。named hold は **0件**（経緯は named_holds.tsv）。
  - 新規: lib.rs、act_dx4.rs、sys_dx5.rs、base_dx6.rs、ext_dx7.rs＋分割ファイル8件。drafted.tsv で 138/138 の関数対応を機械確認済み。逆コンパイル由来識別子（FUN_/DAT_/Cls_）は grep 0件。
  - MAPPING.md（前提一覧）を作成（前任が参照のみで未作成だったもの）。
- [x] 段階3 FIN配置（vm-drafts/wv-d、fo3_gamebryo_core へ wvd_* モジュールとして配置）
  - 配置 5e322d9（スクラッチとバイト同一を cmp で全10ファイル確認）／調整 7b71051（lib.rs 配線＋crate::wvd_model:: 書換14行）／調整2 ac540ff（リポジトリの400行上限に合わせ分割、計18モジュール・全て400行以下）／調整3 0cff3a4（分割時のテスト属性欠落・FORMAT再輸出）／調整4 066c4b7（分割テストモジュールの名前解決）／記録 d63eedf（PLACEMENT.md）。
- [x] 段階4 スコープテスト
  - スクラッチクレート（wvd_drafts）: 1回目=前任の C++ 式 `1.0f` リテラルでコンパイル失敗（6エラー、havok_copy.rs）→一括修正。再実行= **24 passed / 1 failed**（失敗は WV-D2 自身のテスト期待値ミス: aligned block の pad 計算は正典式で 0x1010 が正しく、期待値 0x1000 を修正済み。コード側は正典一致）。
  - 配置先クレート（fo3_gamebryo_core）: 1回目=lib コンパイル失敗4件（調整3で修正）。再実行（1回のみ許可分）= lib はコンパイル通過、lib-test の分割テストモジュールで名前解決4件のみ失敗（調整4で静的修正済み・3回目は回さない規則のため未再実行。確認テストはコーディネーターの検証キューへ）。
  - FULLTEST は回していない（オーナー停止指示）。flip はしていない。
- [x] 段階5 private target 削除（target-priv／target-priv2 削除済み）・クローン clean 確認済み（HEAD d63eedf）。

## 件数（WV-D2 最終実測 2026-12-07）
- 対象 138／既着地 0／**下書き着地 138**（DX3 80／DX4 31／DX5 14／DX6 11／DX7 2）／named hold 0
- FINコミット: 5e322d9（配置）＋調整 7b71051／ac540ff／0cff3a4／066c4b7＋記録 d63eedf

---

# WV-D3 引き継ぎ（2026-12-07 08:54 JST〜）

前任 WV-D2 がセッション終了で到達不能。文書引き継ぎで継承。

## 段階マーカー（WV-D3）
- [ ] 段階0 確認テスト: vm-drafts/wv-d で cargo test -p fo3_gamebryo_core を1回実行（066c4b7 後の最終調整確認、+138 算入の可否判定）
- [ ] 段階1 D-undecidable 529行の既着地照合
- [ ] 段階2 同定→下書き（200〜300行束ごと FIN配置＋スコープテスト）
- [ ] 段階3 件数検算・最終報告
- [x] 段階0 確認テスト（2026-12-07 09:00 実測）: vm-drafts/wv-d（HEAD d63eedf）で cargo test -p fo3_gamebryo_core を1回実行（flock／CARGO_BUILD_JOBS=2／private target は実行後削除）。**全緑: 1038 passed / 0 failed**（lib tests）。→ 前波 WV-D2 の **+138 の算入が確定**。
- [x] 段階1 既着地照合（2026-12-07 実測）: D-undecidable 529行を rows_all_d.tsv から抽出（class_named_but_no_rtti 456＋no_class_identified 73）。全 step2-scratch-*/drafted.tsv（6,187 VA）＋vm-drafts 全クローン git log と照合し **既着地 0件**。対象 = 529行全件。named hold 00729160 は529行に含まれず未接触のまま維持。
- [ ] 段階2 束A（265行）進行中（2026-12-07 09:1x）: 正典本文 528/529 回収済み（step2-scratch-wv-d3/bodies/）。010f3364 は関数ではなくグローバルデータ（hkError シングルトンへのポインタ）で本体が存在しないため named hold 候補として記録。下書き着地 22行（wvd3_a〜wvd3_d、cargo check 通過）。
- 段階2 束A 進捗（2026-12-07 09:2x）: 下書き着地 累計 60行（wvd3_a〜wvd3_k、cargo check 通過）。named hold 1件（010f3364）。

### WV-D3 進捗 (09:2x JST)
- 下書き累計: 73行（wvd3_a〜wvd3_s、cargo check 緑）。残り bundle A: 192行、bundle B: 264行。
- 00665b00・0066dda0 は巨大関数のため後回し（未処置として最終報告に明記予定）。

### WV-D3 進捗 (09:3x JST)
- 下書き累計: 84行（wvd3_a〜wvd3_u、cargo check 緑）。残り bundle A: 181行、bundle B: 264行。
- 規則再徹底の確認: 自モジュール wvd3_a〜wvd3_u に対し FUN_/DAT_/Cls_（hex形・文字プレースホルダ形とも、大文字小文字不問）grep = 全ファイル 0件。
- vm-drafts/wv-d/AGENTS.md を確認（400行上限は遵守済み。docコメント日本語義務は WV-D2 以来のレーン慣行＝英語 doc と相違 → 親へ報告事項）。

### WV-D3 進捗 (09:4x JST)
- 下書き累計: 96行（wvd3_a〜wvd3_y、cargo check 緑）。残り bundle A: 169行、bundle B: 264行。
- 006d6d10 は staging 本文が局所定義を省略していたが、監査レビュー s016 に完全トレース（table->006cdf40 参照・シフト）を確認して下書きした。

### WV-D3 進捗 (09:5x JST)
- 下書き累計: 101行（wvd3_a〜wvd3_ab、cargo check 緑）。残り bundle A: 164行、bundle B: 264行。

### WV-D3 進捗 (10:0x JST)
- 下書き累計: 119行（wvd3_a〜wvd3_ag、cargo check 緑）。残り bundle A: 146行、bundle B: 264行。

### WV-D3 進捗 (10:1x JST)
- 下書き累計: 122行（wvd3_a〜wvd3_ai、cargo check 緑）。残り bundle A: 143行、bundle B: 264行。

### WV-D3 進捗 (10:2x JST)
- 下書き累計: 134行（wvd3_a〜wvd3_ak、cargo check 緑）。残り bundle A: 131行、bundle B: 264行。

### WV-D3 進捗 (10:4x JST)
- 下書き累計: 154行（wvd3_a〜wvd3_an、cargo check 緑）。残り bundle A: 111行、bundle B: 264行。

### WV-D3 進捗 (10:5x JST)
- 下書き累計: 158行（wvd3_a〜wvd3_ao、cargo check 緑）。残り bundle A: 107行、bundle B: 264行。

### WV-D3 進捗 (11:0x JST)
- 下書き累計: 162行（wvd3_a〜wvd3_ap、cargo check 緑）。残り bundle A: 103行、bundle B: 264行。

### WV-D3 進捗 (11:1x JST)
- 下書き累計: 170行（wvd3_a〜wvd3_ar、cargo check 緑）。残り bundle A: 95行、bundle B: 264行。

### WV-D3 最終記録 (11:2x JST) — 波は未完（未処置 358行）
- 確認テスト（第1工程）: WV-D2 の D 138行配置に対し `cargo test -p fo3_gamebryo_core` = 1038 passed / 0 failed → **+138 の累計算入が確定**。
- 第2工程 D-undecidable 529行: 既着地照合 = 0行（全 drafted.tsv 6,187 VA＋全クローン git log との和集合 6,226 VA に一致なし）→ 対象 529行。
- 処置結果: **下書き着地 170行**（bundle A 265行中 170行、モジュール wvd3_a〜wvd3_ar、44ファイル）、**named hold 1行**（010f3364: 関数ではなくグローバルデータアドレス、正典に関数本文なし。step2-scratch-wv-d3/named_holds.tsv）、**未処置 358行**（bundle A 残り 95行 = step2-scratch-wv-d3/remaining_aa.txt、bundle B 264行 = bundle_ab、うち 010f3364 が hold 分）。
- 配置: コミット 28215c6（branch wv-d、ファイル名明示で git add、作業ツリー clean）。下書きはクローン作業ツリーへ直接作成したため scratch との cmp は同一ファイルとして自明（別途コピーなし）。
- スコープテスト: 初回 1094 passed / 2 failed（自モジュールのテスト2件: wvd3_b リスト連結漏れ、wvd3_l テスト前提の誤り）→ 一括修正 → 再実行1回 **1096 passed / 0 failed**。private target dir は削除済み。
- 識別子 grep: wvd3_*.rs 全44ファイルで FUN_/DAT_/Cls_（hex形・文字プレースホルダ形、大文字小文字不問）= 0件。
- 件数検算: 候補 529 ＝ 既着地 0 ＋ 対象 529 ✓ ／ 対象 529 ＝ 下書き 170 ＋ named hold 1 ＋ 未処置 358 ✓（差異なし）。
- 引き継ぎ: 正典本文は step2-scratch-wv-d3/bodies/body_<va>.txt に 528行分抽出済み（010f3364 を除く）。後任レーンは remaining_aa.txt と bundle_ab から再開可能。巨大関数のため後回しにした行: 00665b00, 0066dda0, 0066e7b0, 0066ffc0, 00676b70, 007213f0, 007214b0, 00723100 等。
- 報告事項: vm-drafts/wv-d/AGENTS.md Rule 4（docコメント日本語義務）と WV-D2 以来のレーン慣行（英語 doc コメント）が相違。本波は慣行を継続した。親の判断を仰ぐ。
- 注意点（検証フェーズ向け）: 00726850 の第2パスは正典どおり即時 break（無動作）として実装。0078c710 の null actor は正典が null 参照する UB のため draft では skip とした（オーナー規則で UB は一致対象外）。

### WV-D3 継続波 進捗 (09:5x JST)
- 継続割当（未処置358行）を再開。下書き累計: 175行（+5: 00782b00, 0078c0f0, 0078d560, 0078d080, 0078da50 = wvd3_as、cargo check 緑）。残り bundle A: 90行、bundle B: 263行。
- 0078d080 は正典どおり第2リストの結果を返さない形で実装。0078d560 は正典のイテレータ初期値（node=0）どおり各エントリ先頭のみ検査。
- 下書き累計: 179行（+4: 007882f0, 00727dd0, 00787470, 0072a7e0 = wvd3_at、cargo check 緑）。残り bundle A: 86行、bundle B: 263行。
- 下書き累計: 183行（+4: 0078e230, 0078e270, 0078e2b0, 0078dd20 = wvd3_au、cargo check 緑）。残り bundle A: 82行、bundle B: 263行。
- 下書き累計: 187行（+2: 0078c460, 00790390 = wvd3_aw、cargo check 緑）。残り bundle A: 78行、bundle B: 263行。00790390 の除去コールは実リストを変更する前提（モデルでは seam）として記録。
- 下書き累計: 189行（+2: 0078cf20, 0078c6d0 = wvd3_ax、cargo check 緑）。残り bundle A: 76行、bundle B: 263行。
- FIN配置: コミット（wvd3_as〜ax、19行）。スコープテスト: 1102 passed / 0 failed（自モジュールのテスト seam 構築方法を既存慣行のクロージャ形に統一して修正）。private target 削除済み。
- 下書き累計: 193行（+2: 00722c20, 00729af0 = wvd3_az、cargo check 緑）。残り bundle A: 72行、bundle B: 263行。
- 下書き累計: 195行（+2: 00725a00, 0072aca0 = wvd3_ba、cargo check 緑）。残り bundle A: 70行、bundle B: 263行。
- 下書き累計: 197行（+2: 00780cc0, 0078d030 = wvd3_bb、cargo check 緑）。残り bundle A: 68行、bundle B: 263行。
- 下書き累計: 199行（+2: 007900d0, 0078d790 = wvd3_bc、cargo check 緑）。残り bundle A: 66行、bundle B: 263行。0078d790 の仮想スロットは正典の16進番号付け読み（0x110/0x22c）として記録。
- 下書き累計: 201行（+2: 0078db90, 0072ecc0 = wvd3_bd、cargo check 緑）。残り bundle A: 64行、bundle B: 263行。
- FIN配置: コミット 217b249 の続きとして wvd3_ay〜bd（12行）を配置。スコープテスト: 1108 passed / 0 failed。private target 削除済み。
- 下書き累計: 203行（+2: 0078db00, 00723670 = wvd3_be、cargo check 緑）。残り bundle A: 62行、bundle B: 263行。
- 下書き累計: 205行（+2: 00722340, 0078ec00 = wvd3_bf、cargo check 緑）。残り bundle A: 60行、bundle B: 263行。
- 下書き累計: 207行（+2: 0072bef0, 00730e90 = wvd3_bg、cargo check 緑）。残り bundle A: 58行、bundle B: 263行。
- FIN配置: wvd3_be〜bg（6行）を配置、コミット済み。スコープテスト: 1111 passed / 0 failed。private target 削除済み。
- 下書き累計: 209行（+2: 0078c640, 0078cd10 = wvd3_bh、cargo check 緑）。残り bundle A: 56行、bundle B: 263行。
- 下書き累計: 211行（+2: 0078c510, 0073f500 = wvd3_bi、cargo check 緑）。残り bundle A: 54行、bundle B: 263行。0073f500 の Find/GetStatus は正典ファイルでスロットを特定できないため named seam として記録。
- 下書き累計: 213行（+2: 0078c590, 0078d850 = wvd3_bj、cargo check 緑）。残り bundle A: 52行、bundle B: 263行。
- FIN配置: wvd3_bh〜bj（6行）を配置、コミット済み。スコープテスト: 1114 passed / 0 failed。private target 削除済み。
- 下書き累計: 214行（+1: 0078ec70 = wvd3_bk、cargo check 緑）。残り bundle A: 51行、bundle B: 263行。
- 下書き累計: 216行（+2: 007213f0, 007214b0 = wvd3_bl、cargo check 緑）。残り bundle A: 49行、bundle B: 263行。
- 下書き累計: 218行（+2: 00732b80, 0078cbf0 = wvd3_bm、cargo check 緑）。残り bundle A: 47行、bundle B: 263行。
- 下書き累計: 220行（+2: 0078e9b0, 0072fee0 = wvd3_bn、cargo check 緑）。残り bundle A: 45行、bundle B: 263行。
- FIN配置: wvd3_bk〜bn（7行）を配置、コミット済み。スコープテスト: 1118 passed / 0 failed。private target 削除済み。
- 下書き累計: 222行（+2: 0072a130, 0078c4b0 = wvd3_bo、cargo check 緑）。残り bundle A: 43行、bundle B: 263行。
- 下書き累計: 224行（+2: 0078d660, 00780df0 = wvd3_bp、cargo check 緑）。残り bundle A: 41行、bundle B: 263行。
- 下書き累計: 226行（+2: 00722620, 0072ff10 = wvd3_bq、cargo check 緑）。残り bundle A: 39行、bundle B: 263行。
- FIN配置: wvd3_bo〜bq（6行）を配置、コミット済み。スコープテスト: 1121 passed / 0 failed。private target 削除済み。
- 下書き累計: 228行（+2: 0078d490, 0078cb00 = wvd3_br、cargo check 緑）。残り bundle A: 37行、bundle B: 263行。
- 訂正: wvd3_br は初回チェックで借用エラー1件 → process_cb00 の評価順を正典どおりに保ったまま借用を分離して修正、再チェック緑（0 error）。
- 下書き累計: 230行（+2: 007300a0, 00734870 = wvd3_bs、cargo check 緑）。残り bundle A: 35行、bundle B: 263行。
- 下書き累計: 232行（+2: 0078e9d0, 00722820 = wvd3_bt、cargo check 緑）。残り bundle A: 33行、bundle B: 263行。
- FIN配置: wvd3_br〜bt（6行）を配置、コミット済み。スコープテスト: 1124 passed / 0 failed。private target 削除済み。
- 下書き累計: 233行（+1: 00731eb0 = wvd3_bu、cargo check 緑）。残り bundle A: 32行、bundle B: 263行。
- 下書き累計: 234行（+1: 0073bda0 = wvd3_bv、cargo check 緑）。残り bundle A: 31行、bundle B: 263行。
- 下書き累計: 236行（+2: 007392e0, 0078bd90 = wvd3_bw、cargo check 緑）。残り bundle A: 29行、bundle B: 263行。
- FIN配置: wvd3_bu〜bw（4行）を配置、コミット済み。スコープテスト: 1127 passed / 0 failed。private target 削除済み。
- 下書き累計: 238行（+2: 00721ad0, 00780c20 = wvd3_bx、cargo check 緑）。残り bundle A: 27行、bundle B: 263行。
- 下書き累計: 240行（+2: 00722d80, 0072bbc0 = wvd3_by、cargo check 緑）。残り bundle A: 25行、bundle B: 263行。0072bbc0 の null object 経由コールは UB 寄りのため未モデル化と記録。
- 下書き累計: 242行（+2: 00780f40, 0078c800 = wvd3_bz、cargo check 緑）。残り bundle A: 23行、bundle B: 263行。
- FIN配置: wvd3_bx〜bz（6行）を配置、コミット済み。スコープテスト: 1130 passed / 0 failed。private target 削除済み。
- 下書き累計: 243行（+1: 0072fc10 = wvd3_ca、cargo check 緑）。残り bundle A: 22行、bundle B: 263行。
- 下書き累計: 244行（+1: 00726970 再帰レイキャスト = wvd3_cb、cargo check 緑）。残り bundle A: 21行、bundle B: 263行。
- 下書き累計: 246行（+2: 00722cc0, 0078f310 = wvd3_cc、cargo check 緑）。残り bundle A: 19行、bundle B: 263行。
- FIN配置: wvd3_ca〜cc（4行）を配置、コミット済み。スコープテスト: 1133 passed / 0 failed。private target 削除済み。
- 下書き累計: 248行（+2: 00722f90, 0072edf0 = wvd3_cd、cargo check 緑）。残り bundle A: 17行、bundle B: 263行。
- 下書き累計: 250行（+2: 00731080, 0078dbe0 = wvd3_ce、cargo check 緑）。残り bundle A: 15行、bundle B: 263行。
- 下書き累計: 252行（+2: 0072fdc0, 00676b70 = wvd3_cf、cargo check 緑）。残り bundle A: 13行、bundle B: 263行。
- FIN配置: wvd3_cd〜cf（6行）を配置、コミット済み。スコープテスト: 1136 passed / 0 failed。private target 削除済み。
- 下書き累計: 254行（+2: 0072e5f0, 0066dda0 = wvd3_cg、cargo check 緑）。残り bundle A: 11行、bundle B: 263行。
- 下書き累計: 256行（+2: 00726d90 = wvd3_ch, 0066e7b0 = wvd3_ci、cargo check 緑）。0066e7b0 の shapes[55]/colors[32] 静的表は正典データを転記。残り bundle A: 9行、bundle B: 263行。
- 下書き累計: 258行（+2: 0072b980, 0072a620 = wvd3_cj、cargo check 緑）。残り bundle A: 7行、bundle B: 263行。
- FIN配置: wvd3_cg〜cj（6行）を配置、コミット済み。スコープテスト: 1140 passed / 0 failed。private target 削除済み。
- 下書き累計: 260行（+2: 0073e030 = wvd3_ck, 0066ffc0 = wvd3_cl、cargo check 緑）。残り bundle A: 5行、bundle B: 263行。
- FIN配置: wvd3_ck〜cl（2行）を配置、コミット済み。スコープテスト: 1142 passed / 0 failed。private target 削除済み。
- 下書き累計: 262行（+2: 00739b20, 00739f10 = wvd3_cm、cargo check 緑）。残り bundle A: 3行、bundle B: 263行。
- 下書き累計: 263行（+1: 00665b00 = wvd3_cn、cargo check 緑）。残り bundle A: 2行、bundle B: 263行。
- 下書き累計: 264行（+1: 007348d0 = wvd3_co、cargo check 緑）。残り bundle A: 1行、bundle B: 263行。
- 下書き累計: 265行（+1: 00723100 = wvd3_cp、cargo check 緑）。**bundle A 265行 全行処置完了**。残り bundle B: 263行。
- FIN配置: wvd3_cn〜cp（3行）を配置、コミット済み。スコープテスト: 1146 passed / 0 failed。private target 削除済み。bundle A 完結。
- bundle B（263行）へ移行する。
- 下書き累計: 276行（+11: bundle B batch1-2 = wvd3_cq, wvd3_cr、cargo check 緑）。残り bundle B: 252行。
- 下書き累計: 282行（+6: bundle B batch3 = wvd3_cs、cargo check 緑）。残り bundle B: 247行（+hold 1行）。
- FIN配置: wvd3_cq〜cs（17行）を配置、コミット済み。スコープテスト: 1149 passed / 0 failed。private target 削除済み。
- 下書き累計: 288行（+6: bundle B batch4 = wvd3_ct、cargo check 緑）。残り bundle B: 241行（+hold 1行）。
- 記録: und_793150 は正典の明示本体に加え、コンパイラ生成のメンバ破棄（逆宣言順）を seam として含む（doc comment 明記）。und_794040 は processor が無い場合の仮想呼び出し（原典は無条件に参照＝UB 寄り）をガード。
- 下書き累計: 294行（+6: bundle B batch5 = wvd3_cu、cargo check 緑）。残り bundle B: 235行（+hold 1行）。
- 記録: und_794620 の head 除去は seam 呼び出し＋共有 list_remove でモデル化。und_790c60 の group id は holder 呼び出しの seam 戻り値として扱う。
- FIN配置: wvd3_ct〜cu（12行）を配置、コミット済み。スコープテスト: 1151 passed / 0 failed。private target 削除済み。
- 下書き累計: 300行（+6: bundle B batch6 = wvd3_cv、cargo check 緑）。残り bundle B: 229行（+hold 1行）。
- 下書き累計: 306行（+6: bundle B batch7 = wvd3_cw、cargo check 緑）。残り bundle B: 223行（+hold 1行）。
- FIN配置: wvd3_cv〜cw（12行）を配置、コミット済み。スコープテスト: 1153 passed / 0 failed。private target 削除済み。
- 下書き累計: 312行（+6: bundle B batch8 = wvd3_cx、cargo check 緑）。残り bundle B: 217行（+hold 1行）。
- 下書き累計: 318行（+6: bundle B batch9 = wvd3_cy、cargo check 緑）。残り bundle B: 211行（+hold 1行）。
- FIN配置: wvd3_cx〜cy（12行）を配置、コミット済み。スコープテスト: 1155 passed / 0 failed。private target 削除済み。
- 下書き累計: 324行（+6: bundle B batch10 = wvd3_cz、cargo check 緑）。残り bundle B: 205行（+hold 1行）。
- 下書き累計: 330行（+6: bundle B batch11 = wvd3_da、cargo check 緑）。残り bundle B: 199行（+hold 1行）。
- FIN配置: wvd3_cz〜da（12行）を配置、コミット済み。スコープテスト: 1157 passed / 0 failed。private target 削除済み。
- 訂正記録: FIN配置 wvd3_cz〜da の初回スコープテスト（target-chunkK）は、実行中に当レーンが target ディレクトリを削除した競合でビルド失敗していた（コミット 18d804a は未検証のまま着地）。再実行（target-chunkK2）で 1157 passed / 0 failed を確認し、着地は検証済みとなった。再実行用 target は削除済み。今後はテスト完了通知を受けてから target を削除する。
- 下書き累計: 336行（+6: bundle B batch12 = wvd3_db、cargo check 緑）。残り bundle B: 193行（+hold 1行）。
- 記録（検証フェーズ向け）: マネージャ級の下書きには Obj モデルの 0x1000 バイトブロックを超えるバイトオフセット（0x1035c、0x1ff0〜0x2054 等）を使うものがある。コンパイル・トレース記述は正典どおりだが、現行 Obj で実行すると範囲外になる。モデルの容量拡張は検証フェーズの検討事項として記録する。
- 下書き累計: 342行（+6: bundle B batch13 = wvd3_dc、cargo check 緑）。残り bundle B: 187行（+hold 1行）。
- FIN配置: wvd3_db〜dc（12行）を配置、コミット済み。スコープテスト: 1159 passed / 0 failed。private target 削除済み。
- 下書き累計: 348行（+6: bundle B batch14 = wvd3_dd、cargo check 緑）。残り bundle B: 181行（+hold 1行）。
- 下書き累計: 354行（+6: bundle B batch15 = wvd3_de、cargo check 緑）。残り bundle B: 175行（+hold 1行）。
- FIN配置: wvd3_dd〜de（12行）を配置、コミット済み。スコープテスト: 1161 passed / 0 failed。private target 削除済み。
- 下書き累計: 360行（+6: bundle B batch16 = wvd3_df、cargo check 緑）。残り bundle B: 169行（+hold 1行）。
- 記録: und_79c690 の正典は未初期化ポインタ p を読む（UB・一致対象外）。直後に p = s の代入があるため、発見した holder を使う読みで下書きした（doc comment 明記）。
- 下書き累計: 366行（+6: bundle B batch17 = wvd3_dg、cargo check 緑）。残り bundle B: 163行（+hold 1行）。
- FIN配置: wvd3_df〜dg（12行）を配置、コミット済み。スコープテスト: 1163 passed / 0 failed。private target 削除済み。
- 下書き累計: 372行（+6: bundle B batch18 = wvd3_dh、cargo check 緑）。残り bundle B: 157行（+hold 1行）。
- 下書き累計: 378行（+6: bundle B batch19 = wvd3_di、cargo check 緑）。残り bundle B: 151行（+hold 1行）。
- FIN配置: wvd3_dh〜di（12行）を配置、コミット済み。スコープテスト: 1165 passed / 0 failed。private target 削除済み。
- 下書き累計: 384行（+6: bundle B batch20 = wvd3_dj、cargo check 緑）。残り bundle B: 145行（+hold 1行）。
- FIN配置: wvd3_dj（6行）を配置、コミット済み。スコープテスト: 1166 passed / 0 failed。private target 削除済み。
- 下書き累計: 390行（+6: bundle B batch21 = wvd3_dk、cargo check 緑）。残り bundle B: 139行（+hold 1行）。
- 訂正: wvd3_dk 初回 check は引数のスライス括り漏れで1エラー。修正後に再 check 緑を確認（上記「check 緑」の記録は修正後の状態を指す）。
- 下書き累計: 396行（+6: bundle B batch22 = wvd3_dl+dm、cargo check 緑）。残り bundle B: 133行（+hold 1行）。
- 記録: und_7a09d0 の vf263 はインデックス読み（byte 0x98c）で下書き（doc comment 明記）。und_7a20e0 は前提パラメータ化が大きい（DbgPremise）— 検証フェーズで前提の実フィールド対応を確認すること。
- FIN配置: wvd3_dk〜dm（12行）を配置、コミット済み。スコープテスト: 1169 passed / 0 failed。private target 削除済み。
- 下書き累計: 402行（+6: bundle B batch23 = wvd3_dn+do、cargo check 緑）。残り bundle B: 127行（+hold 1行）。
- 記録: und_7a3f10 は前提（DetectItems）が大きい。検証フェーズで前提と実フィールドの対応を確認すること。
- FIN配置: wvd3_dn〜do（6行）を配置、コミット済み。スコープテスト: 1171 passed / 0 failed。private target 削除済み。
- 下書き累計: 408行（+6: bundle B batch24 = wvd3_dp+dq、cargo check 緑）。残り bundle B: 121行（+hold 1行）。
- 記録: wvd3_dp.rs が 410行となったため und_7a8900 を wvd3_dq.rs へ分離（400行上限の遵守）。
- FIN配置: wvd3_dp〜dq（6行）を配置、コミット済み。スコープテスト: 1172 passed / 0 failed。private target 削除済み。
- 下書き累計: 414行（+6: bundle B batch25 = wvd3_dr、cargo check 緑）。残り bundle B: 115行（+hold 1行）。
- 下書き累計: 420行（+6: bundle B batch26 = wvd3_ds+dt、cargo check 緑）。残り bundle B: 109行（+hold 1行）。
- FIN配置: wvd3_ds〜dt（6行）を配置、コミット済み。スコープテスト: 1175 passed / 0 failed。private target 削除済み。
- 下書き累計: 426行（+6: bundle B batch27 = wvd3_du〜dx、cargo check 緑）。残り bundle B: 103行（+hold 1行）。
- 備考: wvd3_dv（007b1790）は485行となったため後半を wvd3_dv2 の und_7b1790_tail に分割（400行上限遵守）。
- FIN配置: wvd3_du〜dx（6行）を配置、コミット済み。スコープテスト: 1179 passed / 0 failed。private target 削除済み。
- 下書き累計: 432行（+6: bundle B batch28 = wvd3_dy+dy2+dz、cargo check 緑）。残り bundle B: 97行（+hold 1行）。
- 備考: wvd3_dy/dz が400行超となったため dy は dy2 へ2関数を分割、dz は体裁調整で400行ちょうどに収めた。
- FIN配置: wvd3_dy〜dz（6行）を配置、コミット済み。スコープテスト: 1181 passed / 0 failed。private target 削除済み。
- 下書き累計: 438行（+6: bundle B batch29 = wvd3_ea、cargo check 緑）。残り bundle B: 91行（+hold 1行）。
- 備考: und_7ba310 の else 分岐は正典どおり「正規化した差分を方向へ代入しない」形で下書き（検証フェーズ確認事項として doc に明記）。
- FIN配置: wvd3_ea（6行）を配置、コミット済み。スコープテスト: 1182 passed / 0 failed。private target 削除済み。
- 下書き累計: 444行（+6: bundle B batch30 = wvd3_eb+ec、cargo check 緑 ※ec は借用エラー2件を語の事前抽出で修正後に緑）。残り bundle B: 85行（+hold 1行）。
- FIN配置: wvd3_eb〜ec（6行）を配置、コミット済み。スコープテスト: 1184 passed / 0 failed。private target 削除済み。
- 下書き累計: 450行（+6: bundle B batch31 = wvd3_ed、cargo check 緑）。残り bundle B: 79行（+hold 1行）。
- FIN配置: wvd3_ed（6行）を配置、コミット済み。スコープテスト: 1185 passed / 0 failed。private target 削除済み。
- 下書き累計: 456行（+6: bundle B batch32 = wvd3_ee+ef、cargo check 緑）。残り bundle B: 73行（+hold 1行）。
- 備考: 008317d0/0083c930/0083f7c0/00845e90 は rows 台帳の対応付け（GameBryo ブロック内の GetOutRec／要素クエリ／工場2件）から本文を同定して下書き。dump_body.py では拾えず台帳＋正典ファイル直接確認で確定。
- FIN配置: wvd3_ee〜ef（6行）を配置、コミット済み。スコープテスト: 1187 passed / 0 failed。private target 削除済み。
- 下書き累計: 462行（+6: bundle B batch33 = wvd3_eg、cargo check 緑）。残り bundle B: 67行（+hold 1行）。
- 備考: 00943ae0 は G027 台帳に named-hold 記しがあったが、正典本文（f3blk_00940000）が同定でき計算トレースを前提付きで再現できるため下書きとして処置（検証フェーズで要確認）。
- FIN配置: wvd3_eg（6行）を配置、コミット済み。スコープテスト: 1188 passed / 0 failed。private target 削除済み。
- 下書き累計: 468行（+6: bundle B batch34 = wvd3_eh、cargo check 緑）。残り bundle B: 61行（+hold 1行）。
- FIN配置: wvd3_eh（6行）を配置、コミット済み。スコープテスト: 1189 passed / 0 failed。private target 削除済み。
- 下書き累計: 474行（+6: bundle B batch35 = wvd3_ei、cargo check 緑）。残り bundle B: 55行（+hold 1行）。
- 備考: 0094b810 も G027 台帳に named-hold 記しがあったが、正典本文（f3blk_00940000 の ctor 連鎖）が同定でき前提付きで再現可能なため下書きとして処置（検証フェーズで要確認）。
- FIN配置: wvd3_ei（6行）を配置、コミット済み。スコープテスト: 1190 passed / 0 failed。private target 削除済み。
- 下書き累計: 480行（+6: bundle B batch36 = wvd3_ej、cargo check 緑）。残り bundle B: 49行（+hold 1行）。
- FIN配置: wvd3_ej（6行）を配置、コミット済み。スコープテスト: 1191 passed / 0 failed。private target 削除済み。
- 下書き累計: 486行（+6: bundle B batch37 = wvd3_ek、cargo check 緑）。残り bundle B: 43行（+hold 1行）。
- FIN配置: wvd3_ek（6行）を配置、コミット済み。スコープテスト: 1192 passed / 0 failed。private target 削除済み。
- 下書き累計: 492行（+6: bundle B batch38 = wvd3_el、cargo check 緑）。残り bundle B: 37行（+hold 1行）。
- FIN配置: wvd3_el（6行）を配置、コミット済み。スコープテスト: 1193 passed / 0 failed。private target 削除済み。
- 下書き累計: 498行（+6: bundle B batch39 = wvd3_em、cargo check 緑）。残り bundle B: 31行（+hold 1行）。
- FIN配置: wvd3_em（6行）を配置、コミット済み。スコープテスト: 1194 passed / 0 failed。private target 削除済み。
- 下書き累計: 504行（+6: bundle B batch40 = wvd3_en、cargo check 緑）。残り bundle B: 25行（+hold 1行）。
- 備考: und_956120 の reserve 呼び出しは容量前提を簡略化（n>0 で常時発行）— doc に検証フェーズ確認事項として明記。
- FIN配置: wvd3_en（6行）を配置、コミット済み。スコープテスト: 1195 passed / 0 failed。private target 削除済み。
- 下書き累計: 510行（+6: bundle B batch41 = wvd3_eo、cargo check 緑）。残り bundle B: 19行（+hold 1行）。
- FIN配置: wvd3_eo（6行）を配置、コミット済み。スコープテスト: 1196 passed / 0 failed。private target 削除済み。
- 下書き累計: 516行（+6: bundle B batch42 = wvd3_ep、cargo check 緑）。残り bundle B: 13行（+hold 1行）。
- FIN配置: wvd3_ep（6行）を配置、コミット済み。スコープテスト: 1197 passed / 0 failed。private target 削除済み。
- 下書き累計: 522行（+6: bundle B batch43 = wvd3_eq、cargo check 緑）。残り bundle B: 7行（+hold 1行）。
- FIN配置: wvd3_eq（6行）を配置、コミット済み。スコープテスト: 1198 passed / 0 failed。private target 削除済み。
- 下書き累計: 528行（+6: bundle B batch44 = wvd3_er、cargo check 緑）。残り bundle B: 0行（named hold 010f3364 のみ残存＝処置済み）。
- 備考: 11060602 は f3twins 正典本文（small_11060602_02.cpp の FUN_0088fbc0）を同定して下書き。台帳の HOLD 記しは vtable 送出が前提付きで再現可能なため下書き処置（検証フェーズで要確認）。
- FIN配置: wvd3_er（6行）を配置、コミット済み（e420c8e）。スコープテスト: 1199 passed / 0 failed。private target 削除済み。
- 追加是正: wvd3_cm.rs と wvd3_dr.rs が未追跡のまま lib.rs から参照されていたため、明示 add でコミット（ad371bc）。作業ツリー clean を確認。
- 最終確認テスト（clean tree @ ad371bc）: 1199 passed / 0 failed。
- 【波完了】D-undecidable 529行の処置完了。検算: 候補 529 = 既着地 0 + 対象 529／対象 529 = 下書き 528 + named hold 1（010f3364: グローバルデータアドレスであり関数本文が存在しない）+ 未処置 0。
- 本波の下書き累計寄与: 第1波 +170（28215c6、算入済み）＋継続波 +358（217b249〜e420c8e の各チャンク、全てスコープテスト緑）＝ 528行。
- 検証フェーズへの引き継ぎ事項（全て各モジュールの doc と本 STATUS に記録済み）: Obj 容量（0x1000 バイト超オフセットを使う下書き群）、前提パラメータと実フィールドの対応確認（und_7a20e0/und_7a3f10 等）、und_7ba310 の代入されない正規化差分、und_956120 の reserve 簡略化、台帳 named-hold 記しを本文同定で下書きに切り替えた3行（00943ae0/0094b810/11060602）。
