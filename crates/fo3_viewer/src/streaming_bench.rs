//! Threading lane (12-H) measurement bench — NOT part of the normal suite.
//!
//! Reproduces `ViewerState::update`'s synchronous streaming procedure
//! headlessly and times it: per-grid `load_scene` durations during a
//! multi-cell walk (= how long the frame thread is blocked today), plus
//! the initial world loads. Run with:
//!   set FO3_LOAD_PERF=1
//!   cargo test -p fo3_viewer --release streaming_bench -- --ignored --nocapture
//! Phase splits inside `load_scene` come from the [LOADPERF] lines that
//! `loader::cell` prints when FO3_LOAD_PERF is set.
//!
//! Self-skips when the game data or a GPU adapter is unavailable
//! (same convention as streaming_tests).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use fo3_esm::EsmMasterContext;
use fo3_physics::RapierPhysicsWorld;
use fo3_render::{GpuTexture, NifCache, RenderContext, RenderScene};
use fo3_vfs::VfsManager;

use fo3_engine::init::{initialize_master_context, initialize_vfs};
use fo3_engine::loader::load_scene;
use fo3_engine::streamer::WorldStreamer;
use fo3_engine::types::ViewerTarget;

const DATA_DIR: &str = "A:\\SteamLibrary\\steamapps\\common\\Fallout 3 goty\\Data";
const CELL: f32 = fo3_esm::LAND_REAL_SIZE;

struct Rig {
    device: wgpu::Device,
    queue: wgpu::Queue,
    context: Arc<RenderContext>,
    vfs: VfsManager,
    master_context: Arc<EsmMasterContext>,
    nif_cache: NifCache,
    texture_cache: HashMap<String, GpuTexture>,
}

fn build_rig() -> Option<Rig> {
    if !Path::new(DATA_DIR).join("Fallout3.esm").exists() {
        eprintln!("bench skipped: game data not found at {}", DATA_DIR);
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
            label: Some("StreamingBenchDevice"),
            required_features: wgpu::Features::TEXTURE_COMPRESSION_BC,
            required_limits: wgpu::Limits::default(),
            memory_hints: Default::default(),
        },
        None,
    ))
    .ok()?;
    let context = Arc::new(RenderContext::new(&device, wgpu::TextureFormat::Bgra8UnormSrgb));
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

/// Minimal replica of update()'s streaming merge (scene + physics only;
/// bindings/interactables do not affect load cost or cell identity).
struct BenchWorld {
    scene: RenderScene,
    physics: RapierPhysicsWorld,
    streamer: WorldStreamer,
    loaded_cells: BTreeSet<u32>,
}

impl BenchWorld {
    fn new(world_edid: &str) -> Self {
        Self {
            scene: empty_scene(),
            physics: RapierPhysicsWorld::new(),
            streamer: WorldStreamer::new(world_edid.to_string(), 1),
            loaded_cells: BTreeSet::new(),
        }
    }

    /// One synchronous grid load, exactly as update() performs it.
    /// Returns (blocked_ms, cells_contributed).
    fn stream_load(&mut self, rig: &mut Rig, grid: (i32, i32)) -> (f64, usize) {
        let t = Instant::now();
        let mut loaded = load_scene(
            &rig.device,
            &rig.queue,
            &rig.context,
            DATA_DIR,
            &ViewerTarget::WorldGrids(self.streamer.world_edid.clone(), vec![grid]),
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
            loaded.scene.unload_cell(*cell_id);
            self.physics.unload_cell_physics(*cell_id);
        }
        let contributed = newly.len();
        for c in newly {
            self.loaded_cells.insert(c);
        }
        self.scene.append(loaded.scene);
        (t.elapsed().as_secs_f64() * 1e3, contributed)
    }

    fn stream_unload_grid(&mut self, grid: (i32, i32)) {
        for cell_id in self.streamer.unregister_grid(&grid) {
            self.scene.unload_cell(cell_id);
            self.physics.unload_cell_physics(cell_id);
            self.loaded_cells.remove(&cell_id);
        }
    }
}

struct WalkReport {
    per_grid: Vec<((i32, i32), f64, usize)>,
    crossing_blocks: Vec<f64>,
    loaded_cells: BTreeSet<u32>,
    meshes: usize,
    bodies: usize,
    colliders: usize,
}

fn cell_set_hash(cells: &BTreeSet<u32>) -> u64 {
    // FNV-1a over the sorted FormIDs — compact identity fingerprint.
    let mut h: u64 = 0xcbf29ce484222325;
    for id in cells {
        for b in id.to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
    }
    h
}

/// Walk east along row `y` from grid x_from to x_to (centres), stepping
/// 512 units; every grid change runs update()'s unload+load procedure.
fn run_walk(rig: &mut Rig, world_edid: &str, y: i32, x_from: i32, x_to: i32) -> WalkReport {
    let mut world = BenchWorld::new(world_edid);
    let mut per_grid = Vec::new();
    let mut crossing_blocks = Vec::new();
    let start_x = (x_from as f32 + 0.5) * CELL;
    let end_x = (x_to as f32 + 0.5) * CELL;
    let py = (y as f32 + 0.5) * CELL;
    let mut x = start_x;
    while x <= end_x {
        let pos = glam::Vec3::new(x, py, 0.0);
        if let Some((to_load, to_unload)) = world.streamer.check_update(pos) {
            let t = Instant::now();
            for g in &to_unload {
                world.stream_unload_grid(*g);
            }
            for g in to_load {
                let (ms, cells) = world.stream_load(rig, g);
                per_grid.push((g, ms, cells));
            }
            crossing_blocks.push(t.elapsed().as_secs_f64() * 1e3);
        }
        x += 512.0;
    }
    WalkReport {
        per_grid,
        crossing_blocks,
        meshes: world.scene.meshes.len(),
        bodies: world.physics.rigid_body_set.len(),
        colliders: world.physics.collider_set.len(),
        loaded_cells: world.loaded_cells,
    }
}

fn print_walk(tag: &str, rep: &WalkReport) {
    let total: f64 = rep.per_grid.iter().map(|(_, ms, _)| ms).sum();
    let worst_grid = rep.per_grid.iter().map(|(_, ms, _)| *ms).fold(0.0f64, f64::max);
    let worst_cross = rep.crossing_blocks.iter().copied().fold(0.0f64, f64::max);
    println!(
        "[BENCH] {}: grids_loaded={} total_load={:.1}ms worst_grid={:.1}ms crossings={} worst_crossing_block={:.1}ms",
        tag,
        rep.per_grid.len(),
        total,
        worst_grid,
        rep.crossing_blocks.len(),
        worst_cross,
    );
    for ((gx, gy), ms, cells) in &rep.per_grid {
        println!("[BENCH]   grid ({},{}) load={:.1}ms cells={}", gx, gy, ms, cells);
    }
    println!(
        "[BENCH] {}: final loaded_cells={} set_hash={:016x} meshes={} bodies={} colliders={}",
        tag,
        rep.loaded_cells.len(),
        cell_set_hash(&rep.loaded_cells),
        rep.meshes,
        rep.bodies,
        rep.colliders,
    );
}

/// Async replica of update()'s NEW streaming procedure (Phase 12-H):
/// grid loads are dispatched to the StreamLoader worker; each frame only
/// polls and merges whatever has completed.
struct AsyncWorld {
    scene: RenderScene,
    physics: RapierPhysicsWorld,
    streamer: WorldStreamer,
    loaded_cells: BTreeSet<u32>,
    loader: fo3_engine::stream_loader::StreamLoader,
    merges: Vec<((i32, i32), f64, usize)>,
}

impl AsyncWorld {
    fn new(rig: &Rig, world_edid: &str) -> Self {
        Self {
            scene: empty_scene(),
            physics: RapierPhysicsWorld::new(),
            streamer: WorldStreamer::new(world_edid.to_string(), 1),
            loaded_cells: BTreeSet::new(),
            loader: fo3_engine::stream_loader::StreamLoader::spawn(
                rig.device.clone(),
                rig.queue.clone(),
                rig.context.clone(),
                DATA_DIR.to_string(),
                rig.master_context.clone(),
            ),
            merges: Vec::new(),
        }
    }

    fn merge(&mut self, grid: (i32, i32), mut loaded: fo3_engine::loader::LoadedSceneResult) {
        let t = Instant::now();
        if loaded.physics_input.is_some() {
            fo3_engine::loader::finish_cell_physics(&mut loaded, Some(&mut self.physics));
        }
        let grid_cells: Vec<u32> = loaded
            .cells_by_grid
            .iter()
            .find(|(g, _)| *g == grid)
            .map(|(_, ids)| ids.clone())
            .unwrap_or_else(|| loaded.cell_ids.clone());
        let newly = self.streamer.register_grid_cells(grid, &grid_cells);
        let newly_set: HashSet<u32> = newly.iter().copied().collect();
        for cell_id in loaded.cell_ids.iter().filter(|c| !newly_set.contains(c)) {
            loaded.scene.unload_cell(*cell_id);
            self.physics.unload_cell_physics(*cell_id);
        }
        let contributed = newly.len();
        for c in newly {
            self.loaded_cells.insert(c);
        }
        self.scene.append(loaded.scene);
        self.merges.push((grid, t.elapsed().as_secs_f64() * 1e3, contributed));
    }

    fn unload_grid(&mut self, grid: (i32, i32)) {
        for cell_id in self.streamer.unregister_grid(&grid) {
            self.scene.unload_cell(cell_id);
            self.physics.unload_cell_physics(cell_id);
            self.loaded_cells.remove(&cell_id);
        }
    }

    /// One frame's streaming work: check_update + dispatch + poll/merge.
    /// Returns the frame's streaming cost in ms (what the frame thread pays).
    fn frame(&mut self, pos: glam::Vec3) -> f64 {
        let t = Instant::now();
        if let Some((to_load, to_unload)) = self.streamer.check_update(pos) {
            for g in &to_unload {
                self.unload_grid(*g);
            }
            let edid = self.streamer.world_edid.clone();
            for g in &to_load {
                self.loader.request(&edid, *g);
            }
        }
        let done = self.loader.poll();
        for item in done {
            if self.streamer.world_edid == item.world_edid && self.streamer.wants_grid(item.grid) {
                self.merge(item.grid, item.result);
            }
        }
        t.elapsed().as_secs_f64() * 1e3
    }
}

/// Same walk as run_walk, driven through the async path. After the last
/// step, settle frames (same position) run until every requested grid has
/// been merged or dropped — the player-visible cost is the worst single
/// frame's streaming work, not the total.
fn run_walk_async(
    rig: &Rig,
    world_edid: &str,
    y: i32,
    x_from: i32,
    x_to: i32,
) -> (WalkReport, f64, f64) {
    let wall = Instant::now();
    let mut world = AsyncWorld::new(rig, world_edid);
    let mut frame_costs: Vec<f64> = Vec::new();
    let start_x = (x_from as f32 + 0.5) * CELL;
    let end_x = (x_to as f32 + 0.5) * CELL;
    let py = (y as f32 + 0.5) * CELL;
    let mut x = start_x;
    let mut last_pos = glam::Vec3::new(start_x, py, 0.0);
    while x <= end_x {
        last_pos = glam::Vec3::new(x, py, 0.0);
        frame_costs.push(world.frame(last_pos));
        x += 512.0;
    }
    // Settle: keep framing (poll+merge) until nothing is in flight.
    let settle_deadline = Instant::now();
    while world.loader.pending_count() > 0 {
        std::thread::sleep(std::time::Duration::from_millis(2));
        frame_costs.push(world.frame(last_pos));
        if settle_deadline.elapsed().as_secs() > 120 {
            panic!("async walk settle timed out");
        }
    }
    // One final frame to merge anything received in the last poll window.
    frame_costs.push(world.frame(last_pos));
    let worst_frame = frame_costs.iter().copied().fold(0.0f64, f64::max);
    let rep = WalkReport {
        per_grid: world.merges.clone(),
        crossing_blocks: frame_costs,
        meshes: world.scene.meshes.len(),
        bodies: world.physics.rigid_body_set.len(),
        colliders: world.physics.collider_set.len(),
        loaded_cells: world.loaded_cells,
    };
    (rep, worst_frame, wall.elapsed().as_secs_f64() * 1e3)
}
#[test]
#[ignore = "measurement bench: run explicitly with --ignored"]
fn bench_threading_measurements() {
    // --- Scenario A: DCWorld08 initial load (cold caches) ---
    if let Some(mut rig) = build_rig() {
        let t = Instant::now();
        let loaded = load_scene(
            &rig.device,
            &rig.queue,
            &rig.context,
            DATA_DIR,
            &ViewerTarget::World("DCWorld08".to_string(), Some((17, -8))),
            &mut rig.vfs,
            &rig.master_context,
            &mut rig.nif_cache,
            &mut rig.texture_cache,
            None,
        );
        println!(
            "[BENCH] initial DCWorld08 (17,-8): total={:.1}ms cells={} meshes={}",
            t.elapsed().as_secs_f64() * 1e3,
            loaded.cell_ids.len(),
            loaded.scene.meshes.len(),
        );
    }

    // --- Scenario B: MegatonWorld initial load (cold caches) ---
    if let Some(mut rig) = build_rig() {
        let t = Instant::now();
        let loaded = load_scene(
            &rig.device,
            &rig.queue,
            &rig.context,
            DATA_DIR,
            &ViewerTarget::World("MegatonWorld".to_string(), None),
            &mut rig.vfs,
            &rig.master_context,
            &mut rig.nif_cache,
            &mut rig.texture_cache,
            None,
        );
        println!(
            "[BENCH] initial MegatonWorld: total={:.1}ms cells={} meshes={}",
            t.elapsed().as_secs_f64() * 1e3,
            loaded.cell_ids.len(),
            loaded.scene.meshes.len(),
        );
    }

    let mut sync_ref: Option<(u64, usize, usize, usize)> = None;

    // --- Scenario C: DCWorld08 streaming walk, cold then warm ---
    if let Some(mut rig) = build_rig() {
        let cold = run_walk(&mut rig, "DCWorld08", -8, 15, 20);
        print_walk("DCWorld08 walk COLD", &cold);
        let warm = run_walk(&mut rig, "DCWorld08", -8, 15, 20);
        print_walk("DCWorld08 walk WARM", &warm);
        assert_eq!(
            cell_set_hash(&cold.loaded_cells),
            cell_set_hash(&warm.loaded_cells),
            "cold and warm walks must end with identical loaded-cell sets"
        );
        sync_ref = Some((
            cell_set_hash(&cold.loaded_cells),
            cold.meshes,
            cold.bodies,
            cold.colliders,
        ));
    }

    // --- Scenario D: same walk through the background StreamLoader ---
    if let Some(rig) = build_rig() {
        let (rep, worst_frame, wall) = run_walk_async(&rig, "DCWorld08", -8, 15, 20);
        print_walk("DCWorld08 walk ASYNC", &rep);
        println!(
            "[BENCH] ASYNC summary: worst_frame_streaming_cost={:.1}ms total_wall={:.1}ms",
            worst_frame, wall
        );
        if let Some((hash, meshes, bodies, colliders)) = sync_ref {
            assert_eq!(cell_set_hash(&rep.loaded_cells), hash, "async/sync cell set drift");
            assert_eq!(rep.meshes, meshes, "async/sync mesh count drift");
            assert_eq!(rep.bodies, bodies, "async/sync body count drift");
            assert_eq!(rep.colliders, colliders, "async/sync collider count drift");
        }
    }
}
