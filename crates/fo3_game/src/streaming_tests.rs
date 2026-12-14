//! Phase 5 検証: 実データ (Fallout 3 GOTY の Fallout3.esm) を使った
//! ワールドストリーミング所有権の統合テスト。
//!
//! 中核の実物手順 (`GameState::merge_streamed_grid` /
//! `GameState::unload_streamed_cells`) を呼び、ロード→アンロードの
//! 繰り返しで全カウントが基準値へ戻ること (リークなし) と、残存セルの
//! バインディングが常に有効なメッシュインデックスを指すこと
//! (ダングリング参照なし) を検証する。
//!
//! ヘッドレス実行のため実機描画・実ゲーム内挙動の証明ではない。
//! ゲームデータまたは GPU アダプタが無い環境ではスキップする
//! (fo3_esm の real_esm_test と同じ自己スキップ方式)。
//!
//! S8-8 で実物呼び出し化した経緯: 本ファイルは以前 `GameSession::update`
//! のマージ／アンロード手順を `StreamingWorld` として複製していたが、
//! 更新ループの `GameState::update` への集約に伴い手順本体が中核の
//! メソッドになったため、複製を廃して実物を呼ぶ形に置き換えた。
//! 複製時代の簡略化 (AI 登録・スクリプト接続・共有セルの物理
//! ロールバック・アニメーター再マップ・image_space / current_cell
//! 更新の欠落) もこれで解消している。

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use fo3_esm::EsmMasterContext;
use fo3_physics::RapierPhysicsWorld;
use fo3_render::{GpuTexture, ImageSpaceState, NifCache, PlacedPointLight, RenderContext, RenderScene};
use fo3_vfs::VfsManager;

use fo3_engine::init::{initialize_master_context, initialize_vfs};
use fo3_engine::loader::load_scene;
use fo3_engine::streamer::WorldStreamer;
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;

const DATA_DIR: &str = "A:\\SteamLibrary\\steamapps\\common\\Fallout 3 goty\\Data";

struct Rig {
    device: wgpu::Device,
    queue: wgpu::Queue,
    context: RenderContext,
    vfs: VfsManager,
    master_context: Arc<EsmMasterContext>,
    nif_cache: NifCache,
    texture_cache: HashMap<String, GpuTexture>,
}

fn build_rig() -> Option<Rig> {
    if !Path::new(DATA_DIR).join("Fallout3.esm").exists() {
        eprintln!("streaming test skipped: game data not found at {}", DATA_DIR);
        return None;
    }
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(
        &wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
        },
    ))?;
    let (device, queue) = pollster::block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("StreamingTestDevice"),
            required_features: wgpu::Features::TEXTURE_COMPRESSION_BC,
            required_limits: wgpu::Limits::default(),
            memory_hints: Default::default(),
        },
        None,
    ))
    .ok()?;
    let context = RenderContext::new(&device, wgpu::TextureFormat::Bgra8UnormSrgb);
    Some(Rig {
        device,
        queue,
        context,
        vfs: initialize_vfs(DATA_DIR),
        master_context: Arc::new(initialize_master_context(DATA_DIR)),
        nif_cache: NifCache::new(),
        texture_cache: HashMap::new(),
    })
}

fn empty_scene() -> RenderScene {
    RenderScene {
        meshes: Vec::new(),
        collision_meshes: Vec::new(),
        bounds_center: glam::Vec3::ZERO,
        bounds_radius: 0.0,
        anim_skin_meshes: Vec::new(),
        anim_rigid_meshes: Vec::new(),
        actors: Vec::new(),
        refr_mesh_ranges: Vec::new(),
        particle_systems: Vec::new(),
        nif_lights: Vec::new(),
        decals: Vec::new(),
        nif_ambient: Vec::new(),
    }
}

/// テスト用に最小構成の `GameState` を構築する (初期化本体
/// `GameSession::new_with_preloaded` と同じ編成)。
fn build_game_state(rig: &Rig) -> GameState {
    let mut vfs = initialize_vfs(DATA_DIR);
    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(&rig.master_context);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&rig.master_context.script_map);
    let anim_target = GameTarget::World("Wasteland".to_string(), None);
    let anim = fo3_engine::anim::AnimState::new(&anim_target, &mut vfs);
    GameState {
        vm,
        dispatcher,
        master_context: rig.master_context.clone(),
        vfs,
        data_dir: DATA_DIR.to_string(),
        nav_graph: fo3_navigation::NavGraph::new(),
        markers: HashMap::new(),
        markers_by_cell: HashMap::new(),
        refrs_by_cell: HashMap::new(),
        screen_fade_color: [0.0, 0.0, 0.0, 1.0],
        screen_fade_alpha: 0.0,
        frame_count: 0,
        ai: fo3_engine::ai::AiManager::new(),
        combat: fo3_engine::combat::CombatResolver::from_master(&rig.master_context),
        inventory: fo3_engine::inventory::PlayerInventory::new(),
        interactables: Vec::new(),
        focused_interactable: None,
        refr_bindings: HashMap::new(),
        animators: HashMap::new(),
        player: fo3_engine::player::PlayerController::new(
            1.0,
            glam::Vec3::ZERO,
            RapierPhysicsWorld::new(),
        ),
        anim,
        streamer: Some(WorldStreamer::new("Wasteland".to_string(), 1)),
        stream_loader: None,
        sound_engine: fo3_engine::sound::SoundEngine::new(),
        music_manager: fo3_engine::music::MusicManager::new(),
        radio_manager: fo3_engine::radio::RadioManager::new(&rig.master_context),
        chargen_menu: fo3_engine::chargen_menu::ChargenMenu::new(),
        current_cell: None,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Counts {
    meshes: usize,
    collision_meshes: usize,
    actors: usize,
    anim_skin: usize,
    anim_rigid: usize,
    refr_ranges: usize,
    bodies: usize,
    colliders: usize,
    interactables: usize,
    lights: usize,
    bindings: usize,
    markers: usize,
}

/// 実物手順を呼ぶためのテストワールド: 中核 (`GameState`) と提示側が
/// 所有するシーン・配置光源・イメージスペース状態の組。
struct TestWorld {
    game: GameState,
    scene: RenderScene,
    lights: Vec<PlacedPointLight>,
    image_space: ImageSpaceState,
}

impl TestWorld {
    fn new(rig: &Rig) -> Self {
        Self {
            game: build_game_state(rig),
            scene: empty_scene(),
            lights: Vec::new(),
            image_space: ImageSpaceState::new(),
        }
    }

    fn counts(&self) -> Counts {
        Counts {
            meshes: self.scene.meshes.len(),
            collision_meshes: self.scene.collision_meshes.len(),
            actors: self.scene.actors.len(),
            anim_skin: self.scene.anim_skin_meshes.len(),
            anim_rigid: self.scene.anim_rigid_meshes.len(),
            refr_ranges: self.scene.refr_mesh_ranges.len(),
            bodies: self.game.player.physics_world.rigid_body_set.len(),
            colliders: self.game.player.physics_world.collider_set.len(),
            interactables: self.game.interactables.len(),
            lights: self.lights.len(),
            bindings: self.game.refr_bindings.len(),
            markers: self.game.markers.len(),
        }
    }

    /// 全バインディングのメッシュインデックスが実在範囲内にあることを検証する。
    fn assert_bindings_valid(&self) {
        let mesh_count = self.scene.meshes.len();
        for (form_id, binding) in &self.game.refr_bindings {
            for &idx in &binding.static_mesh_indices {
                assert!(
                    idx < mesh_count,
                    "binding 0x{:08X} static index {} out of range (meshes: {})",
                    form_id, idx, mesh_count
                );
            }
            for part in &binding.moving_parts {
                for &idx in &part.mesh_indices {
                    assert!(
                        idx < mesh_count,
                        "binding 0x{:08X} part index {} out of range (meshes: {})",
                        form_id, idx, mesh_count
                    );
                }
            }
        }
        for range in &self.scene.refr_mesh_ranges {
            assert!(
                range.end <= mesh_count,
                "refr_mesh_range {:?} out of range (meshes: {})",
                range, mesh_count
            );
        }
        for anim in &self.scene.anim_skin_meshes {
            assert!(anim.mesh_index < mesh_count, "anim_skin index dangling");
        }
        for anim in &self.scene.anim_rigid_meshes {
            assert!(anim.mesh_index < mesh_count, "anim_rigid index dangling");
        }
    }

    /// 実物手順で 1 グリッドをロードする (同期ロード + マージ)。
    fn stream_load(&mut self, rig: &mut Rig, grid: (i32, i32)) {
        // 差分ロードは既ロードセル分も共有物理ワールドへ再登録するため、
        // ロード前のレジストリ長を控える (実物 update と同じ)。
        let registry_before = self.game.player.physics_world.cell_registry_lengths();
        let loaded = load_scene(
            &rig.device,
            &rig.queue,
            &rig.context,
            DATA_DIR,
            &GameTarget::WorldGrids("Wasteland".to_string(), vec![grid]),
            &mut rig.vfs,
            &rig.master_context,
            &mut rig.nif_cache,
            &mut rig.texture_cache,
            Some(&mut self.game.player.physics_world),
        );
        self.game.merge_streamed_grid(
            &mut self.scene,
            grid,
            loaded,
            &registry_before,
            &mut self.lights,
            &mut self.image_space,
        );
    }

    /// 実物手順で 1 グリッドをアンロードする。
    fn stream_unload(&mut self, grid: (i32, i32)) {
        let cells = self
            .game
            .streamer
            .as_mut()
            .expect("streamer must exist")
            .unregister_grid(&grid);
        let mut unbind = |_: &mut dyn fo3_engine::renderer_backend::RendererBackend| {};
        self.game.unload_streamed_cells(
            &mut self.scene,
            &cells,
            &mut self.lights,
            &mut unbind,
        );
    }
}

/// Wasteland から実在する 2 つのグリッド座標を取得する (GPU 構築なし)。
fn discover_two_grids() -> Option<((i32, i32), (i32, i32))> {
    let esm_path = Path::new(DATA_DIR).join("Fallout3.esm");
    let mut reader = fo3_esm::EsmReader::open(&esm_path).ok()?;
    let (_, group_start, group_end) = reader.find_world_by_edid("Wasteland").ok()??;
    let (_, cells) = reader
        .read_cells_in_world_region(group_start, group_end, None, 1)
        .ok()?;
    let mut grids: Vec<(i32, i32)> = cells
        .iter()
        .filter_map(|(c, _, _)| c.grid)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    grids.sort();
    if grids.len() < 2 {
        return None;
    }
    Some((grids[0], grids[1]))
}

#[test]
fn streaming_cycles_over_real_data_return_to_baseline() {
    let Some(mut rig) = build_rig() else {
        return;
    };
    let Some((grid_a, grid_b)) = discover_two_grids() else {
        eprintln!("streaming test skipped: could not discover two Wasteland grids");
        return;
    };
    println!("streaming test grids: A={:?} B={:?}", grid_a, grid_b);

    let mut world = TestWorld::new(&rig);
    assert_eq!(world.counts(), Counts::default());

    // まず B 単独の基準値を取る
    world.stream_load(&mut rig, grid_b);
    let counts_b = world.counts();
    assert!(counts_b.meshes > 0, "grid B must contribute meshes");
    assert!(counts_b.bodies > 0, "grid B must contribute physics bodies");
    world.assert_bindings_valid();
    world.stream_unload(grid_b);
    assert_eq!(
        world.counts(),
        Counts::default(),
        "unloading the only grid must return every count to zero"
    );
    let streamer = world.game.streamer.as_ref().unwrap();
    assert!(streamer.cell_refcounts.is_empty());
    assert!(streamer.loaded_grids.is_empty());

    // A+B ロード → A アンロードで B 単独と一致 → B アンロードでゼロ、を 3 周
    let mut counts_ab: Option<Counts> = None;
    for cycle in 0..3 {
        world.stream_load(&mut rig, grid_a);
        world.stream_load(&mut rig, grid_b);
        let now = world.counts();
        world.assert_bindings_valid();
        if let Some(first) = counts_ab {
            assert_eq!(now, first, "cycle {} combined counts drifted", cycle);
        } else {
            counts_ab = Some(now);
        }

        world.stream_unload(grid_a);
        assert_eq!(
            world.counts(),
            counts_b,
            "cycle {}: after unloading A, counts must equal B-only baseline",
            cycle
        );
        world.assert_bindings_valid();

        world.stream_unload(grid_b);
        assert_eq!(
            world.counts(),
            Counts::default(),
            "cycle {}: after unloading both grids, counts must return to zero",
            cycle
        );
        assert!(world
            .game
            .streamer
            .as_ref()
            .unwrap()
            .cell_refcounts
            .is_empty());
    }
    println!("streaming cycles OK: B-only = {:?}, A+B = {:?}", counts_b, counts_ab);
}

#[test]
fn interior_cell_load_unload_returns_to_baseline() {
    let Some(mut rig) = build_rig() else {
        return;
    };
    let mut game = build_game_state(&rig);
    // 内装はストリーミング対象外 (初期化本体と同じく streamer は使わない)
    game.streamer = None;
    let mut scene = empty_scene();
    let loaded = load_scene(
        &rig.device,
        &rig.queue,
        &rig.context,
        DATA_DIR,
        &GameTarget::Cell("Vault101d".to_string()),
        &mut rig.vfs,
        &rig.master_context,
        &mut rig.nif_cache,
        &mut rig.texture_cache,
        None,
    );
    assert!(!loaded.cell_ids.is_empty(), "interior load must yield cells");
    assert!(loaded.scene.meshes.len() > 0);
    assert!(loaded.physics_world.rigid_body_set.len() > 0);

    // 初期化本体と同じ編入をしてから、実物のアンロード手順で全セルを除去する
    game.player = fo3_engine::player::PlayerController::new(
        1.0,
        glam::Vec3::ZERO,
        loaded.physics_world,
    );
    game.interactables = loaded.interactables;
    game.refr_bindings = loaded.refr_bindings;
    game.markers = loaded.markers;
    game.markers_by_cell = loaded.markers_by_cell;
    game.refrs_by_cell = loaded.refrs_by_cell;
    let cell_ids = loaded.cell_ids.clone();
    let mut lights = loaded.placed_lights;
    scene.append(loaded.scene);

    let mut unbind = |_: &mut dyn fo3_engine::renderer_backend::RendererBackend| {};
    game.unload_streamed_cells(&mut scene, &cell_ids, &mut lights, &mut unbind);

    assert_eq!(scene.meshes.len(), 0, "interior meshes leaked");
    assert_eq!(scene.actors.len(), 0, "interior actors leaked");
    assert_eq!(
        game.player.physics_world.rigid_body_set.len(),
        0,
        "interior bodies leaked"
    );
    assert_eq!(
        game.player.physics_world.collider_set.len(),
        0,
        "interior colliders leaked"
    );
    assert_eq!(game.interactables.len(), 0, "interior interactables leaked");
    assert_eq!(lights.len(), 0, "interior lights leaked");
    assert_eq!(game.refr_bindings.len(), 0, "interior bindings leaked");
    println!("interior load/unload OK: {} cells", cell_ids.len());
}
