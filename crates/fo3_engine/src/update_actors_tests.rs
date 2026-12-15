//! Step 17 スライス3 の回帰テスト: 出生シーン (CG00) の視点合成で
//! プレイヤーのアニメーションが 1 フレームに 2 回進む二重更新を固定する。
//!
//! 欠陥 (修正前): `GameState::update_actors` は前段で
//! `PlayerActor::update` がプレイヤー所有アクター (三人称全身・
//! 一人称腕) を更新した後、NPC ループでも全アクターを無差別に
//! `actor.update(dt)` していたため、プレイヤーだけアニメーション
//! 時刻が毎フレーム 2dt 進んでいた。カメラは 1 回目の進行直後の
//! Camera3rd ノード姿勢を読むため、実効サンプリング間隔が 2dt に
//! 広がり、原典 KF の上下動がエイリアシングして視点が上下に震えた
//! (実機報告 2026-12-15、dt は 0.10〜0.16s)。NPC は単一進行で
//! 一貫していたため、震えはプレイヤー視点にだけ現れた。
//!
//! 正典: 原典のモデル更新は 1 フレーム 1 回で、視点はポーズ済み
//! カメラノードのワールド位置そのもの (PlayerCharacter::
//! FUN_0077d670)。よって本テストは本番の `update_actors` を直接
//! 駆動し、(1) プレイヤー/NPC ともアニメーション時刻の進みが
//! ちょうど dt/フレームであること、(2) 目位置 Z がノード由来で
//! あり (足元 + Camera3rd バインド Z + ポーズ上下動)、フレーム間
//! 変化が原典ポーズの毎フレーム変化量を超えないことを固定する。
//!
//! 実データ: マスター文脈と開始マーカー座標は実 Fallout3.esm
//! (CG00PlayerStartMarker 0x00039562: (-5275.8867, -7148.175,
//! 7542.536)、Step 17 証拠テストで固定済み) を使う。KF 本体は
//! Meshes BSA が VM に無いため、同じ構造 (ループ・上下動) の
//! 合成 KF で代用する。実 ESM / GPU が無い環境ではスキップする。

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_render::{
    GpuTexture, ImageSpaceState, NifCache, OrbitCamera, PlacedPointLight, RenderContext,
};
use fo3_vfs::VfsManager;
use glam::Vec3;

use fo3_esm::{EsmMasterContext, EsmReader};

use crate::frame::{FrameInput, FrameSeams};
use crate::player::{PlayerActor, PlayerController, PlayerInput};
use crate::renderer_backend::RendererBackend;
use crate::types::GameTarget;
use crate::GameState;

#[path = "update_actors_test_support.rs"]
mod support;
use support::*;

/// 合成 KF の上下動 (三角波) を時刻 t で評価する。
fn bob(t: f32) -> f32 {
    let t = t.rem_euclid(BOB_PERIOD);
    if t <= 0.5 {
        10.0 * t
    } else {
        10.0 * (1.0 - t)
    }
}

#[test]
fn cg00_birth_camera_advances_once_per_frame_and_eye_z_is_continuous() {
    let esm = Path::new(ESM_PATH);
    if !esm.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", esm);
        return;
    }
    // --- 実 ESM のマスター文脈で GameState を構築 (step17b と同じ形) ---
    let mut reader = EsmReader::open(esm).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = crate::combat::CombatResolver::from_master(&master);
    let radio_manager = crate::radio::RadioManager::new(&master);
    let mut vfs = VfsManager::new();
    let anim = crate::anim::AnimState::new(
        &GameTarget::Cell("Vault101d".to_string()),
        &mut vfs,
    );
    let mut player = PlayerController::new(
        1.0,
        MARKER + Vec3::new(0.0, 0.0, 64.0),
        fo3_physics::RapierPhysicsWorld::new(),
    );
    let mut actor_vfs = VfsManager::new();
    player.player_actor = Some(PlayerActor::new(
        MARKER,
        std::f32::consts::FRAC_PI_2 - std::f32::consts::PI,
        &mut actor_vfs,
        0,
        Some(1),
        Vec::new(),
        Vec::new(),
    ));
    let mut game = GameState {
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
    };
    // 出生シーンの状態: SetInCharGen 1 かつステージ 5 の
    // DisablePlayerControls で Looking 無効。
    game.vm.in_chargen = true;
    game.vm.player_controls.looking = false;

    // --- シーン: [プレイヤー三人称, プレイヤー腕, NPC] ---
    let skeleton = synthetic_skeleton();
    let (kf, clip) = synthetic_bob_kf();
    let mut third = make_actor(0x14, &skeleton);
    third.set_animation(Arc::clone(&kf), Arc::clone(&clip));
    let mut arms = make_actor(0x14, &skeleton);
    arms.set_animation(Arc::clone(&kf), Arc::clone(&clip));
    let mut npc = make_actor(0x000290A7, &skeleton);
    npc.set_animation(Arc::clone(&kf), Arc::clone(&clip));
    let mut scene = StubScene {
        actors: vec![third, arms, npc],
        meshes: Vec::new(),
        ranges: Vec::new(),
    };

    // GPU デバイスはフレーム駆動にだけ要る。デバイスの無い環境
    // (VM 等) ではここまでの構築 (実 ESM 読込・プレイヤー構築・
    // クリップ生成) を実行した上でスキップし、フレーム検証は
    // GPU のある環境 (PC 本検証) で実施する。
    let Some((device, queue)) = headless_device() else {
        eprintln!("ヘッドレス GPU デバイスが無いためフレーム検証をスキップ");
        return;
    };
    let render_context = Arc::new(RenderContext::new(
        &device,
        wgpu::TextureFormat::Rgba8UnormSrgb,
    ));

    let mut nif_cache = NifCache::new();
    let mut texture_cache: HashMap<String, GpuTexture> = HashMap::new();
    let mut sound = StubSound;
    let mut movie = StubMovie;
    let mut placed_lights: Vec<PlacedPointLight> = Vec::new();
    let mut image_space = ImageSpaceState::new();
    let mut orbit = OrbitCamera::new(16.0 / 9.0);
    let mut unbind = |_scene: &mut dyn RendererBackend| {};
    let input = FrameInput {
        player: PlayerInput::default(),
        simulate_player: true,
    };

    let frames = 90usize;
    let mut player_times = Vec::new();
    let mut npc_times = Vec::new();
    let mut eye_zs = Vec::new();
    for _ in 0..frames {
        let mut seams = FrameSeams {
            scene: &mut scene,
            device: &device,
            queue: &queue,
            render_context: &render_context,
            nif_cache: &mut nif_cache,
            texture_cache: &mut texture_cache,
            sound_output: &mut sound,
            movie: &mut movie,
            placed_lights: &mut placed_lights,
            image_space: &mut image_space,
            camera: &mut orbit,
            unbind_ui: &mut unbind,
        };
        game.update_actors(DT, &input, &mut seams);
        player_times.push(
            scene.actors[0]
                .anim_player
                .as_ref()
                .expect("プレイヤーのアニメーション")
                .current_time,
        );
        npc_times.push(
            scene.actors[2]
                .anim_player
                .as_ref()
                .expect("NPC のアニメーション")
                .current_time,
        );
        eye_zs.push(game.player.player_camera.current_eye.z);
    }

    // (1) アニメーション時刻の進みは全アクターとも dt/フレームちょうど。
    // 修正前はプレイヤーだけ 2dt になり、この assert が落ちる。
    for (label, times) in [("プレイヤー", &player_times), ("NPC", &npc_times)] {
        for w in times.windows(2) {
            let delta = (w[1] - w[0]).rem_euclid(BOB_PERIOD);
            assert!(
                (delta - DT).abs() < 0.01,
                "{} のアニメーション進行が dt と一致しない: {:?} -> {:?} (delta {})",
                label,
                w[0],
                w[1],
                delta
            );
        }
    }

    // (2) 目位置 Z はノード由来 (足元 + Camera3rd バインド Z + ポーズ
    // 上下動) で、フレーム間変化は原典ポーズの傾斜上限を超えない。
    for (f, &z) in eye_zs.iter().enumerate() {
        let t_read = ((f + 1) as f32 * DT).rem_euclid(BOB_PERIOD);
        let expected = MARKER.z + 118.4 + bob(t_read);
        assert!(
            (z - expected).abs() < 0.05,
            "フレーム {} の目位置 Z がノード由来でない: {} != {}",
            f,
            z,
            expected
        );
        if f > 0 {
            let jump = (z - eye_zs[f - 1]).abs();
            assert!(
                jump <= BOB_MAX_PER_FRAME + 0.05,
                "フレーム {} で目位置 Z が不連続に跳んだ: {} -> {}",
                f,
                eye_zs[f - 1],
                z
            );
        }
    }
}
