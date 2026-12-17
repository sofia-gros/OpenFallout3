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
//! あり (足元 + Camera1st バインド Z + ポーズ上下動)、フレーム間
//! 変化が原典ポーズの毎フレーム変化量を超えないことを固定する。
//!
//! カメラノードの是正 (S17-5、STEP17F の実測センサス): 出生
//! セクション KF が動かすカメラノードは一人称スケルトンの
//! Camera1st であり、chargen 拘束カメラは posed_camera_first を
//! 読む。旧フィクスチャは全アクターに Camera3rd のみの合成
//! スケルトンを使い 118.4 を期待していたが、それはセンサス前の
//! 前提 (S17-4 の代用) を符号化したものだったため、腕アクターには
//! Camera1st (バインド Z 118.0) の一人称スケルトンを与え、
//! 期待値を 118.0 へ是正した。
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
    // 三人称/NPC は Camera3rd のみの _male 型、腕は Camera1st のみの
    // _1stperson 型 (実スケルトンの構成どおり、S17-5)。
    let skeleton = synthetic_skeleton();
    let first_skeleton = synthetic_first_person_skeleton();
    let (kf, clip) = synthetic_bob_kf();
    let mut third = make_actor(0x14, &skeleton);
    third.set_animation(Arc::clone(&kf), Arc::clone(&clip));
    let mut arms = make_actor(0x14, &first_skeleton);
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
        let mut mat_state = crate::materialize::MaterializationState::default();
        let mut hud_notifs = crate::hud_state::HudNotificationQueue::default();
        let mut vats_state = crate::vats::VatsState::new();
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
            materialization: &mut mat_state,
            hud_notifications: &mut hud_notifs,
            vats: &mut vats_state,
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

    // (2) 目位置 Z はノード由来 (足元 + Camera1st バインド Z 118.0 +
    // ポーズ上下動) で、フレーム間変化は原典ポーズの傾斜上限を
    // 超えない。
    for (f, &z) in eye_zs.iter().enumerate() {
        let t_read = ((f + 1) as f32 * DT).rem_euclid(BOB_PERIOD);
        let expected = MARKER.z + 118.0 + bob(t_read);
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

/// Step 17 スライス 7 (S17-5 是正) の回帰テスト: 実データの出生
/// セクション KF (cg00playersection01) を本番経路
/// (AddScriptPackage 消化 -> update_actors) で駆動し、chargen
/// 拘束カメラが Camera1st チャンネルで実際に動くことを固定する。
///
/// 実測 (STEP17F センサス + 是正時の実測、実 _1stperson スケルトン
/// + 実 KF、単位ルートでの合成): バインド (0, -3.741, 118.000)。
/// セクション姿勢は開始直後から保持姿勢 (≒ (-2.13, -16.5, 79.13))
/// にあり、中盤 (t=1.0) で (-2.57, -16.49, 78.66) へ振れて
/// t=2 以降は保持へ戻り、終端 (t=7.0, Clamp) は (-2.13, -16.81,
/// 79.13)。つまりカメラは区間中ずっとバインド (Z 118.0) から
/// 離れたセクション姿勢にあり、開始値と終端値はほぼ一致する。
///
/// 修正前の振る舞い: パッケージクリップは三人称アクターへしか
/// 適用されず (Camera1st チャンネルは同名ノード不在で脱落)、
/// chargen カメラは一度も動かない Camera3rd バインドを読んで
/// いたため、目位置は全フレーム足元 + 118.4 に固定された。
/// 本テストの帯域 assert (Z 77.5〜80.0) はその両方を弾く。
/// 実 ESM / 実 BSA / GPU が無い環境ではスキップする。
#[test]
fn cg00_section01_camera_moves_on_camera1st_through_production_path() {
    use std::io::Cursor as IoCursor;

    let esm = Path::new(ESM_PATH);
    if !esm.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", esm);
        return;
    }
    let bsa_path = "/home/hatch/workspace/openfallout3/game-data/Fallout - Meshes.bsa";
    if !Path::new(bsa_path).exists() {
        eprintln!("Meshes BSA が無いためスキップ: {}", bsa_path);
        return;
    }
    let load_nif = |vfs: &mut VfsManager, path: &str| -> Arc<fo3_nif::NifFile> {
        let bytes = vfs.read(path).expect("BSA から読めること");
        Arc::new(fo3_nif::NifFile::read(&mut IoCursor::new(bytes)).expect("NIF パース"))
    };
    let mut bsa_vfs = VfsManager::new();
    bsa_vfs.add_bsa(fo3_bsa::BsaArchive::open(bsa_path).expect("open bsa"));
    let male_skeleton = load_nif(
        &mut bsa_vfs,
        "meshes\\characters\\_male\\skeleton.nif",
    );
    let first_skeleton = load_nif(
        &mut bsa_vfs,
        "meshes\\characters\\_1stperson\\skeleton.nif",
    );

    // --- 実 ESM のマスター文脈で GameState を構築 (スライス3と同じ形。
    // ただし game.vfs は実 BSA を積み、パッケージ KF の読み込みを
    // 本番どおり BSA 経由にする) ---
    let mut reader = EsmReader::open(esm).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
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
        vfs: bsa_vfs,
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

    // --- シーン: [プレイヤー三人称 (実 _male), プレイヤー腕 (実 _1stperson)] ---
    let third = make_actor(0x14, &male_skeleton);
    let arms = make_actor(0x14, &first_skeleton);
    let mut scene = StubScene {
        actors: vec![third, arms],
        meshes: Vec::new(),
        ranges: Vec::new(),
    };

    // --- 本番の AddScriptPackage 消化: CG00 のスクリプトが
    // player.AddScriptPackage CG00PlayerSection1 を積むのと同じ形 ---
    game.vm
        .script_package_requests
        .push((None, "CG00PlayerSection1".to_string()));
    crate::action::process_package_requests(&mut game, &mut scene, Some(0), Some(1));

    // 是正 1: クリップは三人称と一人称腕の両方へ適用されること。
    // 修正前は腕側が None で、Camera1st チャンネルはどこにも載らなかった。
    assert!(
        scene.actors[0].anim_player.is_some(),
        "三人称アクターへセクションクリップが適用されること"
    );
    assert!(
        scene.actors[1].anim_player.is_some(),
        "一人称腕アクターへも同じセクションクリップが適用されること (S17-5)"
    );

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

    game.vm.in_chargen = true;
    game.vm.player_controls.looking = false;

    // 7.0 秒のクリップを DT 刻みで最後まで駆動する (55 フレーム = 7.7 秒)。
    let frames = 55usize;
    let mut eyes: Vec<Vec3> = Vec::new();
    let mut local_zs: Vec<f32> = Vec::new();
    let mut arms_time_at_10: Option<f32> = None;
    for f in 0..frames {
        let mut mat_state = crate::materialize::MaterializationState::default();
        let mut hud_notifs = crate::hud_state::HudNotificationQueue::default();
        let mut vats_state = crate::vats::VatsState::new();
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
            materialization: &mut mat_state,
            hud_notifications: &mut hud_notifs,
            vats: &mut vats_state,
        };
        game.update_actors(DT, &input, &mut seams);
        let eye = game.player.player_camera.current_eye;
        let pos_z = game.player.player_actor.as_ref().unwrap().position.z;
        eyes.push(eye);
        local_zs.push(eye.z - pos_z);
        if f == 9 {
            arms_time_at_10 = scene.actors[1]
                .anim_player
                .as_ref()
                .map(|p| p.current_time);
        }
    }

    // 腕側のクリップも 1 フレームに dt だけ進む (二重更新の再発防止)。
    let t10 = arms_time_at_10.expect("腕のプレイヤーが存在すること");
    assert!(
        (t10 - 10.0 * DT).abs() < 0.02,
        "腕クリップの進行が dt/フレームであること: {}",
        t10
    );

    // カメラは区間中ずっとセクション姿勢の帯域 (実測 Z 78.66〜79.13)
    // にあること。バインド (118.0) でも旧 Camera3rd 代用 (118.4)
    // でもない。
    for (f, &lz) in local_zs.iter().enumerate() {
        assert!(
            (77.5..=80.0).contains(&lz),
            "フレーム {} の目位置 Z がセクション姿勢の帯域外: {}",
            f, lz
        );
    }
    // 中盤の振れ: 最小 Z は終端 (保持) より 0.3 以上低い (実測差 0.47)。
    let min_z = local_zs.iter().copied().fold(f32::INFINITY, f32::min);
    let last_z = *local_zs.last().unwrap();
    assert!(
        min_z <= last_z - 0.3,
        "中盤でカメラが保持姿勢から振れること: min {} vs 終端 {}",
        min_z, last_z
    );
    // 開始と終端はほぼ一致する (実測距離 ≒ 0.33)。
    let start_end = (eyes[0] - *eyes.last().unwrap()).length();
    assert!(
        start_end < 0.75,
        "開始と終端の目位置がほぼ一致すること: 距離 {}",
        start_end
    );

    // 通常経路 (S17-8 で 17D の分離を是正): chargen でなくても一人称の
    // 目位置は姿勢済み Camera1st ノードから決まる (原典 FUN_0077d670 の
    // 一人称分岐は拘束の有無によらない)。クリップは終端保持姿勢に
    // あるため、目位置はその帯域 (Z 77.5〜80.0) に留まるはずで、
    // 向きはノード回転ではなく保持角のまま (scripted_orientation は
    // 設定されない)。
    game.vm.in_chargen = false;
    for _ in 0..3 {
        orbit.override_eye = None;
        // 本番のフレーム開始 (GameState::update -> PlayerCamera::update)
        // は scripted_orientation を毎フレーム破棄する。本テストは
        // update_actors を直接駆動するため、その破棄をここで再現する
        // (拘束分岐が置いたノード由来の向きを持ち越さない)。
        game.player.player_camera.scripted_orientation = None;
        let mut mat_state = crate::materialize::MaterializationState::default();
        let mut hud_notifs = crate::hud_state::HudNotificationQueue::default();
        let mut vats_state = crate::vats::VatsState::new();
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
            materialization: &mut mat_state,
            hud_notifications: &mut hud_notifs,
            vats: &mut vats_state,
        };
        game.update_actors(DT, &input, &mut seams);
        assert_eq!(
            orbit.override_eye,
            Some(game.player.player_camera.current_eye),
            "通常経路でも目位置がノードから提示側へ渡ること"
        );
        let lz = game.player.player_camera.current_eye.z
            - game.player.player_actor.as_ref().unwrap().position.z;
        assert!(
            (77.5..=80.0).contains(&lz),
            "通常経路の目位置 Z が保持姿勢の帯域外: {}",
            lz
        );
        assert!(
            game.player.player_camera.scripted_orientation.is_none(),
            "通常経路では向きは保持角のまま (ノード回転を使わない)"
        );
    }
}

/// S17-8 の回帰テスト: 通常経路 (chargen でない一人称) でも目位置が
/// 姿勢済み Camera1st ノードから決まることを固定する。
///
/// 欠陥 (修正前): ノード消費は chargen 拘束分岐にしか無く、通常経路の
/// 一人称視点は足元 + 固定高 (camera_height) で合成されていたため、
/// 歩行の上下動・揺れや姿勢由来の目線変化が一切出なかった。原典の
/// 一人称分岐 (PlayerCharacter::FUN_0077d670) は拘束の有無によらず
/// ノードのワールド位置を目位置にし、向きだけが保持角になる。
///
/// 本テストは出生テストと同じ合成ボブ KF を本番の update_actors で
/// 駆動し、(1) 目位置 Z が毎フレーム ノード由来 (足元 + バインド
/// 118.0 + ボブ) であること、(2) 向きは保持角のままで
/// scripted_orientation が立たないこと、(3) しゃがみ係数を 1.0 に
/// 固定しても目位置が発明値 76.0 へ寄らずノードに従うこと
/// (固定高補間の廃止)、を固定する。実 ESM / GPU が無い環境では
/// スキップする。
#[test]
fn normal_first_person_eye_consumes_posed_camera1st_node() {
    let esm = Path::new(ESM_PATH);
    if !esm.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", esm);
        return;
    }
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
    // 通常経路: chargen ではなく、Looking も有効なまま。
    game.vm.in_chargen = false;
    // 保持角を非自明な値にし、ノード回転へ化けていないことを見る。
    game.player.player_camera.yaw = 0.7;
    game.player.player_camera.pitch = -0.1;
    // しゃがみ係数を全開に固定する: 固定高補間が残っていれば目位置は
    // 76.0 側へ寄る。ノード消費が正なら影響しない。
    game.player.player_camera.crouch_factor = 1.0;

    let skeleton = synthetic_skeleton();
    let first_skeleton = synthetic_first_person_skeleton();
    let (kf, clip) = synthetic_bob_kf();
    let mut third = make_actor(0x14, &skeleton);
    third.set_animation(Arc::clone(&kf), Arc::clone(&clip));
    let mut arms = make_actor(0x14, &first_skeleton);
    arms.set_animation(Arc::clone(&kf), Arc::clone(&clip));
    let mut npc = make_actor(0x000290A7, &skeleton);
    npc.set_animation(Arc::clone(&kf), Arc::clone(&clip));
    let mut scene = StubScene {
        actors: vec![third, arms, npc],
        meshes: Vec::new(),
        ranges: Vec::new(),
    };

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

    let frames = 30usize;
    for f in 0..frames {
        let mut mat_state = crate::materialize::MaterializationState::default();
        let mut hud_notifs = crate::hud_state::HudNotificationQueue::default();
        let mut vats_state = crate::vats::VatsState::new();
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
            materialization: &mut mat_state,
            hud_notifications: &mut hud_notifs,
            vats: &mut vats_state,
        };
        game.update_actors(DT, &input, &mut seams);
        let eye = game.player.player_camera.current_eye;
        assert_eq!(
            orbit.override_eye,
            Some(eye),
            "フレーム {} で目位置が提示側へ渡ること",
            f
        );
        let t_read = ((f + 1) as f32 * DT).rem_euclid(BOB_PERIOD);
        let expected = MARKER.z + 118.0 + bob(t_read);
        assert!(
            (eye.z - expected).abs() < 0.05,
            "フレーム {} の目位置 Z がノード由来でない (しゃがみ補間の混入も弾く): {} != {}",
            f,
            eye.z,
            expected
        );
        assert!(
            game.player.player_camera.scripted_orientation.is_none(),
            "フレーム {} で向きがノード回転に化けていないこと",
            f
        );
        assert!(
            (game.player.player_camera.effective_yaw() - 0.7).abs() < 1e-6,
            "フレーム {} で保持ヨーが維持されること",
            f
        );
    }
}
