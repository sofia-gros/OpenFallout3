# S2-VV-73 STATUS — 修正: f3blk_00640000_o2.cpp 行 00644100 の第2の精度不一致（π 加算の定数）

- Lane: VV-73（修正レーン。台帳フリップ・push・PC 作業・vm-drafts/b111 同期はしていない。判定は RA-81、統合は MG-44 の担当）
- 日時: 2026-12-07 21:25–21:28 JST
- 対象: B111 スクラッチクレート step2-scratch-nextwave-b111/crate/src/nw_b111_core.rs（b111_00644100_angle_degrees）
- 実行リスク確認について: 本プロジェクト自身の git／ビルド／テスト出力に対する確認はオーナーの恒常事前承認（2026-11-26、2026-12-07 再確認済み）の範囲内。本レーンでは対象事象は発生しなかった。

## 1. 正典の自己確認（仕様を鵜呑みにしていない）

- 正典 f3_decomp/src/f3staging/f3blk_00640000_o2.cpp 5637行を自分で読んだ（関数本体 5628–5643行、sed + cat -A でバイト確認）:
  `angle = (float)((double)angle + 3.14159265358979323846f);`
  リテラル末尾の `f` によりこれは float リテラル。(double)angle との加算では float 値が double へ widen されるため、実際に加わる値は (double)(float)π = **3.1415927410125732421875**。
- 兄弟関数の整合確認: f3blk_00460000_o2.cpp 4554行（FUN_00477b20）は同じ π 加算を `angle = angle + 3.1415927410125732;` と書く。3.1415927410125732 は (double)(float)π の10進表記と一致し、正典内で加算定数が f32 の π であることと整合する。
- 修正前の移植形は f64 リテラル 3.14159265358979323846f64（= 3.141592653589793116）を加えており、正典と異なる値だった。RA-80 の指摘は正典本文どおりで正しい。

## 2. 修正内容

- nw_b111_core.rs 45行（b111_00644100_angle_degrees、dy<0 分岐）:
  - 変更前: `angle = (angle as f64 + 3.14159265358979323846f64) as f32;`
  - 変更後: `angle = (angle as f64 + (3.14159265358979323846f32 as f64)) as f32;`
- 同関数の doc コメントに、π 加算定数が float リテラル由来で widen 値 3.1415927410125732421875 である旨を追記。
- 最終因子（180.0f32 / 3.14159265f32 を f32 で割って widen、VV-71 修正点）は正しく確定済みのため一切触っていない。その他の要素（初期値、dx/dy の順、dy!=0 条件、atanf、dy==0 かつ dx<0 の else-if、正規化シーム呼び出し順）も変更なし。
- ハッシュ: 変更前 core 52ffc09e…（RA-80 記録と一致）→ 変更後 core 33cd1ba8f317a315bf070ae0ec5a2e27eb003c062aaedf62886d96d228c6e83c。tests 7a4b3c4a… → 398209028efda484aee0884b66e72494e42477b0fe08696ca1aca46ff397428d。

## 3. 回帰テスト（witness）

- nw_b111_tests.rs に `angle_644100_pi_addend_is_float_pi_widened` を追加。
- witness 入力: from=(0,0), to=(1.0000002384185791015625, -1.0)（比 dx/dy = -1.0000002384185791015625、dy<0）、恒等 normalize。
- テスト内で正典モデルと旧形（f64 リテラル加算）を両方計算し、判別可能性を数値で assert する:
  - 正典形と旧形で angle（f32）が異なる（1 ulp 差）こと: `assert_ne!(canon_angle, old_angle)` / `assert_ne!(canon, old)`
  - 正典モデル値が 134.9999929292826（RA-80 実測）に 1e-9 以内で一致、旧形が 134.999979268905 に 1e-9 以内で一致
  - 実関数の戻り値が正典モデルと exact 一致: `assert_eq!(got, canon)`
- 修正前の形ではこのテストは落ちる（旧形の値 134.999979268905 ≠ 正典 134.9999929292826。RA-80 が copyA で同 witness の FAILED を実測済みであり、本テストの旧形計算もその値を再現する）。

## 4. テスト実行（最後に1回だけまとめて実行）

- 実行: B111 スクラッチクレートで `cargo test`（cargo 1.99.1 toolchain、flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、私有 CARGO_TARGET_DIR=~/workspace/openfallout3/vv-73/target、実行後に削除済み）。
- 結果（ログ vv-73/cargo-test.log から読んだ件数のみ）: **exit 0、単体テスト 18 passed / 0 failed**（従来17＋新規回帰1: angle_644100_pi_addend_is_float_pi_widened ok）、doc-tests 0件。
- 透明性メモ: 最初の起動試行は PATH に cargo がなく flock が exec に失敗し（exit 69）、コンパイル・テストは一切走らなかった。その後 toolchain（~/.rustup/toolchains/1.99.1-…/bin）の PATH を通して上記の本実行1回のみ（VV-71 と同じ経緯）。

## 5. 範囲外として触らなかった事項

- RA-80 が記録した「正典 float 戻りの丸め vs 移植 f64 戻りシームの形の違い」は B111 バッチ共通のシーム規約の問題であり、本レーンの範囲外。コードにも触れていない。統合時に親／MG が扱うべき事項としてここに明記する。
- 00645920（VV-71 修正済み・RA-80 PASS）には触れていない。
- 台帳フリップ、push、PC 作業、vm-drafts/b111 への同期はしていない（判定 RA-81／統合 MG-44 の担当）。

## チェックリスト
- [x] 手順1 正典本文（5637行の f サフィックス）と兄弟関数 4554行の整合を自分の目で確認
- [x] 手順2 修正適用（π 加算を f32 リテラル widen 形へ、最終因子は不変）
- [x] 手順3 witness 回帰テスト追加（判別可能性を数値 assert で明示）
- [x] 手順4 cargo test を最後に1回まとめて実行、ログを vv-73/ に保存、私有 target 削除
- [x] 手順5 vm-drafts 同期なし、本記録に変更内容を記載
