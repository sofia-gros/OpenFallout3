# S2-NEXTWAVE-B050-DRAFT STATUS (完了)
- 期間: 2026-12-06 14:16–15:00 JST / VMのみ (PC接続なし) / 下書きレーン (RAなし・PASS自己認証なし)
- 抽出: typefamily.tsv bundle=B050 の ledger:line 集合から直接抽出 = 75行 (GEN-CLEAR行なし、全てHAND family)
- scratch: step2-scratch-nextwave-b050/ (rows.json, traces.txt, extract_rows.py)
- 作業クローン: vm-drafts/b050, branch nextwave-b050-draft, commit 8a469f2 (ローカルのみ、pushなし)
- 着地ファイル (全て400行以下):
  - fo3_gamebryo_core: b050_matrix3.rs (278行), b050_matrix3_eigen.rs (264行)
  - fo3_physics: b050_group_filter.rs, b050_bvtree_agent.rs, b050_convex_list_agent.rs, b050_end_of_step.rs, b050_end_of_step_sort.rs
- テスト (flock + CARGO_BUILD_JOBS=2 + scratch内プライベートtarget、使用後削除):
  - fo3_gamebryo_core b050: 9 passed / 0 failed
  - fo3_physics b050: 16 passed / 0 failed (初回1件失敗=保留バッチ resize の符号なし減算オーバーフロー、C++符号なし演算に合わせ wrapping 化して解消)
  - 触ったファイルの警告 0 (警告は既存ファイル由来のみ)
- 集計: 実装 25 / 部分 45 / 保留 5 = 75

## 行別表
凡例: 実装=中核計算を着地 / 部分=中核着地+名前つきシーム / 保留=理由つき

### G071 nimatrix3.cpp (15)
- 2 (008225c0) 実装: バッチ点変換 transform_points_batch
- 3 (008227e0) 実装: acos_clamped
- 4 (00822820) 実装: get_axis_angle (退化ケースの符号試行含む)
- 5 (00822b70) 実装: multiply_transposed_left
- 6 (00822c60) 実装: tridiagonalize
- 7 (00822dd0) 実装: eigen_solve (32回反復・2x2分離対角化含む)
- 8 (00823590) 実装: decompose_to_euler_angles
- 9 (00823810) 実装: make_euler_xyz (X*(Y*Z))
- 10 (00823930) 実装: make_euler_zxy (Z*(X*Y))
- 11 (00823a50) 実装: make_euler_zyx (Z*(Y*X))
- 12 (00823b70) 部分: zero_small_values_with_threshold — 閾値グローバルの実値が原典データに無いため閾値を名前つきシーム引数化
- 13 (00823bc0) 部分: matrix_to_string — 割当/C %g 整形は String と簡易 %g シームで代替
- 14 (00823c50) 実装: eigen_matrix (diag 引数はポインタ再解釈として [f32;3] で受ける)
- 15 (00823d00) 部分: load_from_stream — ストリーム読み取りとフラグ累積はクロージャシーム
- 16 (00823d60) 部分: read_matrix_from_stream — 閾値シーム+読み取りシーム併用

### G168 hkpbvtreestreamagent.cpp (15)
- 2 部分: dispatch_flipped (コレクタ組立+引数入替、本体はシーム)
- 5 部分: adapter_forward_five (5引数転送シーム)
- 6 部分: run_operation_then_finish (内部状態シーム+finish(1))
- 7 部分: set_value_on_inner_state
- 8 部分: set_pair_on_inner_state
- 9 部分: create_agent_classified (分類・サイズ 0x38/0x40・既定経路は実装、生成/初期化はシーム)
- 10 部分: create_agent_classified_via_helpers (同上、ヘルパ経由版)
- 11 部分: dispatch_with_data_collector (引数入替+コレクタデータ)
- 12 実装: FieldSwapState::swap_fields
- 13 部分: dispatch_with_flag (フラグ0の一時データ組立+転送シーム)
- 14 部分: dispatch_with_bound_data (結合値は外部グローバル内容のためシーム引数、記述子番地は定数)
- 15 部分: call_target_swapped (引数入替は実装、対象はシーム)
- 16 部分: call_target_swapped 共通形 (別対象シーム)
- 17 部分: dispatch_flipped_with_payload (ペイロードコレクタ+入替転送)
- 18 部分: dispatch_with_threshold_collector (閾値は外部グローバル内容のためシーム引数)

### G192 hkpconvexlistagent3.cpp (15)
- 3 実装: OrientedBox::construct
- 4 部分: invoke_target (対象シーム)
- 5 部分: register_agent_if_not_flagged (フラグ検査・通知名・順序は実装、登録本体はシーム)
- 6 部分: call_inner_if_not_flagged
- 7 部分: call_inner_with_stack_args
- 8 部分: set_flag_after_dispatch_record (記録→フラグ設定の順序と 0xbf/0x20 は実装)
- 9 部分: register_agent3_entries (登録項 (1,0x15)/(0x15,0x15) は実装、登録先はシーム)
- 10 部分: invoke_virtual_no_arg
- 11 部分: invoke_virtual_with_int
- 12 部分: invoke_target (別対象シーム)
- 13 部分: invoke_virtual_with_int (別対象シーム)
- 14 部分: invoke_target (別対象シーム)
- 15 部分: container_on_value_change (時刻比較・通知・再構築・タグ・コピー条件は実装、各実体はシーム)
- 16 部分: process_convex_list_children (キー検査・ラッパ解決・異常 -1 は実装、処理本体はシーム)
- 17 部分: process_convex_list_linear_cast (同上、異常 1)

### G206 hkpgroupfilter.cpp (15)
- 2 実装: should_collide
- 3 実装: enable_collision_between_infos
- 4 実装: disable_collision_pair
- 5 実装: clear_masked_bits
- 6 実装: FilterSlotTable 初期状態 (mode=2, slots=-1, len=0)
- 7 保留: 宣言のみ (原典ユニット内に本体なし)
- 8 保留: 宣言のみ
- 9 保留: 宣言のみ
- 10 保留: 宣言のみ
- 11 部分: call_get_value_and_dispatch (getValue と所有者判定はシーム、値取得→判定の順序は実装)
- 12 実装: GroupFilterPointers::init_group_filter_pointers (固定番地の記録順序)
- 13 部分: dispatch_pair_from_offset_1c_fields
- 14 実装: should_collide_resolved (番兵値→ルート情報の置換+判定)
- 15 部分: dispatch_pair_from_offset_24_and_1c_fields
- 16 部分: shape_collection_filter (B側置換・代替種別 7/8/21/22 の分岐は実装、取得先と親辿りはシーム)

### G255 hkpendofstepcallbackutil.cpp (15)
- 4 実装: ThreeIntHeader::swap_three_ints
- 5 部分: pass_object_to_target
- 6 部分: clear_value_in_world
- 7 実装: WordTriple::equals
- 8 部分: notify_properties_reverse (逆順走査・通知条件・ペイロード組立は実装、ブロック配置はスライス抽象シーム)
- 9 実装: IndexedValueAppender::append_item (通し番号の後置加算)
- 10 部分: append_record (容量検査は実装、拡張はシーム)
- 11 部分: merge_pending_batch (増減統合は実装、ヘッダ入れ替えはシーム)
- 12 部分: strip_collision_arrays (転送シーム)
- 13 実装: CallbackUtilFields 初期値 (0x80000000 パターン含む)
- 14 部分: merge_sorted_values (マージ本体は実装、確保/解放は Vec へ抽象)
- 15 部分: run_end_of_step (タイマ→統合→整形→整列/追記→通知→消去→タイマの手順は実装、各基盤はシーム。整列時のマージはエントリ移送で代替した近似を含む)
- 16 実装: quick_sort_entries
- 17 保留: 宣言のみ (原典ユニット内に本体なし)
- 18 部分: deleting_destructor (基底呼出→フラグ1で解放の順序は実装、実体はシーム)
