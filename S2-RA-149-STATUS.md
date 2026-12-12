# S2-RA-149 STATUS — 独立再照合 f3blk_006e0000_o2.cpp / VV-138 新規85行

- 担当: RA-149（独立再照合レーン、実装者ではない）
- 対象: VV-138 が vv-136 audit の no-draft 分類から実装した85行（hold 006ed140 を除く）
- 正典: f3_decomp/src/f3staging/f3blk_006e0000_o2.cpp（VV-138 notes/canon_dump.txt の抽出と照合）
- バイナリ: work/p3/Fallout3.exe md5 cca1519163124089e768cfe336c416a5（実測一致）

## 結果（完了）

- **PASS 83 / MISMATCH 2 / HOLD 0**（全85行判定済み）
- 判定表: ~/workspace/openfallout3/ra-149/verdicts.tsv

### MISMATCH 要点

1. **006f9560** — メッセージ文字列定数がバイナリと不一致。実装は `"Interface\\Icons\\Message Icons\\glow_message_vault"`（Rust値では区切りが二重バックスラッシュ、末尾欠落）をハードコード。バイナリ 0x00de3790 の実測文字列は `Interface\Icons\Message Icons\glow_message_vaultboy_surprised.dds`（単一バックスラッシュ、完全名）。実装メモの文字列申告も末尾欠落の虚偽だった。条件部と 2.0（0x00dbcbd0 実測 f32 2.0）は一致。
2. **006f9d30** — slot135=false 分岐で link pointer（+0x60）が無い場合、正典は cond = embedded check（FUN_0040aec0）の結果を使うが、実装は LinkedFlag::Absent を false として embedded_check を呼ばない（true 分岐では Absent→embedded と非対称）。

### 定数の機械検証（全て申告を主張として扱い自分で実測）

- 0x00db4cd4 f32 = 1000.0 ✓ / 0x00f60144 f32 = 0.5 ✓ / 0x00f5fe68 f32 = 2.0 ✓ / 0x00f5ee78 f32 = 10.0 ✓ / 0x00dbcbd0 f32 = 2.0 ✓
- 0x00db7268 f64 = -3.4028234663852886e38 ✓（006f7e40 の fcompl 実測）/ 0x00db8670 f64 = 5.0 ✓（fsubl）/ 0x00dbe5e0 f64 = 0.75 ✓（fmull）
- 文字列: 0x00e0e500 spacer ログ ✓ / 0x00e126f0 stage 書式 ✓ / 0x00de3790 メッセージ文字列は上記 MISMATCH のとおり実装側が不一致

### 重点検証

- 精度: 006f5de0 はバイナリ fsubrl/fmull で double 幅を確認、006f7a00 も fsubrl+fmull(0xdbe5e0) で double、else 側は fmuls で f32 — 実装と一致。
- 繰り返し評価: 006f6c90 getter 2回、006f63d0 query 2回（1回目破棄）、006f71b0 value 2回/呼出、006f7e40 clamp 内 getter 再読込 — 全て正典どおりで PASS。
- null 呼出: 006f6ba0 はバイナリ実測で owner null 時 ecx=0 のまま (%ecx) 読込＝クラッシュ経路。正典・実装とも無条件呼出で一致（PASS、根拠にクラッシュ経路を明記）。006f6c50 も両経路無条件呼出で一致。006f9520 は正典側に guard あり。
- if 範囲・括弧対応: 006f8ff0 の `(has && !contains) || marked` 等、演算子優先順位と短絡を機械確認済み。
- 差分範囲: crate 内の対象 VA はちょうど85件で過不足なし（grep 実測）。

### テスト実測（判定根拠には不使用）

- 自分で実行: `cargo test`（flock 直列化、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR=ra-149/target、実行後削除済み）
- 結果: smoke 4 passed / 0 failed、lib 0件、doc 0件
- ログ: ~/workspace/openfallout3/ra-149/logs/cargo-test.log

## 進捗記録

- 開始〜定数実測・重点行バイナリ確認・part01〜04 全件照合・verdicts.tsv 作成まで完了（判定済み 85/85）
