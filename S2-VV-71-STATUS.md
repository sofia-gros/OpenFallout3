# S2-VV-71 STATUS — f3blk_00640000_o2.cpp 精度不一致2行の修正（VV-53 仕様適用）

- Lane: VV-71. 開始 2026-12-07 21:13 JST。
- 対象: B111 スクラッチクレート step2-scratch-nextwave-b111/crate/src/ の nw_b111_core.rs / nw_b111_extra.rs（git 管理外、その場編集）。
- 台帳フリップ・push・PC 作業・vm-drafts/b111 同期はしない（判定は独立再照合レーン、統合は MG レーン）。

## ゲート状態（MG-43）
- 編集前ハッシュ確認済み（想定どおり）: nw_b111_core.rs = 34fc2f296621f9802d09e330863c3ac4921df938d02f2f65c6e1caac9666e869、nw_b111_extra.rs = dd5281cb9e36022c97be065f9afb5d840b646ee9b1d536758fb805847b42b44c。
- ~/workspace/openfallout3/mg-43/payload/ は現時点で 0 ファイル。6ファイルが揃うまでスクラッチは編集しない。S2-MG-43-STATUS.md は現時点で存在しない（MG-43 の作業フォルダ mg-43/ に flip-list.tsv 等のみ）。

## 手順1: 正典全文の自己確認（仕様を鵜呑みにしない）
正典: f3_decomp/src/f3staging/f3blk_00640000_o2.cpp を自分で読んだ。

### 00644100（正典 5622–5643行、関数本体 5628–5642）
要素:
- angle: float、初期値 0.0f。
- d.x = to->x - from->x、d.y = to->y - from->y（float 成分の減算）。
- if (d.y != 0.0f): angle = atanf(d.x / d.y)（float 除算＋atanf）。内側 if (d.y < 0.0f): angle = (float)((double)angle + 3.14159265358979323846)（widen して加算し float へ戻す）。
- else if (d.x < 0.0f): angle = 3.14159265f。
- return FUN_00475910(angle) * (double)(180.0f / 3.14159265f) — **180.0f / 3.14159265f は float 除算で先に計算し、その結果を double へ widen してから掛ける**。FUN_00475910 の引数・戻りは float。
- 移植側の現行: 上記分岐・定数・順序は一致するが、最終因子だけ `180.0f64 / 3.14159265f64`（f64 除算）→ 精度不一致。VV-53 仕様の修正形 `normalize(angle) * ((180.0f32 / 3.14159265f32) as f64)` は正典と一致する。仕様との差なし。

### 00645920（正典 8830–8979行、関数本体 8967–8979、Pt3 定義 8833–8837）
要素:
- Pt3 は float 成分 x,y,z。Dot は `x*o.x + y*o.y + z*o.z`（float 演算、左結合）。Sub は成分ごとの float 減算。
- 順序: p = グローバルの GetPos() → pa = (*a)->GetPos() → da = Sub(pa, p) → float d1 = fabs(da.Dot(da)) → pb = (*b)->GetPos() → db = Sub(pb, p) → float d2 = fabs(db.Dot(db))。**a を完全に先に処理**。
- fabs は double 版: float の Dot 結果を double へ widen して絶対値、float 変数 d1/d2 へ代入時に float へ戻る。
- 比較: if (d1 > d2) return 1; if (d1 < d2) return -1; return 0（float 比較、> の次に <）。
- 移植側の現行: 呼び出し順（a が先、> の次に <）は一致するが、入力 (f64,f64,f64) で全演算 f64、f32 丸めなし → 精度不一致。VV-53 仕様の修正（入力 (f32,f32,f32)、dot は f32、d = ((dot as f64).abs()) as f32、比較は f32）は正典と一致する。仕様との差なし。
- 両行とも移植側の精度の読み違いであり「バグ修正済み」候補ではない（オーナー裁定 2026-12-07、本レーンも正典にバグの証拠なしと確認）。

## 修正設計（ゲート解除後に適用）
1. nw_b111_core.rs: `normalize(angle) * (180.0f64 / 3.14159265f64)` → `normalize(angle) * ((180.0f32 / 3.14159265f32) as f64)`。doc コメントに「180/π は f32 で割ってから widen」を明記。
2. nw_b111_extra.rs: `b111_00645920_compare_distance` の引数を (f32,f32,f32) に変更。da/db は f32 成分減算、dot は f32（x*x + y*y + z*z の左結合順を維持）、d1/d2 = ((dot as f64).abs()) as f32、比較は f32、順序は現行どおり（a を完全に先に、> の次に <）。
3. 既存テスト（nw_b111_tests.rs 161–163行）の 00645920 呼び出しは整数リテラルなので f32 推論でそのまま通る見込み。型注釈が必要なら最小限で対応する。

## 回帰テスト設計（判別可能性を数値で事前検証済み）
- 00644100: from=(0,0), to=(1,1), normalize=恒等 widen。angle=atanf(1)=0.7853981852531433 (f32)。正典因子 (180.0f/3.14159265f を f32 で計算→widen) = 57.2957763671875、結果 = 44.999998781459。旧 f64 因子 = 57.29577957855229、結果 = 45.000001303659076。** exact 一致 assert で判別可能**（差 2.5e-6）。
- 00645920: p=(0,0,0), a=(4096,0,0), b=(4096,1,0)。実数では d1=16777216 < d2=16777217 で旧 f64 実装は -1 を返すが、f32 では d2 の dot（16777216+1）が 16777216 へ丸まり（2^24 の ulp=2、中点は偶数丸め）d1==d2 → 0。**判別可能**。注: 署名が f64→f32 に変わるため、このテストは旧コードに対してはコンパイル不能という形で「落ちる」。判別力は上記の数値検証（f32/f64 両計算の実測）で裏付ける。

## 手順2: 修正適用（ゲート解除後）
- ゲート: 21:14 JST 時点で mg-43/payload/ に 7 ファイル（lib.rs, nw_b111_cmp.rs, nw_b111_core.rs, nw_b111_extra.rs, nw_b111_tests.rs, nw_b111_traits.rs, wv_b20_rangeset.rs）が揃い解除。編集直前のスクラッチハッシュは想定どおり（core 34fc2f29… / extra dd5281cb…）で、MG-43 同期以降の変化なし。
- nw_b111_core.rs（b111_00644100_angle_degrees）: 最終因子を `180.0f64 / 3.14159265f64` → `((180.0f32 / 3.14159265f32) as f64)` に変更。doc に精度順序を明記。
- nw_b111_extra.rs（b111_00645920_compare_distance）: 引数 (f64,f64,f64) → (f32,f32,f32)。da/db は f32 成分減算、dot は f32（x*x + y*y + z*z 左結合の順序維持）、d1/d2 = ((dot as f64).abs()) as f32、比較は f32。処理順序（a を完全に先に、> の次に <）は現行どおり維持。doc に精度順序を明記。
- 編集後ハッシュ: core 52ffc09efce673a55a97f6827a51c328e81bb316d9f34138567b0d89e1145914、extra 64eee3b8149be7449442f56f07bed3b9728a2e7b7ae47d51457ea7185eaee402、tests 7a4b3c4a4cfb9d7d1f23dda0c2a05a49fd7959f624fa64c6e01f21880849d4c8。

## 手順3: 回帰テスト追加（nw_b111_tests.rs）
- angle_644100_factor_precision_f32: from=(0,0), to=(1,1), normalize=恒等 widen。正典因子で計算した期待値と exact 一致を assert し、f64 因子の値とは異なること（canon != old_f64）も assert。数値検証: 正典 44.999998781459 vs 旧 45.000001303659076 → 判別可能。
- compare_distance_645920_f32_rounding: p=(0,0,0), a=(4096,0,0), b=(4096,1,0) とその逆順。f32 では両方向とも 0、旧 f64 計算では -1 / 1 → 判別可能。注: 署名変更（f64→f32）のため旧コードに対してはこのテストはコンパイル不能という形で落ちる。判別力は f32/f64 両計算の数値検証で裏付け済み。
- 既存の 00645920 テスト（161–163行）は整数リテラルで f32 推論により無変更で有効。

## 手順4: テスト実行（1回に集約）
- 実行: B111 スクラッチクレートで `cargo test`（cargo 1.99.1 toolchain、flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、私有 CARGO_TARGET_DIR=~/workspace/openfallout3/vv-71/target、実行後に削除済み）。
- 結果（ログ vv-71/cargo-test.log から読んだ件数）: exit 0、単体テスト 17 passed / 0 failed（従来15＋新規回帰2: angle_644100_factor_precision_f32 ok、compare_distance_645920_f32_rounding ok）、doc-tests 0件。
- 透明性メモ: 最初の起動試行は PATH に cargo がなく flock が exec に失敗し（exit 69）、コンパイル・テストは一切走らなかった。その後 toolchain の PATH を通して上記の本実行1回のみ。

## 進捗
- [x] 手順1 正典確認・設計
- [x] ゲート解除（mg-43/payload 7ファイル）
- [x] 手順2 修正適用
- [x] 手順3 回帰テスト追加
- [x] 手順4 cargo test 1回

## 完了範囲と残
- 完了: 00644100 / 00645920 の精度修正＋判別可能な回帰テスト＋テスト全通過。
- していないこと（任務どおり）: 台帳フリップ、push、PC 作業、vm-drafts/b111 への同期（MG レーンの仕事）。判定は後続の独立再照合レーン待ち。
