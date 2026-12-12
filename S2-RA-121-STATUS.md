# S2-RA-121 状態 (RA-121 / f3blk_00640000_o2.cpp VV-113修正29行の独立再照合)
- 開始・完了: 2026-12-08。判定者≠実装者。VV-113の修正内容・テスト結果・記録は主張として扱い根拠にせず、正典本文 (f3_decomp/src/f3staging/f3blk_00640000_o2.cpp) を直接読み要素トレースで突合。
- 出力: ~/workspace/openfallout3/ra-121/verdicts.tsv (29行)。
- 結果: **PASS 21 / 条件付きPASS 7 / MISMATCH 1 / 保留 0**。

## MISMATCH 1件
- 0065e9f0: 対象大域は正典で float 宣言 (本文27687行)。正典の加算代入は double和を float へ丸めて格納するが、実装は global_advance を f64 保持し丸めず蓄積 → 繰り返しで格納値と次回 prop 値がずれる。修正仕様は verdicts.tsv 参照。RA-120仕様自体が格納幅を落としていた点も指摘。

## 条件付きPASS 7件 (条件は verdicts.tsv 根拠欄)
- 00647f30 / 0065a4a0: 角度係数 const double の値が seam 未証明。
- 006578d0 / 00658bf0: 係数定数 FUN_00e061d0 相当の値が seam 未証明。
- 0065a680: const double 群 (C1/C2/C3・z加算) の値が seam 未証明。
- 0065e350: 閾値 const double と measure 結果が seam 未証明。
- 00649f60: seam入力 head_after は「除去後 messages.item (=正典 FUN_00421610 本体により一致message自身)」を供給する契約でのみ一致。VVのテストが使う異なる見出し値は正典到達不能 — seam契約の明記が必要。

## 重点確認の結果 (全て自分の目で正典確認)
- VV-113の「仕様と正典の食い違い・正典優先」4件は全て正典側が正しい: 00649e40 stamp は category後・append直前 (RA仕様が誤り)、006447b0 係数大域は float宣言で積は double未丸め、0065a680 tile trait は double戻り、0065e180 除数大域2件は int宣言。
- 00657d50 捏造除去は妥当 (stream読取の実経路が生産者、seam入力化は折り畳みとして一致、rank比較も unsigned化済み)。
- 00654490 の nullマーカー扱いは整合的 (選択null+trait有のtake分岐は正典側 null参照=未定義範囲で一致対象外、定義済み範囲は正典通り)。

## 命名監査
- 対象範囲内の移植コード・コメントに FUN_/DAT_/Cls_ 由来識別子は無し (VVが除去した m5/m6分も確認)。
- m4.rs:605 の DAT_ コメント (00656640・対象範囲外) は残存を確認 — 申し送り事項は未解消、次レーンで除去を推奨。

## テスト
- 判定根拠には使用していない。自レーンの cargo test は未実測: このVMのシェルPATHに cargo が無く (env: cargo: No such file or directory)、実行できなかった。ログは ra-121/test.log に残置。VV-113申告の49件合格は主張として扱い未検証。
- FULLTEST は実行していない (オーナー停止指示中)。PC側ツリー・凍結ペイロード未接触。作業ファイルは ra-121/ 配下のみ (target dir は作成されなかった)。
