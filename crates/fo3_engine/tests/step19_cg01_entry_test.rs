//! Step 19 回帰テスト: CG00 ステージ 100 → CG01 ("Baby Steps")
//! 入場連鎖の実機停止 3 件。
//!
//! オーナー実機セッション (2026-12-16, build f28adcd、ログ
//! evidence/2026-12-16/run4-owner/fo3_game.log) の実測:
//!
//! 1. CG01 ステージ 5 が `set CG01DadREF.doTalk to 1` を書いた後、
//!    Dad の INFO が二度と選択されず連鎖が停止した (プレイヤーは
//!    「見るだけ」の DisablePlayerControls のまま固まる)。
//!    実データ: CG01DadREF (0x0002EA4D) はレコードフラグ 0xC00 =
//!    初期無効であり、本番ローダ (loader/cell.rs の refr_enabled
//!    ゲート) は無効な配置を描画・物理・インタラクトの全てから
//!    除外する。そのため本番の setup_scripts_for_cell は従来、
//!    interactables / scene actors のどちらにも彼を含まず、ベース
//!    NPC のスクリプト CG01DadSCRIPT (0x0002EA3B) がディスパッチャ
//!    へアタッチされなかった。doTalk を読む GameMode ブロック自体が
//!    存在しないことが停止の正体。
//!    (全 REFR を interactables 化する従来ハーネスでは再現しない。
//!    本テストは本番登録規則 = 有効な配置のみ interactables 化を
//!    再現した上で、本番の setup_scripts_for_cell をそのまま使う。)
//! 2. playBink "1 year later.bik" がファイル名 "0" を開いた件は、
//!    本連鎖の実経路 (set_stage → Result Script 実文) でキュー内容を
//!    固定する (単体側は fo3_script の playbink_args_test)。
//! 3. 幼児状態の入力 (SetScale 0.4 / SetPCToddler / SetPCYoung の
//!    要求) が遷移で失われないことを VM 境界で固定する。アクターへ
//!    の適用値 (スケール 0.4 / 目線 118.0×0.4 ≒ 47.2) は
//!    player_age_tests (GPU 不要部) と player_age_rebuild_tests
//!    (GPU 部) が既に固定している。
//!
//! 駆動は本番フレームのうち GPU を要しない節 (テレポート消化 →
//! 音声更新 → update_scripts) を本番順序で回す。実データの無い
//! 環境ではスキップする。

use std::collections::HashMap;
use std::io::Cursor;
use std::path::Path;
use std::sync::{Arc, Mutex};

use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_gamebryo_core::NiTransform;
use fo3_nif::NifFile;
use fo3_render::{RenderScene, SkeletonPose};
use fo3_vfs::VfsManager;
use glam::Vec3;

use fo3_engine::action::process_teleport_requests;
use fo3_engine::interact::{InteractableKind, InteractableObject};
use fo3_engine::loader::register_marker;
use fo3_engine::player::{camera_node_pose, PlayerActor};
use fo3_engine::sound::{SharedPlayback, SoundEngine, SoundOutput};
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const MESHES_BSA_PATH: &str =
    "/home/hatch/workspace/openfallout3/game-data/Fallout - Meshes.bsa";

const CG00: FormId = FormId(0x0001F388);
const CG01: FormId = FormId(0x00014E83);
const CG01_DAD_REF: FormId = FormId(0x0002EA4D);
/// CG01DadSpeech (DIAL 0x0001F3D8) の INFO 群 (実データ実測)。
const CG01_DAD_SPEECH_INFOS: &[u32] = &[
    0x0001F3E8, 0x0001F3E9, 0x0001F3E6, 0x0001F3E7, 0x0001F3E1, 0x0001F3E2, 0x0001F3E3,
    0x0001F3E4, 0x0001F3E5, 0x0001F3E0, 0x0001F3DF, 0x0001F3DE, 0x0001F3DD, 0x0001F3DC,
    0x0002016A, 0x00020169, 0x00020168, 0x00020167, 0x0001F3DB, 0x0001F3DA,
];

/// 一定回数の is_empty 照会の後に終了する疑似ボイス Sink
/// (step13 fullhistory ハーネスと同じ形)。
struct FakeSink {
    calls_left: Mutex<i32>,
}

impl fo3_engine::sound::PlaybackHandle for FakeSink {
    fn is_empty(&self) -> bool {
        let mut n = self.calls_left.lock().unwrap();
        *n -= 1;
        *n <= 0
    }
    fn stop(&self) {}
    fn set_volume(&self, _volume: f32) {}
}

struct VoiceOutput;

impl SoundOutput for VoiceOutput {
    fn play_sound_file(
        &mut self,
        _rel_path: &str,
        _vfs: &mut VfsManager,
        is_voice: bool,
    ) -> Option<(Option<f32>, SharedPlayback)> {
        if is_voice {
            Some((
                None,
                Arc::new(FakeSink {
                    calls_left: Mutex::new(40),
                }),
            ))
        } else {
            None
        }
    }
}

/// 本番ローダ (loader/cell.rs の refr_enabled) と同じ規則で配置の
/// 有効状態を解決する: XESP 親チェーン (フラグ 0x01 で反転) を
/// 辿り、無ければレコードフラグ 0x800 (初期無効) で判定する。
fn production_enabled(
    form_id: u32,
    index: &HashMap<u32, &fo3_esm::RefrRecord>,
    cache: &mut HashMap<u32, bool>,
    depth: u32,
) -> bool {
    if let Some(&enabled) = cache.get(&form_id) {
        return enabled;
    }
    let Some(refr) = index.get(&form_id) else {
        return true;
    };
    let enabled = if let Some(xesp) = refr.enable_parent {
        if depth >= 16 {
            true
        } else {
            let parent_enabled = production_enabled(xesp.parent.0, index, cache, depth + 1);
            if xesp.flags & 0x01 != 0 {
                !parent_enabled
            } else {
                parent_enabled
            }
        }
    } else {
        !refr.initially_disabled()
    };
    cache.insert(form_id, enabled);
    enabled
}

#[test]
fn cg01_entry_chain_dad_talks_and_toddler_state_survives() {
    if !Path::new(ESM_PATH).exists() || !Path::new(MESHES_BSA_PATH).exists() {
        eprintln!("実データが無いためスキップ");
        return;
    }

    // 本番と同じ全プラグイン統合マスター。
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
        Vec3::new(-5275.8867, -7148.175, 7542.536),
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

    // 本番登録経路の再現: Vault101d 実セル走査から、有効な配置だけを
    // interactables 化し (本番ローダのゲート)、マーカーを登録する。
    {
        let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
        let cells = reader
            .find_cell_and_neighbors("Vault101d", 0)
            .expect("cell scan")
            .expect("Vault101d exists");
        let index: HashMap<u32, &fo3_esm::RefrRecord> = cells
            .iter()
            .flat_map(|(_, refrs, _)| refrs.iter().map(|r| (r.form_id.0, r)))
            .collect();
        let mut cache: HashMap<u32, bool> = HashMap::new();
        for (cell, refrs, _) in &cells {
            for refr in refrs {
                if !production_enabled(refr.form_id.0, &index, &mut cache, 0) {
                    continue;
                }
                if !refr.edid.is_empty() {
                    register_marker(
                        &mut game.markers,
                        &mut game.markers_by_cell,
                        cell.form_id.0,
                        refr.form_id.0,
                        &refr.edid,
                        Vec3::from_array(refr.position),
                        Vec3::from_array(refr.rotation),
                    );
                }
                let kind = if game.master_context.npc_map.contains_key(&refr.base_object) {
                    InteractableKind::Actor {
                        form_id: refr.form_id.0,
                        base_form_id: refr.base_object.0,
                        is_dead: false,
                    }
                } else {
                    InteractableKind::Item {
                        form_id: refr.form_id.0,
                    }
                };
                game.interactables.push(InteractableObject {
                    cell_id: Some(cell.form_id.0),
                    form_id: refr.form_id.0,
                    base_id: refr.base_object.0,
                    edid: refr.edid.clone(),
                    name: String::new(),
                    position: Vec3::from_array(refr.position),
                    height: 0.0,
                    radius: 0.0,
                    kind,
                });
            }
        }
    }
    // 前提の固定: 本番登録では CG01Dad は interactables に居ない
    // (初期無効のため)。ここが居ると再現にならない。
    assert!(
        !game
            .interactables
            .iter()
            .any(|o| o.form_id == CG01_DAD_REF.0),
        "前提: CG01DadREF は本番ローダの有効ゲートで interactables から落ちる"
    );
    game.setup_scripts_for_cell("Vault101d", &[]);

    // GPU 不要のプレイヤーアクター (状態オブジェクト) を用意し、
    // カメラバインドは実スケルトンの実測で確定させる
    // (player_age_tests と同じ手法)。
    {
        let bytes = game
            .vfs
            .read("meshes\\characters\\_1stperson\\skeleton.nif")
            .expect("1stperson skeleton");
        let skel = NifFile::read(&mut Cursor::new(bytes)).expect("parse skeleton");
        let bind = camera_node_pose(
            &skel,
            &SkeletonPose::default(),
            &NiTransform::default(),
            "Camera1st",
        )
        .expect("Camera1st node")
        .world_position
        .z;
        assert!((bind - 118.0).abs() < 0.5, "Camera1st バインド実測 ≒ 118.0: {bind}");
        let mut actor = PlayerActor::new(Vec3::ZERO, 0.0, &mut game.vfs, 0, None, Vec::new(), Vec::new());
        actor.camera_bind_height = bind;
        actor.set_scale(1.0);
        game.player.player_actor = Some(actor);
    }

    // 駆動: 本番と同じく CG00 ステージ 100 へ進める。Result Script は
    // set_stage が即時実行し、連鎖 (100 → CG01 0 → CG01 5) が同期で走る。
    game.vm.set_stage(CG00, 100);
    assert_eq!(game.vm.get_stage(CG01), 5, "連鎖が CG01 ステージ 5 へ到達すること");

    // 欠陥 2 の実経路固定: 再生キューには実ファイル名が入る。
    assert_eq!(
        game.vm.play_bink_queue,
        vec!["1 year later.bik".to_string()],
        "playBink の実ファイル名がキューへ入ること (実機では \"0\" だった)"
    );

    // 欠陥 3 の入力固定: スケールと年齢要求が遷移で失われていない。
    assert_eq!(
        game.vm.locals.get("00000014.scale").copied(),
        Some(0.4),
        "player.setscale .4 が VM ローカルへ届いていること"
    );
    assert!(
        game.vm
            .player_age_requests
            .iter()
            .any(|r| matches!(r, fo3_script::PlayerAgeRequest::SetToddler(true))),
        "SetPCToddler 1 の要求が記録されていること"
    );
    assert!(
        game.vm
            .player_age_requests
            .iter()
            .any(|r| matches!(r, fo3_script::PlayerAgeRequest::SetYoung(true))),
        "SetPCYoung 1 の要求が記録されていること"
    );

    // 本番フレームの GPU 不要節を本番順序で回す:
    // テレポート消化 → 音声更新 → スクリプト GameMode 駆動。
    let mut scene = RenderScene {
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
    };
    let mut output = VoiceOutput;
    let dt = 1.0 / 30.0;
    let mut saw_cg01_dad_info = false;
    for _frame in 0..900 {
        let mut player_teleports = Vec::new();
        process_teleport_requests(&mut game, &mut scene, &mut player_teleports);
        for tp in &player_teleports {
            game.apply_player_teleport(tp);
        }
        game.sound_engine.update(
            dt,
            &mut game.vm,
            &game.master_context,
            &mut game.vfs,
            &mut output,
        );
        game.update_scripts(dt);
        for (sub, _) in game.sound_engine.active_subtitles.values() {
            if CG01_DAD_SPEECH_INFOS.contains(&sub.form_id.0) {
                saw_cg01_dad_info = true;
            }
        }
        if saw_cg01_dad_info {
            break;
        }
    }

    // 欠陥 1: Dad の GameMode が doTalk を消費し、最初の CG01 INFO が
    // 選択されること (実機ではここが永遠に起きなかった)。
    assert!(
        saw_cg01_dad_info,
        "CG01Dad の最初の INFO (CG01DadSpeech) が選択されること"
    );
    assert_eq!(
        game.vm.get_attached_script_variable(CG01_DAD_REF, "talking"),
        Some(1.0),
        "Dad の GameMode が SayTo を発行し talking が立つこと"
    );
}
