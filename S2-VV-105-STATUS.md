# S2-VV-105 修正ステータス — f3blk_00580000_o2.cpp 不一致6行（RA-110 仕様）

開始: 2026-12-08 02:51 JST。担当 VV-105。仕様出典: ra-110/verdicts.tsv。
方法: 各行を正典本文（f3_decomp/src/f3staging/f3blk_00580000_o2.cpp）で自己確認してから適用。仕様と正典が食い違えば正典優先。

## 正典自己確認（適用前）

- 00584330: 正典 `value=(float)((base+0.0)*factor+extra)`。0.0 は double リテラル → 全体 double 演算→float 化。仕様一致。
- 005844d0: 正典 `scale = level / DAT_00dc2d10`（double 10.0、float へ代入）、`scale=(float)pow(scale, 1.5f)`、`result = value*0.25f + value*(1.0f-0.25f)*0.03162f*scale`（f32 左結合）、`r=fabsf(result); if (r>=1.0f) r=FUN_0047ca30(result,1.0f)`。仕様一致。
- 005856a0: 正典 `z = d==0 ? 1.0f : (float)pow((float)d, DAT_00f62b74)`。double pow→float 化。仕様一致。
- 0058f5c0: 正典 `fAge8 += (double)0.1f` / `-= (double)0.1f`、`if (fAge8 >= 10.0)` / `<= -10.0`（double 比較）。仕様一致。
- 00596070: **仕様と正典が食い違う（下記）**。
- 0059ce80: 正典 `float shade = ((leafData.unk9c[cardIndex] & 0xff00) >> 8) / 255.0;`（整数 / double リテラル → double 除算→float 化）、`if (shade >= 1.0) shade = 0.99f;`。仕様一致。

## ⚠ 00596070: RA-110 仕様の誤り（正典優先）

RA-110 は「正典は FUN_0058d5c0 の成否によらず直後に `if (!model->data)` ゲートを持つ」としたが、正典本文を括弧対応で機械確認した結果、2番目の `if (!model->data)` は `if (!FUN_0058d5c0(this)) { … }` ブロックの**内側**（深さ2）にある。ensure 成功時は再チェックを行わず先へ進むのが正典。
現行下書き（reatk-b1-580000c m04.rs morph_geometry_apply）はこの入れ子構造を正しく再現している:
- ensure 失敗時のみ: !has_data → filename 検査 → create_data → !data_created で false（正典の2番目の `if (!model->data)` は has_data=false かつ生成失敗の組合せで発動し、下書きの data_created 検査と等価）。
RA 仕様通り無条件ゲート（effective_data = has_data || data_created）を追加すると、ensure_ok=true かつ has_data=false の入力で正典（先へ進む）と分岐し、かえって不一致になる。
→ **この行はコード変更なし**。正典形を固定する判別テストのみ追加し、RA-110 へ差し戻し事項として記録する。

## 行単位の進捗（全行完了 2026-12-08）

- 00584330 (b118 b118_formulas_c.rs va_00584330_pair): **修正済み**。value を `((base as f64)*(factor as f64)+(extra as f64)) as f32` の double チェーンに変更（extra の +0.0 も double 形に統一）。判別テスト追加（b118_tests.rs）: base=3.4672098, factor=2.5, extra=1e-8 → 正典 bits 0x410ab03b（旧 f32 形は 0x410ab03a で実際に落ちることを確認済み）。
- 005844d0 (reatk-b1-580000 fo3_ui barter.rs condition_adjusted_value): **修正済み**。cond=`((cond_raw as f64)/10.0) as f32`、pow=`((cond as f64).powf(exp as f64)) as f32`（指数は設定 seam 経由、同値 1.5）、result は正典結合順 `value*base + value*(1.0-base)*mult*cond_pow`（f32）、丸めは `result.abs() >= 1.0` で `conv::round_mul(result, 1.0)`。判別テスト追加: cond_raw bits 0x3dc793d1, value=1 → 正典 bits 0x3e8002fd（旧形 0x3e8002fe で落ちることを確認済み）。
- 005856a0 (reatk-b1-580000 fo3_combat m01.rs power_formula): **修正済み**。z=`((d as f64).powf(exp as f64)) as f32`。判別テスト追加: d=720, exp=2.3 → 正典 bits 0x4a63be28（旧 f32 powf は 0x4a63be29 で落ちることを確認済み）。
- 0058f5c0 (reatk-b1-580000c m03.rs face_morph_apply): **修正済み**。age 加減算を `((age as f64) ± (0.1f32 as f64)) as f32`、反転判定を `(age as f64) >= 10.0 / <= -10.0` に変更。注記: 単一ステップでは f64 精度（53bit）が f32（24bit）の2倍+2以上あるため二重丸めは無害で、値が変わる入力は存在しない（走査でも差ゼロ）。これはトレース型忠実度の修正であり、テストは正典形で期待値を固定する形（face_age_step_formed_in_double）。
- 00596070 (reatk-b1-580000c m04.rs morph_geometry_apply): **コード変更なし（RA-110 仕様が正典と食い違い、正典優先）**。上記の通り再チェックは ensure 失敗ブロック内側が正典で、現行下書きは等価。正典形を固定するテスト morph_apply_ensure_success_skips_data_gate を追加（ensure 成功+has_data=false で先へ進む／ensure 失敗+生成失敗で false）。RA-110 への差し戻し事項。
- 0059ce80 (reatk-b1-580000d m01.rs build_leaf_lods): **修正済み**。shade=`(((word & 0xff00) >> 8) as f64 / 255.0) as f32`。注記: 入力は 0..=255 の整数で、二重丸め無害性のため f32 除算と値が変わる入力は存在しない（全数走査で差ゼロ確認）。トレース型忠実度の修正で、テストは正典形で slot ビットを固定（leaf_shade_division_formed_in_double）。

## テスト実測（flock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR（vv-105 配下、終了後削除済み）、ログ実読・cargo 実走確認済み）

- 判別確認: 修正3行（00584330/005844d0/005856a0）の新テストを旧実装で実行し、全て予測ビット差で FAILED になることを実測（vv-105/disc.log）。
- b118 `cargo test --offline -p fo3_combat`: **159 passed / 0 failed**（156+3）
- reatk-b1-580000 `-p fo3_ui`: **454 passed / 0 failed**（451+1+2）
- reatk-b1-580000 `-p fo3_combat`: 209 件中 **207 passed / 2 failed**。失敗2件（t_normalize_adjust, t_round_count）は対象6行と無関係の既存失敗: 私の変更（power_formula の z 行）を戻しても再現することを実測で確認済み。両関数は先行レーンの未コミット変更領域。私の追加テスト t_power_formula_pow_in_double は passed。
- reatk-b1-580000c `-p fo3_combat`: **178 passed / 0 failed**（149+3+26）— RA-110 未実測だった c 系統の実測を兼ねる
- reatk-b1-580000d `-p fo3_combat`: **184 passed / 0 failed**（149+3+32）— 同 d 系統の実測を兼ねる
- reatk-b1-580000a/b には対象行が無いため未実行（指示の範囲外）。
- FULLTEST は実行していない（オーナー停止指示）。

## コミット

行っていない。各クローンには先行レーンの未コミット変更（配置・FIN 作業）が混在しており、コミットするとそれらを巻き込むため。VV-105 の変更は作業ツリー上に残した（git diff で行単位に確認可能）。
