# S2-NEXTWAVE-B033-FIN STATUS
更新: 2026-12-06 15:10 JST 完了（フィニッシャー、前任 DRAFT は実行リスク通知で停止・成果物引き継ぎ済み）

- 承認: オーナー事前承認済み（2026-11-26 恒常ルール／2026-12-06 11:48 オーナー本人 go-ahead、STEP2-STATUS 記録済み）。本レーンはその承認を明示して継続し、完走した。
- クローン: vm-drafts/b033（branch nextwave-b033-draft）
- コミット: f7bd8c7（ローカルのみ、push なし）
- テスト: cargo test -p fo3_gamebryo_core -p fo3_physics b033（flock + CARGO_BUILD_JOBS=2 + scratch 内プライベート CARGO_TARGET_DIR、終了後削除済み）
  - fo3_gamebryo_core: 21 passed / 0 failed
  - fo3_physics: 22 passed / 0 failed
  - 触ったファイルの警告: 0（check で確認。他ファイルの既存警告のみ）
- 結果: 75行中 実装 60／部分 14／保留 1（named-hold）

## 行別表

凡例: 実装=中核計算を実装（名前付きシームあり）／部分=中核＋シーム明示の部分着地／保留=理由つき保留

### src/bsshader/particleshaderproperty.cpp (G008)
| 行 | VA | 結果 | 備考 |
|---|---|---|---|
| G008:290 | 00b28f90 | 実装 | advance_particle_times |
| G008:291 | 00b290a0 | 実装 | init_particles（乱数/テクスチャ添字シーム） |
| G008:292 | 00b29470 | 実装 | spawn_particle_from_targets。先頭要素が無効な場合の原典未初期化読みはゼロとして記録 |
| G008:293 | 00b29640 | 実装 | ensure_float_quad_table |
| G008:295 | 00b29740 | 部分 | pick_particle。メッシュビューはデータ＋有効フラグでモデル化、補間のスクラッチベクトルは素のスケーリングとして解釈 |
| G008:296 | 00b29b00 | 実装 | spawn_particle_from_emitters |
| G008:297 | 00b29e00 | 実装 | update_particles（スポーン方式切替はシーム側） |
| G008:298 | 00b2a070 | 実装 | destroy（共有参照数/表解放） |
| G008:299 | 00b2a1f0 | 実装 | ParticleEmitterState::new |

### src/f3staging/f3blk_00420000_o2_2.cpp (G011)
| 行 | VA | 結果 | 備考 |
|---|---|---|---|
| G011:11 | 004225a0 | 実装 | sampler_maybe_add |
| G011:14 | 004260d0 | 実装 | release_indirect_refcount |
| G011:15 | 00427200 | 実装 | lookup_map_entry |
| G011:17 | 00429340 | 実装 | run_queued_magic_item |
| G011:18 | 0042b280 | 実装 | guarded_pool_owner_new |
| G011:19 | 0042ba60 | 実装 | hazard_queue_push（CAS 操作は trait シーム） |
| G011:20 | 0042c010 | 実装 | queued_helmet_new |
| G011:24 | 00434130 | 実装 | classify_argument_category |
| G011:26 | 0043ac20 | 部分 | batch_test_set_mode。モード遷移+ワールド選択が中核、セル走査パスは scan_pass シーム |

### src/f3staging/f3blk_00460000_o2_2.cpp (G012)
| 行 | VA | 結果 | 備考 |
|---|---|---|---|
| G012:2 | 00461690 | 実装 | assign_anim_group（種別表/適用/通知シーム） |
| G012:3 | 00462020 | 部分 | anim_data_update。キュー排出/予約発送/タイマ/アイドルが中核、移動・セクション更新は update_sections シーム。スイッチ fallthrough は f3_decomp 原典で確認済み |
| G012:7 | 0046c770 | 実装 | obj46c770_new |
| G012:8 | 0046c8c0 | 実装 | plane_owner_init |
| G012:10 | 0046dbe0 | 実装 | primitive_box_new |
| G012:11 | 0046df60 | 部分 | build_quad_vertices + quad_node_branch。頂点/色/添字計算が中核、シーングラフ組み立ては対象外シーム |
| G012:12 | 00470960 | 実装 | classify_record_by_name |
| G012:13 | 00472750 | 部分 | remap_skin_bones。ボーン付け替え+警告収集が中核、親アタッチはボーンループ内の原典を 1 回に集約 |
| G012:16 | 004792a0 | 実装 | delete_global_singletons（52 全域ポインタ分を順序取り出し） |

### src/havok/.../hkpspheretriangleagent.cpp (G178)
全行、距離計算はシーム、プロファイル記録（rdtsc 計測）は計測専用として省略。
| 行 | VA | 結果 |
|---|---|---|
| G178:2 | 009c2b20 | 実装（create_target_agent、確保はシーム側） |
| G178:3 | 009c6cc0 | 実装（query_d3d_collector） |
| G178:4 | 009c6f40 | 実装（forward_if_flag_set） |
| G178:5 | 009c6fd0 | 実装（sphere_triangle_process） |
| G178:6 | 009c7130 | 実装（agent_process_with_quaternion） |
| G178:7 | 009c7b00 | 実装（d3d_object_dispatch） |
| G178:8 | 009c7e50 | 実装（cpu_object_dispatch） |
| G178:9 | 009c7e90 | 実装（dispatch_with_functor） |

### src/havok/.../hkppredgskagent3.cpp (G197)
| 行 | VA | 結果 | 備考 |
|---|---|---|---|
| G197:2 | 009ca110 | 実装 | forward_to_target |
| G197:3 | 009cbf10 | 実装 | register_script_handlers（ハンドラは割当順の抽象トークン） |
| G197:4 | 009cbfb0 | 実装 | remove_entry_by_id |
| G197:5 | 009cbff0 | 実装 | insert_slot_id |
| G197:6 | 009cc030 | 実装 | find_entry_by_key |
| G197:7 | 009cc070 | 実装 | agent_record_release_size |
| G197:8 | 009cc0e0 | 実装 | dispatch_input_record |
| G197:9 | 009cc270 | 部分 | agent3_process。連続物理の分岐と次オフセット計算が中核、TOI/マニフォールド実処理はシーム |

### src/havok/.../hkpconvexlistshape.cpp (G232)
| 行 | VA | 結果 | 備考 |
|---|---|---|---|
| G232:2 | 00896c00 | 保留 | family=ACC-LOADRET／held=HELD の named-hold のため書かない（指示通り） |
| G232:4 | 009edb10 | 実装 | get_child_shape_data |
| G232:5 | 009edba0 | 実装 | sum_virtual_results |
| G232:7 | 009ede40 | 実装 | get_next_key |
| G232:8 | 009ede60 | 実装 | shape_table_lookup |
| G232:9 | 009ede70 | 実装 | convex_list_support_point（初期最大値は原典定数を f32 最小値でモデル化） |
| G232:10 | 009ee1f0 | 実装 | search_entry（末端判定はシーム） |
| G232:11 | 009ee2f0 | 実装 | convex_list_cast_ray |

### src/havok/.../hkptransformcollapseutil.cpp (G324)
| 行 | VA | 結果 | 備考 |
|---|---|---|---|
| G324:2 | 00a04270 | 実装 | collect_shape（ラッパ） |
| G324:3 | 00a050e0 | 部分 | process_shape。リスト/変換の置換が中核、追加畳み込みはシーム、凸変換の末尾はトレース切断部 |
| G324:4 | 00a05580 | 部分 | remap_collision_shapes。完走時の戻り値はトレース未確定のため 0 で記録 |
| G324:5 | 00a056a0 | 実装 | cleanup_shape_data |
| G324:6 | 00a05750 | 実装 | find_mapped_value |
| G324:7 | 00a05790 | 実装 | set_entry_value（旧値の参照 0 時の削除は参照数モデルに集約） |
| G324:8 | 00a058b0 | 実装 | build_shape_data_table |
| G324:9 | 00a29d60 | 実装 | cleanup_ref_pairs |

### src/staging/blk_00ca0000_o2_rtm_variant.cpp (G348)
| 行 | VA | 結果 | 備考 |
|---|---|---|---|
| G348:351 | 0090f200 | 実装 | advance_packed_index |
| G348:352 | 00924a70 | 実装 | quaternion_axis_decomposition（軸調整シーム、角度 = 2*acos(w) でモデル化） |
| G348:353 | 0092b950 | 実装 | velocity_controller_apply |
| G348:354 | 0092b9f0 | 部分 | attach_time_controller。取得/生成/補助はシーム、定数は引数 |
| G348:355 | 0092ce00 | 部分 | shape_updater_apply。本体差し替えが中核、子形状ループはシーム |
| G348:356 | 00931b40 | 実装 | owner_validate_and_notify |
| G348:357 | 00931b80 | 部分 | apply_node_color。色/アルファ計算が中核、適用先書き込みはシーム |
| G348:358 | 00943080 | 実装 | register_slot（プロファイル記録は省略） |

### src/staging/blk_00e20000_od_o2_nood_variant.cpp (G351)
| 行 | VA | 結果 | 備考 |
|---|---|---|---|
| G351:363 | 00a994b0 | 部分 | init_tetra_hull。初期化表は原典でも extern のため引数シーム、法線計算はシーム、差分符号は (頂点0 - 頂点1) でモデル化 |
| G351:1504 | 00e29a10 | 実装 | split_positions |
| G351:1505 | 00e2a390 | 部分 | add_split_jobs。自動経路は全実装、非自動経路は分割シーム＋末尾トレース切断 |
| G351:1506 | 00e2ab00 | 実装 | transpose_vectors（シャッフル列を完全再現） |
| G351:1507 | 00e2b510 | 部分 | process_ray_batch。初期化と書き戻しが中核、バンドル構築/ディスパッチはシーム |
| G351:1508 | 00e31470 | 実装 | min_vector_array（空列は原典未定義→ゼロで記録） |
| G351:1509 | 00e314c0 | 実装 | max_point_array（同上） |
| G351:1510 | 00e3a1e0 | 実装 | init_track_keys |

## モジュール配置
- fo3_gamebryo_core: b033_particle_emitter / b033_particle_update / b033_particle_pick / b033_staging_0042 / b033_batch_test / b033_staging_0046 / b033_staging_0046_small / b033_staging_0047
- fo3_physics: b033_sphere_triangle_agent / b033_predgsk_agent3 / b033_convex_list_shape / b033_transform_collapse / b033_staging_ca / b033_shape_updater / b033_staging_e2 / b033_staging_e2_jobs
- 全ファイル 400 行以下、lib.rs 登録済み。RA は呼んでいない（下書きのみ、PASS 自己認証なし）。
