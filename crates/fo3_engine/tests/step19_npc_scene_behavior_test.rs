//! Step 19 回帰テスト: NPC 場面振る舞い (S-NPC-4 家具着席 /
//! S-NPC-12 Dialogue パッケージ実行 / S-NPC-1 look-at / S-NPC-2 瞬き)。
//!
//! 棚卸し (VAULT-ESCAPE-NPC-INVENTORY) の burn-down #1〜#3 の受け入れ:
//! 1. 家具着席: CG03 Brotch が SitAtDesk パッケージで自分の椅子
//!    (REFR 0x00033D51) へ歩いて着席し (進入クリップ→着席アイドル、
//!    体の位置と向きが椅子の配置と一致)、パッケージが離れると
//!    退出して所有権が通常層へ戻ること。
//! 2. Dialogue 実行: CG02 Amata が GreetPlayerBeginning パッケージ
//!    でプレイヤーへ近づき、PTDT の会話距離 (150) まで来たら会話を
//!    開始し、構築済み会話状態 (pending_dialog) が話者と挨拶を
//!    持って現れること。
//! 3. look-at: スクリプト Look の VM ローカルを消費して CG01 Dad の
//!    体がプレイヤーを向き、瞬きドライバが顔重みの BlinkLeft /
//!    BlinkRight (モディファイア 0 / 1) を周期的に駆動すること。
//!
//! 駆動方式は step19_cg01_dad_anim_test と同じ本番フレームの節の
//! 手組み (本番順序)。実データ／GPU の無い環境ではスキップする。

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

use fo3_engine::furniture::FurniturePhase;
use fo3_engine::loader::load_scene;
use fo3_engine::materialize::MaterializationState;
use fo3_engine::player::{camera_node_pose, PlayerActor};
use fo3_engine::sound::{SharedPlayback, SoundEngine, SoundOutput};
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const MESHES_BSA_PATH: &str =
    "/home/hatch/workspace/openfallout3/game-data/Fallout - Meshes.bsa";
const TEXTURES_BSA_PATH: &str =
    "/home/hatch/workspace/openfallout3/game-data/Fallout - Textures.bsa";

const PLAYER: FormId = FormId(0x00000014);
const CG00: FormId = FormId(0x0001F388);
/// CG03 Brotch のベースと着席パッケージ・椅子 (センサス実測)。
const BROTCH_BASE: FormId = FormId(0x0001CFB7);
const PACK_BROTCH_SIT: FormId = FormId(0x0005F9C7);
const BROTCH_CHAIR: FormId = FormId(0x00033D51);
/// CG02 Dad のベースと挨拶パッケージ (センサス実測)。
const CG02_AMATA_BASE: FormId = FormId(0x000300E9);
const PACK_AMATA_GREET: FormId = FormId(0x000319C0);
/// CG01 Dad の配置 (step19_cg01_dad_anim_test と同じ実測値)。
const CG01_DAD_REF: FormId = FormId(0x0002EA4D);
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
            label: Some("npc-scene-behavior-test"),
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
    /// ベース FormID -> 配置 REFR FormID の候補群 (初期無効の保持
    /// データとインタラクト候補から構築。同一ベースが複数セルに
    /// 配置される場合があるため候補は複数持ち、Enable 時はロード
    /// 済みセルの配置詳細にあるものを優先する)。
    refr_by_base: HashMap<u32, Vec<u32>>,
    /// 配置 REFR -> 有効化親 (XESP) REFR (初期無効の保持データ
    /// 由来)。Enable は親連鎖ごと解く必要がある (sync_xesp_states
    /// が子の状態を親から導出し直すため)。
    xesp_parents: HashMap<u32, u32>,
}

/// 本番の初期ロードと同じ編成で Vault101d の世界を構築する
/// (step19_cg01_dad_anim_test の build_rig と同じ)。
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

    // ベース -> 配置の対応 (初期無効の保持データが正本。CG02/CG03 の
    // キャストは初期無効で、Enable されるまで体が現れない)。
    let mut refr_by_base: HashMap<u32, Vec<u32>> = HashMap::new();
    for build in &loaded.disabled_builds {
        refr_by_base
            .entry(build.refr.base_object.0)
            .or_default()
            .push(build.refr.form_id.0);
    }
    for obj in &loaded.interactables {
        if let fo3_engine::interact::InteractableKind::Actor {
            base_form_id,
            ..
        } = &obj.kind
        {
            let list = refr_by_base.entry(*base_form_id).or_default();
            if !list.contains(&obj.form_id) {
                list.push(obj.form_id);
            }
        }
    }

    let mut materialization = MaterializationState::default();
    materialization.absorb_builds(&loaded.disabled_builds);
    // 有効化親 (XESP) の対応表 (Enable の連鎖解決用)。
    let xesp_parents: HashMap<u32, u32> = loaded
        .disabled_builds
        .iter()
        .filter_map(|b| {
            b.refr
                .enable_parent
                .map(|x| (b.refr.form_id.0, x.parent.0))
        })
        .collect();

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
    for record in game.master_context.navm_map.values() {
        game.nav_graph.add_navmesh(record);
    }
    game.ai.absorb_refr_positions(&loaded.refr_positions);
    game.ai.absorb_refr_details(&loaded.refr_placements);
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
        refr_by_base,
        xesp_parents,
    })
}

impl Rig {
    /// 本番フレームの節を本番順序で 1 フレーム分駆動する
    /// (`GameState::update` の節立てと同じ。家具・会話開始・
    /// look-at の新節も本番と同じ位置に入る)。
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
        // プレイヤーは本番ではシーンアクターとして位置表に入る。
        // 本リグではコントローラの足元位置を同じ形で供給する。
        actor_positions.insert(
            PLAYER,
            self.game.player.character_controller.feet_position(),
        );
        self.game.ai.update(
            &mut self.game.vm,
            &self.game.master_context,
            &self.game.nav_graph,
            &actor_positions,
        );
        self.game.dispatch_package_completions();
        self.game.dispatch_dialogue_starts(&self.scene);
        fo3_engine::action::apply_active_package_idles(&mut self.game, &mut self.scene);
        fo3_engine::npc_locomotion::apply_npc_locomotion(&mut self.game, &mut self.scene);
        fo3_engine::furniture::apply_furniture_use(&mut self.game, &mut self.scene, DT);

        self.game.sound_engine.update(
            DT,
            &mut self.game.vm,
            &self.game.master_context,
            &mut self.game.vfs,
            &mut self.output,
        );
        self.update_actors_segment();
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

    /// update_actors の NPC 節の複製 (経路追従 / 対面 / 顔・瞬き /
    /// アクター更新 / 頭部追従を本番と同じ順序・同じ関数で駆動)。
    fn update_actors_segment(&mut self) {
        use fo3_engine::renderer_backend::RendererBackend;
        let scene_positions: HashMap<u32, Vec3> = self
            .scene
            .actors
            .iter()
            .map(|a| (a.form_id, a.world_transform.translation))
            .collect();
        let (actors, meshes) = self.scene.actors_and_meshes_mut();
        for actor in actors.iter_mut() {
            let fid = FormId(actor.form_id);
            if self.materialization.dematerialized.contains_key(&actor.form_id) {
                continue;
            }
            let actor_dead = self.game.ai.is_dead(fid);
            let look_pos = if !actor_dead {
                self.game
                    .ai
                    .look_targets
                    .get(&fid)
                    .and_then(|t| {
                        fo3_engine::look_at::look_target_position(
                            &self.game,
                            &scene_positions,
                            *t,
                        )
                    })
            } else {
                None
            };
            let seated = self
                .game
                .ai
                .actors
                .get(&fid)
                .map(|s| s.furniture.is_some())
                .unwrap_or(false);
            if !actor_dead {
                if let Some(ai_state) = self.game.ai.actors.get_mut(&fid) {
                    if let Some(path) = &ai_state.current_path {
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
                                let yaw = move_dir.y.atan2(move_dir.x)
                                    - std::f32::consts::FRAC_PI_2;
                                actor.world_transform.rotation =
                                    glam::Mat3::from_rotation_z(yaw);
                            }
                        } else {
                            ai_state.path_exhausted = true;
                            ai_state.current_path = None;
                        }
                    } else if let (Some(lp), false) = (look_pos, seated) {
                        fo3_engine::look_at::apply_body_facing(actor, lp);
                    }
                }
            }
            actor.face_weights = fo3_engine::lipsync::current_face_weights(
                &self.game.sound_engine,
                fid,
            )
            .unwrap_or_default();
            if !actor_dead {
                let w = fo3_engine::look_at::blink_weight(&mut self.game.ai, fid, DT);
                if w > 0.0 {
                    actor.face_weights.modifiers[0] = actor.face_weights.modifiers[0].max(w);
                    actor.face_weights.modifiers[1] = actor.face_weights.modifiers[1].max(w);
                }
            }
            actor.update(DT, &self.device, &self.queue, &mut *meshes);
            if !actor_dead {
                match look_pos {
                    Some(tp) => fo3_engine::look_at::apply_head_tracking(actor, tp),
                    None => fo3_engine::look_at::clear_head_tracking(actor),
                }
            }
        }
    }

    fn run_until(&mut self, max_frames: usize, cond: impl Fn(&Rig) -> bool) -> bool {
        for _ in 0..max_frames {
            if cond(self) {
                return true;
            }
            self.frame();
        }
        cond(self)
    }

    fn actor_pos(&self, refr: FormId) -> Option<Vec3> {
        self.scene
            .actors
            .iter()
            .find(|a| a.form_id == refr.0)
            .map(|a| a.world_transform.translation)
    }

    fn quest_by_edid(&self, edid: &str) -> FormId {
        self.game
            .master_context
            .quest_map
            .values()
            .find(|q| q.editor_id.eq_ignore_ascii_case(edid))
            .map(|q| q.form_id)
            .expect("quest edid")
    }

    /// ベース FormID のアクターを Enable し、実体化と AI 登録まで
    /// 駆動する。配置 REFR を返す。
    fn enable_actor(&mut self, base: FormId) -> FormId {
        let candidates = self
            .refr_by_base
            .get(&base.0)
            .cloned()
            .unwrap_or_default();
        // ロード済みセル (Vault101d) の配置詳細に実在する候補を優先
        // する (同一ベースの別セル配置はここでは実体化しない)。
        // 候補表に無い場合は配置詳細をベースで直接引く (初期有効で
        // 配置されたアクターは無効保持データにも候補にも載らない)。
        let refr = candidates
            .iter()
            .copied()
            .find(|id| self.game.ai.refr_details.contains_key(&FormId(*id)))
            .map(FormId)
            .or_else(|| {
                self.game
                    .ai
                    .refr_details
                    .iter()
                    .find(|(_, d)| d.base_object == base)
                    .map(|(id, _)| *id)
            })
            .unwrap_or_else(|| FormId(candidates[0]));
        // スクリプト Enable と同じ対で有効化する (実体化ゲートは
        // disabled_objects 側を見る: functions/state.rs の Enable)。
        // 有効化親 (XESP) がある配置は親連鎖ごと解く: 子だけ解いても
        // sync_xesp_states が親の状態から子を無効へ戻す (実測:
        // Brotch の親 0x0001CE3A は初期無効)。
        let mut cur = refr;
        for _ in 0..8 {
            self.game.vm.disabled_objects.remove(&cur);
            self.game.vm.enabled_objects.insert(cur);
            match self.xesp_parents.get(&cur.0) {
                Some(parent) => cur = FormId(*parent),
                None => break,
            }
        }
        let ok = self.run_until(600, |r| {
            r.actor_pos(refr).is_some() && r.game.ai.actors.contains_key(&refr)
        });
        assert!(ok, "アクター 0x{:08X} が実体化すること", refr.0);
        refr
    }

    /// クエストステージを段階的に上げ、対象アクターの現在パッケージ
    /// が目標になるステージを探す (条件はデータ側が決めるため、
    /// テストはステージ値を決め打ちしない)。
    fn probe_stage_for_package(
        &mut self,
        quest: FormId,
        actor: FormId,
        pack: FormId,
    ) -> Option<u32> {
        self.probe_stage_for_package_with_frames(quest, actor, pack, 40)
    }

    /// ステージ探索のフレーム予算指定版 (長時間駆動はヘッドレス
    /// 描画の RSS 増大 (S-CG01DAD-7) で不利なため、対象パッケージ
    /// の選択が即時に落ち着く場合は予算を絞る)。
    fn probe_stage_for_package_with_frames(
        &mut self,
        quest: FormId,
        actor: FormId,
        pack: FormId,
        frames_per_stage: usize,
    ) -> Option<u32> {
        for stage in (0..=100u32).step_by(5) {
            self.game.vm.set_stage(quest, stage);
            let hit = self.run_until(frames_per_stage, |r| {
                r.game.ai.actors.get(&actor).map(|s| s.current_package)
                    == Some(Some(pack))
            });
            if hit {
                return Some(stage);
            }
        }
        None
    }

    fn set_player_feet(&mut self, feet: Vec3) {
        self.game.player.character_controller.position = feet + Vec3::new(0.0, 0.0, 64.0);
        self.game.player.player_camera.current_eye = feet + Vec3::new(0.0, 0.0, 60.0);
    }

    fn player_feet(&self) -> Vec3 {
        self.game.player.character_controller.feet_position()
    }
}

/// S-NPC-4: Brotch が椅子へ着席し、パッケージが離れると退出する。
#[test]
fn cg03_brotch_sits_at_his_desk_chair() {
    let Some(mut rig) = build_rig() else { return };
    let cg03 = rig.quest_by_edid("CG03");
    rig.game.vm.set_stage(CG00, 100);
    let cg01 = rig.quest_by_edid("CG01");
    rig.game.vm.set_stage(cg01, 100);
    let cg02 = rig.quest_by_edid("CG02");
    rig.game.vm.set_stage(cg02, 100);

    let brotch = rig.enable_actor(BROTCH_BASE);
    // 椅子の近くへ寄せる (教室の反対端からの長距離移動は本テストの
    // 対象ではない。配置は本番の MoveTo と同じく体の位置書換え)。
    let chair_detail = *rig
        .game
        .ai
        .refr_details
        .get(&BROTCH_CHAIR)
        .expect("椅子の配置詳細");
    assert_eq!(chair_detail.base_object, FormId(0x00079A73), "椅子ベースは ChairVault01R");
    if let Some(actor) = rig
        .scene
        .actors
        .iter_mut()
        .find(|a| a.form_id == brotch.0)
    {
        actor.world_transform.translation =
            chair_detail.position + Vec3::new(120.0, 0.0, 0.0);
    }

    let stage = rig.probe_stage_for_package_with_frames(cg03, brotch, PACK_BROTCH_SIT, 15);
    assert!(
        stage.is_some(),
        "CG03 のいずれかのステージで SitAtDesk が選択されること"
    );

    let seated = rig.run_until(600, |r| {
        r.game
            .ai
            .actors
            .get(&brotch)
            .and_then(|s| s.furniture.as_ref())
            .map(|f| f.phase == FurniturePhase::Seated && f.chair == BROTCH_CHAIR)
            .unwrap_or(false)
    });
    assert!(seated, "Brotch が椅子に着席完了すること");
    let pos = rig.actor_pos(brotch).expect("brotch pos");
    let furn = rig
        .game
        .ai
        .actors
        .get(&brotch)
        .and_then(|s| s.furniture.as_ref())
        .expect("brotch furniture state");
    assert!(
        pos.distance(furn.seat_pos) < 2.0,
        "着席位置が家具マーカーの算出着席点と一致すること (pos={:?}, seat={:?})",
        pos,
        furn.seat_pos
    );
    let h_dist = Vec3::new(
        pos.x - chair_detail.position.x,
        pos.y - chair_detail.position.y,
        0.0,
    )
    .length();
    assert!(
        h_dist < 40.0 && (pos.z - chair_detail.position.z).abs() < 48.0,
        "着席位置が椅子の近傍に収まること (pos={:?}, chair={:?}, h_dist={:.2})",
        pos,
        chair_detail.position,
        h_dist
    );
    // 体の向きが家具マーカーの算出回転 (seat_rot * +Y) と一致すること。
    let actor = rig
        .scene
        .actors
        .iter()
        .find(|a| a.form_id == brotch.0)
        .unwrap();
    let facing = actor.world_transform.rotation * Vec3::Y;
    let expected = furn.seat_rot * Vec3::Y;
    assert!(
        facing.dot(expected) > 0.99,
        "着席時の体の向きが家具マーカーの heading と一致すること (facing={:?}, expected={:?})",
        facing,
        expected
    );

}

/// S-NPC-4 (退出): Brotch が着席した後、パッケージが離れる
/// ステージへ進むと退出クリップを経て家具を離れ、体の所有権が
/// 通常層へ戻ること。着席までの手順は着席テストと同一 (長時間
/// 駆動の RSS 増大 (S-CG01DAD-7) を避けるため別プロセスに分離)。
#[test]
fn cg03_brotch_leaves_chair_when_package_changes() {
    let Some(mut rig) = build_rig() else { return };
    let cg03 = rig.quest_by_edid("CG03");
    rig.game.vm.set_stage(CG00, 100);
    let cg01 = rig.quest_by_edid("CG01");
    rig.game.vm.set_stage(cg01, 100);
    let cg02 = rig.quest_by_edid("CG02");
    rig.game.vm.set_stage(cg02, 100);

    let brotch = rig.enable_actor(BROTCH_BASE);
    let chair_detail = *rig
        .game
        .ai
        .refr_details
        .get(&BROTCH_CHAIR)
        .expect("椅子の配置詳細");
    if let Some(actor) = rig
        .scene
        .actors
        .iter_mut()
        .find(|a| a.form_id == brotch.0)
    {
        actor.world_transform.translation =
            chair_detail.position + Vec3::new(120.0, 0.0, 0.0);
    }
    let _sit_stage = rig
        .probe_stage_for_package_with_frames(cg03, brotch, PACK_BROTCH_SIT, 15)
        .expect("SitAtDesk が選択されるステージ");
    let seated = rig.run_until(600, |r| {
        r.game
            .ai
            .actors
            .get(&brotch)
            .and_then(|s| s.furniture.as_ref())
            .map(|f| f.phase == FurniturePhase::Seated && f.chair == BROTCH_CHAIR)
            .unwrap_or(false)
    });
    assert!(seated, "前提: Brotch が椅子に着席完了すること");

    // パッケージが離れると退出し、所有権が戻ること。Brotch の
    // SitAtDesk はステージ走査では外れない (条件はステージ窓では
    // ない) ため、原典の離脱経路である AddScriptPackage (別パッ
    // ケージのスクリプト追加、選択では base より優先) で切り替える。
    let npc_packages: Vec<FormId> = rig
        .game
        .master_context
        .npc_map
        .get(&BROTCH_BASE)
        .expect("Brotch NPC レコード")
        .ai_packages
        .clone();
    let mut exited = false;
    for cand in npc_packages.iter().copied().filter(|p| *p != PACK_BROTCH_SIT) {
        rig.game
            .vm
            .script_package_requests
            .push((Some(brotch), format!("{:08X}", cand.0)));
        let done = rig.run_until(200, |r| {
            let s = r.game.ai.actors.get(&brotch);
            s.map(|s| s.current_package != Some(PACK_BROTCH_SIT) && s.furniture.is_none())
                .unwrap_or(false)
        });
        if done {
            exited = true;
            break;
        }
    }
    assert!(exited, "パッケージ離脱で Brotch が椅子から退出すること");
    let state = rig.game.ai.actors.get(&brotch).unwrap();
    assert!(
        !state.package_clip_applied,
        "退出後は体の所有権が通常層へ戻ること"
    );
}

/// S-NPC-12: CG02 Amata がプレイヤーへ近づいて会話を開始する。
///
/// 正典: CG02AmataGreetPlayerBeginning (0x000319C0) は Dialogue
/// パッケージで、対象は Player (PTDT 距離 150)、PLDT は現在位置
/// (種別 2)。パーティ開始直後の挨拶はこのパッケージが担う
/// (実測: probe_records、PACK 0x000319C0 の EDID は Amata のもの)。
#[test]
fn cg02_amata_approaches_and_greets_player() {
    let Some(mut rig) = build_rig() else { return };
    rig.game.vm.set_stage(CG00, 100);
    let cg01 = rig.quest_by_edid("CG01");
    rig.game.vm.set_stage(cg01, 100);

    let amata = rig.enable_actor(CG02_AMATA_BASE);
    let amata_pos0 = rig.actor_pos(amata).expect("amata pos");
    // ステージ探索の間はプレイヤーを全会話距離の外 (2000) へ置く:
    // 探索フレーム中に別の Dialogue パッケージで挨拶が発火すると、
    // 対象パッケージの開始と取り違えるため。探索後に接近位置へ
    // 置き直す (挨拶済み記録は探索中は付かない)。
    rig.set_player_feet(amata_pos0 + Vec3::new(2000.0, 0.0, 0.0));

    let cg02 = rig.quest_by_edid("CG02");
    let stage = rig.probe_stage_for_package(cg02, amata, PACK_AMATA_GREET);
    assert!(
        stage.is_some(),
        "CG02 のいずれかのステージで GreetPlayerBeginning が選択されること"
    );

    // プレイヤーを Amata の現在位置から 350 単位先へ置き直す
    // (会話距離 150 より遠く、接近が観測できる距離)。
    let amata_pos0 = rig.actor_pos(amata).expect("amata pos");
    rig.set_player_feet(amata_pos0 + Vec3::new(350.0, 0.0, 0.0));
    let player_pos = rig.player_feet();
    let dist0 = amata_pos0.distance(player_pos);
    assert!(dist0 > 200.0, "初期距離が会話距離より大きいこと ({})", dist0);

    // 接近フェーズ: 他の客も Dialogue パッケージでプレイヤーへ
    // 話しかける (食堂は全員が有効) ため、保留会話は毎フレーム
    // 引き取って話者を確認し、Amata のものだけを対象にする
    // (他人の会話は閉じたものとして扱う)。
    let mut dialog = None;
    for _ in 0..4000 {
        rig.frame();
        if let Some(d) = rig.game.take_pending_dialog() {
            if d.speaker == Some(CG02_AMATA_BASE) {
                dialog = Some(d);
                break;
            }
        }
    }
    let amata_pos = rig.actor_pos(amata).expect("amata pos");
    assert!(
        dialog.is_some(),
        "Amata が近づいて会話状態が構築されること (pos={:?}, player={:?}, dist={:.1})",
        amata_pos,
        player_pos,
        amata_pos.distance(player_pos)
    );
    let dist = amata_pos.distance(player_pos);
    let talk_dist = rig
        .game
        .master_context
        .pack_map
        .get(&PACK_AMATA_GREET)
        .and_then(|p| p.target.as_ref().map(|t| t.distance))
        .unwrap_or(0);
    assert!(
        dist <= talk_dist as f32 + 30.0,
        "会話開始時点で PTDT 距離内に入っていること (dist={:.1}, talk={})",
        dist,
        talk_dist
    );
    assert!(
        dist < dist0 - 50.0,
        "Amata が実際に接近したこと ({} -> {})",
        dist0,
        dist
    );
    assert_eq!(
        rig.game
            .ai
            .actors
            .get(&amata)
            .map(|s| s.dialogue_greeted),
        Some(Some(PACK_AMATA_GREET)),
        "挨拶済みとして記録されること"
    );
    let dialog = dialog.expect("pending dialog");
    assert_eq!(dialog.speaker, Some(CG02_AMATA_BASE), "話者は CG02 Amata");
    assert!(
        !dialog.current_speech.is_empty(),
        "挨拶テキストが構築されていること"
    );
}

/// S-NPC-1 / S-NPC-2: Look の消費による対面と、瞬きの駆動。
#[test]
fn cg01_dad_faces_player_and_blinks() {
    let Some(mut rig) = build_rig() else { return };
    rig.game.vm.set_stage(CG00, 100);
    let placed = rig.run_until(300, |r| {
        r.actor_pos(CG01_DAD_REF)
            .map(|p| p.distance(DAD_START_POS) < 1.0)
            .unwrap_or(false)
    });
    assert!(placed, "Dad が開始マーカーへ配置されること");
    let dad_pos = rig.actor_pos(CG01_DAD_REF).unwrap();

    // プレイヤーを Dad の東 150 単位に置き、スクリプト Look が書く
    // VM ローカルをそのまま書く (書式は fo3_script の実物と同一)。
    rig.set_player_feet(dad_pos + Vec3::new(150.0, 0.0, 0.0));
    rig.game
        .vm
        .locals
        .insert(format!("{:08X}.lookat", CG01_DAD_REF.0), PLAYER.0 as f32);

    let faced = rig.run_until(120, |r| {
        match r.scene.actors.iter().find(|a| a.form_id == CG01_DAD_REF.0) {
            Some(actor) => {
                let facing = actor.world_transform.rotation * Vec3::Y;
                let to_player =
                    (r.player_feet() - actor.world_transform.translation).normalize();
                facing.dot(to_player) > 0.98
            }
            None => false,
        }
    });
    assert!(faced, "Dad の体がプレイヤーを向くこと");
    let actor = rig
        .scene
        .actors
        .iter()
        .find(|a| a.form_id == CG01_DAD_REF.0)
        .unwrap();
    let facing = actor.world_transform.rotation * Vec3::Y;
    let to_player = (rig.player_feet() - actor.world_transform.translation).normalize();
    assert!(
        facing.dot(to_player) > 0.98,
        "体の向きがプレイヤー方向と一致すること (dot={:.3})",
        facing.dot(to_player)
    );
    assert_eq!(
        rig.game.ai.look_targets.get(&CG01_DAD_REF),
        Some(&PLAYER),
        "Look の消費で視線目標が登録されること"
    );

    // 瞬き: 30 秒分 (600 フレーム) の間に BlinkLeft が 0.9 を超え、
    // その後 0.1 未満へ戻る (瞬きが完了する) こと。
    let mut saw_peak = false;
    let mut saw_release = false;
    for _ in 0..600 {
        rig.frame();
        let w = rig
            .scene
            .actors
            .iter()
            .find(|a| a.form_id == CG01_DAD_REF.0)
            .map(|a| a.face_weights.modifiers[0])
            .unwrap_or(0.0);
        if w > 0.9 {
            saw_peak = true;
        }
        if saw_peak && w < 0.1 {
            saw_release = true;
            break;
        }
    }
    assert!(saw_peak, "瞬きの重みがピークへ達すること");
    assert!(saw_release, "瞬きが完了して重みが戻ること");
}
