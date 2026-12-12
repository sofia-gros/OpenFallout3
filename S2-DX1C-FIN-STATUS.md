# S2-DX1C-FIN-STATUS (DX1C-FIN-RET)

## 着手確認
- 統合先クローン ~/workspace/openfallout3/vm-drafts/dx1c: HEAD da77641（ブリーフ想定と一致）、branch dx1c、クリーン、identity sofia-gros <sofiagros4@gmail.com> 設定済み。再確認済み、相違なし。
- スクラッチ実パス: step2-scratch-dx1c/crate/src/（ブリーフ記載の src/ 直下ではなく crate/ 配下に実在）。

## grep 独立検証（PLACEMENT 主張 vs 実測）
- 全モジュール j1〜j7 が crate::model を使用: 実測一致（j1_core/j2_detect/j3_package/j4_interact/j5_travel/j6_eat/j7_dispatch 全件にヒット。加えて layout.rs・tagged.rs 自身も model を参照）。
- j3 を除く全モジュールが crate::tagged::tagged を使用: 実測一致（j1,j2,j4,j5,j6,j7 のみ）。
- j2_detect が crate::j1_core::trunc_i64 を使用: 実測一致（j2_detect.rs:6 の1件のみ）。
- crate::layout の参照は j3 のテストモジュールのみ（src 本体なし）: 実測一致（j3_package.rs の #[cfg(test)] mod tests 内 use crate::layout::HIGH_PROCESS; のみ。他は layout_tests.rs 自身の use crate::layout::*;）。
- 禁止識別子 grep（FUN_/DAT_/Cls_/GlobalObjectO2、小文字 fun_/dat_ 含む）: スクラッチ全ファイル 0 件。

## 共有ファイルの扱い（コーディネーター裁定の実施）
- PLACEMENT は model/layout/tagged を「配置済みのため再配置不要」とするが、BASE（本クローン）には存在しないため、DX1B-FIN 先例の命名で本クローンにも配置する:
  model.rs→process_model.rs、layout.rs→process_vtable_layout.rs、layout_tests.rs→process_layout_tests.rs、tagged.rs→process_named_seams.rs。
- 実測: scratch model.rs は DX1/DX1B の process_model.rs とバイト同一。layout.rs/tagged.rs は DX1B 配置分とパス書き換え行（crate::model→crate::process_model）のみ相違し、内容は同一系統。先行クローン分との重複は統合ツリー／ステージング側で解消される事項として開示する。

## マーカー: 配置
（以下、配置時に追記）

## 配置結果
- 配置11ファイル全件バイト同一（cmp/sha256 検証 OK）: process_gate_use.rs / process_detect.rs / process_procedure.rs / process_dialogue.rs / process_travel.rs / process_eat.rs / process_dispatch_loop.rs + 共有 process_model.rs / process_vtable_layout.rs / process_layout_tests.rs / process_named_seams.rs。
- 集約は行っていない（PLACEMENT の分割はファイル単位でクリーン、配置後の crate:: 参照は全て解決可能）。
- lib.rs 登録: 上記モジュール宣言＋ #[cfg(test)] mod process_layout_tests; を末尾に追加（DX1B 先例形式）。

## マーカー: コミット前
- 配置コミット: bfa95bb（バイト同一配置＋lib.rs 登録）
- 調整コミット: d92295a（パス書き換え: crate::model→crate::process_model 16件、crate::tagged→crate::process_named_seams 6件、crate::layout→crate::process_vtable_layout 2件、crate::j1_core→crate::process_gate_use 1件、計25行・10ファイル）。テストモジュール内 use（j3 の #[cfg(test)]、process_layout_tests）も配置先名で解決する必要があるため書き換え対象とした（DX1B 先例と同処理、全て開示）。
- 禁止識別子 grep: 配置した自作ファイル11件で 0 件（コード・コメント両方）。

## マーカー: テスト
（実行後に追記）
- 試行1回で成功（失敗試行なし）。flock 1回取得（要求 2026-12-06T21:39:15Z / 取得 同時刻 / 解放 21:40:18Z、ログ: vm-drafts/dx1c-fin-flock.log）。
- cargo check --offline --tests -p fo3_gamebryo_core: CHECK_EXIT=0（yanked pin-project-lite には当たらず、兄弟 Cargo.lock の一時コピーは不使用）。
- cargo test --offline -p fo3_gamebryo_core: TEST_EXIT=0、1034 passed / 0 failed（lib テスト一式。DX1C 分の21件を含む。ログ: vm-drafts/dx1c-fin-test.log）。hk_string_ptr の失敗なし（言及自体なし）。
- 私有 CARGO_TARGET_DIR (.dx1c-target) と cargo が生成した Cargo.lock は使用後削除済み。作業ツリー clean。
- コミット: 配置 bfa95bb / 調整 d92295a（HEAD）。

## 申し送り（継承・検証フェーズへ）
- タグシーム69種（MAPPING §3、タグ1〜79のうち本群使用分）: 実シーム配線時にタグ→実アドレス対応付けが必要。
- UB: 0073e740 の null actor 参照は正典 UB のため再現対象外。actor トークン 0 のとき早期 return で代替済み。
- モデリング注記: j4（process_dialogue）の speaker 判定はトークン一致、j7（process_dispatch_loop）case 22 の again 扱いは正典どおり不変（ループ継続）。
- 保持事項: 0073c620 の到達不能分岐（maximum >= total）を保持、007362e0 の未使用 delay 局所変数を保持、0073cf20 の候補ループ条件（counter==0 は全候補を通じて真）を保持。
- 相互呼び出しは「データモデル化（既定）」のまま配線していない（捏造配線なし）。検証フェーズへ個別に申し送る。
- named_holds 8件は DX1D 以降の対象（本配置の対象外）。
