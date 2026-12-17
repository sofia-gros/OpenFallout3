//! Step 19 回帰テスト: 実行時 Enable の実体化 (S19-9)。
//!
//! オーナー実機セッション (2026-12-16) で CG01 が進むようになった
//! 後も、ステージ 5 で Enable される CG01DadREF (0x0002EA4D、
//! レコードフラグ 0xC00 = 初期無効) には体と AI が無かった:
//! Enable の全実行経路は `ScriptVm::enabled_objects` へ記録する
//! だけで読み手がゼロであり、本番ローダは初期無効の配置の構築
//! データ (位置・回転・モデル) を保持せず破棄していた。
//!
//! 本テストは本番経路そのもので固定する:
//! 1. 本番ローダ (`load_scene`) で Vault101d を構築し、Dad が
//!    シーン／AI／インタラクト対象のどこにも居ないこと、代わりに
//!    保持データ (`disabled_builds`) に居ることを確認する。
//! 2. CG00 ステージ 100 → CG01 ステージ 5 の実連鎖 (ステージ 5
//!    Result Script が Dad を Enable する) を駆動し、本番の
//!    フレーム節 (テレポート消化 → 音声更新 → update_scripts →
//!    実体化同期) を回すと、Dad のアクターが保持データの配置に
//!    ちょうど 1 体だけ現れ、AI 登録とインタラクト対象が揃い、
//!    会話 (INFO 選択) まで成立すること。
//! 3. 有効な配置の Disable → Enable 往復で、アクターが二重化
//!    せず正確に 1 体へ戻ること (退避した登録の復元)。
//!
//! 実データ／GPU (ソフトウェア Vulkan で可) の無い環境では
//! スキップする。

use std::collections::HashMap;
use std::io::Cursor;
use std::path::Path;
use std::sync::{Arc, Mutex};

use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_gamebryo_core::NiTransform;
use fo3_nif::NifFile;
use fo3_render::{GpuTexture, NifCache, RenderContext, RenderScene, SkeletonPose};
use fo3_vfs::VfsManager;
use glam::Vec3;

use fo3_engine::action::process_teleport_requests;
use fo3_engine::interact::InteractableKind;
use fo3_engine::loader::load_scene;
use fo3_engine::materialize::MaterializationState;
use fo3_engine::player::{camera_node_pose, PlayerActor};
use fo3_engine::renderer_backend::RendererBackend;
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
/// CG01DadSpeech (DIAL 0x0001F3D8) の INFO 群 (実データ実測、
/// step19_cg01_entry_test と同じ集合)。
const CG01_DAD_SPEECH_INFOS: &[u32] = &[
    0x0001F3E8, 0x0001F3E9, 0x0001F3E6, 0x0001F3E7, 0x0001F3E1, 0x0001F3E2, 0x0001F3E3,
    0x0001F3E4, 0x0001F3E5, 0x0001F3E0, 0x0001F3DF, 0x0001F3DE, 0x0001F3DD, 0x0001F3DC,
    0x0002016A, 0x00020169, 0x00020168, 0x00020167, 0x0001F3DB, 0x0001F3DA,
];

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

/// ソフトウェア Vulkan (lavapipe) を含むヘッドレスデバイス。
/// player_age_rebuild_tests の実証済みパターン。
fn headless_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::default();
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::LowPower,
        force_fallback_adapter: true,
        compatible_surface: None,
    }))?;
    // シーン構築は BC 圧縮テクスチャを使うため、アダプタが提供
    // する全フィーチャ (TEXTURE_COMPRESSION_BC を含む) を要求する。
    let features = adapter.features();
    block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("s19-9-test"),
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

/// 一定回数の is_empty 照会の後に終了する疑似ボイス Sink
/// (step19_cg01_entry_test と同じ形)。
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
    context: RenderContext,
    nif_cache: NifCache,
    texture_cache: HashMap<String, GpuTexture>,
    game: GameState,
    scene: RenderScene,
    materialization: MaterializationState,
}

/// 本番の初期ロードと同じ編成で Vault101d の世界を構築する
/// (ローダー → GameState への振り分け → スクリプト登録 →
/// AI 登録、fo3_game app/init と同じ順序)。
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

    // GPU 不要のプレイヤーアクター (カメラバインドは実スケルトン
    // 実測、step19_cg01_entry_test と同じ手法)。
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
    })
}

impl Rig {
    /// 本番フレームの実体化同期を 1 回分駆動する。
    fn sync(&mut self) {
        self.game.sync_refr_materialization(
            &mut self.scene,
            &self.device,
            &self.queue,
            &self.context,
            &mut self.nif_cache,
            &mut self.materialization,
        );
    }
}

/// ESM のセル走査から独立に Dad の配置レコードを引く
/// (保持データとの突き合わせ用)。
fn refr_record_position(target: FormId) -> Vec3 {
    let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
    let cells = reader
        .find_cell_and_neighbors("Vault101d", 0)
        .expect("cell scan")
        .expect("Vault101d exists");
    for (_, refrs, _) in &cells {
        for refr in refrs {
            if refr.form_id == target {
                return Vec3::from_array(refr.position);
            }
        }
    }
    panic!("対象 REFR が Vault101d 走査に存在すること");
}

#[test]
fn cg01_dad_materializes_on_stage5_enable() {
    let Some(mut rig) = build_rig() else { return };
    let dad = CG01_DAD_REF;

    // 前提: 本番ローダは Dad を構築していない (初期無効)。
    // 代わりに保持データへ居て、ベースは NPC である。
    assert!(
        !rig.scene.actors.iter().any(|a| a.form_id == dad.0),
        "前提: ローダーは初期無効の Dad をシーンへ構築しない"
    );
    let build = rig
        .materialization
        .builds
        .get(&dad.0)
        .expect("前提: Dad の構築データが保持されていること");
    assert!(
        rig.game.master_context.npc_map.contains_key(&build.refr.base_object),
        "前提: Dad のベースは NPC_ であること"
    );
    assert!(
        rig.game.vm.disabled_objects.contains(&dad),
        "前提: 登録時に初期無効が種付けされていること"
    );
    assert!(!rig.game.ai.actors.contains_key(&dad));
    assert!(!rig.game.interactables.iter().any(|o| o.form_id == dad.0));

    // 無効のまま同期しても何も起きない。
    rig.sync();
    assert!(!rig.scene.actors.iter().any(|a| a.form_id == dad.0));

    // 実連鎖: CG00 100 → CG01 5。ステージ 5 の Result Script が
    // Dad を Enable し、doTalk を立てる。
    rig.game.vm.set_stage(CG00, 100);
    assert_eq!(rig.game.vm.get_stage(CG01), 5);
    assert!(
        !rig.game.vm.disabled_objects.contains(&dad),
        "ステージ 5 の Enable で Dad が無効集合から外れること"
    );

    // 本番フレーム節を本番順序で回す (テレポート消化 → 音声 →
    // スクリプト → 実体化同期)。
    // 期待位置は Dad の配置レコード位置ではなく開始マーカー位置。
    // CG01 ステージ 0 の Result Script が `CG01DadREF.moveto
    // CG01DadStartMarker` を実行しており、原典では MoveTo は
    // 実体化の有無によらず参照の位置データを書き換えるため、
    // ステージ 5 の Enable で現れる Dad はマーカー位置に居る
    // (CG01-DAD-ANIM-REPORT 参照。旧期待値は MoveTo が無言で
    // 捨てられていた頃の配置レコード位置だった)。
    let expected_pos = refr_record_position(FormId(0x0002EA4E));
    let mut output = VoiceOutput;
    let dt = 1.0 / 30.0;
    let mut materialized = false;
    let mut saw_info = false;
    for _frame in 0..900 {
        let mut player_teleports = Vec::new();
        process_teleport_requests(&mut rig.game, &mut rig.scene, &mut player_teleports);
        for tp in &player_teleports {
            rig.game.apply_player_teleport(tp);
        }
        rig.game.sound_engine.update(
            dt,
            &mut rig.game.vm,
            &rig.game.master_context,
            &mut rig.game.vfs,
            &mut output,
        );
        rig.game.update_scripts(dt);
        rig.sync();

        if !materialized {
            let dads: Vec<_> = rig
                .scene
                .actors
                .iter()
                .filter(|a| a.form_id == dad.0)
                .collect();
            assert_eq!(dads.len(), 1, "Enable 後に Dad のアクターがちょうど 1 体現れること");
            let pos = dads[0].world_transform.translation;
            assert!(
                (pos - expected_pos).length() < 0.5,
                "Dad のアクターが開始マーカーの位置に居ること: {pos:?} vs {expected_pos:?}"
            );
            assert!(
                rig.game.ai.actors.contains_key(&dad),
                "Dad が AI へ登録されること"
            );
            let entries: Vec<_> = rig
                .game
                .interactables
                .iter()
                .filter(|o| o.form_id == dad.0)
                .collect();
            assert_eq!(entries.len(), 1, "Dad のインタラクト対象が 1 件だけあること");
            assert!(
                matches!(entries[0].kind, InteractableKind::Actor { .. }),
                "Dad のインタラクト対象がアクター種別であること"
            );
            materialized = true;
        }
        for (sub, _) in rig.game.sound_engine.active_subtitles.values() {
            if CG01_DAD_SPEECH_INFOS.contains(&sub.form_id.0) {
                saw_info = true;
            }
        }
        if materialized && saw_info {
            break;
        }
    }
    assert!(materialized, "Dad が実体化すること");
    assert!(saw_info, "実体化した Dad の INFO が選択されること");
    assert_eq!(
        rig.game.vm.get_attached_script_variable(dad, "talking"),
        Some(1.0),
        "Dad の GameMode が SayTo を発行し talking が立つこと"
    );

    // 同期を重ねても二重化しない。
    rig.sync();
    assert_eq!(
        rig.scene.actors.iter().filter(|a| a.form_id == dad.0).count(),
        1,
        "実体化同期を重ねても Dad は 1 体のままであること"
    );
    let _ = &rig.texture_cache;
}

#[test]
fn disable_enable_round_trip_restores_exactly_one_actor() {
    let Some(mut rig) = build_rig() else { return };

    // 対象: ローダーが構築した有効な NPC アクターから 1 体を
    // データ駆動で選ぶ。シーンのアクター一覧にはアニメーション
    // 対象のドア・端末等も混在するため、NPC ベースを持ち AI と
    // アクター種別インタラクト対象へ登録済みのものに限る
    // (= 初期有効な NPC の本番の姿)。
    let target = rig
        .scene
        .actors
        .iter()
        .find(|a| {
            a.cell_id.is_some()
                && rig
                    .game
                    .master_context
                    .npc_map
                    .contains_key(&FormId(a.base_id))
                && rig.game.ai.actors.contains_key(&FormId(a.form_id))
                && rig
                    .game
                    .interactables
                    .iter()
                    .any(|o| o.form_id == a.form_id
                        && matches!(o.kind, InteractableKind::Actor { .. }))
        })
        .map(|a| (a.form_id, a.base_id))
        .expect("Vault101d に有効な NPC アクターが居ること");
    let fid = FormId(target.0);
    let total_actors = rig.scene.actors.len();
    let mesh_indices: Vec<usize> = {
        let actor = rig
            .scene
            .actors
            .iter()
            .find(|a| a.form_id == target.0)
            .unwrap();
        actor
            .anim_skin_meshes
            .iter()
            .map(|m| m.mesh_index)
            .chain(actor.anim_rigid_meshes.iter().map(|m| m.mesh_index))
            .collect()
    };
    assert!(!mesh_indices.is_empty(), "対象アクターがメッシュを持つこと");
    assert!(rig.game.ai.actors.contains_key(&fid));
    assert_eq!(
        rig.game.interactables.iter().filter(|o| o.form_id == target.0).count(),
        1
    );

    // 変化の無い同期は有効な配置へ何もしない (冪等)。
    rig.sync();
    assert_eq!(rig.scene.actors.len(), total_actors);
    assert!(mesh_indices
        .iter()
        .all(|&i| rig.scene.meshes[i].is_visible));

    for round in 0..2 {
        // Disable (実行経路が維持する無効集合への投入で代表する。
        // 消費者の入力契約は集合そのもの)。
        rig.game.vm.disabled_objects.insert(fid);
        rig.sync();
        assert_eq!(
            rig.scene.actors.iter().filter(|a| a.form_id == target.0).count(),
            1,
            "往復 {round}: Disable でもアクターは 1 体のまま (破棄しない)"
        );
        assert!(
            mesh_indices.iter().all(|&i| !rig.scene.meshes[i].is_visible),
            "往復 {round}: Disable で全メッシュがカリングされること"
        );
        assert!(!rig.game.ai.actors.contains_key(&fid), "往復 {round}: AI 登録が外れること");
        assert_eq!(
            rig.game.interactables.iter().filter(|o| o.form_id == target.0).count(),
            0,
            "往復 {round}: インタラクト対象が外れること"
        );
        assert!(rig.materialization.dematerialized.contains_key(&target.0));

        // 同期を重ねても状態は変わらない。
        rig.sync();
        assert!(mesh_indices.iter().all(|&i| !rig.scene.meshes[i].is_visible));

        // Enable → 正確に元の 1 体へ戻る。
        rig.game.vm.disabled_objects.remove(&fid);
        rig.sync();
        assert_eq!(rig.scene.actors.len(), total_actors, "往復 {round}: アクター総数が不変");
        assert_eq!(
            rig.scene.actors.iter().filter(|a| a.form_id == target.0).count(),
            1,
            "往復 {round}: Enable でアクターが二重化しないこと"
        );
        assert!(
            mesh_indices.iter().all(|&i| rig.scene.meshes[i].is_visible),
            "往復 {round}: Enable で全メッシュが戻ること"
        );
        assert!(rig.game.ai.actors.contains_key(&fid), "往復 {round}: AI 登録が戻ること");
        assert_eq!(
            rig.game.interactables.iter().filter(|o| o.form_id == target.0).count(),
            1,
            "往復 {round}: インタラクト対象が 1 件だけ戻ること"
        );
        assert!(!rig.materialization.dematerialized.contains_key(&target.0));
    }
    let _ = &rig.texture_cache;
}
