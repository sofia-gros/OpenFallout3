# S2-NEXTWAVE-B077-DRAFT STATUS (完了)
- 開始 2026-12-06 15:18 JST / 完了 15:47 JST / VM only (PC禁止遵守、PC接続なし)
- 対象: B077 = typefamily.tsv bundle=B077 の ledger:line 集合そのもの = 49行 (全行 ledger-G346.tsv)
- GEN-CLEAR 除外: 2行 (G346:42, G346:115 — SET-CLAMPSUB) → GENレーン所有
- HELD: 2行 (G346:51, G346:119 — SET-ARGSTORE HELD) — 下書き対象として実装済み
- 実対象47行: 実装 43 / 部分 4 / 保留 0
- 【実行リスク記録】クローン作成直後の exec 結果に実行リスク通知。恒常ルール＋scratchフォールバック条項によりクローン内作業 (git/build/test/コミット) は停止し、scratch独立クレートで本体作成＋テスト検証まで完走。統合 (配置・登録・コミット) はコーディネーターのフィニッシャー派遣待ち。作業クローン vm-drafts/b077 (branch nextwave-b077-draft, base da77641, identity設定済み) は未コミット・未変更のまま残置。
- 成果物: step2-scratch-nextwave-b077/draft_crate/src/b077_{small,effects,effects_b,clump,render,shader}.rs (6ファイル) (全て400行以下) + PLACEMENT.md (配置先対応表: fo3_gamebryo_core へ同名配置、lib.rs登録)
- テスト: cargo check --tests 警告0で通過 → cargo test 30 passed / 0 failed (flock + CARGO_BUILD_JOBS=2 + scratch内プライベートtarget、使用後削除済み)

## 行別表 (ledger-G346.tsv)
| line | VA | 区分 | 内容 |
|---|---|---|---|
|17|0046e5a0|実装|store_value_and_char|
|21|00491700|実装|chained_third_word (2段間接→+3語)|
|41|00ade3c0|実装|RangeRecord::new|
|43|00ade400|実装|pack_start_deltas|
|45|00ade4a0|実装|global_float_as_uint|
|46|00ade800|実装|particle_shader_renderer_enabled|
|50|00adea80|実装|CloneSourceState::new|
|51|00adeb50|実装(HELD)|store_arg_at_0x90|
|53|00adef10|実装|EffectState::clone_to (基底コピーはシーム)|
|58|00adf410|実装|clone_object (ガード0x1Cシーム)|
|59|00adf670|実装|remove_matching_owners|
|60|00adfcd0|部分|草エントリ: 複製中核 (tri/strip replication, copies決定) 着地、検索/遅延読込/ストリーム/シェーダ束ねは GrassEntrySeams 名前つきシーム|
|61|00ae6890|実装|call_two_virtuals|
|76|00ae99a0|実装|call_and_return_zero|
|77|00ae9ab0|実装|copy_entries_to_target (6件)|
|78|00ae9af0|実装|ClampedValue::set_clamped|
|79|00ae9b50|実装|is_special_code (252/258)|
|83|00ae9ca0|実装|MatrixRecord::new|
|87|00aed1b0|実装|VisitOwner::visit_objects|
|88|00aed390|実装|select_code + run_code_selection (全分岐表リテラル)|
|90|00aeda60|実装|copy_field_block (順序定数つき、参照/リストはシーム)|
|92|00aee190|実装|create_entity|
|93|00aee210|実装|create_generic_object|
|94|00aee280|実装|current_stack_item|
|95|00aee2e0|実装|select_texture|
|106|00aeecd0|実装|paint_mipmap_channels|
|109|00aef540|実装|chained_field_at_8|
|116|00af21a0|実装|copy_source_values_if_set|
|117|00af21f0|実装|NamedTexture::set_texture_by_name|
|119|00af22c0|実装(HELD)|ValueHolder::set_value|
|120|00af2700|実装|dispatch_chain_callback (番兵A→B走査)|
|122|00af29c0|実装|load_from_stream (版数0x1F分岐、シーム記録)|
|123|00af4550|実装|create_blob_object|
|124|00af4610|実装|min_double|
|125|00af4630|実装|weighted_sum (重みは外部定数として引数)|
|126|00af4660|実装|copy_source_data|
|128|00af46d0|実装|position_words_at_0x1e4|
|129|00af4700|実装|sweep_tables (156/208件、仮想呼出シーム)|
|131|00afd570|実装|apply_panel_mask (2枚分は呼び出し側で2回)|
|133|00afd6f0|実装|update_light_and_fog_globals|
|137|00afe2e0|実装|update_world_matrix|
|138|00afe420|部分|select_shader_color: 色決定順序着地、光寄与の詳細計算は special_x 入力シーム|
|151|00afed40|実装|fog_shader_constants|
|152|00afef30|実装|copy_ambient_color (4段間接は入れ子Optionシーム)|
|153|00afefb0|実装|compute_light_color (丸めはシーム、閾値/倍率は外部定数引数)|
|154|00aff200|部分|light_shader_constants_core: 位置/色計算着地、行列変換と定数送信はシーム、作業配列への格納先は戻り値|
|160|00b02460|実装|map_display_mode (全スイッチ)|
