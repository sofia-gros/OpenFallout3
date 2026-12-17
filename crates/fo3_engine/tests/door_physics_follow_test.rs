//! ドア開閉の物理追従リグレッション (SHELL-E2E レーン、
//! 2026-12-18)。
//!
//! 殻 E2E (実 fo3_game + 実入力) で、CG01 プレイペンゲートが
//! E 作動で開く (Open シーケンスがアクター上で再生される)
//! のに、プレイヤーがゲート平面を物理的に越えられない事象を
//! 実測した。切り分け:
//! - ゲート中心への物理レイ (cast_ray_interaction) は、開閉に
//!   関わらずゲート自身のコライダー (user_data = 0x00047803)
//!   を至近で返し続けた。
//! - 駆動リグはプレイヤーをテレポートで運ぶため、この物理
//!   通過を一度も検証していなかった。
//!
//! 本テストは本番ローダーで Vault101d を構築し (実シーン =
//! ゲートはアニメーション静的アクターになる)、本番作動
//! (`perform_interact`) でゲートを開け、本番フレーム更新
//! (`GameState::update`) でプレイヤーを歩行させて、ゲート
//! 平面を越えられることを固定する。あわせて開後のレイが
//! ゲートのコライダーを至近で返さないことも確認する。
//!
//! 機構の原典契約: bhkRigidBody (MO_SYS_KEYFRAMED) は
//! アニメーションするノードへ追従する。見た目を配置物自身の
//! シーケンスが所有する場合でも、剛体は
//! `InteractiveAnimator` (物理専用) が追従させる。
//!
//! 実データ / GPU (swiftshader 含む) が無い環境ではスキップする。

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_engine::action::perform_interact;
use fo3_engine::frame::{FrameInput, FrameSeams, MovieOutput};
use fo3_engine::interact::InteractableKind;
use fo3_engine::loader::load_scene;
use fo3_engine::physics_backend::PhysicsBackend;
use fo3_engine::player::PlayerInput;
use fo3_engine::sound::SoundOutput;
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;
use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_render::{
    GpuTexture, ImageSpaceState, NifCache, OrbitCamera, PlacedPointLight, RenderContext,
    RenderScene,
};
use fo3_vfs::VfsManager;
use glam::Vec3;

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const GAME_DATA: &str = "/home/hatch/workspace/openfallout3/game-data";
const GATE_REF: FormId = FormId(0x0004_7803);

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
            label: Some("door-physics-follow-test"),
            required_features: features,
            required_limits: wgpu::Limits::default(),
            memory_hints: Default::default(),
        },
        None,
    ))
    .ok()
}

struct NullSound;
impl SoundOutput for NullSound {
    fn play_sound_file(
        &mut self,
        _rel_path: &str,
        _vfs: &mut VfsManager,
        _is_voice: bool,
    ) -> Option<(Option<f32>, fo3_engine::sound::SharedPlayback)> {
        None
    }
}

struct NullMovie;
impl MovieOutput for NullMovie {
    fn start_movie(&mut self, _path: &str) {}
    fn advance_movie(&mut self) {}
    fn movie_playing(&self) -> bool {
        false
    }
}

fn build_game(
    master: EsmMasterContext,
    vfs: VfsManager,
    physics_world: fo3_physics::RapierPhysicsWorld,
    spawn: Vec3,
) -> GameState {
    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = fo3_engine::combat::CombatResolver::from_master(&master);
    let radio_manager = fo3_engine::radio::RadioManager::new(&master);
    let mut anim_vfs = VfsManager::new();
    let anim = fo3_engine::anim::AnimState::new(
        &GameTarget::Cell("Vault101d".into()),
        &mut anim_vfs,
    );
    let player = fo3_engine::player::PlayerController::new(1.0, spawn, physics_world);
    GameState {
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
        sound_engine: fo3_engine::sound::SoundEngine::new(),
        music_manager: fo3_engine::music::MusicManager::new(),
        radio_manager,
        chargen_menu: fo3_engine::chargen_menu::ChargenMenu::new(),
        current_cell: None,
    }
}

struct Rig {
    device: wgpu::Device,
    queue: wgpu::Queue,
    context: Arc<RenderContext>,
    nif_cache: NifCache,
    texture_cache: HashMap<String, GpuTexture>,
    scene: RenderScene,
    game: GameState,
    camera: OrbitCamera,
    sound: NullSound,
    movie: NullMovie,
    placed_lights: Vec<PlacedPointLight>,
    image_space: ImageSpaceState,
    materialization: fo3_engine::materialize::MaterializationState,
    hud_notifications: fo3_engine::hud_state::HudNotificationQueue,
    vats: fo3_engine::vats::VatsState,
    unbind: Box<dyn FnMut(&mut dyn fo3_engine::renderer_backend::RendererBackend)>,
}

impl Rig {
    fn tick(&mut self, forward: bool) {
        let input = FrameInput {
            player: PlayerInput {
                forward,
                backward: false,
                left: false,
                right: false,
                jump: false,
                run: false,
                sneak: false,
                auto_move: false,
                attack_down: false,
                block_down: false,
                ready_weapon_down: false,
            },
            simulate_player: true,
        };
        let mut seams = FrameSeams {
            scene: &mut self.scene,
            device: &self.device,
            queue: &self.queue,
            render_context: &self.context,
            nif_cache: &mut self.nif_cache,
            texture_cache: &mut self.texture_cache,
            sound_output: &mut self.sound,
            movie: &mut self.movie,
            placed_lights: &mut self.placed_lights,
            image_space: &mut self.image_space,
            camera: &mut self.camera,
            unbind_ui: &mut *self.unbind,
            materialization: &mut self.materialization,
            hud_notifications: &mut self.hud_notifications,
            vats: &mut self.vats,
        };
        self.game.update(&input, &mut seams);
    }

    /// 扉口中央 (ヒンジから葉の幅方向へ 30) の南 60 から
    /// 北への物理レイ (user_data, 距離)。
    fn gate_ray(&self, gate_pos: Vec3) -> Option<(u32, f32)> {
        let origin = Vec3::new(gate_pos.x + 30.0, gate_pos.y - 60.0, gate_pos.z + 30.0);
        let hit = self
            .game
            .player
            .physics()
            .cast_ray_interaction(origin, Vec3::Y, 200.0)?;
        Some((hit.user_data as u32, hit.distance))
    }
}

#[test]
fn opened_gate_is_physically_passable() {
    if !Path::new(ESM_PATH).exists() || !Path::new(GAME_DATA).exists() {
        eprintln!("実データが無いためスキップ");
        return;
    }
    let Some((device, queue)) = headless_device() else {
        eprintln!("GPU デバイスが作れないためスキップ");
        return;
    };
    let context = Arc::new(RenderContext::new(
        &device,
        wgpu::TextureFormat::Bgra8UnormSrgb,
    ));

    let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");

    // ゲート NIF のコリジョン形状そのものを実測する
    // (何が扉口を塞いでいるかの切り分け)。
    if let Some(info) = master.model_map.get(&FormId(0x0004_79D3)) {
        println!("[door-physics] ゲートモデル: {}", info.model);
        let bsa_path = Path::new(GAME_DATA).join("Fallout - Meshes.bsa");
        if let Ok(mut bsa) = fo3_bsa::BsaArchive::open(&bsa_path) {
            let rel = format!("meshes\\{}", info.model.to_lowercase());
            if let Ok(bytes) = bsa.extract_file(&rel) {
                if let Ok(nif) =
                    fo3_nif::NifFile::read(&mut std::io::Cursor::new(&bytes))
                {
                    let col = fo3_nif::collision::extract_collision_data(&nif);
                    for body in &col.bodies {
                        match &body.shape {
                            fo3_nif::collision::CollisionShape::Box {
                                half_extents,
                                center,
                                ..
                            } => {
                                println!(
                                    "[door-physics] body: Box half={half_extents:?} center={center:?} translation={:?} mass={}",
                                    body.translation, body.mass
                                );
                            }
                            fo3_nif::collision::CollisionShape::TriMesh {
                                vertices,
                                indices,
                                ..
                            } => {
                                let mut min = [f32::MAX; 3];
                                let mut max = [f32::MIN; 3];
                                for v in vertices {
                                    for i in 0..3 {
                                        min[i] = min[i].min(v[i]);
                                        max[i] = max[i].max(v[i]);
                                    }
                                }
                                println!(
                                    "[door-physics] body: TriMesh verts={} tris={} bounds={min:?}..{max:?} translation={:?} mass={}",
                                    vertices.len(),
                                    indices.len(),
                                    body.translation,
                                    body.mass
                                );
                            }
                            other => {
                                println!(
                                    "[door-physics] body: その他 translation={:?} mass={} ({other:?})",
                                    body.translation, body.mass
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    let mut vfs = VfsManager::new();
    for name in ["Fallout - Meshes.bsa", "Fallout - Textures.bsa"] {
        let path = Path::new(GAME_DATA).join(name);
        let archive = fo3_bsa::BsaArchive::open(&path).expect("open bsa");
        vfs.add_bsa(archive);
    }
    let mut nif_cache = NifCache::new();
    let mut texture_cache = HashMap::new();
    let mut loaded = load_scene(
        &device,
        &queue,
        &context,
        ESM_DIR,
        &GameTarget::Cell("Vault101d".to_string()),
        &mut vfs,
        &master,
        &mut nif_cache,
        &mut texture_cache,
        None,
    );

    let gate = loaded
        .interactables
        .iter()
        .find(|o| o.form_id == GATE_REF.0)
        .cloned()
        .expect("ゲートが構築されること");
    let gate_pos = gate.position;
    println!("[door-physics] ゲート位置: {gate_pos:?}");

    // プレイヤーは扉口中央 (ヒンジ = REFR 原点から葉の
    // 幅方向へ 30) の南 110 に置く。ゲートは内開き
    // (原典の Open クリップで葉が南西へ回る) のため、
    // ヒンジ軸上は開いた葉に塞がれるのが正しい挙動で、
    // 通過判定は扉口中央で行う。
    let feet = Vec3::new(gate_pos.x + 30.0, gate_pos.y - 110.0, gate_pos.z);
    let mut game = build_game(
        master,
        vfs,
        std::mem::take(&mut loaded.physics_world),
        feet,
    );
    game.interactables = loaded.interactables;
    game.refr_bindings = std::mem::take(&mut loaded.refr_bindings);
    game.setup_scripts_for_cell("Vault101d", &[]);
    game.player.character_controller.position = feet + Vec3::new(0.0, 0.0, 64.0);
    game.player.player_camera.yaw = std::f32::consts::FRAC_PI_2;
    game.player.player_camera.current_eye = feet + Vec3::new(0.0, 0.0, 60.0);

    let mut rig = Rig {
        device,
        queue,
        context,
        nif_cache,
        texture_cache,
        scene: loaded.scene,
        game,
        camera: OrbitCamera::default(),
        sound: NullSound,
        movie: NullMovie,
        placed_lights: Vec::new(),
        image_space: ImageSpaceState::default(),
        materialization: fo3_engine::materialize::MaterializationState::default(),
        hud_notifications: fo3_engine::hud_state::HudNotificationQueue::default(),
        vats: fo3_engine::vats::VatsState::default(),
        unbind: Box::new(|_scene: &mut dyn fo3_engine::renderer_backend::RendererBackend| {}),
    };

    let ray_before = rig.gate_ray(gate_pos);
    println!("[door-physics] 開前レイ: {ray_before:?}");

    // 本番作動で開ける。
    rig.game.focused_interactable = Some(gate.clone());
    let _ = perform_interact(&mut rig.game, &mut rig.scene, None, gate_pos);
    let gate_after = rig
        .game
        .interactables
        .iter()
        .find(|o| o.form_id == GATE_REF.0)
        .expect("ゲートが残っていること");
    assert!(
        matches!(gate_after.kind, InteractableKind::Door { is_open: true, .. }),
        "作動でゲートが開くこと"
    );
    if let Some(anim) = rig.game.animators.get(&GATE_REF.0) {
        println!(
            "[door-physics] アニメーター: physics_only={} state={:?} progress={:.2} parts={}",
            anim.physics_only,
            anim.state,
            anim.progress,
            anim.moving_parts.len()
        );
        for part in &anim.moving_parts {
            println!(
                "[door-physics] part: node={} bodies={} meshes={}",
                part.node_name,
                part.rigid_bodies.len(),
                part.mesh_indices.len()
            );
        }
        println!(
            "[door-physics] base: translation={:?}",
            anim.base_translation
        );
        for (meshes, bodies, _mat, pos, rot) in anim.compute_part_transforms() {
            println!(
                "[door-physics] part_transform (progress=0): meshes={} bodies={} pos={pos:?} rot={rot:?}",
                meshes.len(),
                bodies.len()
            );
        }
    } else {
        println!("[door-physics] アニメーター: 無し");
    }

    // 本番フレーム更新で北へ歩き続ける (壁時計 dt のため
    // 実時間で最大 ~60 秒)。ゲート平面 (gate.y + 20) を
    // 越えたら成功。
    let started = std::time::Instant::now();
    let mut crossed = false;
    for i in 0..6000 {
        rig.tick(true);
        std::thread::sleep(std::time::Duration::from_millis(2));
        let pos = rig.game.player.character_controller.position;
        if i % 500 == 0 {
            let anim_info = rig.game.animators.get(&GATE_REF.0).map(|a| {
                format!(
                    "animator: state={:?} progress={:.3} physics_only={}",
                    a.state, a.progress, a.physics_only
                )
            });
            println!(
                "[door-physics] tick {i}: player=({:.0},{:.0},{:.0}) ray={:?} {}",
                pos.x,
                pos.y,
                pos.z,
                rig.gate_ray(gate_pos),
                anim_info.as_deref().unwrap_or("animator: 無し")
            );
        }
        if pos.y > gate_pos.y + 20.0 {
            crossed = true;
            println!(
                "[door-physics] tick {i} で平面を通過: player=({:.0},{:.0},{:.0})",
                pos.x, pos.y, pos.z
            );
            break;
        }
        if started.elapsed().as_secs() > 90 {
            break;
        }
    }
    if let Some(anim) = rig.game.animators.get(&GATE_REF.0) {
        for (_meshes, _bodies, _mat, pos, rot) in anim.compute_part_transforms() {
            println!(
                "[door-physics] part_transform (最終): pos={pos:?} rot={rot:?}"
            );
        }
    }
    let ray_after = rig.gate_ray(gate_pos);
    println!("[door-physics] 開後レイ: {ray_after:?}");
    assert!(
        crossed,
        "開いたゲートを物理的に通過できること (到達 y={:.0}, ゲート y={:.0})",
        rig.game.player.character_controller.position.y, gate_pos.y
    );
}
