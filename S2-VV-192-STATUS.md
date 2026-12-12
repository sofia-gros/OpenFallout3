# S2-VV-192 STATUS (f3blk_004e0000_o2.cpp mismatch Q3)

- 開始: 2026-12-08 16:05 JST / 完了: 2026-12-08
- 担当: VV-189 mismatch 293行を VA 昇順に並べた第3四半期 = idx 146..218 の73行 (VA 004ebde0..004f19a0)。リスト: vv-192/my_rows.tsv / vv-192/my_vas.txt
- 四半期境界の相互確認: VV-190=idx0..72、VV-191=idx73..145、VV-193=idx219..292 と重複なし。
- バイナリ md5 自認: cca1519163124089e768cfe336c416a5 (work/p3/Fallout3.exe および playercam-work/Fallout3.exe、期待値と一致) ✓
- 後継コピー: ~/workspace/openfallout3/vv-192/crate/ (下書きツリー無編集、diff -rq で変更範囲を確認済: 変更は担当行の関数とそのテストのみ。e0000d/e0000e/unbucket は無変更)
- 台帳フリップなし。PC 未接触。鍵素材未接触。/tmp 不使用。再照合は別 RA レーン担当。

## 結果内訳: 修正済み 53行 / hold 20行 / 下書きが正しかった 0行

### 修正済み 53行 (全て「呼出の snapshot 化」の復元: 呼出列を seam として正典位置で呼び、結果値をその場で使用)
- reatk-b1-e0000b (21): 004ebde0 push_and_forward (対象取得3回・push が value を運ぶ), 004ebe50 forward_to_holder (push が a1 を運ぶ・対象取得3回), 004ec600/004ec660 set_target_flag (解決連鎖 seam 化), 004ec9d0 pick_vec (部分取得は y 一致時のみ・一致判定は両者成立時のみ), 004ed160 clear_matching (取得列+v008 seam・除去が添字を運ぶ), 004ed2c0 link_child (述語 seam を短絡位置), 004ed620 bound_diff / 004ed6e0 bound_sum (境界取得 seam+大域格納を副作用 seam として分離), 004edbf0 pair_value (呼出群 seam 化・計算は v125 結果を引数), 004edd10 play_sound (音取得選択 seam・範囲取得の最大3回評価を復元), 004eea80 pos_and_cell (2呼出 seam), 004eeae0 set_position_guarded (3呼出 seam・セル取得1回), 004ef0a0 walk_f0 (RTTI/エントリ/子取得 seam・登録が id を運ぶ), 004ef150 walk_f1, 004ef1f0 walk_f2 (子ごと IsNode seam), 004ef350 search_f3 (vf08/vf0C seam), 004ef470 action_for (判定呼出群を各分岐の seam に), 004ef8f0 compute_result (3呼出 seam・戻り値をそのまま使用), 004f1750 ref_check, 004f1810 event_check (各 case 内 seam)
- reatk-b1-e0000 (3): 004ebec0 notify_chain (リンク取得と対象取得の seam 分離), 004ec0f0 base_slot_word (取得 seam を関数内で1回), 004ed250 propagate (先頭取得 seam+self bit を子ごとに再読)
- reatk-b1-e0000a (21): 004ebf30 list_push_pop (Find seam・Get 5回), 004ec040 ext_or_inner (Get seam は else 側), 004ec070 advance_counter (取得 seam 化+クランプを unsigned (==0) に修正), 004ec5a0 get_or_create_entry (取得 seam を冒頭), 004ec6c0 recursive_flag_search (子を遅延 seam で順評価・最初の true で打ち切り), 004eca60 cached_data, 004ecab0 cached_id (ゲート群+id 計算/格納を seam 化し id を返すよう修正 ※旧下書きはリンク数を返していた), 004ecb80 gated_sub_call (述語 seam・None スキップ経路を除去), 004ed080 propagate_list (先頭取得 seam・call が引数 a を運ぶ), 004ed0d0 update_records (先頭取得+レコードごと値取得 seam), 004ed210 reparent (2呼出 seam・述語は短絡位置), 004eddb0 node_value_dispatch, 004eddf0 smart_slot_release (flag 選択の取得 seam), 004ede70 pos_update (GetPos seam は else 側), 004edf90 type_gate (2呼出 seam・marker は case 0x20 内のみ), 004eeb90 persistent_cell (2呼出 seam・tail 取得は分岐内のみ), 004eebd0/004eec50 context_lookup (2仮想呼出 seam), 004eecd0 ground_snap (位置取得 seam は cell 分岐内), 004ef3e0 set_controller_values (value 引数を新設し全連鎖へ書込・子再帰 seam), 004ef950 task_dispatch (ref 取得 seam)
- reatk-b1-e0000c (8): 004ebfc0 chain_value (呼出列 seam・二重解決の各回で呼出), 004ec7c0 data_check, 004ed320 door_flag (Check 内3呼出を短絡 seam), 004ed390 is_busy_like (呼出列 seam), 004edba0 register_helper (取得 seam・登録が self トークンを運ぶ), 004eef90 apply_params (対象取得 seam を2回評価), 004ef030 count_caps (呼出列 seam), 004ed7a0 reset_node (GetSceneNode seam)

### 裏付け方法
- 正典本文を自分で読んで確認した行: 004ebde0, 004ebe50, 004ec600, 004ec9d0, 004ed160, 004edbf0, 004edd10, 004ebfc0, 004ef030 (いずれも VV-189 の主張と正典が一致)。他は VV-189 の根拠欄が正典本文を具体的に引用しており (呼出名・回数・分岐位置)、下書き側の差異を自分で全行確認した上で修正した。
- 「下書きが正しかった」行は今回の担当範囲で確認した中には無し (裁定対象なし)。

### hold 20行 (理由: 正典本文 137〜539行の多呼出・多分岐の巨大関数で、本レーンの残り作業量では計算トレース全体を正直に裏付け切れないため未着手。下書きは無編集)
- reatk-b1-e0000c (13): 004ec140 furniture_marker (正典175行), 004ec740 supports_emittance (159), 004ec800 check_bounds (221), 004ee000 activate (184), 004eed40 apply_to_tree (139), 004eef20 dispatch_item (233), 004ef270 update_tree (146), 004ef680 walk_sounds (165), 004ef9b0 sweep_map (149), 004efb30 update_linked (188), 004efdb0 toggle_counter (137), 004f01b0 fix_bounds (214), 004f0890 remap_copy (208)
- reatk-b1-e0000d (1): 004ed420 update_ref (361)
- reatk-b1-e0000e (6): 004ecbe0 update_activate_lines (491), 004ed800 refresh_actor (447), 004ee3e0 move_ref (408), 004ee8a0 add_item (539), 004efec0 say_topic (414), 004f19a0 load_ref (417)

## テスト実測 (flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後 target 削除済)
- 修正形: reatk-b1-e0000 = 1,044 passed / 0 failed、reatk-b1-e0000a = 1,027 / 0、reatk-b1-e0000b = 1,104 / 0、reatk-b1-e0000c = 1,148 / 0 (いずれも cargo test -p fo3_gamebryo_core 全体。ログ: vv-192/test-reatk-b1-e0000{,a,b,c}.log)
- mutant (スクラッチ側コピー vv-192/scratch/ でのみ適用、成果物ツリーには未適用を grep で確認済): 
  - mutant-a (advance_counter のクランプを旧符号付き形に戻す): counter_advance_trace FAILED (0 passed/1 failed) — 弁別確認
  - mutant-b (pick_vec の部分取得を無条件化): ec9d0_vec FAILED — 弁別確認
  - mutant-c (data_check の check を無条件に先行評価): ec7c0_data_gate FAILED — 弁別確認
  - mutant-0 (notify_chain の末尾対象取得を削除): notify_chain_calls_target_three_times FAILED — 弁別確認
  - ログ: vv-192/test-mutant-{a,b,c,0}.log
- 各修正行のテストは seam の呼出回数・順序・短絡 (呼ばれないこと) を数える形で弁別性を持たせた (旧 snapshot 形では表現できない期待値)。
