# S2-VV-99 一次照合ステータス — f3blk_00580000_o2.cpp

最終更新: 2026-12-08（照合完了）

## 対象の実測確定
- 台帳 (`audit/chunks/ledger-*.tsv`、verdict=第5フィールド) を全走査し、正典ファイル `src/f3staging/f3blk_00580000_o2.cpp` の行を実測: 全 503 行 = 未実装 329 + 中身が違う 5 + 合格 20 + PASS 5 + 現代化層 141 + SPLIT-FOLDED 3。
- **対象 = 未合格 334 行**（未実装 329 + 中身が違う 5: 005838a0, 00583a40, 005844d0, 00585020, 00585130）。データ差異行は当該ファイルに存在しない。
- 正典本文は 498 個の `// @f3` マーカーで分割し 334 行分を個別抽出（0x00585bc0 はマーカー無しのため 0x00587660 ブロック内から個別切出し、実在確認済み）。

## 下書きの所在（実測）
- **B118 バンドル = 当該ファイルの 334 行そのもの**（`vm-drafts/b118`、b118_formulas_a/c.rs, b118_state_b/d.rs, b118_tests.rs）。B118 自己申告は 実装 89 + 部分 1 + 保留 244。申告 90 件全件に実在の fn 定義を確認。
- **reatk 下書き**（`vm-drafts/reatk-b1-580000{,a,b,c,d}`）が B118 保留分の大半を再下書き。VA 記載のある fn 定義 182 件を抽出し照合（当初抽出器の取りこぼし 21 件を手動で追加回収）。
- 残り 62 件は vm-drafts 全クローン・step2-scratch-*・audit を VA 文字列で実測検索（.rs/.md 両方）。うち 0058c320 / 0058c4c0 は記述名のみの下書き `derive_sibling_name`（reatk-b1-580000d m01.rs）の実在を確認し照合。**60 件は実装の実在なし**（言及のみの箇所は下書きに当たらない）。

## 分類結果（全 334 行、`vv-99/classification.tsv` に行ごと記録）
| 分類 | 件数 |
|---|---|
| 一致 | 244 |
| 不一致 | 29 |
| 保留 | 1 |
| 下書きなし | 60 |

- 台帳「中身が違う」5 行の決着: 005838a0・005844d0・00585020・00585130 は下書きが正典と一致（台帳側の旧判定を覆す）。**00583a40 のみ不一致のまま**（reatk の paper_damage は再構成物: finalScale 欠落、kind −1/0 の conditionFactor が設定値でなく `rng.next_f32()` を使用、base が GetRating() でなく base_damage、factor が FUN_00582b90 経由でない — 生産者不一致）。
- 不一致 29 件の主パターン:
  - fallback グローバル `DAT_0116d104 = 0.0f` 書込み欠落（B118 6 件 + reatk 3 件）— `unwrap_or(0.0)` 等で代替し共有グローバルへの副作用を落としている。
  - 乱数式の中間積の f32 丸め位置（B118 2 件 + reatk 系統複数）— 正典は `(float)r×(hi−lo)` を f32 化してから double 定数倍、下書きは全段 f64（または逆）。
  - double チェーンの f32 化位置（00580050 の offset 3 分岐、0059aa00 の Blend、00599c30 の閾値 ±10.0 比較、00584a00 / 0058a410 / 00580ef0 等）。
  - switch fallthrough の誤読（005969d0: mode 0 かつ count==1 で正典は default 節に落ちて無条件選択、下書きは「選択なし」）。
  - seam へ定数を渡す捏造（00587bc0: Apply seam に現物でなく定数 0、0059a280: base に flags でなく 0）。
  - ステップ欠落（0058f8a0 の ensure-manager、0059e860 の leaf alpha attach、0059fcf0 の剰余除数の u8 化）。
- 保留 1 件: 0058dd90 — 正典の結果要素数が Owner8DD コンストラクタ (a,b) の内容に依存し、その本文が正典セグメント内に無い（不足証拠を classification.tsv に明記）。

## テスト（自前実行・実読）
- B118: `cargo test --offline -p fo3_combat b118`（vm-drafts/b118、flock・CARGO_BUILD_JOBS=2・専用 target）→ **7 passed / 0 failed**（149 filtered out）。ログ `vv-99/work/test-b118.log`。
- reatk-b1-580000a: `cargo test --offline -p fo3_combat`（同条件）→ **217 passed / 0 failed**（149+3+65+0、4 スイート）。ログ `vv-99/work/test-reatk-a.log`。
- 専用 CARGO_TARGET_DIR は両方とも終了後削除済み。テスト全緑は一致の証拠としては使っていない（分類は全て要素トレースによる）。

## 命名規則チェック
- 下書きモジュール本体（b118_*.rs、reatk_b1_580000*/ 配下）: FUN_/DAT_/Cls_ 由来識別子 **0 件**。
- ただし共有ベースクレート側ファイル（各 reatk クローン共通の `crates/fo3_combat/src/damage.rs` / `lib.rs` / `settings.rs` / `state.rs`）の doc コメントに `FUN_00583a40` 等の逆コンパイル由来識別子への言及が各クローン 18 件ずつ存在する。本レーンは照合のみのため未編集、指摘として記録する。

## 成果物
- `~/workspace/openfallout3/vv-99/classification.tsv` — 全 334 行（分類・根拠・修正仕様・不足証拠・下書き所在）。
- 中間生成物: `vv-99/work/`（verdicts-b118.tsv / verdicts-reatk.tsv / verdicts-extra.tsv、正典抽出 canon/、検索記録）。
