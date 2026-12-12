# S2-VV-84 状態（RA-88 修正仕様5行 / f3blk_00bc0000_o2.cpp）

開始: 2026-12-07 22:39 JST。PC は接続障害中のため一切触らない。push 禁止。
他レーン接触の記録: VV-82 が共有スクラッチ step2-scratch-wv-b03 の batch11.rs に最小修復（構文括弧1文字＋テスト RefCell 化、S2-VV-82-STATUS.md 記載）。VV-84 の差分説明ではこの2点を VV-82 由来として扱う。VV-84 の対象 batch10.rs への接触はない。

## 正典自己確認（全行、正典本文＋units.json の型/格納幅で裏取り）

- DAT_ 名の実体（f3_decomp/build/units.json で確認）: DAT_0116d138 = `?DAT_0116d138@@3PAVUpdateManager@@A`（クラスへのポインタ、0x0116d138）。DAT_00dc8088 = `?DAT_00dc8088@@3NB`（const double）。DAT_00de73d0 = `__real@3ff8000000000000`（double 定数 1.5）。DAT_ 名そのものはアドレスとして使っていない。
- 00bd4200 case37: 正典本文（f3blk_00bc0000_o2.cpp:37736-）は `if (!DAT_0116d138) 再投稿; else if (pkSound) 処理`。仕様どおり（スレッドオブジェクト有無が条件）。types24/25 else（同 38289/38314）: `SetFlagAndApplyValue`＋明示 `RefreshVolume()`。SetFlagAndApplyValue 本体（37258）は内部で `v3c(volume)` を呼び、RefreshVolume 本体（37372）も `v3c(volume)` — よって正典 else 経路は v3c 2回。下書き set_flag_apply は内部 refresh 1回のみ。仕様どおり。
- 00bd8f90: UpdateTarget の unk13c/unk140 は float 宣言（35201-35202）、unk150 も float。`double span=unk13c-unk140;`（35321 付近）= f32 減算→double 化。ゲート `distance<unk13c*DAT_00dc8088` は double 定数との積で f64 比較。仕様どおり。
- 00bd9640: P010Object の unk13c/unk140 は float 宣言（4070-4071）。`fabs(unk13c-unk140) > 10.0` と lowVal 等（4227-4231）: 減算は f32、lowVal/mid4/highVal は float ローカル（格納時 f32 化）。仕様どおり。**自己確認で判明した差異**: 下書き position_update.rs の閾値行（旧109-111）は `(o.max - o.min)` が f32 減算の形に既になっており正典と一致していた。不一致は fabs 判定行（旧108）の f64 減算のみ。よって修正は判定行のみに限定した（仕様文面「下書きは全て f64」とはこの点で食い違うが、正典＋下書き実物の確認に基づく）。
- 00bdccc0: 正典本文（32542）`double noise = FUN_00be54b0() * scale * DAT_00de73d0; dst = src + noise;` FUN_00be54b0 は float 戻り宣言（32528）、scale は float 引数、DAT_00de73d0 は double 1.5、Matrix::At は float&（格納幅4バイト）。→ 前段積は f32、以降 f64、格納時 f32 化。仕様どおり。下書きは積全体 f64＋noise を f32 化して f32 加算（二重丸め）。
- 00bc04d0: 正規化本体は f3blk_00ba0000_o2.cpp:11001 `float sum=x*x+y*y+z*z; float inverse=1.0f/(float)sqrt((double)sum); 各成分 *= inverse;`（float フィールド、float ローカル）。仕様どおり。下書き project_04d0 は f32 sqrt で長さを求め除算していた。

## 適用した修正（下書き実物、git 管理外スクラッチはその場で編集）

1. step2-scratch-reatk-b1-bc0000/crate/src/msg_dispatch.rs::case37 — 再投稿条件を `arg_sound.is_none()` から `!has_thread` へ変更。thread あり＆sound なしは無動作。
2. 同 msg_dispatch2.rs types 24/25 else — set_flag_apply の後に refresh_volume を1回追加（v3c 合計2回）。他ケース（26/27 等、正典でも単独呼び）の set_flag_apply は変更なし。
3. 同 target_update.rs — span を `(t.max - t.min) as f64`（f32 減算）へ。ゲートを `(distance as f64) < t.max as f64 * cc.gate`（積を f32 に戻さない）へ。
4. 同 position_update.rs — fabs 判定を `((o.max - o.min) as f64).abs() > 10.0` へ。閾値行は現状が正典形のため不変更。モジュール冒頭コメントの精度説明も実態に合わせて修正。
5. step2-scratch-wv-b03/crate/src/batch10.rs::fill_matrix_noise — `n = (noise() * scale) as f64 * unit_constant`、`v = (src as f64 + n) as f32` へ。
6. vm-drafts/b137/crates/fo3_gamebryo_core/src/b137_values.rs::project_04d0 — 正規化を `inverse = 1.0f32 / ((sum as f64).sqrt() as f32)` の逆数乗算へ（コメントは同ファイル規範に従い日本語）。

## 判別テスト（追加分。旧形で落ちることを数値ケースで確認済み）

- msg_dispatch_tests.rs: type37_thread_present_no_sound_no_repost / type37_no_thread_with_sound_reposts / type24_else_double_refresh / type25_else_double_refresh（v3c 回数=2 を assert）。
- target_update.rs: gate_product_stays_f64（max*gate=50.000001、distance 50: 旧形は f32 化で gate 不成立→二値分岐、新形は curve で band_set:200）、span_subtraction_in_f32（旧形 band 217 → 新形 216、Python による f32/f64 シミュレーションで両形を事前検証）。
- position_update.rs: span_test_subtraction_in_f32（max=10, min=-2^-23: 正確な差 10.000000119 は f64 では >10 で旧形は curve→volume 200、f32 減算では 10.0 に丸まり二値分岐→volume 0）。
- batch10.rs: matrix_noise_precision（格納ビット 0xc0215c84 を assert、旧形は 0xc0215c83）。
- b137 tests/b137_draft_tests.rs: projection_04d0_normalise_precision（旧形は全成分 1 ulp ずれる入力で新形の正確値を assert）。

## テスト実行結果（実行ログ裏付けあり）

統合ログ: ~/workspace/openfallout3/vv-84/cargo-test.log（クレート別: cargo-test-reatk.log / cargo-test-wvb03.log / cargo-test-b137.log）。実行方式: flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、クレートごとに専用 CARGO_TARGET_DIR（終了後削除済み）。cargo は rustup toolchain 1.99.1 の絶対パスを使用（シェル PATH に cargo が無かったため）。

- reatk クレート: **91 passed; 0 failed**。新規7件すべて ok（type37_thread_present_no_sound_no_repost / type37_no_thread_with_sound_reposts / type24_else_double_refresh / type25_else_double_refresh / gate_product_stays_f64 / span_subtraction_in_f32（target_update）/ span_test_subtraction_in_f32（position_update））。既存 type37_no_io_repost も引き続き ok（has_thread=false のため再投稿経路は不変）。
- wv-b03 クレート: **166 passed; 0 failed**。matrix_noise / matrix_noise_precision とも ok。なお初回実行はサービス再起動で中断されログが 0 バイトになったため再実行し、上記は再実行ログの実測。
- b137 fo3_gamebryo_core: lib **1013 passed; 0 failed**、統合テスト **45 passed; 0 failed**（projection_04d0 / projection_04d0_normalise_precision とも ok）。

## コミット

- vm-drafts/b137: ローカルコミット `10b7459`（branch nextwave-b137-draft、push していない）。対象2ファイルのみ（b137_values.rs / tests/b137_draft_tests.rs）。同リポジトリの house rules（AGENTS.md: doc/内部説明は日本語）に従い、追加コメントは日本語にした。
- reatk / wv-b03 スクラッチは git 管理外のためその場で編集し、上記の変更一覧が記録である。

## 証明できない点・残件

- 00bd9640 の閾値行は「仕様文面（下書きは全て f64）」と下書き実物が食い違った（実物は f32 減算で正典一致）。判定行のみ修正した根拠は上記の自己確認節に記録済み。RA-88 側の仕様文面の訂正要否は親側で判断されたい。
- DAT_00dc2f10 / DAT_00db7de8 / DAT_00dbe5e0（00bd8f90 の a/b/c 係数）や DAT_00ea89b8 は継ぎ目定数のまま（今回の5行の仕様範囲外）。
- PC 側ツリー・MG 凍結ペイロードには一切触っていない。PC 接続障害のため PC 検証は行っていない。

完了: 2026-12-07（全5行修正＋判別テスト＋実行ログ裏付け済み）。
