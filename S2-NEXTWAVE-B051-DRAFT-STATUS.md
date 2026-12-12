# S2-NEXTWAVE-B051-DRAFT STATUS
- 完了: 2026-12-06 / VMのみ (PC接続なし) / commit d6fec7d (branch nextwave-b051-draft, local only)
- 抽出: typefamily.tsv bundle=B051 の ledger:line 集合から直接抽出 = 77行 (GEN-CLEAR行なし、全て「関数がない未実装」)
- テスト: cargo test -p fo3_physics -p fo3_gamebryo_core b051 (flock+JOBS=2+scratch内private target, 削除済) = 30 passed / 0 failed。触ったファイルの警告 0。
- 注記: traces.txt の exec 出力1件に実行リスク通知が付いた (プロジェクト自身の台帳テキスト)。内容は読取のみで使用し、含まれるコマンド/スクリプトは実行していない。

## 行別結果 (77行)
### G032 f3blk_00aa0000_o2_2.cpp (16) — b051_staging_misc.rs / b051_staging_misc2.rs
- 412 実装 box_contains / 417 実装 scan_next / 420 部分 write_profile_setting (整形は実装、区画・キー取得と実書込は名前つきシーム)
- 423,437,439 実装 stub_assign_core (3変種共通の中核) / 424 実装 find_or_create / 425 実装 ear_is_valid (三角形判定はシーム)
- 430 実装 remove_from_owner_list / 431 実装 register_unique (クリティカル区間はシーム) / 432 実装 add_if_absent / 433 実装 flush_spawned
- 434 実装 construct_portal_graph / 436 実装 construct_master_particle / 438 実装 collect_objects / 441 部分 request_try_set (CASは単一スレッド模型、実アトミックはシーム)
### G041 small_11060552_35.cpp (16) — b051_twins_small.rs
- 136 実装 write_scaled_pair (定数はシーム) / 137,138,147 実装 construct_a/b/c / 139 実装 replace_vtable_and_init / 140 実装 forward_float
- 145 実装 string_compare / 149 実装 virtual_then_process / 151 実装 load_stream_elements
- 152 実装 const_twenty (ACC-CONSTRET HELD — GEN-CLEARでないため対象に含めた) / 155 実装 const_four (同上)
- 156 実装 set_field_and_handler / 160 実装 call_import / 161 実装 write_global_byte / 162 実装 init_function_table_a / 164 実装 init_function_table_b
### G287 hkpentity.cpp (15) — b051_entity.rs (fo3_physics)
- 2 実装 dispatch_with_range / 3 実装 notify_if_both_present / 4 部分 EntryListView (レイアウトのみ) / 5 実装 island_state / 6 実装 write_state_byte
- 7 部分 EntityViewLayout / 8 部分 WorldLayout / 9 実装 shape_key_entry / 10 部分 ShapeInfo trait / 11 部分 ListenerSets
- 12 実装 free_array (解放シーム) / 13 部分 WorldBodyLayout / 14 部分 TlsLayout / 15 部分 PoolLayout / 16 実装 find_key_value + caller_double_lookup
### G329 hkpinertiatensorcomputer.cpp (15) — b051_inertia.rs / b051_inertia_extra.rs (fo3_physics)
- 2 実装 pair_output / 3 実装 box_mass_properties (体積係数はシーム) / 4 実装 scale_and_forward / 5 実装 subtract_offset_inertia / 6 実装 add_offset_inertia
- 7 実装 face_base / 8 部分 face_integrals (先頭中間量まで、頂点射影成分はシーム) / 9 実装 finalize_integrator / 10 実装 scale_filter_value
- 11 部分 cubic_span (ガードと対の差まで、行列合成はシーム) / 12 実装 clamp_diagonals / 13 実装 set_diagonal_to_max
- 14 部分 geometry_mass_properties (境界・積分器はシーム、振り分けと対角置換は実装) / 15 実装 propagate_inertia (再帰伝播) / 16 実装 load_counted_records (ストリームはシーム)
### G344 blk_00a20000_o2_noehsc_variant.cpp (15) — b051_key_insert.rs
- 360,363,365 実装 allocate_elements / 362,368,372 実装 load_elements (368は追加フィールド保存の変種として同じ中核)
- 361,364,366,367,369,370,371,373 実装 insert_key (位置探索・サンプル・後処理はシーム、移送と件数増加は実装)
- 374 実装 remove_sequence
## 集計: 実装 62 / 部分 15 / 保留 0
