# S2-NEXTWAVE-B079-DRAFT STATUS
- 開始 2026-12-06 15:20 JST / 完了 16:16 JST / VM only (PC禁止遵守、PC接続なし)
- 対象: B079 = typefamily.tsv bundle=B079 の ledger:line 集合そのもの = 53行 (全行 ledger-G029.tsv, src/f3staging/f3blk_009a0000_o2_2.cpp, 全て「関数がない未実装」, family=HAND)
- GEN-CLEAR 除外: 0行 (本バンドルに GEN 行なし) / HELD: 0行
- 抽出: step2-scratch-nextwave-b079/{extract_rows.py, rows.json, traces.txt, perrow/} (53行、typefamily集合と完全一致を assert 済み)
- 配置先: crates/fo3_physics/src/b079_*.rs (16モジュール、全て400行以下) → lib.rs 登録済み
- 作業クローン: vm-drafts/b079 (branch nextwave-b079-draft, base da77641)
- コミット: 6ed9e2a (ローカルのみ、push なし)
- テスト: cargo check --tests 通過 → cargo test -p fo3_physics b079 = 45 passed / 0 failed (test2.log)。触ったファイルの警告 0 (check2.log/test2.log で b079 警告なしを確認)。target dir は削除済み
- DAT 定数4件 (L5 の aabb 初期スカラ2件、L48 のセル clamp/add ベクトル2件) は f3_decomp でも extern 宣言のみで実値不明 → 名前つきシーム引数として実装
- L170 は f3_decomp 本体で確認: ローカル aabb は *out への参照であり加算は書き戻される (台帳トレースの ASN 表記だけでは判別不能だった点)
- 解釈メモ: L61 ピッカーの out は Mul 後に書き戻す解釈。初回テスト失敗7件はいずれもテスト期待値側の誤り (4成分演算の w 成分・NaN ビット比較) で、実装はトレース準拠のまま期待値を修正

## 行別結果 (53行: 実装 51 / 部分 2 / 保留 0)
| ledger:line | 内容 | 結果 | 配置 |
|---|---|---|---|
| G029:3 | 三角形レイキャスト | 実装 | b079_shapes::triangle_cast_ray |
| G029:5 | ペア探索 | 実装 | b079_world::PairFinder::find_pairs |
| G029:11 | 移動面モディファイア | 実装 | b079_shapes2::moving_surface_apply |
| G029:12 | 速度射影ヘルパ | 実装 | b079_shapes2::velocity_projection_apply |
| G029:15 | 線分サポート | 実装 | b079_shapes::line_segment_support |
| G029:20 | 線分間最接近 | 実装 | b079_shapes::segment_segment_closest |
| G029:23 | カプセルレイキャスト | 実装 (最近傍点/球キャストはシーム) | b079_shapes::capsule_cast_ray |
| G029:26 | 形状基底構築 | 実装 | b079_shapes2::shape_base_new |
| G029:28 | 平面速度接近判定 | 実装 | b079_shapes2::plane_velocity_approaching |
| G029:31 | 3平面シンプレックス解法 | 実装 (再ソート/2平面解法はシーム) | b079_solver::simplex_solve_three_planes |
| G029:33 | ハイトフィールド構築 | 実装 (投影オフセット元はシーム) | b079_heightfield::sampled_height_field_new |
| G029:34 | ハイトフィールド AABB | 実装 (高さ取得はシーム) | b079_heightfield::sampled_height_field_get_aabb |
| G029:36 | AABB 算出ユーティリティ | 実装 | b079_heightfield::aabb_from_transform |
| G029:40 | 三角形取得 | 実装 (高さ取得はシーム) | b079_heightfield::height_field_get_triangle |
| G029:48 | ハイトフィールドキー問い合わせ | 実装 (定数ベクトル2件はシーム引数) | b079_heightfield2::height_field_query_aabb |
| G029:52 | 拘束のワールド追加 | 部分 (中核計算+ソート挿入+ランタイム詰め替え着地、アイランド作用はイベントシーム) | b079_world2::add_constraint_to_world |
| G029:56 | 速度アキュムレータ構築 | 実装 (重心計算はシーム) | b079_solver2::build_velocity_accumulators |
| G029:61 | 最近傍ピッカー | 実装 | b079_solver3::picker_pick |
| G029:63 | マルチスフィア AABB | 実装 (中心変換はシーム) | b079_heightfield2::multi_sphere_get_aabb |
| G029:66 | ヒンジ付きボディ作用 | 実装 (インパルス生成/適用はシーム) | b079_solver3::hinged_body_apply |
| G029:89 | 作用ディスパッチ | 実装 (読み出し/事前処理/IF呼出はシーム) | b079_agents::action_apply_dispatch |
| G029:142 | BVツリー問い合わせ | 実装 (形状 query/上限通知はシーム) | b079_agents2::bv_tree_agent_query |
| G029:148 | ストリームエージェント構築 | 実装 (キャッシュ初期化はシーム) | b079_agents::stream_agent_new |
| G029:155 | 反転キャスト委譲 | 実装 (本体はシーム) | b079_flip::flip_cast_delegate |
| G029:156 | 接触点反転コピー | 実装 | b079_core::ContactPoint::flip |
| G029:157 | 点コレクタ反転委譲 | 実装 (本体はシーム) | b079_flip::flip_point_collector_process |
| G029:158 | シンプレックス反転委譲A | 実装 (本体はシーム) | b079_flip::flip_simplex_process_a |
| G029:159 | ベクトル反転委譲A | 実装 (本体はシーム) | b079_flip::flip_vec_body_delegate_a |
| G029:161 | 大入力反転委譲 | 実装 (定数はシーム定数、本体はシーム) | b079_flip::flip_big_input_delegate |
| G029:162 | MOPP 線形キャスト | 実装 (AABB取得/機械はシーム) | b079_agents::mopp_linear_cast |
| G029:164 | スタンドイン反転処理 | 実装 (本体/TOI反転はシーム) | b079_flip2::stand_in_process |
| G029:165 | BVツリーエージェント構築 | 実装 | b079_agents::bv_tree_agent_new |
| G029:170 | AABB+経路拡張 | 実装 | b079_agents::aabb_expand_by_path |
| G029:172 | ベクトル反転委譲B | 実装 (本体はシーム) | b079_flip::flip_vec_body_delegate_b |
| G029:179 | ハイトフィールドペア判定 | 実装 (球取得/球衝突はシーム) | b079_agents2::height_field_pair_agent |
| G029:180 | ハイトフィールド点収集 | 実装 (同上) | b079_agents2::height_field_point_agent |
| G029:181 | 最接近点エージェント | 実装 (球キャストはシーム、:180 を内包) | b079_agents2::height_field_closest_points_agent |
| G029:184 | レイ→接触点コレクタ | 実装 | b079_agents::ray_collector_add_hit |
| G029:187 | 反転キャスト委譲 (HF向け) | 実装 (本体はシーム) | b079_flip::flip_cast_heightfield_delegate |
| G029:188 | GJK 反転委譲 | 実装 (本体はシーム) | b079_flip2::flip_gjk_process |
| G029:189 | 線形キャスト反転A | 実装 (本体はシーム) | b079_flip2::linear_cast_flip_a |
| G029:191 | 凸リストエージェント | 部分 (制御フロー+フォールバック算術着地、プローブ/プロセス/キャッシュ内部はシーム) | b079_convexlist::convex_list_process |
| G029:193 | サイズ検証代入 | 実装 | b079_agents::size_assert_assign |
| G029:198 | ベクトル入力反転委譲 | 実装 (本体はシーム) | b079_flip2::flip_vector_input_delegate |
| G029:201 | 変換ベクトル反転委譲 | 実装 (本体はシーム) | b079_flip2::flip_transform_delegate |
| G029:202 | 線形キャスト反転B | 実装 (本体はシーム) | b079_flip2::linear_cast_flip_b |
| G029:203 | シンプレックス反転委譲B | 実装 (本体はシーム) | b079_flip::flip_simplex_process_b |
| G029:207 | 処理出力反転委譲 | 実装 (本体はシーム) | b079_flip2::flip_process_output |
| G029:208 | 線形キャスト反転C | 実装 (本体はシーム) | b079_flip2::linear_cast_flip_c |
| G029:210 | マルチレイ点収集A | 実装 (レイキャストはシーム) | b079_agents3::multi_ray_convex_agent_a |
| G029:211 | マルチレイ点収集B | 実装 (同上) | b079_agents3::multi_ray_convex_agent_b |
| G029:212 | マルチレイペア判定 | 実装 (同上) | b079_agents3::multi_ray_convex_pair_agent |
