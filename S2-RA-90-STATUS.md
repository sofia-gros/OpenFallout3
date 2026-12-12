# S2-RA-90 状態 (VV-81 処理26行の独立再照合) — 完了

開始: 2026-12-07 22:40 JST / 完了: 2026-12-07 23:0x JST
対象: 正典ファイル f3blk_00bc0000_o2.cpp の VV-76 不一致26行
原典同一性: VM解析コピー Fallout3.exe md5 = cca1519163124089e768cfe336c416a5 (work/p3 と playercam-work の2コピーで一致を確認)
方法: 正典本文を自分で抽出 (ra-90/canon/*.txt)、バイナリは自前で逆アセンブル、テストは自分の手で再実行。VV-81/VV-76 の記録は判定根拠に使っていない。

## 判定集計: PASS 26 / MISMATCH 0 / 保留 0
全行分は ra-90/verdicts.tsv。

## 特に厳密に確認した点の結果
1. **00bc8f60「変更なし」は正しい (PASS)**: 正典本文 10346-10371 で unk2C=1 は if(value>0) の外側。バイナリ 0xbc8f60 (ファイルオフセット 0x7c8360) を自分で逆アセンブルし、0xbc8f78 の jbe が割当て call を飛ばして 0xbc8f88 (mov [esi+0x2c],1) へ合流することを確認。**VV-76 の一次仕様が誤り**で、現行下書きが正典・バイナリ双方と一致。
2. **00bdf740 の型**: 正典構造定義は本文 32827-32829 の FaceRegionEntry { float value; } — 仕様の「u32」が誤り、VV-81 の f32 採用が正典。00bc97a0 の cached 経路も本文 28351-28402 で自分で確認: 即 false は「gate 通過+ハッシュ一致かつ FUN_00bc8d10 が真」の場合のみで、gate 失敗時は二分探索へ進む — VV-81 の読みが正典通り。
3. **divergent 4件 (00bcb240/00bcb7c0/00bde750/00bdf740)**: 併置実装のトレース自体は4件とも正典と要素単位で一致 → PASS。「実ファイル先頭との対応 (マジック分オフセット等)」は各行のトレースに含まれる要素ではなく呼び出し側の配線事項として分離記録した (verdicts.tsv に明記)。統合時に呼び出し側で確定すべき残件として残るが、行判定は妨げない。
4. **BSA 検索中核 (95f0/97a0/99d0)**: キャッシュ+二分探索+パス検証の順序・条件を本文と要素単位で照合し全て一致。
5. **/255.0 系3行 (5520/5570/58c0)**: u8 全256値で f32 経路と f64→f32 経路の結果が同一であることを自分でも全数検証 (差分ゼロ) — 値レベルの判別力は原理的に無いことを確認の上、計算トレース (f64 除算→f32 化) で判定し3行とも PASS。

## テスト実測 (自分の再実行、ログは ra-90/test-*.log、専用 target は終了後削除済み)
- wv-b03 スクラッチ: **166 passed / 0 failed** (ra-90/test-wvb03.log)。VV-81 の報告 137 と件数が違うが、これは自分の実測値。対象判別テスト (quad_rotation_unit_factor, curve_index_uses_double_product, spawn_only_above_chance, spawn_raise_uses_double_intermediates, collect_passes_hashes_and_frees_array, lazy_buffer_ready_set_even_without_allocation, lookup 系4件, dispatch_forwards_callback_token, speed_elapsed_product_wraps_32bit, convert 系2件) は全て個別に ok を確認。
- b137 (fo3_gamebryo_core): **1013 + 45 passed / 0 failed** (ra-90/test-b137.log)。seam_arguments_forwarded、test_attenuation_8580 (入力 9977 → 61539 の判別値含む) の ok を確認。
- BASE (fo3_bsa + fo3_render): **18 + 74 + 1 passed / 0 failed** (ra-90/test-base.log)。canon_archive 6件・facegen canon_layout 2件の ok を確認。※初回実行はサービス再起動で中断されたため再実行した (2回目の完走結果が上記)。

## 備考
- PC には一切触れていない。作業ファイルは ra-90/ 配下のみ。
- 実行リスク確認による停止は発生しなかった。
