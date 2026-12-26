//! V4 往復テスト (合成セーブ)。
//!
//! 実セーブでの往復は 2026-12-04 に実 `.fos` 10 件で実証済み
//! (SAVE-VERIFY)。ここではモデル化した全領域を含む合成セーブで
//! 「読み → 書き = バイト一致」と「状態 → 保存 → 読込 → 状態」の
//! 等価性を検証する。

use fo3_esm::FormId;
use fo3_save::payload::{QuestBlock, QuestStageEntry, ScriptBlock, ScriptVar, ScriptVarValue};
use fo3_save::record::QUEST_TYPE_INDEX;
use fo3_save::{
    ChangeRecord, EngineSaveState, GlobalDataEntry, PlayerWorldState, SaveFile, SaveMeta,
    GLOBAL_DATA_TYPE_PLAYER_WORLD,
};
use fo3_script::scda::Value as ScdaValue;
use fo3_script::ScriptVm;

/// 全領域を含む合成セーブ。
fn full_synthetic_save() -> SaveFile {
    let mut file = SaveFile::default();
    file.header.player_name = b"Albert".to_vec();
    file.header.karma_title = b"Paragon".to_vec();
    file.header.player_level = 7;
    file.header.play_time = b"012.34.56".to_vec();
    file.header.location_name = b"Vault101d".to_vec();
    file.header.shot_width = 2;
    file.header.shot_height = 2;
    file.header.screenshot = vec![0x11; 2 * 2 * 3];
    file.header.save_counter = 0xDEAD_BEEF;
    file.plugins = vec![
        "Fallout3.esm".into(),
        "Anchorage.esm".into(),
        "ThePitt.esm".into(),
    ];
    // グローバルデータ (payload は不透明のまま保持される)
    let mut payload0 = fo3_save::buffer::SaveBuffer::new();
    payload0.write_u32(0x1122_3344);
    file.global_data = vec![
        GlobalDataEntry {
            type_id: 0,
            data: payload0.as_slice().to_vec(),
        },
        GlobalDataEntry {
            type_id: 5,
            data: vec![1, 2, 3, 0x7C, 9],
        },
    ];
    file.global_data_1000 = vec![GlobalDataEntry {
        type_id: 1000,
        data: vec![42],
    }];
    // 変更レコード: サイズクラス 0/1/2 + 生成フォーム + クエスト
    let quest_payload = {
        let qb = QuestBlock {
            base_data: None,
            quest_flags: None,
            float_field: None,
            stages: Some(vec![QuestStageEntry {
                stage_index: 10,
                byte2: 0,
                log_entries: vec![],
            }]),
            script: Some(ScriptBlock {
                vars: vec![ScriptVar {
                    id: 3,
                    value: ScriptVarValue::Float(2.5),
                }],
                tail: None,
            }),
            pairs: None,
        };
        qb.encode().unwrap()
    };
    file.change_records = vec![
        ChangeRecord {
            ref_id: 0x0000_1234,
            change_flags: 0,
            form_type_index: 31, // REFR 系
            version: 21,
            data: vec![7; 10],
        },
        ChangeRecord {
            ref_id: 0xFF00_00AA,
            change_flags: 1,
            form_type_index: 31,
            version: 21,
            data: vec![8; 300], // サイズクラス 1
        },
        ChangeRecord {
            ref_id: 0x0000_9999,
            change_flags: 0,
            form_type_index: 30, // CELL 系
            version: 21,
            data: vec![9; 70_000], // サイズクラス 2
        },
        ChangeRecord {
            ref_id: 0x0000_0777,
            change_flags: 0xC000_0000,
            form_type_index: QUEST_TYPE_INDEX,
            version: 21,
            data: quest_payload,
        },
    ];
    file.form_id_array_1 = vec![0, 0x0000_1111, 0xFF00_2222];
    file.form_id_array_2 = vec![0, 0x0000_3333];
    file.string_table = vec![b"created-thing-1".to_vec(), b"created-thing-2".to_vec()];
    file
}

#[test]
fn synthetic_save_byte_roundtrip() {
    let file = full_synthetic_save();
    let bytes = file.write();
    let parsed = SaveFile::read(&bytes, &|v: u32| Some(v)).expect("parse synthetic save");
    assert_eq!(parsed, file);
    // 再書き出しもバイト一致 (構造的等価性)
    assert_eq!(parsed.write(), bytes);
}

#[test]
fn minimal_save_byte_roundtrip() {
    let file = SaveFile::default();
    let bytes = file.write();
    let parsed = SaveFile::read(&bytes, &|v: u32| Some(v)).expect("parse minimal save");
    assert_eq!(parsed, file);
    assert_eq!(parsed.write(), bytes);
}

#[test]
fn corrupt_inputs_error_not_panic() {
    let bytes = full_synthetic_save().write();
    // マジック破壊
    let mut bad = bytes.clone();
    bad[0] = b'X';
    assert!(SaveFile::read(&bad, &|v: u32| Some(v)).is_err());
    // 切り詰め (各位置)
    for cut in [0, 5, 11, 20, bytes.len() / 2, bytes.len() - 1] {
        assert!(SaveFile::read(&bytes[..cut], &|v: u32| Some(v)).is_err(), "cut at {cut}");
    }
    // spacer 破壊: ヘッダセクション内の spacer を潰す
    let mut bad = bytes.clone();
    // [11 magic][4 len][u32 version]['|'] — spacer は offset 19
    bad[19] = 0;
    assert!(SaveFile::read(&bad, &|v: u32| Some(v)).is_err());
    // 末尾ゴミ
    let mut bad = bytes.clone();
    bad.push(0);
    assert!(SaveFile::read(&bad, &|v: u32| Some(v)).is_err());
}

#[test]
fn state_roundtrip_mapped_surface() {
    let mut vm = ScriptVm::new();
    let quest = FormId(0x0000_0777);
    vm.quest_manager.current_stages.insert(quest, 20);
    vm.quest_manager
        .stage_history
        .insert(quest, [10, 20].into_iter().collect());
    vm.scda_vars.insert((quest, 3), ScdaValue::Num(2.5));
    vm.scda_vars
        .insert((quest, 4), ScdaValue::Ref(FormId(0x0000_1111)));
    // グローバル変数表 (タイプ 3) も .fos にネイティブ往復する
    vm.globals_by_id.insert(FormId(0x0000_2222), 9.0);

    let meta = SaveMeta {
        player_name: "Albert".into(),
        player_level: 7,
        karma_title: "Paragon".into(),
        location_name: "Vault101d".into(),
        play_time: "012.34.56".into(),
        plugins: vec!["Fallout3.esm".into()],
    };
    let state = EngineSaveState::capture(&vm, meta);
    assert_eq!(state.globals.len(), 1);

    let file = state.to_save_file();
    let bytes = file.write();
    let parsed = SaveFile::read(&bytes, &|v: u32| Some(v)).expect("parse state save");
    let restored = EngineSaveState::from_save_file(&parsed);

    // マッピング面の等価性
    assert_eq!(restored.meta, state.meta);
    assert_eq!(restored.quests.len(), 1);
    assert_eq!(restored.quests[0].quest, quest);
    assert_eq!(restored.quests[0].reached_stages, vec![10, 20]);
    assert_eq!(restored.quests[0].current_stage, 20);
    assert_eq!(restored.script_vars.len(), 2);
    assert!(restored
        .script_vars
        .contains(&(quest, 3, ScriptVarValue::Float(2.5))));
    assert!(restored
        .script_vars
        .contains(&(quest, 4, ScriptVarValue::Ref(0x0000_1111))));
    // グローバル変数表 (タイプ 3, FUN_006d1e80) の往復を検証する
    assert_eq!(restored.globals, vec![(FormId(0x0000_2222), 9.0)]);

    // 復元した状態を新しい VM へ適用できる
    let mut vm2 = ScriptVm::new();
    restored.apply(&mut vm2);
    assert_eq!(vm2.quest_manager.current_stages.get(&quest), Some(&20));
    assert_eq!(vm2.scda_vars.len(), 2);
}

#[test]
fn state_roundtrip_player_world() {
    // プレイヤー／ワールド位置状態 (グローバルデータ タイプ 1) が
    // 状態 → ファイル → 状態で往復すること。
    let player_world = PlayerWorldState {
        data_handler_field_194: 0x1122_3344,
        worldspace: 0x0000_003C,
        grid_x: 5,
        grid_y: 0xFFFF_FFFE,
        parent_cell: 0x0001_9ABC,
        position: [1234.5, -678.25, 90.0],
        tail_form_id: 0x0002_ABCD,
        tail_object_field_04: 0x0BAD_F00D,
        tail_float: 0.25,
        tail_player_value: 77,
        tail_flag: 1,
    };
    let mut state = EngineSaveState {
        player_world: Some(player_world),
        ..Default::default()
    };

    let file = state.to_save_file();
    // タイプ 1 エントリが表 1 に 1 件だけ載る。
    assert_eq!(file.global_data.len(), 1);
    assert_eq!(file.global_data[0].type_id, GLOBAL_DATA_TYPE_PLAYER_WORLD);

    let bytes = file.write();
    let parsed = SaveFile::read(&bytes, &|v: u32| Some(v)).expect("parse player world save");
    // ファイルとしてもバイト往復が一致する。
    assert_eq!(parsed.write(), bytes);

    let restored = EngineSaveState::from_save_file(&parsed);
    assert_eq!(restored.player_world, Some(player_world));

    // player_world が無い状態ではエントリ自体が出ない。
    state.player_world = None;
    let file = state.to_save_file();
    assert!(file.global_data.is_empty());
    let bytes = file.write();
    let parsed = SaveFile::read(&bytes, &|v: u32| Some(v)).expect("parse no-player save");
    assert_eq!(EngineSaveState::from_save_file(&parsed).player_world, None);
}

#[test]
fn state_roundtrip_player_world_dlc_ids() {
    // DLC 出自の配置でもプラグイン byte が往復すること。
    // 書き出しが formID 配列 1 へ登録して index を書くようになる
    // 前は、配列が空で格納値も生 ID 前提だったため、24 ビット
    // 格納への切り詰めで出自 byte が落ちていた
    // (実測: 親セル 0x050085FC → 0x000085FC、
    // SAVE-DLC-GATE-REPORT)。
    let player_world = PlayerWorldState {
        data_handler_field_194: 0,
        worldspace: 0x0000_003C,
        grid_x: 0,
        grid_y: 0,
        parent_cell: 0x0500_85FC, // Zeta の DLC05TestUtility (実測)
        position: [100.0, 200.0, 300.0],
        tail_form_id: 0xFF01_2345, // 生成フォームはマーカー経路
        tail_object_field_04: 0,
        tail_float: 0.0,
        tail_player_value: 0,
        tail_flag: 0,
    };
    let state = EngineSaveState {
        player_world: Some(player_world),
        ..Default::default()
    };

    let file = state.to_save_file();
    // 配列 1 にはワールドスペースと親セルが登録順に載り、
    // 生成フォームの末尾 ID は登録されない。
    assert_eq!(file.form_id_array_1, vec![0, 0x0000_003C, 0x0500_85FC]);
    // 格納されたタイプ 1 のフィールドは配列 index (末尾は
    // 生成フォームのマーカー符号化)。
    let stored = PlayerWorldState::decode(&file.global_data[0].data).unwrap();
    assert_eq!(stored.worldspace, 1);
    assert_eq!(stored.parent_cell, 2);
    assert_eq!(stored.tail_form_id, 0x0081_2345);

    let bytes = file.write();
    let parsed = SaveFile::read(&bytes, &|v: u32| Some(v)).expect("parse dlc player world save");
    assert_eq!(parsed.write(), bytes);
    let restored = EngineSaveState::from_save_file(&parsed);
    assert_eq!(restored.player_world, Some(player_world));
}

#[test]
fn capture_apply_roundtrip_full_snapshot() {
    let mut vm = ScriptVm::new();
    let quest = FormId(0x0000_0777);
    vm.quest_manager.current_stages.insert(quest, 20);
    vm.quest_manager
        .stage_history
        .insert(quest, [10, 20].into_iter().collect());
    vm.quest_manager.completed_quests.insert(quest);
    vm.quest_manager
        .objectives_displayed
        .insert((quest, 100), true);
    vm.globals_by_id.insert(FormId(0x0000_2222), 9.0);
    vm.scda_vars.insert((quest, 1), ScdaValue::Num(-1.25));

    let state = EngineSaveState::capture(&vm, SaveMeta::default());
    let mut vm2 = ScriptVm::new();
    state.apply(&mut vm2);
    let state2 = EngineSaveState::capture(&vm2, SaveMeta::default());
    assert_eq!(state, state2);
}
