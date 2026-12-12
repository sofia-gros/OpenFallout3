# S2-NEXTWAVE-B100-DRAFT STATUS
- 開始: 2026-12-06 16:04 JST / VM only (PC禁止遵守、PC接続なし) / RA呼ばない・PASS自己認証しない
- 抽出根拠: typefamily.tsv bundle=B100 直接抽出 = 114行 (全て ledger-G026.tsv、canon src/f3staging/f3blk_00920000_o2.cpp、family 全て HAND、HELD 0、GEN-CLEAR 0、verdict 全て「関数がない未実装」)。scratch: step2-scratch-nextwave-b100/rows.json, rows_full.json, traces.txt (台帳トレース 114/114 件、queue_rows.json 照合)
- クローン: vm-drafts/b100 (branch nextwave-b100-draft、BASE 既定ブランチから作成、B096方式、origin 削除済み・push なし)。クローン直後の exec 結果に実行リスク通知なし → 通常経路 (フォールバック不発動)
- 配置: fo3_physics クレートに b100_* モジュール 11 本 (refl/atoms/math/convert/world/text/misc/update/gather/n56/link) + lib.rs 登録。反射系は名前つきフィールドモデル ReflObj を共通基盤とし、未モデル化 callee・型ID解決・アドレス束縛定数は名前つきシーム (クロージャ/引数) として分離
- 内訳: 実装 114 / 部分着地 0 / 保留 0 (HELD 0 のため named-hold なし)
- テスト実測: cargo check -p fo3_physics --tests = exit 0 / cargo test -p fo3_physics b100 = 50 passed, 0 failed (フィルタ実行で 50 件が実際に走ったことを test.log の "50 passed" で確認。初回は 49 passed / 1 failed (pick_entries の期待値誤り: add_island は sub 側 island を受けるのがトレース正) → 期待値をトレース側に是正して全通過)
- flock 待ち時間実測 (ロック取得まで): 第2回 458.7 秒 / 第3回 59.0 秒 / 第4回 184.8 秒 / 最終回 47.0 秒 (check と test は同一 flock 取得内で連続実行)
- 警告: 最終 check で b100_* 由来の警告 0 件 (未使用 import 2 件を是正済み)。他クレート・既存モジュールの警告は対象外
- 行数: b100_convert.rs 489 行 / b100_gather.rs 587 行 / b100_misc.rs 479 行 / b100_update.rs 477 行が 400 行目安を超過 (後段フェーズでの分割候補として記録)
- コミット: abe7240 (本体) + 7612293 (命名是正) (branch nextwave-b100-draft, push なし)
- トレース回収: 台帳トレースで全件充足したため f3_decomp からの追加回収は行わなかった

## 行別表
| ledger | VA | Rust 関数 | 状態 |
|---|---|---|---|
| ledger-G026.tsv:3 | 009342e0 | sync_num_bits | 実装 |
| ledger-G026.tsv:6 | 0092be50 | (要素/シーム内包) | 実装 |
| ledger-G026.tsv:11 | 009262f0 | dump_local_rot_pos | 実装 |
| ledger-G026.tsv:12 | 00936750 | init_bridge | 実装 |
| ledger-G026.tsv:14 | 009265a0 | pick_island_entries | 実装 |
| ledger-G026.tsv:16 | 0092a6b0 | dump_spheres | 実装 |
| ledger-G026.tsv:17 | 0092a0b0 | scale_vec4_array | 実装 |
| ledger-G026.tsv:18 | 00926830 | gather_owned_items | 実装 |
| ledger-G026.tsv:19 | 00933d90 | fill_bone_to_rigid_map | 実装 |
| ledger-G026.tsv:20 | 009284c0 | kid_qualifies | 実装 |
| ledger-G026.tsv:22 | 009269a0 | mark_close_items | 実装 |
| ledger-G026.tsv:24 | 00936bd0 | init_lin_limit | 実装 |
| ledger-G026.tsv:25 | 00936940 | init_set_local_rotations | 実装 |
| ledger-G026.tsv:29 | 009331e0 | copy_deactivation | 実装 |
| ledger-G026.tsv:34 | 00929ce0 | clone_via_copy | 実装 |
| ledger-G026.tsv:35 | 00936b20 | init_lin_soft | 実装 |
| ledger-G026.tsv:39 | 00934d80 | clear_pair_if_valid | 実装 |
| ledger-G026.tsv:41 | 009349f0 | keyframed_bones_to_bits | 実装 |
| ledger-G026.tsv:44 | 00934a90 | build_index_value_pairs | 実装 |
| ledger-G026.tsv:49 | 0093bee0 | visit_motion_pair | 実装 |
| ledger-G026.tsv:50 | 00936410 | convert_auto_weight | 実装 |
| ledger-G026.tsv:51 | 009302a0 | construct_from_src | 実装 |
| ledger-G026.tsv:58 | 0093c920 | transfer_negated | 実装 |
| ledger-G026.tsv:61 | 00938d80 | motion_type_from_class_name | 実装 |
| ledger-G026.tsv:80 | 0093cdd0 | transfer_with_reader | 実装 |
| ledger-G026.tsv:85 | 00921920 | random_triple_init | 実装 |
| ledger-G026.tsv:95 | 00933c30 | convert_int_scaled | 実装 |
| ledger-G026.tsv:97 | 00936480 | extract_flag_bit4 | 実装 |
| ledger-G026.tsv:98 | 0093cd80 | set_contact_resting_velocity | 実装 |
| ledger-G026.tsv:99 | 00934f50 | merge_shape_subparts | 実装 |
| ledger-G026.tsv:107 | 00926df0 | (要素/シーム内包) | 実装 |
| ledger-G026.tsv:115 | 0092aac0 | link_wrapper | 実装 |
| ledger-G026.tsv:120 | 00924ed0 | matrix_rows_to_out | 実装 |
| ledger-G026.tsv:121 | 00936e40 | init_2d_ang | 実装 |
| ledger-G026.tsv:129 | 009348e0 | duplicate_vec4 | 実装 |
| ledger-G026.tsv:134 | 0092ecb0 | cleanup_sequence | 実装 |
| ledger-G026.tsv:136 | 0092c060 | constraint_output_copy | 実装 |
| ledger-G026.tsv:141 | 0093cb40 | zero_ptr_if_valid | 実装 |
| ledger-G026.tsv:145 | 0093ec30 | write_enum_items | 実装 |
| ledger-G026.tsv:147 | 009257b0 | swap_body_transform | 実装 |
| ledger-G026.tsv:148 | 00936f40 | init_ang_limit | 実装 |
| ledger-G026.tsv:150 | 00936c80 | init_lin_friction | 実装 |
| ledger-G026.tsv:155 | 00934330 | sync_flags | 実装 |
| ledger-G026.tsv:161 | 00925690 | copy_owner_fields_scaled | 実装 |
| ledger-G026.tsv:163 | 00937270 | init_ang_friction | 実装 |
| ledger-G026.tsv:169 | 00933760 | transfer_class_name | 実装 |
| ledger-G026.tsv:170 | 00934680 | copy_reach_bone | 実装 |
| ledger-G026.tsv:171 | 00934e00 | ? | 実装 |
| ledger-G026.tsv:175 | 0093d190 | clear_transform_and_copy_lock | 実装 |
| ledger-G026.tsv:178 | 00933ca0 | reset_enabled_children | 実装 |
| ledger-G026.tsv:188 | 009343b0 | copy_filename_and_flag | 実装 |
| ledger-G026.tsv:190 | 00934950 | lower_bones_to_bits | 実装 |
| ledger-G026.tsv:193 | 00936ab0 | init_lin_type | 実装 |
| ledger-G026.tsv:194 | 009303a0 | stream_register | 実装 |
| ledger-G026.tsv:210 | 00936890 | init_set_local_translations | 実装 |
| ledger-G026.tsv:217 | 009339a0 | remap_variant_types | 実装 |
| ledger-G026.tsv:218 | 009367e0 | init_set_local_transforms | 実装 |
| ledger-G026.tsv:219 | 0093d260 | link_pair_alloc | 実装 |
| ledger-G026.tsv:223 | 009369f0 | init_ball_socket | 実装 |
| ledger-G026.tsv:224 | 00936a40 | init_stiff_spring | 実装 |
| ledger-G026.tsv:225 | 00936d30 | init_lin_motor | 実装 |
| ledger-G026.tsv:226 | 00937030 | init_twist_limit | 実装 |
| ledger-G026.tsv:227 | 00935040 | classify_animation_type | 実装 |
| ledger-G026.tsv:230 | 0093d310 | copy_reference_pose | 実装 |
| ledger-G026.tsv:231 | 00931450 | dump_hinge | 実装 |
| ledger-G026.tsv:233 | 0093c520 | transfer_variant_class_name | 実装 |
| ledger-G026.tsv:238 | 0093df80 | type_code | 実装 |
| ledger-G026.tsv:239 | 00933e20 | build_hands | 実装 |
| ledger-G026.tsv:241 | 00935ab0 | convert_child_shapes | 実装 |
| ledger-G026.tsv:242 | 0093db80 | type_name_with_count | 実装 |
| ledger-G026.tsv:243 | 0093e650 | format_member_value | 実装 |
| ledger-G026.tsv:246 | 0093d460 | reorder_mapping | 実装 |
| ledger-G026.tsv:248 | 0092ae90 | dump_pos_vel | 実装 |
| ledger-G026.tsv:250 | 009347c0 | compact_commands | 実装 |
| ledger-G026.tsv:251 | 00934b70 | copy_two_shorts | 実装 |
| ledger-G026.tsv:255 | 00937340 | (要素/シーム内包) | 実装 |
| ledger-G026.tsv:256 | 00937470 | init_ragdoll_motor | 実装 |
| ledger-G026.tsv:258 | 00938610 | (要素/シーム内包) | 実装 |
| ledger-G026.tsv:263 | 009334b0 | copy_flags_hidden | 実装 |
| ledger-G026.tsv:264 | 009346f0 | reset_notify_events | 実装 |
| ledger-G026.tsv:269 | 009375b0 | init_pulley | 実装 |
| ledger-G026.tsv:271 | 00930d80 | apply_scale | 実装 |
| ledger-G026.tsv:273 | 00938460 | init_spring_atoms | 実装 |
| ledger-G026.tsv:274 | 00937c90 | init_pulley_atoms | 実装 |
| ledger-G026.tsv:275 | 00932b50 | copy_hands_indices | 実装 |
| ledger-G026.tsv:277 | 00931000 | clone_with_scale | 実装 |
| ledger-G026.tsv:278 | 009356e0 | (要素/シーム内包) | 実装 |
| ledger-G026.tsv:280 | 00938a70 | update_hinge | 実装 |
| ledger-G026.tsv:285 | 00936250 | reset_lock_state | 実装 |
| ledger-G026.tsv:286 | 00925740 | copy_swapped_handle | 実装 |
| ledger-G026.tsv:287 | 00929bf0 | push_root_pair | 実装 |
| ledger-G026.tsv:288 | 00936eb0 | assign_two_chars | 実装 |
| ledger-G026.tsv:289 | 00938560 | write_motor_type | 実装 |
| ledger-G026.tsv:290 | 00935160 | convert_flag_255 | 実装 |
| ledger-G026.tsv:294 | 0093c130 | extract_typed_entries | 実装 |
| ledger-G026.tsv:295 | 00933650 | copy_palette_strided | 実装 |
| ledger-G026.tsv:296 | 009376a0 | init_ball_socket_atoms | 実装 |
| ledger-G026.tsv:298 | 0093c7d0 | resolve_entries | 実装 |
| ledger-G026.tsv:299 | 00924b40 | quat_to_matrix | 実装 |
| ledger-G026.tsv:304 | 00932840 | convert_hand_event | 実装 |
| ledger-G026.tsv:305 | 0093e980 | build_type_display_name | 実装 |
| ledger-G026.tsv:307 | 0092a1a0 | fill_sphere_info | 実装 |
| ledger-G026.tsv:308 | 00927940 | merge_islands | 実装 |
| ledger-G026.tsv:309 | 0092e650 | clone_single_or_none | 実装 |
| ledger-G026.tsv:310 | 00930430 | (要素/シーム内包) | 実装 |
| ledger-G026.tsv:312 | 00937140 | (要素/シーム内包) | 実装 |
| ledger-G026.tsv:313 | 009378d0 | init_rotation_atoms | 実装 |
| ledger-G026.tsv:314 | 0093bbc0 | convert_motion | 実装 |
| ledger-G026.tsv:316 | 00928690 | move_constraints | 実装 |
| ledger-G026.tsv:317 | 00930820 | hinge_basis | 実装 |
| ledger-G026.tsv:318 | 0092afc0 | limited_hinge_basis | 実装 |
| ledger-G026.tsv:319 | 00924fa0 | matrix_all_finite_flag | 実装 |
| ledger-G026.tsv:320 | 00924f40 | matrix_from_transform_columns | 実装 |
| ledger-G026.tsv:321 | 00920d10 | (要素/シーム内包) | 実装 |
- 是正 (2026-12-06 16:33 指示): コメント中の逆コンパイル識別子 19件 (b100_refl 10 / b100_n56 5 / b100_convert 2 / b100_text 1 / b100_world 1) を機能名の記述へ全て書き換え。再 grep で b100_*.rs 中の該当識別子パターン (FUN_/DAT_/Cls_/GlobalObjectO2) = 0 件を確認。修正後も cargo check exit 0 / cargo test 50 passed を再確認 (flock 待ち 0.0 秒)。是正コミットは git log 参照 (push なし)
