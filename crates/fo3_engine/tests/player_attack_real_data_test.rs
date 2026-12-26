//! S-PLR-4/5/6 の実データ検証: プレイヤー攻撃アニメーション駆動。
//!
//! (a) センサス (GPU 不要): Vault 導線の 5 クラスについて、本番の
//! クリップ表 (`player_attack::clips`) が指す全ステムが出荷 Meshes
//! BSA に実在し、本番デコーダで攻撃=Hit / 抜刀=Attach / 納刀=Detach
//! のテキストキーが引けることを固定する。
//!
//! (b) 駆動 (lavapipe): 出荷 BB ガンを装備し、本番の
//! `refresh_player_equipment_model` → `tick_player_attack` の順で
//! フレームを進める。検証する原典挙動:
//! - 装備直後は納刀状態で武器メッシュが隠れている。
//! - R 短押しで抜刀し、Attach キー後に武器が見える。
//! - 攻撃でクラス別クリップ (2hr attack 系) が腕に適用され、
//!   ダメージはクリック時ではなく Hit キー時刻に初めて着弾する。
//! - 発射ごとに装填が 1 減り、R 長押しのリロード完了で装弾数まで
//!   戻り、予備弾薬がその分だけ減る。
//! - R 短押しで納刀し、Detach 後に武器が隠れる。
//!
//! 実データが無い環境ではスキップする (他テストと同じ方式)。

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_engine::frame::{FrameSeams, MovieOutput};
use fo3_engine::interact::{InteractableKind, InteractableObject};
use fo3_engine::player::PlayerInput;
use fo3_engine::player_attack::clips::{
    attack_suffixes, clip_path, load_clip, stem_of, AnimClass,
};
use fo3_engine::player_attack::PlayerAttackPhase;
use fo3_engine::sound::SoundOutput;
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;
use fo3_esm::{EsmMasterContext, FormId};
use fo3_render::{
    GpuTexture, ImageSpaceState, NifCache, OrbitCamera, PlacedPointLight, RenderContext,
    RenderScene,
};
use fo3_vfs::VfsManager;
use glam::Vec3;

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const MESHES_BSA: &str = "/home/hatch/workspace/openfallout3/game-data/Fallout - Meshes.bsa";
const TEXTURES_BSA: &str = "/home/hatch/workspace/openfallout3/game-data/Fallout - Textures.bsa";
const DT: f32 = 0.01;

fn find_data_dir() -> Option<std::path::PathBuf> {
    if let Ok(dir) = std::env::var("FO3_DATA_DIR") {
        let p = std::path::PathBuf::from(dir);
        if p.join("Fallout3.esm").exists() && p.join("Fallout - Meshes.bsa").exists() {
            return Some(p);
        }
    }
    let win = std::path::PathBuf::from(r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data");
    if win.join("Fallout3.esm").exists() && win.join("Fallout - Meshes.bsa").exists() {
        return Some(win);
    }
    if Path::new(ESM_PATH).exists() && Path::new(MESHES_BSA).exists() {
        return Some(std::path::PathBuf::from(ESM_DIR));
    }
    None
}

fn find_meshes_bsa() -> Option<std::path::PathBuf> {
    if let Some(dir) = find_data_dir() {
        let p = dir.join("Fallout - Meshes.bsa");
        if p.exists() {
            return Some(p);
        }
    }
    let p = std::path::PathBuf::from(MESHES_BSA);
    p.exists().then_some(p)
}

fn find_textures_bsa() -> Option<std::path::PathBuf> {
    if let Some(dir) = find_data_dir() {
        let p = dir.join("Fallout - Textures.bsa");
        if p.exists() {
            return Some(p);
        }
    }
    let p = std::path::PathBuf::from(TEXTURES_BSA);
    p.exists().then_some(p)
}

fn build_vfs() -> Option<VfsManager> {
    let meshes = find_meshes_bsa()?;
    let mut vfs = VfsManager::new();
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&meshes).ok()?);
    if let Some(tex) = find_textures_bsa() {
        if let Ok(bsa) = fo3_bsa::BsaArchive::open(&tex) {
            vfs.add_bsa(bsa);
        }
    }
    Some(vfs)
}

/// (a) 全クラスのクリップ表とテキストキーのセンサス。
#[test]
fn attack_clip_census_real_data() {
    let Some(mut vfs) = build_vfs() else {
        eprintln!("実データが無いためスキップ");
        return;
    };
    for class in [
        AnimClass::HandToHand,
        AnimClass::OneHandMelee,
        AnimClass::TwoHandMelee,
        AnimClass::OneHandPistol,
        AnimClass::TwoHandRifle,
    ] {
        for suffix in attack_suffixes(class) {
            let stem = stem_of(class, suffix);
            for fp in [true, false] {
                let loaded = load_clip(&mut vfs, &clip_path(fp, &stem))
                    .unwrap_or_else(|| panic!("攻撃クリップが読めること: {}", stem));
                assert!(
                    loaded.hit_time.is_some(),
                    "攻撃クリップ {} に Hit キーがあること",
                    stem
                );
            }
        }
        let equip = load_clip(&mut vfs, &clip_path(true, &stem_of(class, "equip")))
            .expect("抜刀クリップ");
        assert!(equip.attach_time.is_some(), "抜刀に Attach キーがあること");
        let unequip = load_clip(&mut vfs, &clip_path(true, &stem_of(class, "unequip")))
            .expect("納刀クリップ");
        assert!(
            unequip.detach_time.is_some(),
            "納刀に Detach キーがあること"
        );
        if class.is_gun() {
            assert!(
                load_clip(&mut vfs, &clip_path(true, &stem_of(class, "reloada"))).is_some(),
                "リロードクリップが読めること"
            );
        }
        if let Some((idle, hit)) = class.block_stems() {
            assert!(load_clip(&mut vfs, &clip_path(true, idle)).is_some());
            assert!(load_clip(&mut vfs, &clip_path(true, hit)).is_some());
        }
    }
}

// ---------------------------------------------------------------------------
// (b) 駆動テスト
// ---------------------------------------------------------------------------

fn block_on<F: std::future::Future>(fut: F) -> F::Output {
    use std::sync::Arc as StdArc;
    use std::task::{Context, Poll, Wake};
    struct NopWaker;
    impl Wake for NopWaker {
        fn wake(self: StdArc<Self>) {}
        fn wake_by_ref(self: &StdArc<Self>) {}
    }
    let waker = std::task::Waker::from(StdArc::new(NopWaker));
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
            label: Some("player-attack-test"),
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
    fn tick(&mut self, input: &PlayerInput) {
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
        fo3_engine::player_attack::tick_player_attack(&mut self.game, &mut seams, input, DT);
    }

    fn refresh_equipment(&mut self) {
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
        self.game.refresh_player_equipment_model(&mut seams);
    }


    fn tick_n(&mut self, input: &PlayerInput, n: usize) {
        for _ in 0..n {
            self.tick(input);
        }
    }
}

/// 武器メッシュ (Weapon ボーン剛体) の可視状態を両アクターで集める。
fn weapon_mesh_visibility(rig: &Rig) -> Vec<bool> {
    let mut out = Vec::new();
    for actor in &rig.scene.actors {
        for entry in &actor.anim_rigid_meshes {
            if entry.bone_name == "Weapon" {
                if let Some(mesh) = rig.scene.meshes.get(entry.mesh_index) {
                    out.push(mesh.is_visible);
                }
            }
        }
    }
    out
}

fn arms_clip_name(rig: &Rig) -> Option<String> {
    let idx = rig.game.player.player_actor.as_ref()?.first_person_arms_actor_idx?;
    rig.scene
        .actors
        .get(idx)?
        .anim_player
        .as_ref()
        .map(|p| p.clip.name.clone())
}

#[test]
fn bb_gun_attack_timing_and_reload_real_data() {
    let Some(data_dir) = find_data_dir() else {
        eprintln!("実データが無いためスキップ");
        return;
    };
    let Some((device, queue)) = headless_device() else {
        eprintln!("ヘッドレス GPU が無いためスキップ");
        return;
    };
    let context = Arc::new(RenderContext::new(
        &device,
        wgpu::TextureFormat::Rgba8UnormSrgb,
    ));
    let order = fo3_esm::LoadOrder::discover(&data_dir).expect("load order");
    let master = Arc::new(EsmMasterContext::load_from_load_order(&order).expect("load master"));

    // BB ガンとラッドローチを実レコードから引く。
    let bb_id = master
        .weapon_map
        .values()
        .find(|w| w.editor_id.as_deref() == Some("WeapBBGun"))
        .map(|w| w.form_id)
        .expect("WeapBBGun");
    let bb_rec = master.weapon_map.get(&bb_id).unwrap().clone();
    let clip_size = bb_rec.clip_size as u32;
    let ammo_id = bb_rec.ammo_id.expect("BB 弾");
    let roach_base = master
        .creature_map
        .values()
        .find(|c| c.edid.contains("Radroach"))
        .map(|c| c.form_id)
        .expect("Radroach base");
    let caucasian = master
        .race_map
        .values()
        .find(|r| r.edid == "Caucasian")
        .map(|r| r.form_id)
        .expect("Caucasian race");

    let mut game = {
        let mut vm = fo3_script::ScriptVm::new();
        vm.initialize_from_master(&master);
        let mut dispatcher = fo3_script::EventDispatcher::new();
        dispatcher.register_all_scripts(&master.script_map);
        let combat = fo3_engine::combat::CombatResolver::from_master(&master);
        let radio_manager = fo3_engine::radio::RadioManager::new(&master);
        let mut vfs0 = build_vfs().expect("vfs");
        let anim = fo3_engine::anim::AnimState::new(
            &GameTarget::Cell("Vault101d".into()),
            &mut vfs0,
        );
        let player = fo3_engine::player::PlayerController::new(
            1.0,
            Vec3::ZERO,
            fo3_physics::RapierPhysicsWorld::new(),
        );
        GameState {
            vm,
            dispatcher,
            master_context: master.clone(),
            vfs: build_vfs().expect("vfs"),
            data_dir: data_dir.to_string_lossy().into_owned(),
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
    };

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
    let mut nif_cache = NifCache::new();
    let mut texture_cache: HashMap<String, GpuTexture> = HashMap::new();
    let mut player_actor = fo3_engine::player_build::build_player_actor(
        &device,
        &queue,
        &context,
        &mut game.vfs,
        &mut nif_cache,
        &mut texture_cache,
        &mut scene,
        Vec3::ZERO,
        std::f32::consts::FRAC_PI_2,
    )
    .expect("プレイヤーアクター構築");
    player_actor.base_race = Some(caucasian);
    game.player.player_actor = Some(player_actor);

    // 標的: 照準方向 (+Y) 50 先にラッドローチを置く。
    let roach_ref: u32 = 0x00FF_0001;
    game.interactables.push(InteractableObject {
        cell_id: None,
        form_id: roach_ref,
        base_id: roach_base.0,
        edid: "CreatureRadroach".to_string(),
        name: "Radroach".to_string(),
        position: Vec3::new(0.0, 50.0, 60.0),
        height: 60.0,
        radius: 25.0,
        kind: InteractableKind::Actor {
            form_id: roach_ref,
            base_form_id: roach_base.0,
            is_dead: false,
        },
    });

    let mut camera = OrbitCamera::new(16.0 / 9.0);
    camera.override_eye = Some(Vec3::new(0.0, 0.0, 60.0));
    camera.target = Vec3::new(0.0, 0.0, 60.0);
    camera.yaw = std::f32::consts::FRAC_PI_2;
    camera.pitch = 0.0;

    let mut rig = Rig {
        device,
        queue,
        context,
        nif_cache,
        texture_cache,
        scene,
        game,
        camera,
        sound: NullSound,
        movie: NullMovie,
        placed_lights: Vec::new(),
        image_space: ImageSpaceState::new(),
        materialization: Default::default(),
        hud_notifications: Default::default(),
        vats: fo3_engine::vats::VatsState::new(),
        unbind: Box::new(|_scene: &mut dyn fo3_engine::renderer_backend::RendererBackend| {}),
    };

    // 所持と装備 (SSOT 同期ヘルパ経由で両ストアへ書く)。
    rig.game.add_player_item(bb_id, 1);
    rig.game.add_player_item(ammo_id, 150);
    assert!(rig
        .game
        .combat
        .equip_player_weapon(&rig.game.inventory, &rig.game.master_context, bb_id));

    // 本番順序: 装備モデル再構築 → 攻撃駆動。
    rig.refresh_equipment();
    let idle = PlayerInput::default();
    rig.tick(&idle);
    assert!(
        !rig.game.player.attack.is_drawn(),
        "装備直後は納刀状態であること"
    );
    let vis = weapon_mesh_visibility(&rig);
    assert!(!vis.is_empty(), "武器メッシュが両視点に存在すること");
    assert!(
        vis.iter().all(|v| !*v),
        "納刀中は武器メッシュが隠れていること: {:?}",
        vis
    );
    assert_eq!(
        rig.game.player.attack.loaded_ammo(),
        clip_size,
        "装備時に装弾数まで装填されること"
    );
    // 原典 FUN_006ffc60: 装填では総在庫を先引きしない。
    assert_eq!(rig.game.inventory.get_count(ammo_id), 150);
    assert_eq!(rig.game.vm.get_item_count(ammo_id), 150);

    // R 短押しで抜刀する。
    let ready = PlayerInput {
        ready_weapon_down: true,
        ..Default::default()
    };
    rig.tick(&ready);
    rig.tick(&idle);
    // 納刀→抜刀の完了まで進める。
    for _ in 0..300 {
        rig.tick(&idle);
        if rig.game.player.attack.is_drawn() {
            break;
        }
    }
    assert!(rig.game.player.attack.is_drawn(), "R 短押しで抜刀すること");
    let vis = weapon_mesh_visibility(&rig);
    assert!(
        vis.iter().all(|v| *v),
        "抜刀後は武器メッシュが見えること: {:?}",
        vis
    );

    // 攻撃: クリップが適用され、Hit 時刻まではダメージが入らない。
    let firing = PlayerInput {
        attack_down: true,
        ..Default::default()
    };
    let mut shots = 0u32;
    let mut hit_confirmed = false;
    for _shot in 0..12 {
        // 攻撃位相へ入るまで進める。
        let mut entered = false;
        for _ in 0..50 {
            rig.tick(&firing);
            if matches!(rig.game.player.attack.phase, PlayerAttackPhase::Attacking { .. }) {
                entered = true;
                break;
            }
            if rig.game.player.attack.loaded_ammo() == 0 {
                break;
            }
        }
        if !entered {
            break;
        }
        shots += 1;
        if shots == 1 {
            let name = arms_clip_name(&rig).expect("腕に攻撃クリップが適用されること");
            let expected = load_clip(
                &mut rig.game.vfs,
                &clip_path(true, &stem_of(AnimClass::TwoHandRifle, "attack3")),
            )
            .expect("2hrattack3");
            assert_eq!(name, expected.clip.name, "2HR の攻撃クリップであること");
        }
        // Hit 時刻の直前まで体力が蓄積されないことを確認しつつ進める。
        let health_before = rig.game.combat.actor_state_mut(roach_ref).health;
        let mut crossed = false;
        for _ in 0..200 {
            rig.tick(&firing);
            match &rig.game.player.attack.phase {
                PlayerAttackPhase::Attacking {
                    elapsed,
                    hit_at,
                    hit_done,
                    ..
                } => {
                    if !hit_done {
                        assert_eq!(
                            rig.game.combat.actor_state_mut(roach_ref).health,
                            health_before,
                            "Hit 時刻前はダメージが入らないこと"
                        );
                    } else {
                        crossed = true;
                        let _ = (elapsed, hit_at);
                        break;
                    }
                }
                _ => {
                    crossed = true;
                    break;
                }
            }
        }
        assert!(crossed, "攻撃位相が Hit を通過すること");
        if rig.game.combat.actor_state_mut(roach_ref).health.is_some() {
            hit_confirmed = true;
        }
        // 位相の完了まで進める (トリガを離して連射を止める)。
        for _ in 0..200 {
            rig.tick(&idle);
            if matches!(rig.game.player.attack.phase, PlayerAttackPhase::Idle) {
                break;
            }
        }
        if hit_confirmed {
            break;
        }
    }
    assert!(shots >= 1, "少なくとも 1 回発射すること");
    assert!(
        hit_confirmed,
        "Hit 時刻にダメージが蓄積されること ({} 発試行)",
        shots
    );
    assert_eq!(
        rig.game.player.attack.loaded_ammo(),
        clip_size - shots,
        "発射ごとに装填が 1 減ること"
    );
    rig.tick(&idle);

    // R 短押し (抜刀中) でリロード: 完了時に装弾数まで戻り、総在庫は発射分のみ減ったまま両ストア一致。
    let total_after_fire = rig.game.inventory.get_count(ammo_id);
    assert_eq!(total_after_fire, 150 - shots);
    assert_eq!(rig.game.vm.get_item_count(ammo_id), total_after_fire);
    rig.tick(&ready);
    rig.tick(&idle);
    assert!(
        matches!(
            rig.game.player.attack.phase,
            PlayerAttackPhase::Reloading { .. }
        ) || rig.game.player.attack.loaded_ammo() == clip_size,
        "抜刀中の R 短押しでリロードが始まること"
    );
    if matches!(rig.game.player.attack.phase, PlayerAttackPhase::Reloading { .. }) {
        let name = arms_clip_name(&rig).expect("腕にリロードクリップが適用されること");
        let expected = load_clip(
            &mut rig.game.vfs,
            &clip_path(true, &stem_of(AnimClass::TwoHandRifle, "reloada")),
        )
        .expect("2hrreloada");
        assert_eq!(name, expected.clip.name, "2HR のリロードクリップであること");
    }
    rig.tick(&idle);
    for _ in 0..400 {
        rig.tick(&idle);
        if rig.game.player.attack.loaded_ammo() == clip_size {
            break;
        }
    }
    assert_eq!(
        rig.game.player.attack.loaded_ammo(),
        clip_size,
        "リロード完了で装弾数まで戻ること"
    );
    assert_eq!(
        rig.game.inventory.get_count(ammo_id),
        total_after_fire,
        "リロード自体は総在庫を減らさないこと (原典 FUN_006ffc60)"
    );
    assert_eq!(rig.game.vm.get_item_count(ammo_id), total_after_fire);

    // R 長押しで納刀し、武器が隠れる。
    rig.tick_n(&ready, 30);
    rig.tick(&idle);
    for _ in 0..300 {
        rig.tick(&idle);
        if !rig.game.player.attack.is_drawn()
            && matches!(rig.game.player.attack.phase, PlayerAttackPhase::Idle)
        {
            break;
        }
    }
    assert!(!rig.game.player.attack.is_drawn(), "R 長押しで納刀すること");
    let vis = weapon_mesh_visibility(&rig);
    assert!(
        vis.iter().all(|v| !*v),
        "納刀後は武器メッシュが隠れること: {:?}",
        vis
    );
}
