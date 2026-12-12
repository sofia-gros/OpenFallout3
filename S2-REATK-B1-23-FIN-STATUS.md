# S2-REATK-B1-23-FIN STATUS (統合担当, VM側のみ)

## 段階: 配置前検証 (2026-12-07)
- 統合クローン実測: HEAD da77641 (BASE), branch reatk-b1-7a0000, clean, identity設定済み。
- drafted.tsv = 33 VA (g1a:4, g1b:3, g1c:3, g1d:4, g1e:6, g1f:13) を配置対象の正とする。PLACEMENT の VA リストと一致 (差なし)。
- PLACEMENT 相互参照主張の grep 実測: `grep -rn "crate::" src/` → g1a/g1b/g1c/g1d/g1f の `use crate::common::P3;` のみ + tests.rs の use 行。モジュール間 (g1* 相互) 参照なし。pub 項目数 81件 — PLACEMENT 主張と一致。
- 実シーム配線とされた3件の実コード確認 → **全件書き換え不実施** (B1-21/22-FIN の教訓: 捏造しない):
  1. 007bac40→007ba590: g1a `try_side` は `trace: &dyn Fn(f32) -> AimTrace` クロージャシームで、方向/2点入力は `_direction/_first/_second` として未使用 (保持されていない)。相手 007ba590 は g1b に完全な pick 関数として存在せず、補助関数 (asin_clamped / distance_fraction / arc_height) のみで AimTrace を返す呼び出し可能なシームは実在しない。書き換えれば捏造になるため不実施。
  2. 007b3c70→007aec10／007b0540: g1f `state_tick_trace` は `Vec<Ev>` (文字列イベント) を返すデータモデルで実呼び出しなし。007aec10 自体は独立関数として存在せず (トレースモデル内包)、007b0540 は g1f の補助関数 (weapon_threshold / target_close_enough) のみで、state_tick が必要とする入力 (owner/controller) は保持されていない。不実施。
  3. 007aaf60→007aaca0: g1e `dialog_build_trace` は `TreeEv::ExpandNode` 列挙バリアントを Vec へ push するデータモデル。007aaca0 のノード展開に相当する呼び出し可能関数は存在しない (g1e にあるのは node_label / node_cost_label の文字列補助のみ)。不実施。
- データモデル化3系統 (SerEv / TreeEv / Ev トレース) は指示どおり書き換えない。
- 禁止識別子 grep (配置前, スクラッチ自作 .rs 全体・コメント含む): FUN_/DAT_/Cls_/GlobalObjectO2+小文字変種 = **0件**。
- 集約判断: PLACEMENT 自体が全群を単一クレート fo3_combat 指定。共有 `crate::common::P3` 参照と tests.rs の `crate::` 参照があるため、fo3_combat のクレートルートモジュールとして集約配置する (先例 B1-22 と同形式)。tests.rs はクレート内テストモジュールとして `crate::` を維持 (E0433 教訓)。
- 申し送り (直さず配置, 検証フェーズ確認項目): 007aec10 の全トレース照合、末尾部4件 (007b0540/007b2080 候補走査尾部、007af7b0 選択尾部、007bdea0 blocked尾部)、イベントトレースのモデル化 (SerEv/TreeEv/Ev)、UB記録3件 (007b9aa0 未初期化 scaled.w、007a7760 イテレータ内包ループ前進、007be5c0 count==0 での hits[0] 読み ※MAPPING には 007b8200 重力分岐 speed==0 除算も記録あり)。

## 段階: 配置コミット完了
- 配置先: crates/fo3_combat/src/ に common + g1a..g1f (クレートルートモジュール), tests.rs は tests_reatk_b1_7a0000.rs として登録 (ファイル名のみ変更, 中身バイト同一, crate:: 維持)。
- バイト同一検証: cmp で 8/8 ファイル同一。sha256 一致 (例: common cdd96ae4…, g1a 56d971bc…, tests 6f0579ac…)。
- lib.rs に pub mod common / g1a..g1f と #[cfg(test)] mod tests_reatk_b1_7a0000 を登録。
- 禁止識別子 grep (配置後, 新規ファイル全体・コメント含む): 0件。BASE 既存ファイルには従来由来の FUN_ 等言及あり (lib.rs 10件, damage.rs 5件, settings.rs 2件, state.rs 1件 — 対象外, 開示のみ)。
- 配置時書き換え: **実施なし** (実シーム3件は呼び出し可能シーム不存在/入力未保持のため不実施, データモデル3系統は対象外)。よって調整コミットなし。
- 配置コミット: 9dd18a8 (push なし)。

## 段階: テスト完了 (試行1回, 成功)
- flock: 要求/取得 2026-12-06T18:50:43Z (即時取得), 解放 18:51:16Z。ログ: vm-drafts/reatk-b1-7a0000/test-b1-23-fin-flock.log
- `cargo check --offline --tests -p fo3_combat` = exit 0 (警告は fo3_esm 既存分 + 配置モジュールの未使用代入警告のみ)。
- `cargo test --offline -p fo3_combat` = exit 0。結果は test-b1-23-fin.log の出力行から採用: クレート総数 **201 passed / 0 failed** (lib 198 + golden_real_data 3 + doc 0)。
- 自レーン分 (tests_reatk_b1_7a0000): **49 passed / 0 failed** — 下書き側実測 49/0 と完全一致。
- hk_string_ptr の失敗は本クレートには存在しない (fo3_ui 側の既知件、本レーンでは発生なし)。
- Cargo.lock は兄弟クローン b019 の生成済みを一時コピーし使用後削除。私有 CARGO_TARGET_DIR (.target-b1-23) も使用後削除。git status clean。push なし。
- 試行回数: 1回 (失敗なし)。
