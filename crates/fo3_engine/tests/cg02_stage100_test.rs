//! CG02 ステージ 100 Result Script の回帰テスト。
//!
//! S17-3 レーンが実測した事象: 実文の前段 `player.additem vaultsuit101
//! 1 1` が VM の EDID 解決失敗 (ParseError) でブロック実行ごと中断し、
//! 後段の `player.AgeRace 1` と末尾の `setstage CG03 0` が実行されず、
//! CG02→CG03 遷移 (10 歳→16 歳) が発火しなかった。
//!
//! 原因: ScriptVm の名前解決テーブルにはクエストと PACK の EDID しか
//! 登録されておらず、ARMO 等のフォーム引数が引けなかった。原典は
//! SCDA を実行し、フォーム引数はコンパイル時に全レコード種を対象に
//! 解決済みの FormID であるため、この失敗は原典では起こり得ない。
//! 修正: EsmMasterContext が全ベースレコードの EDID 索引を保持し、
//! initialize_from_master がそれを登録する (被覆の全種化)。
//!
//! 本番経路について: 出荷スクリプトのステージ設定はテキスト経路の
//! `setstage` → `ScriptVm::set_stage` に着地し、Result Script は
//! `execute_block` で実行される (SCDA 経由の SetStage も同じ
//! execute_block で遅延消化される)。本テストは実 GameState を構築し
//! その本番入口から駆動する。
//!
//! 実 ESM が無い環境ではスキップする (既存テストと同じ方式)。

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_vfs::VfsManager;
use glam::Vec3;

use fo3_engine::types::GameTarget;
use fo3_engine::GameState;
use fo3_script::PlayerAgeRequest;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const CG02: FormId = FormId(0x00014E84);
const CG03: FormId = FormId(0x00014E85);
/// 実測: ARMO `VaultSuit101` (Fallout3.esm)
const VAULTSUIT101: FormId = FormId(0x0000431E);

/// 実 ESM のマスター文脈で GameState を構築する (chargen_gates_test と同じ形)。
fn build_game() -> Option<GameState> {
    let env_esm = std::env::var("FO3_DATA_DIR")
        .ok()
        .map(|d| std::path::PathBuf::from(d).join("Fallout3.esm"));
    let path = env_esm
        .filter(|p| p.exists())
        .unwrap_or_else(|| Path::new(ESM_PATH).to_path_buf());
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return None;
    }
    let mut reader = EsmReader::open(&path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = fo3_engine::combat::CombatResolver::from_master(&master);
    let radio_manager = fo3_engine::radio::RadioManager::new(&master);
    let mut vfs = VfsManager::new();
    let anim = fo3_engine::anim::AnimState::new(
        &GameTarget::Cell("Vault101d".to_string()),
        &mut vfs,
    );
    let player = fo3_engine::player::PlayerController::new(
        1.0,
        Vec3::new(-5275.8867, -7148.175, 7542.536 + 64.0),
        fo3_physics::RapierPhysicsWorld::new(),
    );
    Some(GameState {
        vm,
        dispatcher,
        master_context: Arc::new(master),
        vfs,
        data_dir: String::new(),
        nav_graph: fo3_navigation::NavGraph::new(),
        markers: HashMap::new(),
        markers_by_cell: HashMap::new(),
        refrs_by_cell: HashMap::new(),
        screen_fade_color: [0.0, 0.0, 0.0, 1.0],
        screen_fade_alpha: 0.0,
        frame_count: 0,
        ai: fo3_engine::ai::AiManager::new(),
        combat,
        inventory: fo3_engine::inventory::PlayerInventory::new(),
        interactables: Vec::new(),
        focused_interactable: None,
        refr_bindings: HashMap::new(),
        animators: HashMap::new(),
        player,
        anim,
        streamer: None,
        stream_loader: None,
        sound_engine: fo3_engine::sound::SoundEngine::new(),
        music_manager: fo3_engine::music::MusicManager::new(),
        radio_manager,
        chargen_menu: fo3_engine::chargen_menu::ChargenMenu::new(),
        current_cell: None,
    })
}

#[test]
fn cg02_stage100_result_script_runs_to_completion() {
    let Some(mut game) = build_game() else {
        return;
    };

    // 本番入口: クエストスクリプトの `setstage CG02 100` が着地する先。
    game.vm.set_stage(CG02, 100);

    // AddItem が着地した (ARMO VaultSuit101 を 1 つ所持)。
    assert_eq!(
        game.vm.get_item_count(VAULTSUIT101),
        1,
        "player.additem vaultsuit101 1 1 が実行されていない"
    );
    // AgeRace が要求キューへ記録された。
    assert!(
        game.vm
            .player_age_requests
            .contains(&PlayerAgeRequest::AgeRace(1)),
        "player.AgeRace 1 が実行されていない: {:?}",
        game.vm.player_age_requests
    );
    // 末尾の setstage CG03 0 が発火した (ステージ項目が visited)。
    // Result Script の最後の文なので、これが本スクリプトの完走の証拠。
    assert!(
        game.vm.quest_manager.get_stage_done(CG03, 0),
        "setstage CG03 0 が実行されていない (Result Script が完走していない)"
    );
}

#[test]
fn edid_registry_covers_all_record_types() {
    let Some(game) = build_game() else {
        return;
    };
    // ARMO: 実測 FormID と完全一致すること。
    assert_eq!(
        game.vm.resolve_form_id("vaultsuit101"),
        Ok(VAULTSUIT101)
    );
    // 大文字小文字を問わない (原典コンパイラの名前解決と同じ)。
    assert_eq!(
        game.vm.resolve_form_id("VAULTSUIT101"),
        Ok(VAULTSUIT101)
    );
    // 同じ実文が参照する BOOK、従来から解決していた PACK / QUST も引ける。
    for name in ["BookSkillMelee", "CG00PlayerSection3", "CG02", "CG03"] {
        assert!(
            game.vm.resolve_form_id(name).is_ok(),
            "EDID が解決できない: {name}"
        );
    }
}

#[test]
fn unknown_edid_aborts_block_and_surfaces_error() {
    let Some(mut game) = build_game() else {
        return;
    };
    // 実在しない EDID は原典ではコンパイル時に弾かれスクリプト自体が
    // 存在しない。本ポートのテキスト経路では、黙って文を読み飛ばす
    // のではなくエラーとして表面化し、ブロックはその行で止まる
    // (fail-closed)。後続文の副作用が起きていないことで固定する。
    let result = game.vm.execute_result_script(
        "player.additem NoSuchEdidXYZ123 1\nsetstage CG03 5",
        None,
    );
    let err = result.expect_err("未知 EDID はエラーになるべき");
    assert!(
        format!("{err:?}").contains("NoSuchEdidXYZ123"),
        "エラーが対象 EDID を名指ししていない: {err:?}"
    );
    assert!(
        !game.vm.quest_manager.get_stage_done(CG03, 5),
        "失敗した文の後続 (setstage CG03 5) が実行されてはならない"
    );
}
