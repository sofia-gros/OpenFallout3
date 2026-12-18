//! トリガー体積 (XPRM) の本番経路回帰テスト (2026-12-18
//! オーナー実機報告「ゲートを開けて父親に向かっても CG01 が
//! 進まない」の是正固定)。
//!
//! 移植側には原典の物理ファントム相当の侵入検出が存在せず、
//! OnTriggerEnter 依存のステージ前進 (CG01 ステージ 12 =
//! DadTrigger 0x0002EA54 へのプレイヤー侵入) が実シェルで
//! 発火しなかった。本テストは本番の setup_scripts_for_cell で
//! 台帳が構築されることと、本番の update_triggers が
//! プレイヤーの体積侵入だけでステージ 10 → 12 を進めることを
//! 固定する (リグの手動ブロック発火は使わない)。
//!
//! DadTrigger の正典値 (Fallout3.esm 実測): 配置 0x0002EA54、
//! 位置 (-2601.0, -5436.6, 7432.8)、XPRM 種別 2 (球)・
//! 半径 69.247、スクリプト CG01DadTriggerSCRIPT 0x00081983
//! (`begin onTriggerEnter player` → setstage CG01 12)。
//! 実データの無い環境ではスキップする。

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_esm::{EsmMasterContext, FormId};
use fo3_render::RenderScene;
use fo3_vfs::VfsManager;
use glam::Vec3;

use fo3_engine::sound::SoundEngine;
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const MESHES_BSA_PATH: &str = "/home/hatch/workspace/openfallout3/game-data/Fallout - Meshes.bsa";

const CG00: FormId = FormId(0x0001F388);
const CG01: FormId = FormId(0x00014E83);
const DAD_TRIGGER_REF: FormId = FormId(0x0002EA54);
/// DadTrigger 配置位置 (ESM DATA の f32 精値)。
const DAD_TRIGGER_CENTER: Vec3 = Vec3::new(-2600.9722, -5436.599, 7432.794);

fn empty_scene() -> RenderScene {
    RenderScene {
        meshes: Vec::new(),
        collision_meshes: Vec::new(),
        bounds_center: Vec3::ZERO,
        bounds_radius: 0.0,
        anim_skin_meshes: Vec::new(),
        anim_rigid_meshes: Vec::new(),
        actors: Vec::new(),
        refr_mesh_ranges: Vec::new(),
        particle_systems: Vec::new(),
        nif_lights: Vec::new(),
        decals: Vec::new(),
        nif_ambient: Vec::new(),
    }
}

#[test]
fn dad_trigger_advances_cg01_stage_12_by_player_entry() {
    if !Path::new(ESM_PATH).exists() || !Path::new(MESHES_BSA_PATH).exists() {
        eprintln!("実データが無いためスキップ");
        return;
    }

    let order = fo3_esm::LoadOrder::discover(Path::new(ESM_DIR)).expect("load order");
    let master = EsmMasterContext::load_from_load_order(&order).expect("load master");

    let mut vfs = VfsManager::new();
    let archive = fo3_bsa::BsaArchive::open(Path::new(MESHES_BSA_PATH)).expect("open bsa");
    vfs.add_bsa(archive);

    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = fo3_engine::combat::CombatResolver::from_master(&master);
    let radio_manager = fo3_engine::radio::RadioManager::new(&master);
    let anim = fo3_engine::anim::AnimState::new(
        &GameTarget::Cell("Vault101d".to_string()),
        &mut VfsManager::new(),
    );
    let player = fo3_engine::player::PlayerController::new(
        1.0,
        Vec3::new(0.0, 0.0, 0.0),
        fo3_physics::RapierPhysicsWorld::new(),
    );
    let mut game = GameState {
        vm,
        dispatcher,
        master_context: Arc::new(master),
        vfs,
        data_dir: ESM_DIR.to_string(),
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
        sound_engine: SoundEngine::new(),
        music_manager: fo3_engine::music::MusicManager::new(),
        radio_manager,
        chargen_menu: fo3_engine::chargen_menu::ChargenMenu::new(),
        current_cell: None,
    };

    // 本番のセルスクリプト登録でトリガー台帳が構築されること。
    game.setup_scripts_for_cell("Vault101d", &[]);
    let dad_volume = game
        .ai
        .trigger_volumes
        .iter()
        .find(|t| t.refr == DAD_TRIGGER_REF)
        .expect("DadTrigger が台帳へ登録されること");
    assert!(dad_volume.has_enter, "OnTriggerEnter ブロックを持つこと");
    match dad_volume.shape {
        fo3_engine::triggers::TriggerShape::Sphere { radius } => {
            assert!(
                (radius - 69.247).abs() < 0.01,
                "XPRM 半径 69.247 と一致すること: {radius}"
            );
        }
        other => panic!("DadTrigger は球であること: {other:?}"),
    }
    assert!(
        (dad_volume.center - DAD_TRIGGER_CENTER).length() < 0.01,
        "体積中心が配置位置と一致すること: {:?}",
        dad_volume.center
    );

    // 本番連鎖で CG01 ステージ 10 (「Walk to Dad.」) へ進める。
    game.vm.set_stage(CG00, 100);
    game.vm.set_stage(CG01, 10);
    assert_eq!(game.vm.get_stage(CG01), 10);

    // プレイヤーが遠方にいる間は発火しない。
    game.player.character_controller.position = Vec3::new(0.0, 0.0, 0.0);
    let scene = empty_scene();
    let scene_ref = &scene as &dyn fo3_engine::renderer_backend::RendererBackend;
    game.update_triggers(scene_ref);
    assert_eq!(
        game.vm.get_stage(CG01),
        10,
        "体積外ではステージが進まないこと"
    );

    // プレイヤーの足元を DadTrigger 中心へ置くと侵入辺で発火し、
    // ステージ 12 へ進む (カプセル中心 = 足元 + 全高の半分 64)。
    game.player.character_controller.position = DAD_TRIGGER_CENTER + Vec3::new(0.0, 0.0, 64.0);
    game.update_triggers(scene_ref);
    assert_eq!(
        game.vm.get_stage(CG01),
        12,
        "DadTrigger 侵入でステージ 12 へ進むこと"
    );

    // 滞在を続けても入場辺は再発火しない (ステージは 12 のまま。
    // DadTrigger 自身の getStageDone 12 == 0 ガードとも一致)。
    game.update_triggers(scene_ref);
    assert_eq!(game.vm.get_stage(CG01), 12);
}
