# S2-VV-03 STATUS (検証専任レーン VV-03 / 実装者 B078 と別人)
- 開始: 2026-12-07 14:47 JST / 監査完了: 同日
- 対象: canon src/f3staging/f3blk_009a0000_o2.cpp、台帳 G029 の対象52行 (全て台帳「関数がない未実装」)
- 証拠チェーン (実測): step2-scratch-wv-m46/landed.tsv の52行全て -> S2-NEXTWAVE-B078-DRAFT-STATUS.md -> 下書き実体は **どのクローンにも未配置** で、独立スクラッチクレート step2-scratch-nextwave-b078/crate/src/b078_{core,shapes,agents,tests}.rs のみ (B078 レーンはフォールバックでコミット無し)。よって監査対象はそのスクラッチコード。配置先は PLACEMENT.md 指定どおり fo3_physics。
- クローン: vm-drafts/vv-03 (wv-m46 から local clone, branch vv-03, push無し)。配置+修正をコミット 7b48238、作業ツリー clean。target_priv_vv 削除済み。
- element-v1 記録: step2-scratch-vv-03/element_records.md (52行分、正典要素列+移植位置+判定)
- 結果: **合格 51 / 保留 1** → ファイルは **未完了 (NOT COMPLETE)**

## VV-03 が加えた修正 (配置時、監査で発見した不足分)
1. 009a83a0 (b078_shapes::new_sampled_height_field_tree): 子コンテナ構築時の子参照加算 (addReference) 副作用が下書きに無かった → add_reference シーム呼び出しを追加。
2. 009b5e60 / 009b8200 / 009baee0 / 009bf0c0 (b078_agents forward 系): 確保後のサイズ記録 (r->w = 0x40/0x18/0x1c) が落ちていた → record_size シーム手順を追加。
3. 009bbc70: 専用関数が無く登録名のみだった → create_symmetric_heightfield_agent を追加 (タグ31確保→サイズ書込→ボディ入替で内側へ)。

## 保留 (named hold) 1件
- 009bd4a0 build_block_holder: コピー callee (0x00d33330) がオフセット 0x20 / 0x40・0x44 を上書きするか本正典ファイルでは決着しない。同ファイル内コメントは当該コピーを 009bcfd0 のコピーと同一視するが、そのレイアウトでは 0x20 はコピー対象で、事前の最大値設定 (DAT_0104da48) と末尾2浮動小数の 0 クリアが共に死に書き込みになる矛盾がある。下書きは「保持される」前提。推測で判定せず保留 (下書きコードは配置済みだが合格にはしない)。

## 注記つき合格
- 009babf0: プロファイラ計装 timerMark (2箇所) は移植側で省略 (計装でありゲーム計算ではないため注記)。ヒット列構築・末尾 0xffffffff・処理シーム・戻り +0x10 は一致。
- 009ad610: スタック確保/解放は Vec でモデル化 (アロケータ内部)。計数ソート本体の評価順・代入順は一致。
- 009a1680 / 009a9120: 解放系ヘルパ内部は各ヘルパ自身の関数としてシーム化し、呼び出し位置・条件・タグ (0x3d) は一致。
- 登録系6行 (009b5b80/009b6e20/009b6eb0/009b7040/009bbcc0/009be540): 未着地 callee は名前つきシーム識別子で表し、同一 callee の同一名・関数集合・型番号対・フラグ・登録順は全て正典と一致を確認。

## スコープテスト (実測)
- 配置前ベースライン: cargo test -p fo3_physics = unit 42 + 統合 1+2 passed, failed 0
- 配置+修正後: flock + CARGO_BUILD_JOBS=2 + private target で cargo test -p fo3_physics → unit **63 passed** (42+ B078 21) / 統合 1+2 passed / doc 0 / **failed 0**、exit 0
- 逆コンパイル由来識別子 grep (b078_*.rs): FUN_/DAT_/Cls_ 等 **0件**

## 行別表 (VA / 判定 / 移植位置)
| VA | 判定 | 移植位置 (fo3_physics) |
|---|---|---|
| 009a0ef0 | 合格 | b078_core::new_zero_one_record |
| 009a1680 | 合格 | b078_shapes::destroy_array_holder |
| 009a1a20 | 合格 | b078_core::scale_two_targets |
| 009a1a90 | 合格 | b078_core::BlendState::blend_with_state |
| 009a1c20 | 合格 | b078_core::BlendState::store_sources |
| 009a2050 | 合格 | b078_core::gather_vertices |
| 009a2180 | 合格 | b078_core::midpoint_of_sum |
| 009a21d0 | 合格 | b078_core::copy_vec4_out |
| 009a21f0 | 合格 | b078_core::copy_vec8_out |
| 009a2610 | 合格 | b078_shapes::init_two_point_shape |
| 009a30a0 | 合格 | b078_shapes::init_pair_shape |
| 009a46d0 | 合格 | b078_core::sort_entries |
| 009a5e60 | 合格 | b078_core::sample_terrain_cell |
| 009a7ea0 | 合格 | b078_shapes::init_callback_record |
| 009a7f20 | 合格 | b078_shapes::expand_and_compute_bounds |
| 009a83a0 | 合格 (VV-03修正) | b078_shapes::new_sampled_height_field_tree |
| 009a9120 | 合格 | b078_shapes::destroy_guarded_holder |
| 009a9b30 | 合格 | b078_core::metric_t_squared |
| 009ad610 | 合格 | b078_core::counting_sort_indices |
| 009ad920 | 合格 | b078_shapes::new_multi_sphere |
| 009add30 | 合格 | b078_shapes::copy_vector_array |
| 009ae1a0 | 合格 | b078_shapes::init_derived_action |
| 009ae990 | 合格 | b078_shapes::new_entity_action |
| 009aea60 | 合格 | b078_shapes::release_handle_pair |
| 009afd00 | 合格 | b078_shapes::new_base_pair_record |
| 009afde0 | 合格 | b078_agents::create_from_creator |
| 009afea0 | 合格 | b078_shapes::reset_record |
| 009afec0 | 合格 | b078_shapes::invoke_typed_node |
| 009b0360 | 合格 | b078_shapes::create_small_object |
| 009b5b80 | 合格 | b078_agents::register_agents_set_a |
| 009b5e60 | 合格 (VV-03修正) | b078_agents::create_alloc64_forward4 |
| 009b6dd0 | 合格 | b078_agents::create_symmetric_agent |
| 009b6e20 | 合格 | b078_agents::register_agents_set_b |
| 009b6eb0 | 合格 | b078_agents::register_agents_set_c |
| 009b7040 | 合格 | b078_agents::register_conversions_set_a |
| 009b7b40 | 合格 | b078_agents::choose_by_priority |
| 009b8200 | 合格 (VV-03修正) | b078_agents::create_alloc64_init_last_only |
| 009ba5e0 | 合格 | b078_agents::create_alloc64_with_table |
| 009ba620 | 合格 | b078_agents::choose_by_float_value |
| 009babf0 | 合格 (注記) | b078_agents::process_child_hit_list |
| 009bae50 | 合格 | b078_shapes::init_counted_owner |
| 009baee0 | 合格 (VV-03修正) | b078_agents::create_alloc24_forward4 |
| 009bbc70 | 合格 (VV-03追加) | b078_agents::create_symmetric_heightfield_agent |
| 009bbcc0 | 合格 | b078_agents::register_conversions_set_b |
| 009bca80 | 合格 | b078_core::resolve_flagged_output |
| 009bcfd0 | 合格 | b078_core::ValueBlock::copy_from_block |
| 009bd4a0 | **保留** | b078_core::build_block_holder (配置のみ) |
| 009be250 | 合格 | b078_agents::create_classified_a |
| 009be380 | 合格 | b078_agents::create_classified_b |
| 009be540 | 合格 | b078_agents::register_agents_set_d |
| 009bf0c0 | 合格 (VV-03修正) | b078_agents::create_alloc28_forward4 |
| 009bf130 | 合格 | b078_agents::create_derived_swapped |
