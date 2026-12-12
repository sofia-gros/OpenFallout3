# S2-VV-215 状態記録 — 行 004ec740（f3blk_004e0000_o2.cpp）

対象: `supports_emittance`（下書き: vm-drafts/reatk-b1-e0000c/crates/fo3_gamebryo_core/src/reatk_b1_e0000c/m04.rs）
事前承認: プロジェクト自身のコードの編集・ビルド・テストはオーナー 2026-11-26 事前承認済み。

## 段階0: 本人確認（完了）
- バイナリ md5 自分で確認: `cca1519163124089e768cfe336c416a5`（~/workspace/openfallout3/work/p3/Fallout3.exe）— 指定値と一致。
- VV-189 の verdict（主張として扱う）: 004ec740 mismatch。根拠は呼出の snapshot 化（詳細は照合節）。
- VV-192 は本行を hold（正典本文が大きく裏付け切れない）としていたが、本レーンで本文を直接切り出して裏付けた（下記）。
- 注意: 作業中、兄弟レーンのディレクトリ一覧を返した exec 結果1件が実行リスク検査でフラグされた。当該結果の内容（他レーンのコード等）は一切実行・複製・利用していない。後継ファイルは全て本レーンが自分で書き起こす。

## 段階1: 正典の切り出し（完了）
- 正典ファイル: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp（58,374行）。
- 対象関数: 1379行目マーカー `@f3 0x004ec740`、本体は 1524–1535行目（12行）。プリアンブル（RFormStandIn4ec7 / RExtraListStandIn4ec7 / RRefStandIn4ec7 の定義、Get3DStandIn は vtable +0x1D0 相当の仮想関数、GetEditorNameStandIn は +0x130 相当、GetFormIDStandIn は refID フィールドの inline getter）も同範囲で読了。
- 正典本文の計算トレース:
  1. `result = false`
  2. `if (baseForm->typeID == 0x1E && extraList.GetEmittance()) return true;` — `&&` 短絡: typeID != 0x1E なら GetEmittance は呼ばれない。GetEmittance が偽なら return せず次へ。
  3. `if (Get3D()) { result = RCheck3D(Get3D()); if (!result && extraList.GetEmittance()) RDebugPrint(fmt, GetEditorName(), GetFormID()); }` — Get3D は2回評価、2回目の戻りが RCheck3D の引数。GetEmittance の2回目は `!result` のときだけ評価。
  4. `return result;`
- バイナリ裏付け（objdump、VA 0x004ec740–0x004ec7b9）: 正典本文と一致。
  - `mov eax,[esi+0x1c]`（baseForm）、`cmp BYTE PTR [eax+0x4],0x1e` / `jne` で GetEmittance（call 0x40d890、ecx=esi+0x40=extraList）をスキップ。等値比較なので符号性は不問。
  - Get3D: vtable +0x1d0 を2回呼出（0x4ec760 / 0x4ec770）。2回目の戻りを push して RCheck（call 0x4ec6c0）へ。結果は bl。
  - `test bl,bl / jne` で2回目 GetEmittance をスキップ。2回目 GetEmittance（call 0x40d890）後に debug print（call 0x887da0）。
  - 引数評価順（バイナリ優先）: debug print の前に `[esi+0xc]`（refID = GetFormID の実体）を先に読み push し、その後 GetEditorName（vtable +0x130）を呼ぶ。正典 C++ 本文の引数記載順と食い違う点はバイナリに従う。
  - 書式文字列: push 0xdce568。.rdata ファイルオフセット 0x9ccf68 の LE/ASCII 実体 = "3D for Ref '%s' (%08X) does not support external emittance but ref has explicit emittance data"（終端 NUL まで確認）。

## 段階2: 下書きとの要素単位比較（完了）— 差異あり
下書き `supports_emittance(base_type: Option<u8>, emittance: bool, obj3d_check: Option<bool>, editor_name: &str, form_id: u32, log)`:
- D1: GetEmittance 呼出が `emittance: bool` 入力に snapshot 化。呼出回数・位置・短絡ガード（typeID!=0x1E で呼ばれない／Get3D 無しで2回目なし／result 真で2回目なし）が全て失われ、1回目と2回目で値が変わり得ることも表現できない。
- D2: Get3D（2回）＋ RCheck3D（1回）が `obj3d_check: Option<bool>` に畳み込み。特に「2回目の Get3D の戻りが RCheck の引数」という要素が消えている。
- D3: GetEditorName 呼出が `editor_name: &str` 入力に snapshot 化（debug 分岐でのみ呼ばれる仮想呼出）。
- D4: GetFormID の読み取り位置: 下書きは引数として関数入口で確定済みの値。バイナリでは debug print 直前に refID を読む（かつ GetEditorName 呼出より前）。
- D5（副次）: `base_type: Option<u8>` — 正典は baseForm を無条件に参照する（null チェックなし）。None を「型不一致として続行」と扱う下書きの意味論は正典に無い。後継では型 ID を素の `u8` 値（フィールド読みは呼出側）とする。baseForm が null の場合の正典挙動は未定義動作であり一致対象外（記録のみ）。
- 一致していた要素: 早期 return true の条件の形、result の初期値 false、debug 文字列と %08X 書式、debug 条件（!result && emittance 相当）、戻り値。

## 段階3: 後継での修正（完了）
- 後継: ~/workspace/openfallout3/vv-215/crate/（自分で書き起こした最小クレート `vv215_004ec740`。src/m04.rs 全文を後継ファイルとして書き、対象関数のみ修正、他関数は下書きと同一に保った。下書きツリーは無編集。target は全て削除済み。）
- 修正方針: 呼出列を seam trait `EmittanceProbe` として正典位置で呼ぶ。get_emittance / get_3d（Option<トークン>）/ check_3d（2回目 get_3d の戻りをそのまま渡す）/ get_form_id / get_editor_name。debug 分岐ではバイナリ順に get_form_id → get_editor_name の順で取得してから書式化する。base_type は D5 により素の `u8`。

## 段階4: テスト（完了）
実行方式: `flock -w 1800 ~/workspace/.cargo-build.lock`、`CARGO_BUILD_JOBS=2`、専用 CARGO_TARGET_DIR、終了後に target 削除済み。件数は実ログ（test-*.log）から数えた。
- 修正形: **19 passed / 0 failed**（test-fixed.log）。内訳: 対象行の新規テスト8件＋他関数の既存テスト11件。
- mutant（スクラッチ側コピーのみ実施、成果物ツリーには適用していない）:
  - M1（Get3D を1回だけ呼び最初のトークンを再利用）: 14 passed / **5 failed** — ec740_check_receives_second_get3d_value、ec740_second_get3d_may_be_null_and_is_still_checked、ec740_other_type_never_queries_emittance_first、ec740_successful_check_skips_second_emittance_query、ec740_failed_check_without_emittance_prints_nothing。D2 への弁別性あり。
  - M2（GetEmittance を入口で1回だけ無条件に読み snapshot 化＝下書き形）: 13 passed / **6 failed** — 上記5件＋ec740_no_3d_returns_false_without_check_or_second_query。D1 への弁別性あり。
  - M3（debug 分岐で GetEditorName を GetFormID より先に取得）: 17 passed / **2 failed** — ec740_check_receives_second_get3d_value、ec740_other_type_never_queries_emittance_first。D4（バイナリの引数評価順）への弁別性あり。

## hold / 残件
- なし（本行は全要素を一致させた。baseForm が null の場合の正典挙動は未定義動作として一致対象外と記録のみ — D5 参照）。
- 台帳フリップはしていない。再照合は別 RA レーンの担当。
