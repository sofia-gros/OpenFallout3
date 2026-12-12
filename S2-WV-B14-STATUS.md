# S2-WV-B14 — STATUS（下書き専任レーン、wave-B-14）

対象 canon: f3blk_00660000_o2.cpp（ledger-G016）。候補リスト: step2-scratch-recount/wave-B-14.tsv。
配置先: vm-drafts/wv-b14（branch wv-b14、HEAD da77641、clean・identity 設定済み、コーディネーター確認済み）。

## 既着地照合（全クローン走査の完全形、実測）
- 候補: **343**
- 照合ソース: 全 step2-scratch-*/drafted.tsv（ヒット0）、全 step2-scratch-*/implemented*.json（ヒット0）、vm-drafts 全293クローンの git log --all（0066関連ヒット: b122 の B122 統合＋scroll fix、reatk-r5 の33件配置）、全 S2-*-STATUS.md の VA 走査、STEP2-STATUS の着地記録。
- 既着地: **99** — 内訳: NEXTWAVE-B122 実装84（部分実装 00661490 は未着地として対象に含む）、REATK-R5 15。
- 備考: GEN-ACC-5 の定数7件・F4-N5B/N6A の dtor 6件・F4-N5A の6件・MECH-TJ 0067f3e0・B010 の G016:10/320 は候補集合に含まれず（既に flip 済み等で候補外）。B122 の保留261件のうち候補内 236 件は未着地＝本波の対象。
- 確定対象: **244**（step2-scratch-wv-b14/targets.tsv）

## 進捗
- [x] 既着地照合・対象確定（244）
- [x] 正典本文回収（244件全件、bodies/ に抽出済み）
- [x] 下書き完了: **242件**（m01〜m16、step2-scratch-wv-b14/drafted.tsv に VA→モジュール::関数を記録）
- [x] named hold: **2件**（00668c30、00668760 — MSVC STL std::string::replace 内部実装。ゲームロジックではなく MSVC STL 内部状態依存のため書けない。named_holds.tsv に記録）
- [x] 対象244 = 下書き242 + 保留2 で全件会計済み。逆コンパイル由来識別子 grep（FUN_/DAT_/Cls_）= 0。
- [x] FIN配置（クローン vm-drafts/wv-b14、配置先 fo3_ui::wv_b14、スクラッチとバイト同一を cmp で確認）
  - 配置コミット: **da7bfac**
  - 調整コミット（テストのパス書き換え wv_b14_draft:: → fo3_ui::wv_b14::）: **48224fa**
  - 修正コミット（コンパイルエラー4件一括: trait キーワード、flags デリファレンス、close_menu シーム型）: **69b3a96**
  - 修正コミット（テスト内クロージャ借用エラー2件）: **84a63e0**
- [x] スコープテスト（fo3_ui、flock + private target）: **全通過 — lib 450 + 統合 1 + 2 + trace期待値 18 + 0 = 471 passed / 0 failed**
- [x] 後片付け: private target（fin-target）削除済み、クローン clean 確認済み。
- 備考1: 初回のスクラッチ側事前コンパイル確認は実行ディレクトリ誤り（クレート直下でなく scratch ルートで実行）で未実施のまま配置に進んだが、配置先クレートでのスコープテストで同一コード＋同一テストが全通過したため検証はそちらで完結している。
- 備考2: 配置モジュールのうち m02（452行）・m09（436行）・m12（890行）・m14（422行）・m15（577行）・m16（516行）がリポジトリ AGENTS.md の400行上限を超過。親指示の「スクラッチとバイト同一配置」を優先したため分割していない（要否はコーディネーター判断）。
