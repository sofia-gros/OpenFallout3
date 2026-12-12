# S2-RA-88 STATUS — 独立再照合 (VV-76 一致342行)

- 開始: 2026-12-07 22:25 JST / 完了: 2026-12-07 (RA-88 最終版)
- 対象: src/f3staging/f3blk_00bc0000_o2.cpp / VV-76 が「一致」とした 342行 (wv-b03 271, b137 63, reatk 8)
- 方法: 一次記録を鵜呑みにせず、台帳 (audit/chunks) の正典トレースと f3_decomp 本文を自分で読み、実ソースから抽出した下書き本体と要素単位（条件式原文、代入/計算順、呼出順、定数と型）で照合。reatk 8行は正典本文の全文照合。
- 成果物: ~/workspace/openfallout3/ra-88/verdicts.tsv（全342行、VA 重複なし）

## 判定集計（全342行）
- PASS: 337
- MISMATCH: 5
- 保留: 0

## MISMATCH 5行（修正仕様は verdicts.tsv に全量記載）
1. 00bd4200 msg_dispatch (reatk): case37 の再投稿条件の取り違え（正典はスレッドオブジェクト DAT_0116d138 の有無、下書きは引数サウンドの有無）。types24/25 の else 経路で正典は RefreshVolume が実質2回（SetFlagAndApplyValue 内蔵＋明示）、下書きは1回（状態結果は同一、呼出回数が相違）。
2. 00bd8f90 target_update (reatk): 精度差。正典は span = unk13c - unk140 を f32 減算してから double 化（unk13c/unk140 は float 宣言、DAT_00dc8088 は extern double）、ゲート比較も f64 のまま。下書きは f64 減算し、積を f32 に丸めてから比較。
3. 00bd9640 position_update (reatk): 精度差。閾値 (unk13c - unk140) * 0.25 + unk140 と fabs 判定の減算を正典は f32 で行う。下書きは f64 減算。
4. 00bdccc0 fill_matrix_noise (wv-b03): 精度差。正典本文は double noise = FUN_00be54b0() * scale * DAT_00de73d0（前段の float 積は f32 丸め）かつ加算を f64 で行い格納時に f32 化。下書きは積を f64 通しにし、noise を f32 に丸めてから f32 加算（二重丸め）。
5. 00bc04d0 project point (b137): 精度差。正典の正規化 FUN_00ba95b0 は sum(f32) → inverse = 1.0f/(float)sqrt((double)sum) → 成分へ乗算。下書きは f32 sqrt の len で各成分を除算。

## 保留
- なし。候補だった 00bca0b0 destroy_inflate_file は、畳み込まれた ~InflateFile 本体を正典本文で直接確認でき（state あれば FUN_00b9d230＋解放、buffer あれば解放）、下書きの追加解放と一致したため PASS。

## テスト（RA-88 が自分の手で実行、ログ裏付けあり）
VM 上、flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR（~/workspace/openfallout3/ra-88/target-test、終了後削除済み）で実行。ログは ~/workspace/openfallout3/ra-88/ に保存。
- wv-b03 (step2-scratch-wv-b03/crate): 148 passed, 0 failed — test-wv-b03.log
- reatk (step2-scratch-reatk-b1-bc0000/crate): 84 passed, 0 failed — test-reatk.log
- b137 (vm-drafts/b137/crates/fo3_gamebryo_core): 1013 + 44 = 1057 passed, 0 failed — test-b137.log
- 合計 1289 passed, 0 failed

## 備考
- PC は一切触っていない（接続障害中の指示どおり）。作業ファイルは ~/workspace/openfallout3/ra-88/ 配下のみ。
- 実行リスク確認による停止は発生しなかった。
