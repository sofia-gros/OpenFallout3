//! S17-3 回帰テストの支援コード: 実データ (Fallout3.esm / Meshes.bsa)
//! の読込、GameState の構築、実スクリプト文の取得、カメラバインド実測。
//! 本体は `player_age_tests.rs` と `player_age_rebuild_tests.rs`。
//! 実データの無い環境では load_master が None を返し、各テストは
//! スキップする。

use std::collections::HashMap;
use std::io::Cursor;
use std::path::Path;
use std::sync::Arc;

use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_gamebryo_core::NiTransform;
use fo3_nif::NifFile;
use fo3_render::animation::SkeletonPose;
use fo3_vfs::VfsManager;
use glam::Vec3;

use crate::player::{camera_node_pose, PlayerController};
use crate::types::GameTarget;
use crate::GameState;

pub const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
pub const MESHES_BSA_PATH: &str =
    "/home/hatch/workspace/openfallout3/game-data/Fallout - Meshes.bsa";

pub const CAUCASIAN: FormId = FormId(0x00000019);
pub const CAUCASIAN_CHILD: FormId = FormId(0x000042C2);
pub const CG01: FormId = FormId(0x00014E83);
pub const CG02: FormId = FormId(0x00014E84);

pub fn load_master() -> Option<EsmMasterContext> {
    let esm = Path::new(ESM_PATH);
    if !esm.exists() || !Path::new(MESHES_BSA_PATH).exists() {
        eprintln!("実データ (Fallout3.esm / Meshes.bsa) が無いためスキップ");
        return None;
    }
    let mut reader = EsmReader::open(esm).expect("open esm");
    EsmMasterContext::load_from_reader(&mut reader).ok()
}

pub fn meshes_vfs() -> VfsManager {
    let mut vfs = VfsManager::new();
    let archive = fo3_bsa::BsaArchive::open(Path::new(MESHES_BSA_PATH)).expect("open bsa");
    vfs.add_bsa(archive);
    vfs
}

pub fn make_game(master: EsmMasterContext) -> GameState {
    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = crate::combat::CombatResolver::from_master(&master);
    let radio_manager = crate::radio::RadioManager::new(&master);
    let anim = crate::anim::AnimState::new(
        &GameTarget::Cell("Vault101d".to_string()),
        &mut VfsManager::new(),
    );
    let player = PlayerController::new(
        1.0,
        Vec3::ZERO,
        fo3_physics::RapierPhysicsWorld::new(),
    );
    GameState {
        vm,
        dispatcher,
        master_context: Arc::new(master),
        vfs: meshes_vfs(),
        data_dir: String::new(),
        nav_graph: fo3_navigation::NavGraph::new(),
        markers: HashMap::new(),
        markers_by_cell: HashMap::new(),
        refrs_by_cell: HashMap::new(),
        screen_fade_color: [0.0, 0.0, 0.0, 1.0],
        screen_fade_alpha: 0.0,
        frame_count: 0,
        ai: crate::ai::AiManager::new(),
        combat,
        inventory: crate::inventory::PlayerInventory::new(),
        interactables: Vec::new(),
        focused_interactable: None,
        refr_bindings: HashMap::new(),
        animators: HashMap::new(),
        player,
        anim,
        streamer: None,
        stream_loader: None,
        sound_engine: crate::sound::SoundEngine::new(),
        music_manager: crate::music::MusicManager::new(),
        radio_manager,
        chargen_menu: crate::chargen_menu::ChargenMenu::new(),
        current_cell: None,
    }
}

/// クエストステージの Result Script 実文を実データから取得する。
/// ステージ項目の全ログエントリをファイル順に連結したもの
/// (原典 FUN_0055e8a0 は全エントリを実行する。F-15)。
pub fn stage_script(master: &EsmMasterContext, quest: FormId, stage: u16) -> String {
    master
        .quest_map
        .get(&quest)
        .and_then(|q| q.stages.iter().find(|s| s.index == stage))
        .map(|s| s.script_sources.join("\n"))
        .unwrap_or_default()
}

pub fn basenames(parts: &[String]) -> Vec<String> {
    parts
        .iter()
        .map(|p| {
            p.rsplit('\\')
                .next()
                .unwrap_or(p.as_str())
                .to_lowercase()
        })
        .collect()
}

/// 実一人称スケルトンの Camera1st バインド Z を実データから測る。
pub fn measure_camera_bind(vfs: &mut VfsManager) -> f32 {
    let bytes = vfs
        .read("meshes\\characters\\_1stperson\\skeleton.nif")
        .expect("1stperson skeleton");
    let skel = NifFile::read(&mut Cursor::new(bytes)).expect("parse skeleton");
    camera_node_pose(
        &skel,
        &SkeletonPose::default(),
        &NiTransform::default(),
        "Camera1st",
    )
    .expect("Camera1st node")
    .world_position
    .z
}
