# S2-RA-163 状態（独立再照合: f3blk_00600000_o2.cpp VV-150修正8行）

- 開始: 2026-12-08 09:43 JST / 完了: 2026-12-08
- バイナリ md5 自分で確認: cca1519163124089e768cfe336c416a5 ✓
- 判定済み: **8 / 8（全行完了）**
- 内訳: **PASS 8 / MISMATCH 0**
- 成果物: `~/workspace/openfallout3/ra-163/verdicts.tsv`（8行: VA／判定／根拠）

## 自分で実施した証拠
- 逆アセンブル（全て自前 objdump）: 0x600070（0x600103 movw $0xec,0x18 ctor / 0x60012f orw $1,0x18 同一オブジェクト・無条件）、0x601de0（push $0xb8=184→call 0x89ec10、本体 0x600ff0 先行・flag&1 条件）、0x603740（push $0xbc=188）、0x603c60（slot 0x98: standalone 0x603cdb・0x603d5f の2回、GetObj 内包 0x603ce7・0x603d38）、0x604aa0／0x604cd0／0x605d50（fldl -2.0・fmull 3.0 の double 定数→fstps f32、y は中間 f32 格納なしの広幅蓄積→fstps）、0x605ed0（末尾 0x605f68-72: [ebx+0x18]=-1、[ebx+0x1c]=-1、byte[ebx+0x40]=0 の順）、0x606bc0（0x606c8d fsts parameter、0x606ca7 fldl -2.0、0x606cb1 fmull 3.0）
- .rdata LE 自前デコード（.rdata VA 基準 0xD9B000／raw 0x999a00 で換算）: 0xe035c0 off 0xa01fc0 "%.0f" / 0xdc0cd0 off 0x9bf6d0 "%.1f" / 0xdc0ccc off 0x9bf6cc "%d" / 0xe035c8 off 0xa01fc8 "--" / 0xe035cc off 0xa01fcc "%s (%i/%i)" / 0xe026f8 double -2.0 / 0xdc8050 double 3.0
- 正典 sizeof 自前計算: 00601de0 は unk00..unkB4 = 46×4 = 184、00603740 は unk00..unkB8 = 47×4 = 188
- Hermite y の数値検証（自前再計算）: VV-150 の弁別入力で広幅（f64）蓄積は両加算順とも -697382.8125、f32 連鎖は -697382.75。バイナリ 0x604cd0 は中間格納のない広幅蓄積であり、修正の double 蓄積が正しい側。先頭2項の順序差は FP 加算の可換性により同値で、結合法則上の順序は一致。
- 差分範囲: diff -rq を自分で実行 — 変更は対象8行のファイル（band_d／band_e2／held_dtors／band_b／band_c／measured_b／g5_card）＋対応テスト（tests_d の touch 回数 4→2 は正典・バイナリの standalone 2回に合致、tests_b の parameter 列アサート、tests_all の弾薬書式、tests_e2／tests_b への seam 引数追加）＋ lib.rs 登録 ＋ vv150_tests.rs のみ。他ファイルは全て同一で、PASS 確定済みの他行は不変。

## テスト実測（自分で実行、判定根拠には不使用、ログ実読済み）
flock -w 1800 で直列化・CARGO_BUILD_JOBS=2・専用 CARGO_TARGET_DIR（実行後削除済み）・toolchain 1.99.1 で vv-150/work の5クレートを `cargo test --offline`:
- reatk-b1-600000b: 53 passed / wv-a: 229 passed / reatk-b1-600000a: 45 passed / reatk-b1-600000: 19 passed / reatk-b1-600000c: 29 passed
- 合計: **375 passed / 0 failed**（VV-150 の主張と一致）。弁別テスト11件（path_point_y_accumulates_in_double、hermite_end_point_weight_uses_double_arithmetic、hermite_length_stores_each_sample_parameter、sized_delete_184/188、clear_all_resets×2、scaled_box_touches、debug_node_sets、weight_and_value、ammo_line）が全て ok であることをログで確認。
- ログ: `~/workspace/openfallout3/ra-163/test-logs/`

## 規則遵守
台帳フリップなし、コード修正なし（再照合のみ）、PC 接触なし、鍵素材接触なし、作業ファイルは ~/workspace/openfallout3/ 配下のみ。
