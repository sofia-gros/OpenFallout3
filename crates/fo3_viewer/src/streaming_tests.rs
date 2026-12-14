//! Phase 5 検証: 実データ (Fallout 3 GOTY の Fallout3.esm) を使った
//! ワールドストリーミング所有権の統合テスト。
//!
//! `ViewerState::update` の差分ロード／アンロードと同じ手順をコンポーネント
//! レベルで再現し、ロード→アンロードの繰り返しで全カウントが基準値へ
//! 戻ること (リークなし) と、残存セルのバインディングが常に有効な
//! メッシュインデックスを指すこと (ダングリング参照なし) を検証する。
//!
//! ヘッドレス実行のため実機描画・実ゲーム内挙動の証明ではない。
//! ゲームデータまたは GPU アダプタが無い環境ではスキップする
//! (fo3_esm の real_esm_test と同じ自己スキップ方式)。
//!
//! S8-5 判定 (Rig 複製の実物呼び出し化は S8-8 へ申し送り):
//! 本ファイルの `StreamingWorld` は `ViewerState::update` のマージ／
//! アンロード手順の複製であり、実物は `impl ViewerState` のメソッド
//! (`merge_streamed_grid` 等) として殻所有の提示状態 (scene /
//! placed_lights / image_space / current_cell) と一体になっている。
//! ヘッドレスに実物呼び出しへ変えるには、更新ループを
//! `GameState::update` へ集約しマージ手順を明示引数化する S8-8 の
//! 分割が前提になるため、本段 (場所の移送のみ) では行わない。
//! なお複製は実物と細部が既に異なる: 実物は新規アクターの AI 登録と
//! スクリプト接続、共有セルの物理ロールバック (`rollback_cell_objects`)、
//! アニメーターのインデックス再マップ、image_space / current_cell の
//! 更新を含むが、複製は所有権カウントの検証に絞った簡略版である。
//! S8-8 で実物呼び出し化する際にこの差分ごと解消すること。

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use fo3_esm::EsmMasterContext;
use fo3_physics::RapierPhysicsWorld;
use fo3_render::{GpuTexture, NifCache, PlacedPointLight, RenderContext, RenderScene};
use fo3_vfs::VfsManager;

use fo3_engine::init::{initialize_master_context, initialize_vfs};
use fo3_engine::interact::InteractableObject;
use fo3_engine::interactive_anim::RefrBinding;
use fo3_engine::loader::load_scene;
use fo3_engine::streamer::WorldStreamer;
use fo3_engine::types::ViewerTarget;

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

struct StreamingWorld {
    scene: RenderScene,
    physics: RapierPhysicsWorld,
    interactables: Vec<InteractableObject>,
    lights: Vec<PlacedPointLight>,
    bindings: HashMap<u32, RefrBinding>,
    markers: HashMap<String, (glam::Vec3, glam::Vec3)>,
    markers_by_cell: HashMap<u32, Vec<String>>,
    refrs_by_cell: HashMap<u32, Vec<u32>>,
    streamer: WorldStreamer,
}

impl StreamingWorld {
    fn new() -> Self {
        Self {
            scene: empty_scene(),
            physics: RapierPhysicsWorld::new(),
            interactables: Vec::new(),
            lights: Vec::new(),
            bindings: HashMap::new(),
            markers: HashMap::new(),
            markers_by_cell: HashMap::new(),
            refrs_by_cell: HashMap::new(),
            streamer: WorldStreamer::new("Wasteland".to_string(), 1),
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
            bodies: self.physics.rigid_body_set.len(),
            colliders: self.physics.collider_set.len(),
            interactables: self.interactables.len(),
            lights: self.lights.len(),
            bindings: self.bindings.len(),
            markers: self.markers.len(),
        }
    }

    /// 全バインディングのメッシュインデックスが実在範囲内にあることを検証する。
    fn assert_bindings_valid(&self) {
        let mesh_count = self.scene.meshes.len();
        for (form_id, binding) in &self.bindings {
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

    /// `ViewerState::update` の差分ロードと同じ手順で 1 グリッドをロードする。
    fn stream_load(&mut self, rig: &mut Rig, grid: (i32, i32)) {
        let mut loaded = load_scene(
            &rig.device,
            &rig.queue,
            &rig.context,
            DATA_DIR,
            &ViewerTarget::WorldGrids("Wasteland".to_string(), vec![grid]),
            &mut rig.vfs,
            &rig.master_context,
            &mut rig.nif_cache,
            &mut rig.texture_cache,
            Some(&mut self.physics),
        );
        let grid_cells: Vec<u32> = loaded
            .cells_by_grid
            .iter()
            .find(|(g, _)| *g == grid)
            .map(|(_, ids)| ids.clone())
            .unwrap_or_else(|| loaded.cell_ids.clone());
        let newly = self.streamer.register_grid_cells(grid, &grid_cells);
        let newly_set: HashSet<u32> = newly.iter().copied().collect();
        for cell_id in loaded.cell_ids.iter().filter(|c| !newly_set.contains(c)) {
            let removed = loaded.scene.unload_cell(*cell_id);
            if !removed.is_empty() {
                loaded
                    .refr_bindings
                    .retain(|_, b| remap_binding(b, &removed));
            }
            self.physics.unload_cell_physics(*cell_id);
        }
        loaded
            .interactables
            .retain(|o| o.cell_id.map_or(true, |c| newly_set.contains(&c)));
        loaded
            .placed_lights
            .retain(|l| l.cell_id.map_or(true, |c| newly_set.contains(&c)));
        loaded.markers_by_cell.retain(|c, _| newly_set.contains(c));
        loaded.refrs_by_cell.retain(|c, _| newly_set.contains(c));
        let kept_keys: HashSet<&String> =
            loaded.markers_by_cell.values().flatten().collect();
        loaded.markers.retain(|k, _| kept_keys.contains(k));

        let mesh_offset = self.scene.meshes.len();
        if mesh_offset != 0 {
            for binding in loaded.refr_bindings.values_mut() {
                for idx in &mut binding.static_mesh_indices {
                    *idx += mesh_offset;
                }
                for part in &mut binding.moving_parts {
                    for idx in &mut part.mesh_indices {
                        *idx += mesh_offset;
                    }
                }
            }
        }
        self.bindings.extend(loaded.refr_bindings);
        for (cell_id, keys) in loaded.markers_by_cell {
            self.markers_by_cell.entry(cell_id).or_default().extend(keys);
        }
        for (cell_id, ids) in loaded.refrs_by_cell {
            self.refrs_by_cell.entry(cell_id).or_default().extend(ids);
        }
        self.markers.extend(loaded.markers);
        self.scene.append(loaded.scene);
        self.lights.extend(loaded.placed_lights);
        self.interactables.extend(loaded.interactables);
    }

    /// `ViewerState::update` のアンロードと同じ手順で 1 グリッドをアンロードする。
    fn stream_unload(&mut self, grid: (i32, i32)) {
        for cell_id in self.streamer.unregister_grid(&grid) {
            let removed = self.scene.unload_cell(cell_id);
            self.physics.unload_cell_physics(cell_id);
            self.interactables.retain(|o| o.cell_id != Some(cell_id));
            self.lights.retain(|l| l.cell_id != Some(cell_id));
            if let Some(keys) = self.markers_by_cell.remove(&cell_id) {
                for key in keys {
                    self.markers.remove(&key);
                }
            }
            if let Some(ids) = self.refrs_by_cell.remove(&cell_id) {
                let id_set: HashSet<u32> = ids.iter().copied().collect();
                self.bindings.retain(|fid, _| !id_set.contains(fid));
            }
            if !removed.is_empty() {
                self.bindings.retain(|_, b| remap_binding(b, &removed));
            }
        }
    }
}

fn remap_index_list(indices: &mut Vec<usize>, removed: &[usize]) {
    indices.retain_mut(|idx| {
        match fo3_render::scene::remap_mesh_index(removed, *idx) {
            Some(new_index) => {
                *idx = new_index;
                true
            }
            None => false,
        }
    });
}

fn binding_has_indices(binding: &RefrBinding) -> bool {
    !binding.static_mesh_indices.is_empty()
        || binding
            .moving_parts
            .iter()
            .any(|p| !p.mesh_indices.is_empty())
}

fn remap_binding(binding: &mut RefrBinding, removed: &[usize]) -> bool {
    let had = binding_has_indices(binding);
    remap_index_list(&mut binding.static_mesh_indices, removed);
    for part in &mut binding.moving_parts {
        remap_index_list(&mut part.mesh_indices, removed);
    }
    !had || binding_has_indices(binding)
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

    let mut world = StreamingWorld::new();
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
    assert!(world.streamer.cell_refcounts.is_empty());
    assert!(world.streamer.loaded_grids.is_empty());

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
        assert!(world.streamer.cell_refcounts.is_empty());
    }
    println!("streaming cycles OK: B-only = {:?}, A+B = {:?}", counts_b, counts_ab);
}

#[test]
fn interior_cell_load_unload_returns_to_baseline() {
    let Some(mut rig) = build_rig() else {
        return;
    };
    let mut scene = empty_scene();
    let mut physics = RapierPhysicsWorld::new();
    let loaded = load_scene(
        &rig.device,
        &rig.queue,
        &rig.context,
        DATA_DIR,
        &ViewerTarget::Cell("Vault101d".to_string()),
        &mut rig.vfs,
        &rig.master_context,
        &mut rig.nif_cache,
        &mut rig.texture_cache,
        Some(&mut physics),
    );
    assert!(!loaded.cell_ids.is_empty(), "interior load must yield cells");
    assert!(loaded.scene.meshes.len() > 0);
    assert!(physics.rigid_body_set.len() > 0);
    scene.append(loaded.scene);
    let mut bindings = loaded.refr_bindings;
    let mut interactables = loaded.interactables;
    let mut lights = loaded.placed_lights;

    for cell_id in &loaded.cell_ids {
        let removed = scene.unload_cell(*cell_id);
        physics.unload_cell_physics(*cell_id);
        interactables.retain(|o| o.cell_id != Some(*cell_id));
        lights.retain(|l| l.cell_id != Some(*cell_id));
        if let Some(ids) = loaded.refrs_by_cell.get(cell_id) {
            let id_set: HashSet<u32> = ids.iter().copied().collect();
            bindings.retain(|fid, _| !id_set.contains(fid));
        }
        if !removed.is_empty() {
            bindings.retain(|_, b| remap_binding(b, &removed));
        }
    }
    assert_eq!(scene.meshes.len(), 0, "interior meshes leaked");
    assert_eq!(scene.actors.len(), 0, "interior actors leaked");
    assert_eq!(physics.rigid_body_set.len(), 0, "interior bodies leaked");
    assert_eq!(physics.collider_set.len(), 0, "interior colliders leaked");
    assert_eq!(interactables.len(), 0, "interior interactables leaked");
    assert_eq!(lights.len(), 0, "interior lights leaked");
    assert_eq!(bindings.len(), 0, "interior bindings leaked");
    println!("interior load/unload OK: {} cells", loaded.cell_ids.len());
}
