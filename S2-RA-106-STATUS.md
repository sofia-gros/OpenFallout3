# S2-RA-106 STATUS — 行 0069a010 (pick_screen_uv) 独立再照合 (VV-95 修正分)

実施: 2026-12-08 00:07〜 JST。VM 内のみ、PC 不可触。判定者≠実装者 (VV-95 の記録は主張として扱い、全根拠を自分のトレース・実測で再取得)。

## 判定: **PASS**

## 自分の証拠
- 正典本文 (f3_decomp/src/f3staging/f3blk_00680000_o2.cpp、FUN_0069a010): ゲート 0x40c 時に中間 float 変数 scaled 経由の2段形 (x: DAT_00e090d8 / DAT_00e01030、y: DAT_00e090d0 / DAT_00e090c8、全て const double)。RA-101 の「丸め1回」根拠は本文とも食い違うことを再確認 (RA-105 の発見は正しい)。
- バイナリ自己確認: VM解析コピー md5 = cca1519163124089e768cfe336c416a5 (自分で実測、指定値と一致)。逆アセンブル (ra-106/fn69a010.bin + objdump): x 側 fmull→fstps→faddl→fstps (0x69a167-17b)、y 側も同型 (0x69a183-197)。x_scale 側も fildl+2^32補正→fstps、fldl 0xe08e40→fmul→fstps、出力は fmuls 2回 — 下書きと一致。
- 定数実値 (自分の pe_read): mul_x 0.6299999952316284 / add_x 0.3700000047683716 / mul_y 0.6499999761581421 / add_y 0.3400000035762787 / x_scale 1.3333330154418945 — 全て f32 正確値の f64 格納 → 下書きの f32 seam は無損失であり、f32 乗算による積の丸めは正典の fstps と同値。
- 自分の数値計算 (ra-106/mycalc.py): 分岐入力 uv.x=0.1603579968214035 で正典2段形 = 下書き形 = 0.4710255265235901、旧単一丸め形 = 0.4710255563259125 (1ulp 分岐)。VV-94 入力でも 2段形 1.0498857498168945 / 単一丸め 1.049885869026184。
- 自分のテスト実行: flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR (ra-106/test-target、終了後削除済み)、cargo test --offline (680000b クレートのみ)。exit=0、**83 passed / 0 failed** (ra-106/logs/test-680000b.log 実読)。判別テスト2件 (vv94_pick_uv_correction_uses_double、vv95_pick_uv_two_stage_rounding_real_consts) とも通過。
  - 件数注記: VV-95 記録の 82 件との差 +1 は lib 単体テスト側の他レーン変更 (tests_vv91: m01/m03/m05、対象行と無関係) による。対象の vv94_fixes ターゲットは VV-95 記録・自実行とも 8 件で一致。
- FULLTEST は実行していない (オーナー停止指示中)。

## 成果物
- 判定根拠: ~/workspace/openfallout3/ra-106/verdicts.tsv
- 作業物: ~/workspace/openfallout3/ra-106/ (pe_read.py, dis.py, mycalc.py, fn69a010.bin, run-tests.sh, logs/test-680000b.log)

完了: 2026-12-08
