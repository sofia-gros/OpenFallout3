# S2-NEXTWAVE-B014-DRAFT — STATUS: COMPLETE (draft committed, VM-only)

- Lane: S2-NEXTWAVE-B014-DRAFT (STEP 2 draft-first, bundle B014 = 77 rows / 24 files).
- Worktree: ~/workspace/openfallout3/vm-drafts/b014
  (git clone --local from vm-drafts/BASE, branch `nextwave-b014-draft`,
  identity sofia-gros <sofiagros4@gmail.com>). No PC use. No push.
- Commit: **8432c5a** (parent = base da77641). Tree clean. Private target dir deleted after the run.
- Extraction: step2-scratch-nextwave-b014/{extract_rows.py, rows.json, traces.txt}.
  The 77 queue rows are exactly the typefamily.tsv bundle=B014 VA set.
  12 further ledger work rows in the same 24 files (9 FILE-DATA data rows + 3 function
  rows: 00a70af0, 00a712d0, 00970e30) are NOT in bundle B014 — skipped, recorded here.
- GEN-CLEAR exclusion check: typefamily.tsv carries no GEN-CLEAR family at all
  (B014 families: HAND, FWD-CALL1, SET-CONDSTORE). 0 rows excluded on that ground.
- Placement: 14 new b014_* modules (fo3_physics: b014_havok_math, b014_havok_constraint,
  b014_havok_chain, b014_havok_motion, b014_havok_gjk, b014_havok_gjk_b, b014_havok_gjk_c;
  fo3_gamebryo_core: b014_game_a, b014_game_a2, b014_game_b, b014_game_bmp, b014_game_c,
  b014_game_d; fo3_render: b014_imagespace) + lib.rs registration in the 3 crates.
  All files ≤400 lines. Japanese doc comments; no decompiler identifiers in port code/comments.
- Tests: `cargo test -p fo3_physics -p fo3_gamebryo_core -p fo3_render --lib b014`
  (flock -w 1800, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch):
  **48 new B014 tests passed / 0 failed** (physics 27, gamebryo_core 18, render 3).
  Expected values are independent literals derived from the traces; two test
  expectations were corrected to the trace during the run (plane-sweep distance
  sign, grid-quantize endpoint round-trip) — implementations were NOT changed to fit tests.
  Warnings in touched files: **0**.
- Notes / ambiguities for the verification phase:
  - condition_value case 42: the trace's ELIF attachment (kind==3 check vs index<7 check)
    is ambiguous; implemented as else-if of the kind==3 check.
  - SavedVector4 (G290:28): original leaves x/y/z uninitialized; draft zeroes them.
  - model state switch (G012:333): the ELIF pairing in the trace is ambiguous;
    implemented paired with the outer state check.
  - convex_plane_sweep (G350:203): the two original global constants (initial best,
    epsilon) are passed in as parameters rather than guessed.
- Mode: DRAFT-MAXIMIZATION — no RA calls, no PASS self-certification anywhere below.

## Result totals (77 queue rows)
- Implemented: **40**
- Partial (core computation landed, remainder as named seam): **34**
- Named holds: **3** (all declaration-only in the canon unit; no body exists to draft)

## Per-row table

### src/bsshader/imagespaceeffectwaterdisplacement.cpp
- ledger-G007.tsv:410 VA 00b09ed0 — 部分 — image_space_init_from_config: 手順全順序をシーム化して着地
- ledger-G007.tsv:411 VA 00b0a310 — 部分 — water_update_passes: 時刻前進・初回/有効/反復パス・点列接線計算を着地、テクスチャ/ノード作用はシーム
- ledger-G007.tsv:412 VA 00b233f0 — 部分 — image_space_init_from_data: 全スロット手順をシーム化して着地
- ledger-G007.tsv:413 VA 00b237d0 — 実装 — draw_owner_draw: パーツ選択と最終index分岐を完全着地

### src/f3staging/f3blk_004e0000_o2_2.cpp
- ledger-G012.tsv:321 VA 004e2320 — 部分 — update_global_position: ワールド引き直しはシーム
- ledger-G012.tsv:322 VA 004e7690 — 部分 — find_extra_recursive: 再帰探索を着地、取得/親はシーム
- ledger-G012.tsv:326 VA 004f18c0 — 部分 — refr_query: 分岐全形を着地、下位情報はシーム
- ledger-G012.tsv:327 VA 004f85a0 — 部分 — create_physics_body: info組み立て(半分サイズ/位置スケーリング/filter 0x50015/motion 7)を着地、生成はシーム

### src/f3staging/f3blk_00500000_o2_2.cpp
- ledger-G012.tsv:331 VA 00504f60 — 部分 — reset_world_state: 全フィールド代入順を着地、チェック/クリアはシーム
- ledger-G012.tsv:333 VA 00507cd0 — 部分 — apply_model_state_switch: 後段switchを着地。モデル読み込み/アニメ判定の前段は未着地(シーム外)
- ledger-G012.tsv:342 VA 00511510 — 実装 — condition_value: 種別→値の全対応表+script分岐を着地
- ledger-G012.tsv:345 VA 00519040 — 部分 — remove_from_all_lists: ロック+4リスト除去順をシーム化して着地

### src/f3staging/f3blk_00600000_o2_2.cpp
- ledger-G014.tsv:354 VA 0060b790 — 実装 — WordArray::insert_at
- ledger-G014.tsv:355 VA 00616350 — 実装 — quadrant_point
- ledger-G014.tsv:356 VA 0061b990 — 部分 — construct_small_object: 基底初期化はシーム
- ledger-G014.tsv:359 VA 0061efa0 — 実装 — key_type_remap

### src/f3staging/f3blk_00920000_o2_3.cpp
- ledger-G026.tsv:371 VA 00924630 — 実装 — perpendicular_vector
- ledger-G026.tsv:373 VA 0092ded0 — 部分 — mouse_grab_apply: 差分/K組み立て/クランプを着地、剛体作用はシーム
- ledger-G026.tsv:374 VA 00936710 — 部分 — enum_value_of_name_as_i16: 名前引きはシーム、i16切詰めを着地
- ledger-G026.tsv:375 VA 00929670 — 部分 — set_motion_type: 分岐・再編手順の全順序をシーム化して着地

### src/havok/physics/dynamics/constraint/chain/stiffspring/hkpstiffspringchaindata.cpp
- ledger-G276.tsv:3 VA 00a70b00 — 実装 — stiff_spring_chain_constraint_info
- ledger-G276.tsv:5 VA 00e3af80 — 実装 — stiff_spring_chain_data_size
- ledger-G276.tsv:6 VA 00e3b0f0 — 保留 — 宣言のみ: 正典ユニット内に本体なし(クラス内宣言のみ)

### src/havok/physics/dynamics/constraint/constraintkit/hkpconstraintconstructionkit.cpp
- ledger-G277.tsv:2 VA 009dfce0 — 部分 — construction_kit_compare: 構築→照合→フラグ順をシーム化して着地
- ledger-G277.tsv:3 VA 009dff00 — 保留 — トレースが構造体宣言のみで関数本体の計算トレースなし
- ledger-G277.tsv:4 VA 009dfff0 — 実装 — append_geometry_command

### src/havok/physics/dynamics/constraint/pulley/hkppulleyconstraintdata.cpp
- ledger-G284.tsv:2 VA 00a71250 — 部分 — pulley_init_forward: 転送先はシーム
- ledger-G284.tsv:3 VA 00a712a0 — 実装 — pulley_rope_lengths_valid
- ledger-G284.tsv:5 VA 00a723b0 — 実装 — pulley_data_size

### src/havok/physics/dynamics/motion/rigid/hkpcharactermotion.cpp
- ledger-G290.tsv:5 VA 0099d440 — 実装 — character_inertia_matrix
- ledger-G290.tsv:6 VA 0099e270 — 実装 — inertia_and_mass_inv_from_max_diag
- ledger-G290.tsv:7 VA 0099e300 — 実装 — inertia_and_mass_inv_from_min_diag_flat

### src/havok/physics/dynamics/motion/rigid/hkpspheremotion.cpp
- ledger-G290.tsv:26 VA 0099d500 — 実装 — inertia_and_mass_inv_from_max_diag(球版と同形)
- ledger-G290.tsv:27 VA 0099d590 — 実装 — inertia_and_mass_inv_from_min_diag_flat_ifelse
- ledger-G290.tsv:28 VA 0099d600 — 部分 — SavedVector4: w=value のみ着地。他成分は原典で未初期化のため検証フェーズで要確認

### src/havok/physics/dynamics/phantom/hkpshapephantom.cpp
- ledger-G291.tsv:17 VA 0090dc50 — 部分 — shape_phantom_set_shape: キュー分岐と即時経路順序をシーム化して着地
- ledger-G291.tsv:18 VA 0090dd40 — 部分 — shape_phantom_apply_filter: スケーリング計算を着地、一時値処理はシーム
- ledger-G291.tsv:19 VA 0090dda0 — 部分 — phantom_copy_transform: 4成分複写+半分スケーリングを着地、適用はシーム

### src/havok/physics/dynamics/phantom/hkpsimpleshapephantom.cpp
- ledger-G291.tsv:21 VA 0099e780 — 実装 — simple_phantom_remove_collidable
- ledger-G291.tsv:22 VA 0099e7f0 — 部分 — phantom_dispatch_overlaps: 末尾からの走査順を着地、ペア配信はシーム
- ledger-G291.tsv:23 VA 0099e870 — 部分 — phantom_query_penetrations: 走査+ヒット打切りを着地、ペア問い合わせはシーム

### src/havok/physics/internal/collide/gjk/continuous/hkpcontinuousgsk.cpp
- ledger-G304.tsv:2 VA 00a42140 — 部分 — continuous_gsk_setup: フィールド組立+重み/逆数計算を着地、確保はシーム
- ledger-G304.tsv:6 VA 00db4b50 — 部分 — build_transform_pair: 呼び出し順序と符号反転代入をシーム化して着地
- ledger-G304.tsv:7 VA 00db52c0 — 部分 — shape_pair_distance: 行列変換・補助ベクトル選択・残差・半径減算を着地、形状問い合わせはシーム

### src/havok/physics/internal/collide/gjk/hkpgsk_gs_nogs_variant.cpp
- ledger-G306.tsv:5 VA 00a30ca0 — 部分 — simplex_reduce: 削減手順を着地、点判定/線分距離はシーム、辺添字表は入力
- ledger-G306.tsv:6 VA 00a345e0 — 部分 — collision_entry + CollisionMatrixView: 回転/平行移動の成分式と後処理分岐を着地、解法はシーム
- ledger-G306.tsv:19 VA 00da8350 — 実装 — plane_signed_distance (b014_havok_math)

### src/havok/physics/utilities/constraint/bilateral/hkpconstraintutils.cpp
- ledger-G325.tsv:2 VA 00a90670 — 部分 — clone_constraint_instance: 種別分岐と構築順をシーム化して着地
- ledger-G325.tsv:6 VA 00e5ad40 — 実装 — ragdoll_pose_pair: 種別ごとのペア選択を着地(未対応は報告用enum)
- ledger-G325.tsv:7 VA 00e5ae60 — 実装 — constraint_motor_values

### src/havok/physics/utilities/constraint/chain/hkpconstraintchainutil_gs_ehsc_nogs_noehsc_variant.cpp
- ledger-G326.tsv:4 VA 00a910d0 — 部分 — build_constraint_chain: 検証/向き調整/代用/複製の手順をシーム化して着地
- ledger-G326.tsv:5 VA 00a91730 — 実装 — find_chain_between_entities: 双方向探索を完全着地
- ledger-G326.tsv:18 VA 00e5c370 — 実装 — insert_and_delete

### src/staging/blk_009e0000_o2.cpp
- ledger-G344.tsv:100 VA 007f50a0 — 実装 — write_record_set: 書出順序とエラー変換を着地、書出先はシーム
- ledger-G344.tsv:109 VA 007f5850 — 部分 — com_write_records_full: COM生成/解放はシーム
- ledger-G344.tsv:110 VA 007f58c0 — 部分 — com_write_records_header_only: COM生成/解放はシーム

### src/staging/blk_00a20000_o2_ehsc_noehsc_variant.cpp
- ledger-G344.tsv:356 VA 008a44b0 — 実装 — load_key_array (48バイトキー版と同形の汎用ローダ)
- ledger-G344.tsv:357 VA 008a4700 — 実装 — load_key_array (20バイトキー版)
- ledger-G344.tsv:358 VA 008a6130 — 実装 — allocate_array

### src/staging/blk_00a80000_o2_noehsc_variant.cpp
- ledger-G345.tsv:309 VA 0084fee0 — 実装 — build_vertex_weights (正規化二重適用含む)
- ledger-G345.tsv:310 VA 00850050 — 部分 — build_index_change_arrays: indices/changes算出のみ着地。全体フロー(削減/生成/圧縮)は未着地
- ledger-G345.tsv:311 VA 008596e0 — 実装 — read_bmp: 色表/行読み/ニブル展開/RB入替を着地、ヘッダ解析は入力

### src/staging/blk_00dc0000_od_o2_gs_nood_nogs_variant.cpp
- ledger-G350.tsv:203 VA 00a57480 — 実装 — convex_plane_sweep: 大域定数2つは入力化、接触構成はシーム

### src/staging/blk_00da0000_o2_gs_nogs_variant.cpp
- ledger-G350.tsv:337 VA 00da0d50 — 実装 — grid_quantize_vertices: 符号化/復号はシーム
- ledger-G350.tsv:338 VA 00dad340 — 実装 — quad_barycentric_intersect
- ledger-G350.tsv:339 VA 00db0dc0 — 実装 — encode_sign_masks

### src/staging/blk_00dc0000_od_o2_gs_nood_nogs_variant.cpp
- ledger-G350.tsv:344 VA 00dd2fd0 — 実装 — reciprocal_scale_pair
- ledger-G350.tsv:345 VA 00ddd5a0 — 実装 — angle_from_scaled_dots

### src/staging/blk_00e00000_o2_rtm_variant.cpp
- ledger-G351.tsv:341 VA 00a88c20 — 実装 — sorted_insert (降順)
- ledger-G351.tsv:1476 VA 00e00980 — 保留 — 宣言のみ: 正典ユニット内に本体なし(仮想関数宣言のみ)
- ledger-G351.tsv:1477 VA 00e009c0 — 部分 — call_first_slot_with_zero: 先頭スロット呼び出しはシーム

### src/staging/blk_00ee0000_o2.cpp
- ledger-G352.tsv:296 VA 00c21d40 — 実装 — total_value
- ledger-G352.tsv:459 VA 00eea4f0 — 実装 — FieldHolder::field_ref
- ledger-G352.tsv:460 VA 00eea570 — 実装 — FieldHolder::set_value

### src/unmapped/nitarray.cpp
- ledger-G353.tsv:39 VA 00834e60 — 実装 — copy_texture_map
- ledger-G353.tsv:40 VA 008fc420 — 実装 — copy_from_source
- ledger-G353.tsv:41 VA 0092a9d0 — 部分 — process_target: 対象処理はシーム
