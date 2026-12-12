# S2-REATK-B1-22-FIN STATUS (統合担当, VM側のみ)

## 段階: 配置前検証 (2026-12-07)
- 統合クローン実測: HEAD da77641 (BASE), branch reatk-b1-be0000, clean, identity設定済み。
- drafted.tsv = 25 VA (g1a:5, g1b:4, g1c:2, g1d:2, g1e:3, g1f:2, g1g:1, g1h:2, g1i:2, g1j:2) を配置対象の正とする。PLACEMENT の VA リストと一致 (差なし)。
- PLACEMENT 相互参照主張の grep 実測: `grep -rn crate:: src/` → g1a の `use crate::trait_table::...` のみ + tests.rs の use 行。主張と一致。
- 配置時書き換え5件+1件の実コード確認結果 → **全件「データとしてモデル化された呼び出し」であり書き換え不実施** (B1-21-FIN の教訓適用):
  1. 00bfbad0→00bf6260: g1e `add_floating_text` の `shape_ok: bool` 入力パラメータ。実呼び出しではない。
  2. 00bfe5d0→00bfe400: g1b `LoadEvent::ConvertShaders` 列挙バリアントを Vec へ push。
  3. 00bfdec0→00bfe1b0: g1b `SeqEvent::AnimUpdate(1.0, true)` 列挙バリアント。
  4. 00bf0720→00bf00f0: g1c `ValueEvent::TraitChange(id)` 列挙バリアント (コメント明記: caller がイベント順でモデル化。change_value 成否不明のまま無条件 push のため直接呼び出し化は捏造)。
  5. 00bf1eb0→00bf14c0 / →00bfe5d0: g1j に呼び出し箇所自体が無く、数値部分計算 (percent_size / apply_atlas_uv) の再現のみ。
  6. 00be9e80→00be8850: g1h は `apply_arg = 4` フィールド設定のみ。相手は named hold で下書き自体が未存在。
- 禁止識別子 grep (配置前, スクラッチ自作 .rs 全体・コメント含む): FUN_/DAT_/Cls_/GlobalObjectO2+小文字変種 = **0件**。
- 集約判断: PLACEMENT 自体が全群を単一クレート fo3_ui 指定。g1a→trait_table の crate:: 参照と tests.rs の crate:: 参照があるため、fo3_ui のクレートルートモジュールとして集約配置する (分割はバイト同一と両立しない)。tests.rs はクレート内テストモジュールとして `crate::` を維持 (E0433 教訓)。
- 申し送り (直さず配置, 検証フェーズ確認項目): 00bebd10 文字列ポインタ同一性 / 00bf86a0・00bf1eb0 のモデル化された節 / UB記録5件 (00bf0720 空スタック, 00bf11d0 null deref, 00bf86a0 out[-1], 00be7910 path-3, 00bf6260 letters[c])。

## 段階: 配置コミット完了
- 配置先: crates/fo3_ui/src/ に g1a..g1j + trait_table (クレートルートモジュール), tests.rs は tests_reatk_b1_be0000.rs として登録 (ファイル名のみ変更, 中身バイト同一, crate:: 維持)。
- バイト同一検証: cmp で 11/11 モジュール同一 + tests 同一。sha256 例: g1a 0e36db1e…, trait_table c37024e9… (配置元=配置先)。
- lib.rs に pub mod g1a..g1j / trait_table と #[cfg(test)] mod tests_reatk_b1_be0000 を登録。
- 禁止識別子 grep (配置後, 新規ファイル全体・コメント含む): 0件。BASE 既存ファイルには従来由来の FUN_ 等言及 74件あり (対象外, 開示のみ)。
- 配置時書き換え: **実施なし** (全件データモデル化のため)。よって調整コミットなし。

## 段階: テスト完了 (試行2回)
- 試行1: flock 要求/取得 2026-12-06T18:43:16Z 即時取得, 解放 18:44:08Z。`cargo check --offline --tests -p fo3_ui` = exit 0 (警告: g1e unused variable width_in 1件のみ)。`cargo test --offline -p fo3_ui` = exit 101。
- 試行2 (全文ログ取得のため再実行): 自レーン分を全文ログから実測。
- 結果 (test-b1-22-fin-full.log の出力行から採用): クレート総数 **496 passed / 1 failed**。失敗1件は BASE 既存 `hk_string_ptr::tests::assign_returns_the_holder_itself` (ポインタ値 0x...766 vs 0x...767) — 指示どおり記録のみ・修正しない。
- 自レーン分 (tests_reatk_b1_be0000): **47 passed / 0 failed** — 下書き側実測 47/0 と完全一致。
- Cargo.lock は兄弟クローン b019 の生成済みを一時コピーし使用後削除。私有 CARGO_TARGET_DIR (.target-b1-22) も使用後削除。git status clean。push なし。
- ログ: vm-drafts/reatk-b1-be0000/test-b1-22-fin.log, test-b1-22-fin-full.log
