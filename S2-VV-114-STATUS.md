# S2-VV-114 状態 (VV-114 / 0065e9f0 float格納修正 + コメント掃除)

- 開始・完了: 2026-12-08。対象は RA-121 独立再照合の MISMATCH 1件 (0065e9f0) と申し送り1件 (m4.rs:605 の DAT_ コメント)。実装先は VV-112 クレート (~/workspace/openfallout3/vv-112/crate、git外・コミットなし)。

## 正典自己確認 (仕様を鵜呑みにせず本文で検証)
- 型宣言: 正典本文27687行 `extern float DAT_01076c70;` を直接確認。格納幅は隣接大域 DAT_01076c74 とのアドレス差が4バイトであることでも裏付け (float=4バイト格納)。
- 関数範囲: `QMenu65::FUN_0065e9f0` は本文27701–27737行。括弧対応をスクリプトで機械確認し、対象の代入・判定が27716行の `if (GetTickCount() - DAT_01076c74 >= 10) { … }` ブロック内 (27716–27723) にあること、`if (DAT_01076c70 > 1.0) DAT_01076c70 -= 1.0;` (27721行) が単文 if であることを確認。
- 計算トレース: `double v = DAT_01076c70;` (float→double昇格) → `prop->f7c = (float)v;` は加算前の float 大域値そのもの → `DAT_01076c70 = v + 0.1f;` は double 和を float へ丸めて格納 → `> 1.0` 判定と `-= 1.0` はその float 格納値に対して実施。仕様 (verdicts.tsv) と正典は一致、食い違いなし。

## 修正内容 (m5.rs quick_menu_cycle)
- `global_advance: &mut f64` → `&mut f32` に変更。
- 格納を `*global_advance = ((v as f64) + (0.1f32 as f64)) as f32;` とし、格納時に float へ丸める形に変更。`> 1.0` 判定・`-= 1.0` はその f32 格納値に対して実施 (f32 値は double 昇格が厳密なため正典の double 比較と等価、1.0 超範囲での減算も厳密で一致)。
- prop.f7c のログは格納前の float 大域値 v そのもの (従来の `v as f32` キャストを除去)。
- 関数ヘッダコメントの「seam double global」記述も float 格納の実態に合わせて更新。対象行の範囲外には触れていない。

## 申し送り処理 (m4.rs:605、00656640 行 category_select)
- 行末コメント `// DAT_010768f8 seam id slot` → `// seam id slot` に変更 (DAT_ 参照の除去のみ)。
- コード部分 (`set_trait(log, "tile", -8, requested, true);`) は編集前後で文字列同一 — 変更はコメント文言のみ。編集は当該1行のマッチ置換でのみ実施し、他行は未変更。
- 変更後、m4.rs / m5.rs 全体に DAT_ / FUN_ / Cls_ 由来識別子が残っていないことを grep で確認 (0件)。

## テスト (実ログ裏付けあり)
- 実行環境: cargo は rustup toolchain (1.99.1) の bin を PATH に追加して使用。`flock -w 1800 ~/workspace/.cargo-build.lock`、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR=~/workspace/openfallout3/vv-114/target (終了後削除済み)、`cargo test --offline`。cargo プロセスの実走と結果をログ (~/workspace/openfallout3/vv-114/test.log) で実読確認。
- 結果: **50 passed / 0 failed** (従来49件 + 新規判別テスト1件)。ログ: vv-114/test.log。
- 判別テスト `quick_menu_global_advance_float_store` (tests7.rs に追加、既存 quick_menu_float_elapsed の呼出側型も f32 に追随):
  - 0.9f32 から1ステップ: 正典形は double 和 0.9999999776482582 が float 格納でちょうど 1.0 になることを固定。
  - 次ステップで prop.f7c が格納 float 値 1 を書くこと、wrap 後の値 0.10000002384185791 を固定。
  - 0.0 から10回繰り返し蓄積: 正典形は 2^-23 (1.1920928955078125e-07) に wrap、旧 f64 形は 1.4901161193847656e-08 でずれることを固定。
  - 旧形での失敗確認: スクラッチコピー (vv-114/oldform-crate、確認後削除) に旧 f64 実装を復元して同テストを実行し、`left: 0.9999999776482582 / right: 1.0` で FAILED になることを実測 (ログ: vv-114/oldform-test.log)。
- FULLTEST は実行していない (オーナー停止指示中)。PC側ツリー・凍結ペイロード未接触。対象外ファイル未変更。
