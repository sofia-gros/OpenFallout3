//! Step 19 回帰テスト: CG01 Dad の T ポーズ固定とステージ 10 停滞。
//!
//! オーナー実機セッション (2026-12-17、ビルド 9be3f67) で、CG01 は
//! ステージ 10 (Dad の会話開始) まで進むが Dad がバインドポーズ
//! (T ポーズ) のまま固まり、以降の進行が止まった。実データ調査で
//! 特定した機構レベルの欠陥は 5 件:
//! 1. パッケージの移動目標 (マーカー等の配置参照) の位置がシーン
//!    アクターの位置表に無く、Travel/Escort の経路が一切算出され
//!    なかった (目標解決表 `AiManager::refr_positions` で是正)。
//! 2. パッケージ手続きの完了検出と OnPackageDone (SCDA ブロック
//!    種別 16) の発火が存在せず、CG01 の連鎖 (CloseDoor 完了 →
//!    ステージ 18、Return 完了 → ステージ 72) が駆動されなかった。
//! 3. IDLA を持たないパッケージでは NPC にクリップが一切適用されず
//!    バインドポーズのままだった (ロコモーション層で是正。CG01 Dad
//!    の 7 パッケージは全て IDLA 無しの Travel/Escort)。
//! 4. EvaluatePackage が AiManager の切替分岐を通らずに現在
//!    パッケージを差し替えるため、経路の再算出が起きなかった
//!    (差し替え時の完了/経路状態の初期化で是正)。
//! 5. 体が無いアクターへの MoveTo が無言で破棄されていた (実測:
//!    CG01 ステージ 0 の CG01DadREF.moveto は実体化同期より先に
//!    消化される)。原典の MoveTo は参照の位置への操作であり体の
//!    有無に依存しないため、保留して実体化時に適用する形で是正。
//!
//! 本テストは本番フレームの節を本番順序で駆動し (step19_enable_
//! materialize_test と同じ手組み方式)、ステージ 10 時点で Dad に
//! クリップが適用されている (バインドポーズでない) こと、
//! ステージ 14 以降は退出パッケージで実際に移動して連鎖が
//! ステージ 20 (Dad 退出) まで進むこと、ステージ 70 からの帰還
//! パッケージ完了でステージ 72 へ進むことを固定する。
//!
//! 駆動方式の注記: `GameState::update` の丸ごと駆動は使わない。
//! 実測 (2026-12-17) で、フル駆動は lavapipe 上で約 4.2 MB/フレーム
//! の RSS 増大を起こし数千フレームでメモリを使い切る (増大は
//! update_actors の描画更新側にあり、本レーンの手組みセグメント
//! 駆動では RSS が安定することを切り分け済み)。経路追従だけは
//! update_actors 内の移動節と同一の計算を本テスト内に複製する
//! (歩行速度 60.0 は移動層既存の定数、S14-5 台帳の対象)。
//!
//! 実データ／GPU (ソフトウェア Vulkan で可) の無い環境では
//! スキップする。

use std::collections::HashMap;
use std::io::Cursor;
use std::path::Path;
use std::sync::{Arc, Mutex};

use fo3_esm::{EsmMasterContext, FormId};
use fo3_gamebryo_core::NiTransform;
use fo3_nif::NifFile;
use fo3_render::{GpuTexture, NifCache, RenderContext, RenderScene, SkeletonPose};
use fo3_vfs::VfsManager;
use glam::Vec3;

use fo3_engine::loader::load_scene;
use fo3_engine::materialize::MaterializationState;
use fo3_engine::player::{camera_node_pose, LocomotionState, PlayerActor};
use fo3_engine::sound::{SharedPlayback, SoundEngine, SoundOutput};
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const MESHES_BSA_PATH: &str =
    "/home/hatch/workspace/openfallout3/game-data/Fallout - Meshes.bsa";
const TEXTURES_BSA_PATH: &str =
    "/home/hatch/workspace/openfallout3/game-data/Fallout - Textures.bsa";

const CG00: FormId = FormId(0x0001F388);
const CG01: FormId = FormId(0x00014E83);
const CG01_DAD_REF: FormId = FormId(0x0002EA4D);
/// CG01DadStart (無条件の開始パッケージ、実データ実測)。
const PACK_DAD_START: FormId = FormId(0x0002EAB0);
/// CG01DadCloseGate (ステージ >= 14、プレイペンのゲートへ移動)。
const PACK_CLOSE_GATE: FormId = FormId(0x000C6DE4);
/// CG01DadLeaveRoom (ステージ >= 20、部屋から退出)。
const PACK_LEAVE_ROOM: FormId = FormId(0x0002EAAF);
/// CG01DadReturn (ステージ >= 70、帰還)。
const PACK_RETURN: FormId = FormId(0x0002ECC3);
/// CG01DadStartMarker の配置位置 (REFR 0x0002EA4E、実データ実測)。
const DAD_START_POS: Vec3 = Vec3::new(-2601.1814, -5426.611, 7424.0);
/// 移動層の歩行速度 (update_actors の既存定数、S14-5 台帳の対象)。
const WALK_SPEED: f32 = 60.0;
/// フレーム刻み (秒)。
const DT: f32 = 0.05;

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
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: None,
    }))
    .or_else(|| {
        block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            force_fallback_adapter: true,
            compatible_surface: None,
        }))
    })?;
    let features = adapter.features();
    block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("cg01-dad-anim-test"),
            required_features: features,
            required_limits: wgpu::Limits::default(),
            memory_hints: Default::default(),
        },
        None,
    ))
    .ok()
}

fn resolve_data_paths() -> Option<(std::path::PathBuf, std::path::PathBuf, std::path::PathBuf, std::path::PathBuf)> {
    if let Ok(dir) = std::env::var("FO3_DATA_DIR") {
        let base = std::path::PathBuf::from(dir);
        let esm = base.join("Fallout3.esm");
        let meshes = base.join("Fallout - Meshes.bsa");
        let textures = base.join("Fallout - Textures.bsa");
        if esm.exists() && meshes.exists() {
            return Some((esm, base, meshes, textures));
        }
    }
    let esm = Path::new(ESM_PATH).to_path_buf();
    let meshes = Path::new(MESHES_BSA_PATH).to_path_buf();
    if esm.exists() && meshes.exists() {
        return Some((
            esm,
            Path::new(ESM_DIR).to_path_buf(),
            meshes,
            Path::new(TEXTURES_BSA_PATH).to_path_buf(),
        ));
    }
    None
}

fn build_vfs() -> VfsManager {
    let (_, _, meshes_p, textures_p) = resolve_data_paths().expect("data paths");
    let mut vfs = VfsManager::new();
    let meshes = fo3_bsa::BsaArchive::open(&meshes_p).expect("open meshes bsa");
    vfs.add_bsa(meshes);
    let textures = fo3_bsa::BsaArchive::open(&textures_p).expect("open textures bsa");
    vfs.add_bsa(textures);
    vfs
}

/// 一定回数の is_empty 照会の後に終了する疑似ボイス Sink
/// (step19_enable_materialize_test と同じ形)。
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

struct Rig {
    device: wgpu::Device,
    queue: wgpu::Queue,
    context: Arc<RenderContext>,
    nif_cache: NifCache,
    texture_cache: HashMap<String, GpuTexture>,
    game: GameState,
    scene: RenderScene,
    materialization: MaterializationState,
    output: VoiceOutput,
}

/// 本番の初期ロードと同じ編成で Vault101d の世界を構築する
/// (ローダー → GameState への振り分け → スクリプト登録 → AI 登録、
/// fo3_game app/init と同じ順序。NavMesh グラフと配置位置表の
/// 取り込みも初期ロードと同じ点で行う)。
fn build_rig() -> Option<Rig> {
    let Some((_, esm_dir_p, _, _)) = resolve_data_paths() else {
        eprintln!("実データが無いためスキップ");
        return None;
    };
    let esm_dir_str = esm_dir_p.to_string_lossy().into_owned();
    let (device, queue) = headless_device()?;
    let context = Arc::new(RenderContext::new(
        &device,
        wgpu::TextureFormat::Rgba8UnormSrgb,
    ));

    let order = fo3_esm::LoadOrder::discover(&esm_dir_p).expect("load order");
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
        &esm_dir_str,
        &target,
        &mut load_vfs,
        &master,
        &mut nif_cache,
        &mut texture_cache,
        None,
    );

    let mut materialization = MaterializationState::default();
    materialization.absorb_builds(&loaded.disabled_builds);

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
        data_dir: esm_dir_str,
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
    // 本番初期ロードと同じ取り込み: NavMesh グラフの構築と、
    // 配置位置表 (パッケージ目標の解決) の AI への吸収。
    for record in game.master_context.navm_map.values() {
        game.nav_graph.add_navmesh(record);
    }
    game.ai.absorb_refr_positions(&loaded.refr_positions);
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

    // GPU 不要のプレイヤーアクター (step19_enable_materialize_test
    // と同じ手法)。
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
        let mut actor =
            PlayerActor::new(Vec3::ZERO, 0.0, &mut game.vfs, 0, None, Vec::new(), Vec::new());
        actor.camera_bind_height = bind;
        actor.set_scale(1.0);
        game.player.player_actor = Some(actor);
    }

    Some(Rig {
        device,
        queue,
        context,
        nif_cache,
        texture_cache,
        game,
        scene,
        materialization,
        output: VoiceOutput,
    })
}

impl Rig {
    /// 本番フレームの節を本番順序で 1 フレーム分駆動する
    /// (テレポート → パッケージ要求 → PlayGroup → AI → 完了発火 →
    /// Idle → ロコモーション → 音声 → 経路追従 → スクリプト →
    /// 実体化同期。`GameState::update` の節立てと同じ)。
    fn frame(&mut self) {
        let mut player_teleports = Vec::new();
        fo3_engine::action::process_teleport_requests(
            &mut self.game,
            &mut self.scene,
            &mut player_teleports,
        );
        for tp in &player_teleports {
            self.game.apply_player_teleport(tp);
        }
        fo3_engine::action::process_package_requests(
            &mut self.game,
            &mut self.scene,
            None,
            None,
        );
        fo3_engine::action::process_playgroup_requests(&mut self.game, &mut self.scene);

        let mut actor_positions = HashMap::new();
        for actor in self.scene.actors.iter() {
            actor_positions.insert(FormId(actor.form_id), actor.world_transform.translation);
        }
        self.game.ai.update(
            &mut self.game.vm,
            &self.game.master_context,
            &self.game.nav_graph,
            &actor_positions,
        );
        self.game.dispatch_package_completions();
        fo3_engine::action::apply_active_package_idles(&mut self.game, &mut self.scene);
        fo3_engine::npc_locomotion::apply_npc_locomotion(&mut self.game, &mut self.scene);

        self.game.sound_engine.update(
            DT,
            &mut self.game.vm,
            &self.game.master_context,
            &mut self.game.vfs,
            &mut self.output,
        );
        self.follow_paths();
        self.game.update_scripts(DT);
        self.game.sync_refr_materialization(
            &mut self.scene,
            &self.device,
            &self.queue,
            &self.context,
            &mut self.nif_cache,
            &mut self.materialization,
        );
        self.device.poll(wgpu::Maintain::Wait);
    }

    /// 経路追従 (update_actors の移動節と同一の計算の複製)。
    /// ウェイポイント許容 10.0 と歩行速度は移動層の既存値。
    fn follow_paths(&mut self) {
        for actor in self.scene.actors.iter_mut() {
            let fid = FormId(actor.form_id);
            if self.game.ai.is_dead(fid)
                || self.materialization.dematerialized.contains_key(&actor.form_id)
            {
                continue;
            }
            let Some(ai_state) = self.game.ai.actors.get_mut(&fid) else {
                continue;
            };
            let Some(path) = &ai_state.current_path else {
                continue;
            };
            if ai_state.path_target_index < path.points.len() {
                let target_pos = path.points[ai_state.path_target_index];
                let current_pos = actor.world_transform.translation;
                let dir = target_pos - current_pos;
                let dist = dir.length();
                if dist < 10.0 {
                    ai_state.path_target_index += 1;
                } else {
                    let move_dist = (WALK_SPEED * DT).min(dist);
                    let move_dir = dir / dist;
                    actor.world_transform.translation += move_dir * move_dist;
                    let yaw =
                        move_dir.y.atan2(move_dir.x) - std::f32::consts::FRAC_PI_2;
                    actor.world_transform.rotation = glam::Mat3::from_rotation_z(yaw);
                }
            } else {
                ai_state.path_exhausted = true;
                ai_state.current_path = None;
            }
        }
    }

    /// 条件が成立するまでフレームを回す。成立したら true。
    fn run_until(&mut self, max_frames: usize, cond: impl Fn(&Rig) -> bool) -> bool {
        for _ in 0..max_frames {
            if cond(self) {
                return true;
            }
            self.frame();
        }
        cond(self)
    }

    fn dad_pos(&self) -> Option<Vec3> {
        self.scene
            .actors
            .iter()
            .find(|a| a.form_id == CG01_DAD_REF.0)
            .map(|a| a.world_transform.translation)
    }

    fn dad_stage(&self) -> u32 {
        self.game.vm.get_stage(CG01)
    }
}

#[test]
fn cg01_dad_animates_and_chain_advances_past_stage10() {
    let Some(mut rig) = build_rig() else { return };
    let dad = CG01_DAD_REF;

    // 実連鎖: CG00 100 → CG01 5 (ステージ 5 Result Script が Dad を
    // Enable する)。フレームを回すと Dad が実体化し、ステージ 0 の
    // MoveTo (保留経由) で開始マーカーへ配置される。
    rig.game.vm.set_stage(CG00, 100);
    assert_eq!(rig.dad_stage(), 5);
    let placed = rig.run_until(300, |r| {
        r.dad_pos()
            .map(|p| p.distance(DAD_START_POS) < 1.0)
            .unwrap_or(false)
    });
    assert!(
        placed,
        "Dad が実体化し開始マーカーへ配置されること (pos={:?})",
        rig.dad_pos()
    );

    // ステージ 10 (会話開始。実機で停滞した地点): Dad は開始
    // パッケージで静止し、ロコモーションの Idle クリップが体を
    // 駆動していること (バインドポーズでないこと)。
    rig.game.vm.set_stage(CG01, 10);
    let animated = rig.run_until(300, |r| {
        let state = r.game.ai.actors.get(&dad);
        let actor = r.scene.actors.iter().find(|a| a.form_id == dad.0);
        state.map(|s| s.current_package) == Some(Some(PACK_DAD_START))
            && state.map(|s| s.locomotion) == Some(Some(LocomotionState::Idle))
            && actor.map(|a| a.anim_player.is_some()).unwrap_or(false)
    });
    assert!(
        animated,
        "ステージ 10 で Dad に Idle クリップが適用されていること \
         (package={:?}, locomotion={:?})",
        rig.game.ai.actors.get(&dad).map(|s| s.current_package),
        rig.game.ai.actors.get(&dad).map(|s| s.locomotion),
    );
    assert!(
        rig.game
            .ai
            .actors
            .get(&dad)
            .map(|s| s.package_completed)
            .unwrap_or(false),
        "開始マーカー上の DadStart は到着により完了していること"
    );

    // ステージ 14 (Dad の退出開始。実フローでは会話の進行と
    // トリガーが駆動する): EVP で CloseGate パッケージへ切り替わり、
    // ゲートマーカーへ実際に歩行 (WalkForward) して到着し、End
    // セクションの埋め込みスクリプトがステージ 16 を立てること。
    let gate_goal = rig
        .game
        .master_context
        .pack_map
        .get(&PACK_CLOSE_GATE)
        .and_then(|p| p.location.as_ref().and_then(|l| l.form_id))
        .expect("CloseGate の PLDT 目標が存在すること");
    let gate_pos = *rig
        .game
        .ai
        .refr_positions
        .get(&gate_goal)
        .expect("ゲートマーカーの配置位置が目標解決表にあること");
    let gate_dist0 = rig.dad_pos().unwrap().distance(gate_pos);
    rig.game.vm.set_stage(CG01, 14);
    let switched = rig.run_until(300, |r| {
        r.game.ai.actors.get(&dad).map(|s| s.current_package) == Some(Some(PACK_CLOSE_GATE))
    });
    assert!(switched, "ステージ 14 で CloseGate へ切り替わること");
    let walked = rig.run_until(300, |r| {
        let state = r.game.ai.actors.get(&dad);
        state.map(|s| s.locomotion) == Some(Some(LocomotionState::WalkForward))
            && state
                .map(|s| s.current_path.is_some())
                .unwrap_or(false)
    });
    assert!(
        walked,
        "CloseGate の経路が算出され歩行クリップが適用されること \
         (locomotion={:?})",
        rig.game.ai.actors.get(&dad).map(|s| s.locomotion),
    );
    let arrived16 = rig.run_until(3000, |r| r.dad_stage() >= 16);
    assert!(
        arrived16,
        "ゲート到着でステージ 16 へ進むこと (stage={}, dad_pos={:?}, \
         目標までの初期距離={:.1})",
        rig.dad_stage(),
        rig.dad_pos(),
        gate_dist0,
    );

    // ステージ 16 以降: CloseDoor パッケージでドアへ移動し、その
    // 完了が OnPackageDone を発火してステージ 18 → 20 へ進み、
    // Dad は退出パッケージ (LeaveRoom) になること。オーナー実機で
    // 止まったのはこの連鎖である。
    let reached20 = rig.run_until(4000, |r| r.dad_stage() >= 20);
    assert!(
        reached20,
        "CloseDoor 完了 (OnPackageDone) でステージ 20 へ進むこと \
         (stage={}, dad_pos={:?})",
        rig.dad_stage(),
        rig.dad_pos(),
    );
    let leaving = rig.run_until(300, |r| {
        r.game.ai.actors.get(&dad).map(|s| s.current_package) == Some(Some(PACK_LEAVE_ROOM))
    });
    assert!(
        leaving,
        "ステージ 20 で Dad が退出パッケージになること (package={:?})",
        rig.game.ai.actors.get(&dad).map(|s| s.current_package),
    );

    // 帰還の脚: ステージ 70 (実フローでは SPECIAL 本閲覧後の
    // CG01SCRIPT タイマーが立てる) で EVP が Return パッケージを
    // 駆動し、その完了 (OnPackageDone) がステージ 72 を立てること。
    rig.game.vm.set_stage(CG01, 70);
    let returning = rig.run_until(300, |r| {
        r.game.ai.actors.get(&dad).map(|s| s.current_package) == Some(Some(PACK_RETURN))
    });
    assert!(returning, "ステージ 70 で Return へ切り替わること");
    let reached72 = rig.run_until(4000, |r| r.dad_stage() >= 72);
    assert!(
        reached72,
        "Return 完了 (OnPackageDone) でステージ 72 へ進むこと \
         (stage={}, dad_pos={:?})",
        rig.dad_stage(),
        rig.dad_pos(),
    );
}
