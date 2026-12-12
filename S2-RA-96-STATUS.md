# S2-RA-96 状態（RA-88 修正5行の独立再照合 / f3blk_00bc0000_o2.cpp）

開始: 2026-12-07 22:50 JST／完了: 2026-12-07 23:05 JST。判定者≠実装者: VV-84 の記録は鵜呑みにせず、正典本文・バイナリ・下書き実物を全て自分で読み、テストも自分の手で再実行した。PC には触っていない。作業ファイルは ~/workspace/openfallout3/ra-96/ のみ（専用 CARGO_TARGET_DIR は終了後削除済み、判別用コピーも削除済み）。

## 判定集計: PASS 5 / MISMATCH 0 / 保留 0

| VA | 判定 | 要点 |
|---|---|---|
| 00bd4200 | PASS | case37 条件・types24/25 の v3c 2回とも正典一致 |
| 00bd8f90 | PASS | span は f32 減算→f64 化、ゲート積は f64 比較 |
| 00bd9640 | PASS | fabs 行のみが不一致だったという VV-84 の切り分けは正しい（下記） |
| 00bdccc0 | PASS | 前段積 f32 丸め→f64 化、加算 f64、格納時 f32 化 |
| 00bc04d0 | PASS | 逆数乗算形（f32 sum、f64 sqrt→f32、成分へ乗算） |

## 正典同一性・裏取り
- VM 解析コピー2点（step2-scratch-ra-n1/Fallout3_ref.exe、playercam-work/Fallout3.exe）とも md5 cca1519163124089e768cfe336c416a5 で一致。正典本文は f3_decomp（Fallout3.exe v1.7.0.3 由来）。
- DAT_ 名は units.json で解決: DAT_0116d138 = `?DAT_0116d138@@3PAVUpdateManager@@A`（0x0116d138、クラスへのポインタ）、DAT_00dc8088 = const double、DAT_00de73d0 = `__real@3ff8000000000000`。
- バイナリ .rdata を自前 PE パースで実測: DAT_00dc8088 は 8 バイト double（値 1.100000023841858）、DAT_00de73d0 は double 1.5、係数 00dc2f10/00db7de8/00dbe5e0 は double 0.25/0.5/0.75。型宣言と格納幅の両方で double を確認。

## 行ごとの要素根拠

### 00bd4200 — PASS
- 正典（f3blk_00bc0000_o2.cpp:37736-37773）: case37 は `pkSound = GetArgument2()` の後 `if (!DAT_0116d138) { FUN_00bd24f0(37, GetID, GetArgument1, GetArgument2, …) で再投稿 } else if (pkSound) { 処理 }`。スレッド有＋sound 無しでは何も起きない。
- 下書き msg_dispatch.rs::case37: `if !m.has_thread { repost(37, id, a1, a2); return; }` の後 `if arg_sound.is_none() { return; }`。条件・引数順・早期 return の構造まで一致。
- 正典: SetFlagAndApplyValue 本体（37258）は `state 更新; v3c(volume)` の1回、RefreshVolume 本体（37372-37375）も `v3c(volume)` 1回。types24/25 の else（38289-38290 / 38314-38315）は SetFlagAndApplyValue→RefreshVolume の連続呼出＝v3c 2回。
- 下書き: set_flag_apply は内部で refresh_volume を1回呼ぶ（msg_dispatch.rs:159-163）。msg_dispatch2.rs の type24 else（272-273 付近）/ type25 else（290-291 付近）は set_flag_apply の後に refresh_volume を追加＝合計2回。他の set_flag_apply 単独呼出箇所は不変更で、正典側の単独呼出箇所（37879 等）と対応。

### 00bd8f90 — PASS
- 正典: unk13c/unk140 は float 宣言（35196-35197）。35303 `double span = unk13c - unk140;` は C++ 意味論で f32 減算→double 化。35304 `float absolute = (float)span; absolute = fabsf(absolute);`、35305 `absolute > 10.0f && distance < unk13c * DAT_00dc8088`（DAT は double → 積・比較とも f64）。a/b/c（35306-35308）は `(float)(span * double係数 + unk140)`。
- 下書き target_update.rs: `span = (t.max - t.min) as f64`（f32 減算）、`absolute = (span as f32).abs()` と `> 10.0`（f32 比較）、ゲート `(distance as f64) < t.max as f64 * cc.gate`（積を f32 に戻さない）、a/b/c は `(span * 係数 + min as f64) as f32`。全要素一致。

### 00bd9640 — PASS（VV-84 の仕様 narrowing は正典側が正しい）
- 正典: unk13c/unk140 は float（4070-4071）、lowVal/mid4/highVal は float ローカル（4161）。4227 `fabs(unk13c - unk140) > 10.0`、4229-4231 `lowVal = (unk13c - unk140) * 0.25 + unk140` 等。どちらの行も減算は f32（float−float）、分数演算は double リテラルにより f64、代入時に f32 化。
- 下書き position_update.rs 実物: 閾値行は `(o.max - o.min) as f64 * 0.25 + o.min as f64) as f32` — 減算は Rust の f32−f32 で既に正典形。RA-88 の basis 文面「下書きは全て f64」は閾値行については実物と食い違っており、VV-84 の「不一致は fabs 判定行のみ」という切り分けが正しい。修正後の判定行 `((o.max - o.min) as f64).abs() > 10.0` も正典一致。→ RA-88 側の basis 文面の訂正を推奨（判定自体は MISMATCH→修正済み PASS で不変）。

### 00bdccc0 — PASS
- 正典（32528-32540）: FUN_00be54b0 は float 戻り、scale は float 引数、DAT_00de73d0 は double 1.5（バイナリ実測済み）、Matrix::At は float&。`double noise = FUN_00be54b0() * scale * DAT_00de73d0;` は左結合で (float×float)=f32 丸め→ double 化 → ×1.5 は f64。`dst.At = src.At + noise` は f64 加算→格納時 f32 化。
- 下書き batch10.rs::fill_matrix_noise: `n = (noise() * scale) as f64 * unit_constant`、`v = (src as f64 + n) as f32`。ループ範囲（2×2、j==0 のみ noise、他は 0.0f）・Resize 順も正典一致。

### 00bc04d0 — PASS
- 正典 FUN_00bc04d0 本体（32312-32323）は direction.FUN_00ba95b0() を呼ぶ。その本体は f3blk_00ba0000_o2.cpp:11001: `float sum = x*x+y*y+z*z; float inverse = 1.0f/(float)sqrt((double)sum); x*=inverse; y*=inverse; z*=inverse;`（フィールド・ローカルとも float）。
- 下書き b137_values.rs::project_04d0: `sum` は f32 演算（x*x+y*y+z*z の左結合順も一致）、`inverse = 1.0f32 / ((sum as f64).sqrt() as f32)`、各成分へ乗算。除算形ではない。外側の本体（start==end 早期 return、delta・射影・加算順）も正典一致。b137 側コミット 10b7459 の存在を git log で実測確認。

## テスト再実行（自分の実行、ログ裏付け）
方式: flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、クレート別専用 CARGO_TARGET_DIR（ra-96/target-*、終了後削除）、rustup toolchain 1.99.1。
- reatk: **91 passed; 0 failed**（ra-96/cargo-test-reatk.log）。新規7件（type37_thread_present_no_sound_no_repost / type37_no_thread_with_sound_reposts / type24_else_double_refresh / type25_else_double_refresh / gate_product_stays_f64 / span_subtraction_in_f32 / span_test_subtraction_in_f32）すべて ok。
- wv-b03: **166 passed; 0 failed**（ra-96/cargo-test-wvb03.log）。matrix_noise / matrix_noise_precision とも ok。
- b137 fo3_gamebryo_core: lib **1013 passed; 0 failed**、統合 **45 passed; 0 failed**（ra-96/cargo-test-b137.log）。projection_04d0 / projection_04d0_normalise_precision とも ok。
- 件数は VV-84 報告と一致するが、これは自分の再実行ログの実測である。

## 判別力確認（旧形に戻すと落ちるか）
ra-96 内のコピーで各修正を1点ずつ旧形へ戻して実行（原本には触れていない、コピーは削除済み）:
- reatk 旧形: **84 passed; 7 failed** — 落ちたのは新規7件ちょうど（ra-96/discrim-reatk.log）。なお position_update は fabs 行のみ旧形化し閾値行は現行のまま span_test が落ちた＝閾値行が元々正典形だったことの傍証。
- wv-b03 旧形: matrix_noise_precision のみ FAILED（基本 matrix_noise は ok）（ra-96/discrim-wvb03.log）。
- b137 旧形（f32 sqrt＋除算）: projection_04d0_normalise_precision のみ FAILED（ra-96/discrim-b137.log）。

## 残件・申し送り
- RA-88 verdicts.tsv の 00bd9640 basis 文面（「下書きは全て f64」）は閾値行について実物と不一致。判定・修正仕様の結論は正しいが、文面訂正を親側に推奨。
- DAT 係数類（00dc2f10 等）の継ぎ目定数化は今回5行の範囲外（VV-84 記録どおり、正典値は double 0.25/0.5/0.75 と実測一致）。
