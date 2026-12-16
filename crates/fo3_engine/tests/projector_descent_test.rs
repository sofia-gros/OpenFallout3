//! 回帰テスト: 遺伝子プロジェクター (CG00GeneProjectorREF) の昇降。
//!
//! オーナー実機報告 (2026-12-16)「キャラクリエイトのとき天井の
//! モニターが降りてこない」への対策。実データで確定した原典の機構:
//!
//! - REFR 0x000438EA `CG00GeneProjectorREF` (ベース ACTI 0x000438D5
//!   `GeneProjectorAnim01`、モデル `Terminals\GeneProjectorAnim01.NIF`)
//!   が天井の装置そのもの。内蔵シーケンス Forward (3.333 秒) が
//!   アームを展開して viewer を約 60 ユニット下げる「降下」であり、
//!   Backward (3.000 秒) が「収納」である (FK 実測)。
//! - 降下の引き金は INFO 0x000202C3 (父「Looks like they've finished
//!   the gene projection...」) の **開始スクリプト**
//!   `CG00GeneProjectorREF.playgroup forward 0`。同 INFO の終了
//!   スクリプト `setstage CG00 60` が RaceSexMenu を開く段へ進める。
//! - 収納の引き金は INFO 0x0001F381 (父「You're going to look a lot
//!   like your dad.」) の開始スクリプト `playgroup backward 0`。
//!
//! 本ポートでは会話の開始/終了スクリプトはテキスト経路
//! (`ScriptVm::execute_result_script`) で実行されるが、その経路に
//! PlayGroup (ScriptFunction テーブル index 19) のハンドラが無く、
//! SCDA 経路でしか再生要求が積まれなかったため、実データの
//! PlayGroup 9 件 (本装置の昇降・クレーン・橋・ポッド) が全て
//! 無言で落ちていた。本テストは本番経路そのもので固定する:
//! 本番ローダで Vault101d を構築 → 実 INFO の開始スクリプトを
//! sound.rs と同じ実行口で流す → PlayGroup 要求が対象 REFR へ
//! 積まれる → `process_playgroup_requests` が実アクターへ Forward /
//! Backward を載せる → FK で viewer の降下量を実測する。
//!
//! 実データ／GPU (ソフトウェア Vulkan で可) の無い環境ではスキップ。

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_esm::{EsmMasterContext, FormId};
use fo3_render::{GpuTexture, NifCache, RenderContext, RenderScene};
use fo3_vfs::VfsManager;
use glam::Vec3;

use fo3_engine::action::process_playgroup_requests;
use fo3_engine::loader::load_scene;
use fo3_engine::player::camera_node_pose;
use fo3_engine::renderer_backend::RendererBackend;
use fo3_engine::sound::SoundEngine;
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;
use fo3_render::animation::{AnimationClip, SkeletonPose};

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const MESHES_BSA_PATH: &str = "/home/hatch/workspace/openfallout3/game-data/Fallout - Meshes.bsa";
const TEXTURES_BSA_PATH: &str =
    "/home/hatch/workspace/openfallout3/game-data/Fallout - Textures.bsa";

const PROJECTOR_REF: FormId = FormId(0x000438EA);
const CG00: FormId = FormId(0x0001F388);
const INFO_DESCENT: FormId = FormId(0x000202C3);
const INFO_RETRACT: FormId = FormId(0x0001F381);

fn block_on<F: std::future::Future>(fut: F) -> F::Output {
    use std::task::{Context, Poll, Wake};
    struct NopWaker;
    impl Wake for NopWaker {
        fn wake(self: Arc<Self>) {}
        fn wake_by_ref(self: &Arc<Self>) {}
    }
    let waker = std::task::Waker::from(Arc::new(NopWaker));
    let mut cx = Context::from_waker(&waker);
    let mut fut = Box::pin(fut);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

/// ソフトウェア Vulkan (lavapipe) を含むヘッドレスデバイス
/// (step19_enable_materialize_test と同じ実証済みパターン)。
fn headless_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::default();
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::LowPower,
        force_fallback_adapter: true,
        compatible_surface: None,
    }))?;
    let features = adapter.features();
    block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("projector-descent-test"),
            required_features: features,
            required_limits: wgpu::Limits::default(),
            memory_hints: Default::default(),
        },
        None,
    ))
    .ok()
}

fn build_vfs() -> VfsManager {
    let mut vfs = VfsManager::new();
    let meshes = fo3_bsa::BsaArchive::open(Path::new(MESHES_BSA_PATH)).expect("open meshes bsa");
    vfs.add_bsa(meshes);
    let textures =
        fo3_bsa::BsaArchive::open(Path::new(TEXTURES_BSA_PATH)).expect("open textures bsa");
    vfs.add_bsa(textures);
    vfs
}

struct Rig {
    game: GameState,
    scene: RenderScene,
}

/// 本番の初期ロードと同じ編成で Vault101d を構築する
/// (step19_enable_materialize_test の Rig と同じ順序)。
fn build_rig() -> Option<Rig> {
    if !Path::new(ESM_PATH).exists() || !Path::new(MESHES_BSA_PATH).exists() {
        eprintln!("実データが無いためスキップ");
        return None;
    }
    let (device, queue) = headless_device()?;
    let context = RenderContext::new(&device, wgpu::TextureFormat::Rgba8UnormSrgb);

    let order = fo3_esm::LoadOrder::discover(Path::new(ESM_DIR)).expect("load order");
    let master = EsmMasterContext::load_from_load_order(&order).expect("load master");
    let master = Arc::new(master);

    let mut nif_cache = NifCache::new();
    let mut texture_cache: HashMap<String, GpuTexture> = HashMap::new();
    let mut load_vfs = build_vfs();
    let target = GameTarget::Cell("Vault101d".to_string());
    let mut loaded = load_scene(
        &device,
        &queue,
        &context,
        ESM_DIR,
        &target,
        &mut load_vfs,
        &master,
        &mut nif_cache,
        &mut texture_cache,
        None,
    );

    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = fo3_engine::combat::CombatResolver::from_master(&master);
    let radio_manager = fo3_engine::radio::RadioManager::new(&master);
    let anim = fo3_engine::anim::AnimState::new(&target, &mut build_vfs());
    let player = fo3_engine::player::PlayerController::new(
        1.0,
        Vec3::new(-5275.8867, -7148.175, 7542.536),
        fo3_physics::RapierPhysicsWorld::new(),
    );
    let mut game = GameState {
        vm,
        dispatcher,
        master_context: master,
        vfs: build_vfs(),
        data_dir: ESM_DIR.to_string(),
        nav_graph: fo3_navigation::NavGraph::new(),
        markers: std::mem::take(&mut loaded.markers),
        markers_by_cell: std::mem::take(&mut loaded.markers_by_cell),
        refrs_by_cell: std::mem::take(&mut loaded.refrs_by_cell),
        screen_fade_color: [0.0, 0.0, 0.0, 1.0],
        screen_fade_alpha: 0.0,
        frame_count: 0,
        ai: fo3_engine::ai::AiManager::new(),
        combat,
        inventory: fo3_engine::inventory::PlayerInventory::new(),
        interactables: std::mem::take(&mut loaded.interactables),
        focused_interactable: None,
        refr_bindings: std::mem::take(&mut loaded.refr_bindings),
        animators: HashMap::new(),
        player,
        anim,
        streamer: None,
        stream_loader: None,
        sound_engine: SoundEngine::new(),
        music_manager: fo3_engine::music::MusicManager::new(),
        radio_manager,
        chargen_menu: fo3_engine::chargen_menu::ChargenMenu::new(),
        current_cell: loaded.primary_cell.clone(),
    };
    let scene = std::mem::replace(
        &mut loaded.scene,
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
        },
    );

    game.setup_scripts_for_cell("Vault101d", &scene.actors);
    game.register_interactable_actors_ai();

    Some(Rig { game, scene })
}

/// クリップを時刻 t でサンプリングした姿勢で、対象アクターの
/// viewer ノードのワールド Z を返す (FK 合成は本番カメラと同じ
/// camera_node_pose を使う)。
fn viewer_world_z(
    scene: &RenderScene,
    clip: &AnimationClip,
    t: f32,
) -> f32 {
    let actor = scene
        .actors
        .iter()
        .find(|a| a.form_id == PROJECTOR_REF.0)
        .expect("プロジェクターのアクターがシーンに居る");
    let mut pose = SkeletonPose::default();
    for node in clip.channels.keys() {
        if let Some(o) = clip.sample_bone_transform(node, t, &actor.skeleton_nif) {
            pose.overrides.insert(node.clone(), o);
        }
    }
    camera_node_pose(&actor.skeleton_nif, &pose, &actor.world_transform, "viewer")
        .expect("viewer ノード")
        .world_position
        .z
}

fn bind_viewer_world_z(scene: &RenderScene) -> f32 {
    let actor = scene
        .actors
        .iter()
        .find(|a| a.form_id == PROJECTOR_REF.0)
        .expect("プロジェクターのアクターがシーンに居る");
    camera_node_pose(
        &actor.skeleton_nif,
        &SkeletonPose::default(),
        &actor.world_transform,
        "viewer",
    )
    .expect("viewer ノード")
    .world_position
    .z
}

#[test]
fn projector_descends_on_dialogue_begin_script_and_retracts() {
    let Some(mut rig) = build_rig() else {
        return;
    };

    // 装置のアクターが本番ローダでシーンに登録されていること。
    assert!(
        rig.scene.actors.iter().any(|a| a.form_id == PROJECTOR_REF.0),
        "CG00GeneProjectorREF (0x000438EA) のアクターが居ない"
    );
    let bind_z = bind_viewer_world_z(&rig.scene);

    // --- 降下: INFO 0x000202C3 の開始スクリプト (実データ) ---
    // (開始/終了ソースは先に所有文字列へ取り出して借用を終わらせる)
    let (begin_src, end_src) = {
        let info = rig
            .game
            .master_context
            .info_map
            .get(&INFO_DESCENT)
            .expect("INFO 0x000202C3");
        (
            info.begin_script
                .as_ref()
                .and_then(|s| s.source.clone())
                .expect("開始スクリプトのソース"),
            info.end_script
                .as_ref()
                .and_then(|s| s.source.clone())
                .expect("終了スクリプトのソース"),
        )
    };
    assert!(
        begin_src
            .to_ascii_lowercase()
            .contains("cg00geneprojectorref.playgroup forward"),
        "実データの開始スクリプトが想定と違う: {begin_src}"
    );
    // sound.rs の発言開始時スクリプト実行と同一の実行口。
    rig.game.vm
        .execute_result_script(&begin_src, None)
        .expect("開始スクリプト実行");
    assert_eq!(
        rig.game.vm.playgroup_queue,
        vec![(PROJECTOR_REF, "Forward".to_string())],
        "PlayGroup 要求が対象 REFR へ積まれていない"
    );

    process_playgroup_requests(&mut rig.game, &mut rig.scene);
    let (clip_name, clip_duration, clip) = {
        let actor = rig.scene
            .actors
            .iter()
            .find(|a| a.form_id == PROJECTOR_REF.0)
            .unwrap();
        let player = actor.anim_player.as_ref().expect("Forward が載っている");
        (
            player.clip.name.clone(),
            player.clip.duration,
            player.clip.clone(),
        )
    };
    assert!(clip_name.eq_ignore_ascii_case("Forward"), "clip={clip_name}");
    assert!(
        (clip_duration - 3.333).abs() < 0.05,
        "Forward の長さが実測 3.333 秒と違う: {clip_duration}"
    );
    // FK: Forward 終端で viewer が約 60 ユニット下がる (降下)。
    let deployed_z = viewer_world_z(&rig.scene, &clip, clip.stop_time);
    assert!(
        (bind_z - deployed_z - 60.0).abs() < 3.0,
        "降下量が約 60 でない: bind={bind_z:.2} deployed={deployed_z:.2}"
    );
    // Forward 開始時点はバインド姿勢と一致する (収納状態から始まる)。
    let start_z = viewer_world_z(&rig.scene, &clip, clip.start_time);
    assert!(
        (start_z - bind_z).abs() < 1.0,
        "Forward 開始姿勢がバインドと違う: start={start_z:.2} bind={bind_z:.2}"
    );

    // --- 連鎖: 同 INFO の終了スクリプトが CG00 をステージ 60 へ ---
    assert!(end_src.to_ascii_lowercase().contains("setstage cg00 60"));
    rig.game.vm
        .execute_result_script(&end_src, None)
        .expect("終了スクリプト実行");
    assert_eq!(rig.game.vm.get_stage(CG00), 60, "ステージ 60 へ進んでいない");

    // --- 収納: INFO 0x0001F381 の開始スクリプト (実データ) ---
    let info2 = rig.game
        .master_context
        .info_map
        .get(&INFO_RETRACT)
        .expect("INFO 0x0001F381");
    let begin2_src = info2
        .begin_script
        .as_ref()
        .and_then(|s| s.source.clone())
        .expect("開始スクリプトのソース");
    assert!(
        begin2_src
            .to_ascii_lowercase()
            .contains("cg00geneprojectorref.playgroup backward"),
        "実データの開始スクリプトが想定と違う: {begin2_src}"
    );
    rig.game.vm
        .execute_result_script(&begin2_src, None)
        .expect("開始スクリプト実行");
    assert_eq!(
        rig.game.vm.playgroup_queue,
        vec![(PROJECTOR_REF, "Backward".to_string())]
    );

    process_playgroup_requests(&mut rig.game, &mut rig.scene);
    let clip2 = {
        let actor = rig.scene
            .actors
            .iter()
            .find(|a| a.form_id == PROJECTOR_REF.0)
            .unwrap();
        let player = actor.anim_player.as_ref().expect("Backward が載っている");
        assert!(player.clip.name.eq_ignore_ascii_case("Backward"));
        assert!(
            (player.clip.duration - 3.0).abs() < 0.05,
            "Backward の長さが実測 3.000 秒と違う: {}",
            player.clip.duration
        );
        player.clip.clone()
    };
    // FK: Backward 終端で viewer がバインド姿勢 (収納位置) へ戻る。
    let stowed_z = viewer_world_z(&rig.scene, &clip2, clip2.stop_time);
    assert!(
        (stowed_z - bind_z).abs() < 3.0,
        "収納後にバインドへ戻らない: stowed={stowed_z:.2} bind={bind_z:.2}"
    );
}
