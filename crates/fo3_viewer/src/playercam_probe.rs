//! PLAYERCAM lane diagnostic probes (headless, real game data).
//! Not part of the shipped viewer behaviour; used to ground the
//! player/camera/controls parity fixes in measured facts.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use fo3_esm::EsmMasterContext;
use fo3_physics::{RapierCharacterController, WORLD_GRAVITY_Z};
use fo3_render::{GpuTexture, NifCache, RenderContext};
use fo3_vfs::VfsManager;

use fo3_engine::init::{initialize_master_context, initialize_vfs};
use fo3_engine::loader::load_scene;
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
        eprintln!("probe skipped: game data not found at {}", DATA_DIR);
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
            label: Some("PlayercamProbeDevice"),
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

/// GMST dump: every setting whose name touches camera / movement / input.
#[test]
fn probe_gmst_dump() {
    if !Path::new(DATA_DIR).join("Fallout3.esm").exists() {
        return;
    }
    let mc = initialize_master_context(DATA_DIR);
    let pats = [
        "camera", "vanity", "shoulder", "chase", "mouse", "pov", "eye", "sneak",
        "speedmult", "run", "walk", "jump", "gravit", "fall", "fov", "zoom",
        "thirdperson", "firstperson", "1stperson", "3rdperson", "over", "height",
        "swim", "sprint",
    ];
    let mut keys: Vec<&String> = mc.gmst_map.keys().collect();
    keys.sort();
    println!("GMST total: {}", keys.len());
    for k in keys {
        let lk = k.to_lowercase();
        if pats.iter().any(|p| lk.contains(p)) {
            println!("GMST {} = {:?}", k, mc.gmst_map[k]);
        }
    }
}

/// Full GMST dump (all keys) for offline analysis.
#[test]
fn probe_gmst_dump_all() {
    if !Path::new(DATA_DIR).join("Fallout3.esm").exists() {
        return;
    }
    let mc = initialize_master_context(DATA_DIR);
    let mut keys: Vec<&String> = mc.gmst_map.keys().collect();
    keys.sort();
    for k in keys {
        println!("GMSTALL {} = {:?}", k, mc.gmst_map[k]);
    }
}

/// Skeleton camera-node probe: where do the 1st/3rd person cameras sit?
#[test]
fn probe_skeleton_camera_nodes() {
    if !Path::new(DATA_DIR).join("Fallout3.esm").exists() {
        return;
    }
    let mut vfs = initialize_vfs(DATA_DIR);
    let mut cache = NifCache::new();
    for path in [
        "meshes\\characters\\_1stperson\\skeleton.nif",
        "meshes\\characters\\_male\\skeleton.nif",
    ] {
        println!("=== {} ===", path);
        match cache.get_or_load(path, &mut vfs) {
            Ok(nif) => {
                for block in &nif.blocks {
                    let node = match block {
                        fo3_nif::NifBlock::NiNode(n) => Some(n),
                        fo3_nif::NifBlock::BSFadeNode(f) => Some(&f.node),
                        _ => None,
                    };
                    if let Some(node) = node {
                        let name = nif
                            .get_string(node.av.net.name_index)
                            .unwrap_or("")
                            .to_string();
                        let nm = name.to_lowercase();
                        if nm.contains("camera") || nm.contains("head") || nm.contains("neck") {
                            let t = node.av.translation;
                            println!(
                                "  node '{}' local translation=({:.1}, {:.1}, {:.1})",
                                name, t.x, t.y, t.z
                            );
                        }
                    }
                }
            }
            Err(e) => println!("  load failed: {}", e),
        }
    }
}

/// Replicates app/init.rs spawn selection for a world target.
fn app_spawn(loaded: &fo3_engine::loader::LoadedSceneResult) -> glam::Vec3 {
    if let Some((door_pos, _)) = loaded.door_spawn_point {
        let to_center = loaded.scene.bounds_center - door_pos;
        let into_room = if to_center.x.hypot(to_center.y) > 1.0 {
            glam::Vec3::new(to_center.x, to_center.y, 0.0).normalize()
        } else {
            glam::Vec3::X
        };
        door_pos + into_room * 80.0 + glam::Vec3::new(0.0, 0.0, 65.0)
    } else {
        let ray_origin =
            loaded.scene.bounds_center + glam::Vec3::new(0.0, 0.0, loaded.scene.bounds_radius * 0.5);
        let ray_dir = glam::Vec3::new(0.0, 0.0, -1.0);
        if let Some(hit) = loaded
            .physics_world
            .cast_ray(ray_origin, ray_dir, loaded.scene.bounds_radius * 2.0)
        {
            hit.point + glam::Vec3::new(0.0, 0.0, 65.0)
        } else {
            loaded.scene.bounds_center + glam::Vec3::new(0.0, 0.0, 64.0)
        }
    }
}

/// Gravity-only fall simulation replicating the PlayerController integration.
fn simulate_fall(
    loaded: &fo3_engine::loader::LoadedSceneResult,
    spawn: glam::Vec3,
    steps: usize,
) -> (glam::Vec3, bool, f32) {
    let mut kcc = RapierCharacterController::new(spawn);
    let mut vel: f32 = 0.0;
    let dt = 1.0f32 / 60.0;
    let mut min_feet = f32::MAX;
    for _ in 0..steps {
        if kcc.is_grounded {
            vel = 0.0;
        } else {
            vel += WORLD_GRAVITY_Z * dt;
            vel = vel.clamp(-1200.0, 500.0);
        }
        let desired = glam::Vec3::new(0.0, 0.0, vel) * dt;
        kcc.step_move(
            dt,
            desired,
            &loaded.physics_world.rigid_body_set,
            &loaded.physics_world.collider_set,
            &loaded.physics_world.query_pipeline,
        );
        let feet = kcc.feet_position();
        if feet.z < min_feet {
            min_feet = feet.z;
        }
        if kcc.is_grounded && vel <= 0.0 {
            // settled; keep stepping a little to confirm stability
        }
    }
    (kcc.feet_position(), kcc.is_grounded, min_feet)
}

fn grounding_report(label: &str, target: ViewerTarget) {
    let Some(mut rig) = build_rig() else { return };
    let mut loaded = load_scene(
        &rig.device,
        &rig.queue,
        &rig.context,
        DATA_DIR,
        &target,
        &mut rig.vfs,
        &rig.master_context,
        &mut rig.nif_cache,
        &mut rig.texture_cache,
        None,
    );
    println!("=== {} ===", label);
    println!("door_spawn_point: {:?}", loaded.door_spawn_point);
    println!(
        "bounds_center: {:?} radius: {:.1}",
        loaded.scene.bounds_center, loaded.scene.bounds_radius
    );
    println!(
        "physics: colliders={} rigid_bodies={} cells={}",
        loaded.physics_world.collider_set.len(),
        loaded.physics_world.rigid_body_set.len(),
        loaded.cell_ids.len()
    );
    println!("meshes: {}", loaded.scene.meshes.len());
    let spawn = app_spawn(&loaded);
    println!("app spawn (capsule centre): {:?}", spawn);
    // straight-down raycast from the spawn point
    let down = loaded.physics_world.cast_ray(
        spawn + glam::Vec3::new(0.0, 0.0, 500.0),
        glam::Vec3::new(0.0, 0.0, -1.0),
        4000.0,
    );
    println!("raycast down from spawn+500: {:?}", down.map(|h| h.point));
    // ground map around spawn XY
    print!("ground grid (x\\y offsets -160..160 step 40, hit z):");
    for dy in (-160..=160).step_by(40) {
        print!("\n  dy={:>5}:", dy);
        for dx in (-160..=160).step_by(40) {
            let o = glam::Vec3::new(
                spawn.x + dx as f32,
                spawn.y + dy as f32,
                spawn.z + 800.0,
            );
            match loaded
                .physics_world
                .cast_ray(o, glam::Vec3::new(0.0, 0.0, -1.0), 3000.0)
            {
                Some(h) => print!(" {:>7.0}", h.point.z),
                None => print!("    none"),
            }
        }
    }
    println!();
    let (feet, grounded, min_feet) = simulate_fall(&loaded, spawn, 1800);
    println!(
        "fall sim (30 s): final feet={:?} grounded={} min_feet_z={:.1}",
        feet, grounded, min_feet
    );
    // markers near the door spawn for identification
    if let Some((door_pos, _)) = loaded.door_spawn_point {
        for (k, (pos, _rot)) in &loaded.markers {
            if (*pos - door_pos).length() < 1.0 {
                println!("door marker at spawn door: {}", k);
            }
        }
        println!("(markers total: {})", loaded.markers.len());
    }
}

#[test]
fn probe_megaton_grounding() {
    grounding_report(
        "MegatonWorld",
        ViewerTarget::World("MegatonWorld".to_string(), None),
    );
}

/// Replicates the app's runtime streaming cycle at the Megaton spawn:
/// register initial grids, run the first check_update at the spawn focal
/// point, apply the resulting physics unloads, then re-run the fall sim.
#[test]
fn probe_megaton_streamer_cycle() {
    let Some(mut rig) = build_rig() else { return };
    let target = ViewerTarget::World("MegatonWorld".to_string(), None);
    let mut loaded = load_scene(
        &rig.device,
        &rig.queue,
        &rig.context,
        DATA_DIR,
        &target,
        &mut rig.vfs,
        &rig.master_context,
        &mut rig.nif_cache,
        &mut rig.texture_cache,
        None,
    );
    println!("=== Megaton streamer cycle ===");
    for (grid, cells) in &loaded.cells_by_grid {
        println!("  registered grid {:?} -> cells {:?}", grid, cells);
    }
    let mut streamer = fo3_engine::streamer::WorldStreamer::new("MegatonWorld".to_string(), 1);
    for (grid, cells) in &loaded.cells_by_grid {
        streamer.register_grid_cells(*grid, cells);
    }
    let spawn = app_spawn(&loaded);
    let focal = spawn + glam::Vec3::new(0.0, 0.0, 60.0);
    println!("spawn {:?} focal grid {:?}", spawn, fo3_engine::streamer::WorldStreamer::calculate_grid(focal));
    if let Some((to_load, to_unload)) = streamer.check_update(focal) {
        println!("to_load: {:?}", to_load);
        println!("to_unload: {:?}", to_unload);
        let mut unload_cells: Vec<u32> = Vec::new();
        for g in &to_unload {
            unload_cells.extend(streamer.unregister_grid(g));
        }
        println!("cells unloaded by first cycle: {:?}", unload_cells);
        for cell_id in &unload_cells {
            loaded.physics_world.unload_cell_physics(*cell_id);
        }
        println!(
            "colliders after unload: {}",
            loaded.physics_world.collider_set.len()
        );
    } else {
        println!("check_update: no work");
    }
    let down = loaded.physics_world.cast_ray(
        spawn + glam::Vec3::new(0.0, 0.0, 500.0),
        glam::Vec3::new(0.0, 0.0, -1.0),
        4000.0,
    );
    println!("raycast down from spawn after cycle: {:?}", down.map(|h| h.point));
    let (feet, grounded, min_feet) = simulate_fall(&loaded, spawn, 1800);
    println!(
        "fall sim after cycle (30 s): final feet={:?} grounded={} min_feet_z={:.1}",
        feet, grounded, min_feet
    );
}

/// Full runtime simulation of ViewerState::update's movement + streaming
/// parts for the Megaton spawn (real PlayerController, real load/unload cycle),
/// 60 simulated seconds at fixed 1/60 dt. Also audits whether the player
/// actor's stored scene indices still point at the player after streaming.
#[test]
fn probe_megaton_runtime_sim() {
    let Some(mut rig) = build_rig() else { return };
    let target = ViewerTarget::World("MegatonWorld".to_string(), None);
    let mut loaded = load_scene(
        &rig.device,
        &rig.queue,
        &rig.context,
        DATA_DIR,
        &target,
        &mut rig.vfs,
        &rig.master_context,
        &mut rig.nif_cache,
        &mut rig.texture_cache,
        None,
    );
    let spawn = app_spawn(&loaded);
    // S8-4 で旧 Controller は解体されたため、プローブも殻の役割
    // (オービットカメラ生成と視点同期) と中核の PlayerController を
    // 分けて組み立てる。旧 Controller::new はオービットカメラの
    // ヨー／ピッチをプレイヤーカメラへ引き継いでいたため、同じ同期を
    // ここでも行う。
    let mut camera = fo3_render::OrbitCamera::new(16.0 / 9.0);
    camera.focus(loaded.scene.bounds_center, loaded.scene.bounds_radius);
    let mut pc = fo3_engine::player::PlayerController::new(
        16.0 / 9.0,
        spawn,
        loaded.physics_world,
    );
    pc.player_camera.yaw = camera.yaw;
    pc.player_camera.pitch = camera.pitch;
    // Player actor indices audit (build the real player actor like the app).
    let player = fo3_engine::player_build::build_player_actor(
        &rig.device,
        &rig.queue,
        &rig.context,
        &mut rig.vfs,
        &mut rig.nif_cache,
        &mut rig.texture_cache,
        &mut loaded.scene,
        spawn,
        0.0,
    );
    let (tp_idx, fp_idx) = match &player {
        Some(p) => (Some(p.third_person_actor_idx), p.first_person_arms_actor_idx),
        None => (None, None),
    };
    println!(
        "player actors: tp_idx={:?} fp_idx={:?} scene actors={} meshes={}",
        tp_idx,
        fp_idx,
        loaded.scene.actors.len(),
        loaded.scene.meshes.len()
    );
    pc.player_actor = player;

    let mut streamer = fo3_engine::streamer::WorldStreamer::new("MegatonWorld".to_string(), 1);
    for (grid, cells) in &loaded.cells_by_grid {
        streamer.register_grid_cells(*grid, cells);
    }
    let mut scene = loaded.scene;
    let dt = std::time::Duration::from_secs_f32(1.0 / 60.0);
    let mut fell_at: Option<usize> = None;
    for frame in 0..3600usize {
        pc.last_frame_time = std::time::Instant::now() - dt;
        // 旧 Controller の初期入力 (キー無し、常時 Run 既定) を
        // スナップショットで再現する。
        let probe_input = fo3_engine::player::PlayerInput {
            run: true,
            ..Default::default()
        };
        pc.update(&probe_input);
        // 殻側の視点同期 (app/update.rs の sync_orbit_camera_from_player
        // と同じ面): ストリーミング判定はオービットカメラの注視点を使う。
        {
            let feet_pos = pc.character_controller.feet_position();
            camera.override_eye = Some(pc.player_camera.current_eye);
            camera.target = pc.player_camera.focal_point(feet_pos);
            camera.yaw = pc.player_camera.yaw;
            camera.pitch = pc.player_camera.pitch;
            camera.fov_y = pc.player_camera.fov_y;
            camera.z_near = pc.player_camera.z_near;
            camera.z_far = pc.player_camera.z_far;
        }
        // streaming (mirrors app/update.rs)
        let player_pos = camera.target;
        if let Some((to_load, to_unload)) = streamer.check_update(player_pos) {
            let mut unload_cells: Vec<u32> = Vec::new();
            for g in &to_unload {
                unload_cells.extend(streamer.unregister_grid(g));
            }
            for cell_id in &unload_cells {
                let removed_actors: Vec<usize> = scene
                    .actors
                    .iter()
                    .enumerate()
                    .filter(|(_, a)| a.cell_id == Some(*cell_id))
                    .map(|(i, _)| i)
                    .collect();
                let removed = scene.unload_cell(*cell_id);
                pc.physics_world.unload_cell_physics(*cell_id);
                if let Some(player) = &mut pc.player_actor {
                    player.remap_after_unload(&removed, &removed_actors);
                }
            }
            for grid in to_load {
                let registry_before = pc.physics_world.cell_registry_lengths();
                let mut sub = load_scene(
                    &rig.device,
                    &rig.queue,
                    &rig.context,
                    DATA_DIR,
                    &ViewerTarget::WorldGrids("MegatonWorld".to_string(), vec![grid]),
                    &mut rig.vfs,
                    &rig.master_context,
                    &mut rig.nif_cache,
                    &mut rig.texture_cache,
                    Some(&mut pc.physics_world),
                );
                let grid_cells: Vec<u32> = sub
                    .cells_by_grid
                    .iter()
                    .find(|(g, _)| *g == grid)
                    .map(|(_, ids)| ids.clone())
                    .unwrap_or_else(|| sub.cell_ids.clone());
                let newly = streamer.register_grid_cells(grid, &grid_cells);
                let newly_set: std::collections::HashSet<u32> =
                    newly.iter().copied().collect();
                for cell_id in sub
                    .cell_ids
                    .iter()
                    .filter(|c| !newly_set.contains(c))
                {
                    let _ = sub.scene.unload_cell(*cell_id);
                    let (kb, kc) = registry_before.get(cell_id).copied().unwrap_or((0, 0));
                    pc.physics_world.rollback_cell_objects(*cell_id, kb, kc);
                }
                scene.append(sub.scene);
            }
        }
        let feet = pc.character_controller.feet_position();
        if frame % 300 == 0 || (feet.z < 12000.0 && fell_at.is_none()) {
            println!(
                "  frame {} feet={:?} grounded={} colliders={} meshes={} actors={}",
                frame,
                feet,
                pc.character_controller.is_grounded,
                pc.physics_world.collider_set.len(),
                scene.meshes.len(),
                scene.actors.len()
            );
        }
        if feet.z < 12000.0 && fell_at.is_none() {
            fell_at = Some(frame);
            println!("  !! feet dropped below 12000 at frame {}", frame);
        }
    }
    let feet = pc.character_controller.feet_position();
    println!(
        "runtime sim end: feet={:?} grounded={} fell_at={:?}",
        feet, pc.character_controller.is_grounded, fell_at
    );
    // Player index audit after streaming: the remapped indices must still
    // point at the player actors, and first-person visibility must hold.
    let p = pc.player_actor.as_ref().expect("player actor built");
    let tp_ok = scene
        .actors
        .get(p.third_person_actor_idx)
        .map(|a| a.form_id == 0x00000007)
        .unwrap_or(false);
    let fp_ok = p
        .first_person_arms_actor_idx
        .and_then(|i| scene.actors.get(i))
        .map(|a| a.form_id == 0x00000008)
        .unwrap_or(false);
    println!(
        "player index audit: tp_idx={} player={} fp_idx={:?} arms={}",
        p.third_person_actor_idx, tp_ok, p.first_person_arms_actor_idx, fp_ok
    );
    let mut vis_wrong = 0usize;
    for &mi in &p.third_person_mesh_indices {
        if let Some(m) = scene.meshes.get(mi) {
            if m.is_visible {
                vis_wrong += 1;
            }
        }
    }
    println!("stored TP mesh indices visible in first person: {}", vis_wrong);
    // Regression assertions (streaming physics strip + stale player indices):
    assert!(fell_at.is_none(), "player must not fall through the world");
    assert!(
        pc.character_controller.is_grounded,
        "player must end grounded"
    );
    assert!(
        pc.physics_world.collider_set.len() >= 600,
        "streaming must not strip colliders (got {})",
        pc.physics_world.collider_set.len()
    );
    assert!(tp_ok, "stored TP actor index must still point at the player");
    assert!(fp_ok, "stored FP arms index must still point at the arms");
    assert_eq!(vis_wrong, 0, "TP body must stay hidden in first person");
    let _ = (tp_idx, fp_idx);
}

#[test]
fn probe_dc_grounding() {
    grounding_report(
        "DCWorld08 (17,-8)",
        ViewerTarget::World("DCWorld08".to_string(), Some((17, -8))),
    );
}

/// Megaton REFR census: per base object — how many REFRs, does the loader
/// filter skip it, does its NIF carry collision, do its textures resolve?
#[test]
fn probe_megaton_refr_census() {
    if !Path::new(DATA_DIR).join("Fallout3.esm").exists() {
        return;
    }
    let mc = initialize_master_context(DATA_DIR);
    let mut vfs = initialize_vfs(DATA_DIR);
    let mut cache = NifCache::new();
    let target = ViewerTarget::World("MegatonWorld".to_string(), None);
    let (_reader, cells, _grids) = fo3_engine::loader::find_cells_for_target(DATA_DIR, &target);
    println!("MegatonWorld cells: {}", cells.len());

    struct Agg {
        edid: String,
        model: String,
        rectype: String,
        count: usize,
        skipped: bool,
        bodies: usize,
        nif_ok: bool,
    }
    let mut by_base: HashMap<u32, Agg> = HashMap::new();
    let mut total_refrs = 0usize;
    let mut total_skipped = 0usize;
    let mut total_blocking = 0usize; // not skipped AND collision bodies > 0
    for (_cell, refrs, _land) in &cells {
        for refr in refrs {
            total_refrs += 1;
            let entry = by_base.entry(refr.base_object.0).or_insert_with(|| {
                let info = mc.model_map.get(&refr.base_object);
                let (edid, model, rectype) = match info {
                    Some(i) => (
                        i.edid.clone(),
                        i.model.clone(),
                        String::from_utf8_lossy(&i.record_type.0).to_string(),
                    ),
                    None => (String::new(), String::new(), "NOTINMAP".to_string()),
                };
                let skipped = fo3_engine::types::is_editor_marker_or_effect(&edid, &model);
                let (bodies, nif_ok) = if model.is_empty() {
                    (0, false)
                } else {
                    match cache.get_or_load(&model, &mut vfs) {
                        Ok(nif) => {
                            let cd = fo3_nif::collision::extract_collision_data(&nif);
                            (cd.bodies.len(), true)
                        }
                        Err(_) => (0, false),
                    }
                };
                Agg { edid, model, rectype, count: 0, skipped, bodies, nif_ok }
            });
            entry.count += 1;
            if entry.skipped {
                total_skipped += 1;
            } else if entry.bodies > 0 {
                total_blocking += 1;
            }
        }
    }
    println!(
        "REFRs total={} filter-skipped={} port-blocking (collision, not skipped)={}",
        total_refrs, total_skipped, total_blocking
    );
    let mut rows: Vec<&Agg> = by_base.values().collect();
    rows.sort_by(|a, b| b.count.cmp(&a.count));
    for r in rows.iter().take(80) {
        println!(
            "  x{:<4} skip={:<5} bodies={:<3} nif_ok={:<5} {} [{}] model={}",
            r.count, r.skipped, r.bodies, r.nif_ok, r.edid, r.rectype, r.model
        );
    }
}

/// Marker NIF evidence: dump node flags (AppCulled = bit 0) for the marker
/// glyph NIFs vs a normal visible static. Decides whether the original's
/// marker invisibility is data-driven via NiAVObject flags.
#[test]
fn probe_marker_nif_flags() {
    let Some(mut rig) = build_rig() else { return };
    for path in [
        "meshes\\markers\\markerx.nif",
        "meshes\\markers\\markerxheading.nif",
        "meshes\\furniture\\wallmarker.nif",
        "meshes\\architecture\\megaton\\megatonshackwall1.nif",
    ] {
        let Ok(nif) = rig.nif_cache.get_or_load(path, &mut rig.vfs) else {
            println!("MARKERFLAGS {} LOAD FAIL", path);
            continue;
        };
        let nif = nif.clone();
        println!("MARKERFLAGS {} blocks={}", path, nif.blocks.len());
        for (i, b) in nif.blocks.iter().enumerate() {
            match b {
                fo3_nif::NifBlock::NiNode(n) => println!(
                    "  [{}] NiNode {:?} flags=0x{:08x} appculled={}",
                    i,
                    nif.get_string(n.av.net.name_index).unwrap_or(""),
                    n.av.flags,
                    n.av.flags & 1
                ),
                fo3_nif::NifBlock::NiTriShape(s) => println!(
                    "  [{}] NiTriShape {:?} flags=0x{:08x} appculled={}",
                    i,
                    nif.get_string(s.geom.av.net.name_index).unwrap_or(""),
                    s.geom.av.flags,
                    s.geom.av.flags & 1
                ),
                fo3_nif::NifBlock::NiTriStrips(s) => println!(
                    "  [{}] NiTriStrips {:?} flags=0x{:08x} appculled={}",
                    i,
                    nif.get_string(s.geom.av.net.name_index).unwrap_or(""),
                    s.geom.av.flags,
                    s.geom.av.flags & 1
                ),
                _ => {}
            }
        }
    }
}

/// Bind-pose world positions of the skeleton camera nodes, composed with
/// the same transform convention the renderer uses.
#[test]
fn probe_camera_node_world_pos() {
    let Some(mut rig) = build_rig() else { return };
    fn compose(
        nif: &fo3_nif::NifFile,
        idx: usize,
        parent: glam::Mat4,
        depth: usize,
        target: &str,
    ) -> Option<glam::Vec3> {
        let (name, local, children): (String, glam::Mat4, Vec<i32>) = match &nif.blocks[idx] {
            fo3_nif::NifBlock::NiNode(n) => {
                let rot =
                    glam::Mat3::from_cols_array_2d(&n.av.rotation.m).transpose();
                let m = glam::Mat4::from_translation(glam::Vec3::new(
                    n.av.translation.x,
                    n.av.translation.y,
                    n.av.translation.z,
                )) * glam::Mat4::from_mat3(rot)
                    * glam::Mat4::from_scale(glam::Vec3::splat(n.av.scale));
                (
                    nif.get_string(n.av.net.name_index)
                        .unwrap_or("")
                        .to_string(),
                    m,
                    n.children.clone(),
                )
            }
            fo3_nif::NifBlock::BSFadeNode(f) => {
                let n = &f.node;
                let rot =
                    glam::Mat3::from_cols_array_2d(&n.av.rotation.m).transpose();
                let m = glam::Mat4::from_translation(glam::Vec3::new(
                    n.av.translation.x,
                    n.av.translation.y,
                    n.av.translation.z,
                )) * glam::Mat4::from_mat3(rot)
                    * glam::Mat4::from_scale(glam::Vec3::splat(n.av.scale));
                (
                    nif.get_string(n.av.net.name_index)
                        .unwrap_or("")
                        .to_string(),
                    m,
                    n.children.clone(),
                )
            }
            _ => return None,
        };
        let world = parent * local;
        if name == target {
            let t = world.col(3);
            println!(
                "CAMNODE {} found at depth {} world pos=({:.1}, {:.1}, {:.1})",
                target, depth, t.x, t.y, t.z
            );
            return Some(glam::Vec3::new(t.x, t.y, t.z));
        }
        for c in children {
            if c >= 0 {
                if let Some(p) = compose(nif, c as usize, world, depth + 1, target) {
                    return Some(p);
                }
            }
        }
        None
    }
    for (path, target) in [
        ("meshes\\characters\\_1stperson\\skeleton.nif", "Camera1st"),
        ("meshes\\characters\\_male\\skeleton.nif", "Camera3rd"),
    ] {
        let Ok(nif) = rig.nif_cache.get_or_load(path, &mut rig.vfs) else {
            println!("CAMNODE {} LOAD FAIL", path);
            continue;
        };
        let nif = nif.clone();
        let root = nif
            .blocks
            .iter()
            .position(|b| {
                matches!(b, fo3_nif::NifBlock::NiNode(n) if nif.get_string(n.av.net.name_index) == Some("Scene Root"))
            })
            .unwrap_or(0);
        println!("CAMNODE {} root={}", path, root);
        let found = compose(&nif, root, glam::Mat4::IDENTITY, 0, target);
        println!("CAMNODE {} {} -> {:?}", path, target, found);
    }
}

/// Texture census over every NIF the master context can place:
/// which diffuse paths fail VFS resolution, split by shader model.
#[test]
fn probe_texture_census_megaton() {
    let Some(mut rig) = build_rig() else { return };
    // Load the real scene first so the loader's own eprintln warnings fire
    // (visible with --nocapture) and the texture cache shows what resolved.
    let target = ViewerTarget::World("MegatonWorld".to_string(), None);
    let loaded = load_scene(
        &rig.device,
        &rig.queue,
        &rig.context,
        DATA_DIR,
        &target,
        &mut rig.vfs,
        &rig.master_context,
        &mut rig.nif_cache,
        &mut rig.texture_cache,
        None,
    );
    println!(
        "scene meshes: {}, textures cached: {}",
        loaded.scene.meshes.len(),
        rig.texture_cache.len()
    );

    // Census: every model in the model_map is too broad; restrict to models
    // whose NIF contains a BSShaderTextureSet with a diffuse path that the
    // VFS cannot resolve. Report per-NIF.
    let mut checked_paths: HashSet<String> = HashSet::new();
    let mut failures: Vec<(String, String, bool, bool)> = Vec::new(); // (model, tex, has_bs, has_ni_tex)
    let mut models_seen: HashSet<String> = HashSet::new();
    for info in rig.master_context.model_map.values() {
        if info.model.is_empty() {
            continue;
        }
        let model_path = &info.model;
        if !models_seen.insert(model_path.clone()) {
            continue;
        }
        let Ok(nif) = rig.nif_cache.get_or_load(model_path, &mut rig.vfs) else {
            continue;
        };
        let has_ni_tex = nif
            .header
            .block_types
            .iter()
            .any(|t| t == "NiTexturingProperty" || t == "NiSourceTexture");
        let mut has_bs = false;
        for block in &nif.blocks {
            if let fo3_nif::NifBlock::BSShaderTextureSet(set) = block {
                has_bs = true;
                if !set.textures.is_empty() && !set.textures[0].is_empty() {
                    let norm =
                        fo3_render::scene::normalize_texture_path(&set.textures[0]);
                    if checked_paths.insert(norm.clone()) {
                        if rig.vfs.read(&norm).is_err() {
                            failures.push((model_path.clone(), norm, has_bs, has_ni_tex));
                        }
                    }
                }
            }
        }
    }
    println!(
        "texture census: {} unique diffuse paths checked, {} VFS failures",
        checked_paths.len(),
        failures.len()
    );
    for (m, t, bs, nt) in &failures {
        println!("  FAIL model={} tex={} bs_shader={} ni_texturing={}", m, t, bs, nt);
    }
}

/// Shader-family classification of every model placed in MegatonWorld:
/// which visible REFRs use property types find_texture_paths cannot read
/// (BSEffectShaderProperty / BSShaderNoLightingProperty / NiTexturingProperty).
#[test]
fn probe_megaton_shader_classes() {
    if !Path::new(DATA_DIR).join("Fallout3.esm").exists() {
        return;
    }
    let mc = initialize_master_context(DATA_DIR);
    let mut vfs = initialize_vfs(DATA_DIR);
    let mut cache = NifCache::new();
    let target = ViewerTarget::World("MegatonWorld".to_string(), None);
    let (_reader, cells, _grids) = fo3_engine::loader::find_cells_for_target(DATA_DIR, &target);
    let mut refrs_by_model: HashMap<String, (String, usize, bool)> = HashMap::new();
    for (_cell, refrs, _land) in &cells {
        for refr in refrs {
            let Some(info) = mc.model_map.get(&refr.base_object) else { continue };
            if info.model.is_empty() {
                continue;
            }
            let skipped = fo3_engine::types::is_editor_marker_or_effect(&info.edid, &info.model);
            let e = refrs_by_model
                .entry(info.model.clone())
                .or_insert_with(|| (info.edid.clone(), 0, skipped));
            e.1 += 1;
        }
    }
    let mut class_counts: HashMap<String, usize> = HashMap::new();
    let mut non_pp: Vec<(String, String, usize, String)> = Vec::new();
    for (model, (edid, count, skipped)) in &refrs_by_model {
        if *skipped {
            continue;
        }
        let Ok(nif) = cache.get_or_load(model, &mut vfs) else {
            *class_counts.entry("LOADFAIL".to_string()).or_default() += count;
            continue;
        };
        let types = &nif.header.block_types;
        let has = |t: &str| types.iter().any(|x| x == t);
        let class = if has("BSShaderPPLightingProperty") {
            "PPLighting"
        } else if has("BSEffectShaderProperty") {
            "EffectShader"
        } else if has("BSShaderNoLightingProperty") {
            "NoLighting"
        } else if has("NiTexturingProperty") {
            "NiTexturing"
        } else {
            "None"
        };
        *class_counts.entry(class.to_string()).or_default() += count;
        if class != "PPLighting" {
            non_pp.push((model.clone(), edid.clone(), *count, class.to_string()));
        }
    }
    println!("SHADERCLASS MegatonWorld visible REFRs by shader family: {:?}", class_counts);
    non_pp.sort_by(|a, b| b.2.cmp(&a.2));
    for (m, e, c, cl) in &non_pp {
        println!("  NONPP x{:<3} {:<12} {} [{}]", c, cl, e, m);
    }
}

/// FULL-POPULATION collision census over all 6 ESMs (owner scope 2026-12-04
/// 12:36): every REFR/ACHR/ACRE in every CELL/worldspace. Original side =
/// bhk* bodies extracted from the base object's NIF. Port side = the same
/// extraction minus loader-filter skips, minus adapter conversion drops,
/// minus the invisible-light rule. Marker families are their own class.
#[derive(Clone, Default)]
struct CensusVerdict {
    edid: String,
    model: String,
    rectype: String,
    has_entry: bool,
    orig_bodies: usize,
    port_bodies: usize,
    skipped_filter: bool,
    invisible_rule: bool,
    marker_family: bool,
    nif_load_fail: bool,
    phantom_bodies: usize,
    sensor_layer_bodies: usize,
}

fn census_verdict(
    base: u32,
    mc: &fo3_esm::EsmMasterContext,
    vfs: &mut fo3_vfs::VfsManager,
    cache: &mut fo3_render::NifCache,
    verdicts: &mut HashMap<u32, CensusVerdict>,
    shape_families: &mut HashMap<String, (usize, usize)>,
) -> CensusVerdict {
    if let Some(v) = verdicts.get(&base) {
        return v.clone();
    }
    let mut v = CensusVerdict::default();
    if let Some(info) = mc.model_map.get(&fo3_esm::FormId(base)) {
        v.has_entry = true;
        v.edid = info.edid.clone();
        v.model = info.model.clone();
        v.rectype = String::from_utf8_lossy(&info.record_type.0).to_string();
        v.skipped_filter = fo3_engine::types::is_editor_marker_or_effect(&v.edid, &v.model);
        v.invisible_rule = v.edid.to_ascii_lowercase().contains("invisible");
        v.marker_family = v.edid.to_ascii_lowercase().contains("marker")
            || v.model.to_ascii_lowercase().contains("marker");
        if !v.model.is_empty() {
            match cache.get_or_load(&v.model, vfs) {
                Ok(nif) => {
                    let cd = fo3_nif::collision::extract_collision_data(&nif);
                    v.orig_bodies = cd.bodies.len();
                    let mut converted = 0usize;
                    for body in &cd.bodies {
                        let fam = match &body.shape {
                            fo3_nif::collision::CollisionShape::TriMesh { .. } => "TriMesh",
                            fo3_nif::collision::CollisionShape::Box { .. } => "Box",
                            fo3_nif::collision::CollisionShape::Sphere { .. } => "Sphere",
                            fo3_nif::collision::CollisionShape::Capsule { .. } => "Capsule",
                            fo3_nif::collision::CollisionShape::ConvexHull { .. } => "ConvexHull",
                            _ => "Compound/Other",
                        };
                        let ok = fo3_physics::rigid_body_data_to_rapier(
                            body,
                            glam::Vec3::ZERO,
                            glam::Quat::IDENTITY,
                        )
                        .is_some();
                        let e = shape_families.entry(fam.to_string()).or_default();
                        e.0 += 1;
                        if ok {
                            e.1 += 1;
                            converted += 1;
                        }
                    }
                    // Port model after the 2026-12-04 loader fix: physics is
                    // built for every REFR whose NIF carries bodies, regardless
                    // of the render-side name filter (physics-only items).
                    // skipped_filter / invisible_rule remain render-side info.
                    v.port_bodies = converted;
                    // Undecided-class accounting (owner rule 13:28): count
                    // phantom-sourced bodies and sensor-layer bodies per base
                    // so their global population is data, not impression.
                    {
                        use fo3_nif::NifBlock as NB;
                        let mut p = 0usize;
                        for block in &nif.blocks {
                            let body_idx = match block {
                                NB::BhkCollisionObject(co) | NB::BhkSPCollisionObject(co) => co.body,
                                NB::BhkBlendCollisionObject(bco) => bco.col.body,
                                _ => continue,
                            };
                            if body_idx < 0 || (body_idx as usize) >= nif.blocks.len() { continue; }
                            if matches!(nif.blocks[body_idx as usize], NB::BhkSimpleShapePhantom(_)) {
                                if p < cd.bodies.len() { v.phantom_bodies += 1; }
                            }
                            if p < cd.bodies.len() {
                                if matches!(cd.bodies[p].layer, fo3_nif::Fallout3Layer::Trigger | fo3_nif::Fallout3Layer::AcousticSpace) {
                                    v.sensor_layer_bodies += 1;
                                }
                            }
                            if matches!(nif.blocks[body_idx as usize], NB::BhkRigidBody(_) | NB::BhkRigidBodyT(_) | NB::BhkSimpleShapePhantom(_)) {
                                p += 1;
                            }
                        }
                    }
                }
                Err(_) => {
                    v.nif_load_fail = true;
                }
            }
        }
    }
    verdicts.insert(base, v.clone());
    v
}

#[test]
fn probe_collision_census_full() {
    use fo3_esm::{EsmEntry, EsmReader, LoadOrder};
    if !Path::new(DATA_DIR).join("Fallout3.esm").exists() {
        return;
    }
    let mc = initialize_master_context(DATA_DIR);
    let mut vfs = initialize_vfs(DATA_DIR);
    let mut cache = NifCache::new();
    let lo = LoadOrder::discover(Path::new(DATA_DIR)).expect("load order discovery");
    let mut verdicts: HashMap<u32, CensusVerdict> = HashMap::new();
    let mut shape_families: HashMap<String, (usize, usize)> = HashMap::new();

    #[derive(Default, Clone, Copy)]
    struct Totals {
        refr: usize,
        achr: usize,
        acre: usize,
        orig_collision: usize,
        port_collision: usize,
        missing_filter: usize,
        missing_invisible: usize,
        missing_adapter: usize,
        no_model_entry: usize,
        marker_refrs: usize,
        marker_orig_collision: usize,
        marker_port_collision: usize,
        phantom_bodies: usize,
        sensor_layer_bodies: usize,
    }
    let mut grand = Totals::default();
    let mut missing_by_base: HashMap<u32, (String, String, usize, &'static str)> = HashMap::new();

    for (plugin_idx, plugin) in lo.plugins().iter().enumerate() {
        let path = Path::new(DATA_DIR).join(&plugin.file_name);
        let mut reader = EsmReader::open(&path).expect("esm open");
        let mut t = Totals::default();
        let mut group_stack: Vec<u64> = Vec::new();
        loop {
            let pos = reader.stream_position().unwrap_or(0);
            while group_stack.last().map(|&e| pos >= e).unwrap_or(false) {
                group_stack.pop();
            }
            let entry = match reader.read_next_entry() {
                Ok(Some(e)) => e,
                Ok(None) => break,
                Err(_) => break,
            };
            match entry {
                EsmEntry::Group(g) => {
                    let end = reader.stream_position().unwrap_or(0)
                        + (g.group_size as u64).saturating_sub(24);
                    group_stack.push(end);
                }
                EsmEntry::Record(header, subrecords) => {
                    let tid = header.type_id.0;
                    if tid == *b"REFR" || tid == *b"ACHR" || tid == *b"ACRE" {
                        let Ok(refr) = fo3_esm::RefrRecord::from_record(&header, &subrecords)
                        else {
                            continue;
                        };
                        if tid == *b"ACHR" {
                            t.achr += 1;
                            continue;
                        }
                        if tid == *b"ACRE" {
                            t.acre += 1;
                            continue;
                        }
                        t.refr += 1;
                        let Some(global) = lo.globalize(plugin_idx, refr.base_object) else {
                            continue;
                        };
                        let v = census_verdict(
                            global.0,
                            &mc,
                            &mut vfs,
                            &mut cache,
                            &mut verdicts,
                            &mut shape_families,
                        );
                        if !v.has_entry {
                            t.no_model_entry += 1;
                            continue;
                        }
                        if v.orig_bodies > 0 {
                            t.orig_collision += 1;
                        }
                        if v.port_bodies > 0 {
                            t.port_collision += 1;
                        }
                        t.phantom_bodies += v.phantom_bodies;
                        t.sensor_layer_bodies += v.sensor_layer_bodies;
                        if v.marker_family {
                            t.marker_refrs += 1;
                            if v.orig_bodies > 0 {
                                t.marker_orig_collision += 1;
                            }
                            if v.port_bodies > 0 {
                                t.marker_port_collision += 1;
                            }
                        }
                        if v.orig_bodies > 0 && v.port_bodies == 0 {
                            let reason: &'static str = if v.skipped_filter {
                                t.missing_filter += 1;
                                "loader-filter"
                            } else if v.invisible_rule {
                                t.missing_invisible += 1;
                                "invisible-rule"
                            } else {
                                t.missing_adapter += 1;
                                "adapter-drop"
                            };
                            let e = missing_by_base
                                .entry(global.0)
                                .or_insert_with(|| (v.edid.clone(), v.model.clone(), 0, reason));
                            e.2 += 1;
                        }
                    }
                }
            }
        }
        println!(
            "CENSUS {}: REFR={} ACHR={} ACRE={} orig_collision={} port_collision={} missing_filter={} missing_invisible={} missing_adapter={} no_model_entry={} marker_refrs={} marker_orig_col={} marker_port_col={}",
            plugin.file_name, t.refr, t.achr, t.acre, t.orig_collision, t.port_collision,
            t.missing_filter, t.missing_invisible, t.missing_adapter, t.no_model_entry,
            t.marker_refrs, t.marker_orig_collision, t.marker_port_collision
        );
        grand.refr += t.refr;
        grand.achr += t.achr;
        grand.acre += t.acre;
        grand.orig_collision += t.orig_collision;
        grand.port_collision += t.port_collision;
        grand.missing_filter += t.missing_filter;
        grand.missing_invisible += t.missing_invisible;
        grand.missing_adapter += t.missing_adapter;
        grand.no_model_entry += t.no_model_entry;
        grand.marker_refrs += t.marker_refrs;
        grand.marker_orig_collision += t.marker_orig_collision;
        grand.marker_port_collision += t.marker_port_collision;
        grand.phantom_bodies += t.phantom_bodies;
        grand.sensor_layer_bodies += t.sensor_layer_bodies;
    }
    println!(
        "CENSUS undecided classes (placed instances): phantom_bodies={} sensor_layer_bodies={}",
        grand.phantom_bodies, grand.sensor_layer_bodies
    );
    println!(
        "CENSUS TOTAL: REFR={} ACHR={} ACRE={} orig_collision={} port_collision={} missing_filter={} missing_invisible={} missing_adapter={} no_model_entry={} marker_refrs={} marker_orig_col={} marker_port_col={}",
        grand.refr, grand.achr, grand.acre, grand.orig_collision, grand.port_collision,
        grand.missing_filter, grand.missing_invisible, grand.missing_adapter,
        grand.no_model_entry, grand.marker_refrs, grand.marker_orig_collision,
        grand.marker_port_collision
    );
    println!(
        "CENSUS shape families (bodies across distinct models): {:?}",
        shape_families
    );
    let mut missing: Vec<(&u32, &(String, String, usize, &'static str))> =
        missing_by_base.iter().collect();
    missing.sort_by(|a, b| b.1 .2.cmp(&a.1 .2));
    println!("CENSUS missing bases: {} distinct", missing.len());
    for (fid, (edid, model, count, reason)) in missing.iter().take(60) {
        println!(
            "  MISSING x{:<5} {} base=0x{:08x} {} model={}",
            count, reason, fid, edid, model
        );
    }
}

// ---- Megaton volume-class probe (steer 13:24/13:25): bodies by source class
// (RigidBody / RigidBodyT / SimpleShapePhantom) x Havok layer, world AABBs,
// and the "no visible object" population.
fn shape_local_aabb(shape: &fo3_nif::collision::CollisionShape) -> Option<(glam::Vec3, glam::Vec3)> {
    use fo3_nif::collision::CollisionShape as CS;
    let mut mn = glam::Vec3::splat(f32::INFINITY);
    let mut mx = glam::Vec3::splat(f32::NEG_INFINITY);
    let mut push = |p: [f32; 3]| {
        let v = glam::Vec3::new(p[0], p[1], p[2]);
        mn = mn.min(v);
        mx = mx.max(v);
    };
    match shape {
        CS::TriMesh { vertices, .. } | CS::ConvexHull { vertices, .. } => {
            if vertices.is_empty() { return None; }
            for v in vertices { push(*v); }
        }
        CS::Box { half_extents, center, .. } => {
            push([center[0] - half_extents[0], center[1] - half_extents[1], center[2] - half_extents[2]]);
            push([center[0] + half_extents[0], center[1] + half_extents[1], center[2] + half_extents[2]]);
        }
        CS::Sphere { center, radius, .. } => {
            push([center[0] - radius, center[1] - radius, center[2] - radius]);
            push([center[0] + radius, center[1] + radius, center[2] + radius]);
        }
        CS::Capsule { p1, p2, radius, .. } => {
            for p in [p1, p2] {
                push([p[0] - radius, p[1] - radius, p[2] - radius]);
                push([p[0] + radius, p[1] + radius, p[2] + radius]);
            }
        }
        CS::Compound(children) => {
            let mut any = false;
            for s in children {
                if let Some((cmn, cmx)) = shape_local_aabb(s) {
                    push([cmn.x, cmn.y, cmn.z]);
                    push([cmx.x, cmx.y, cmx.z]);
                    any = true;
                }
            }
            if !any { return None; }
        }
        _ => return None,
    }
    Some((mn, mx))
}

#[test]
fn probe_megaton_volume_classes() {
    use fo3_nif::NifBlock;
    use std::collections::HashMap;
    if !Path::new(DATA_DIR).join("Fallout3.esm").exists() {
        return;
    }
    let mc = initialize_master_context(DATA_DIR);
    let mut vfs = initialize_vfs(DATA_DIR);
    let mut cache = NifCache::new();
    let target = ViewerTarget::World("MegatonWorld".to_string(), None);
    let (_reader, cells, _grids) = fo3_engine::loader::find_cells_for_target(DATA_DIR, &target);

    // Per-NIF walk: (source_class, layer_id) per collision object, in the same
    // block order extract_collision_data pushes bodies.
    struct NifWalk {
        classes: Vec<(String, u32)>, // per extracted body, aligned with cd.bodies when possible
        bodies: Vec<fo3_nif::collision::RigidBodyData>,
        has_visible_geometry: bool,
        desync: bool,
    }
    let mut walk_cache: HashMap<String, NifWalk> = HashMap::new();

    let mut class_counts: HashMap<String, usize> = HashMap::new();
    let mut layer_by_class: HashMap<(String, u32), usize> = HashMap::new();
    let mut refrs_with_volume_bodies = 0usize;
    let mut volume_bodies = 0usize;
    let mut total_bodies = 0usize;
    let mut no_visible_bodies = 0usize;
    let mut no_visible_by_class: HashMap<String, usize> = HashMap::new();
    let mut offenders: Vec<(f32, String)> = Vec::new();

    const QUERY_LAYERS: [u32; 12] = [12, 21, 22, 23, 31, 33, 34, 35, 36, 37, 38, 39]; // Trigger, AcousticSpace, ActorZone, ProjectileZone, AvoidBox, CameraSphere, DoorDetection, CameraPick, ItemPick, LineOfSight, PathPick, CustomPick1 (+40 CustomPick2 checked inline)

    for (_cell, refrs, _land) in &cells {
        for refr in refrs {
            let Some(info) = mc.model_map.get(&refr.base_object) else { continue };
            if info.model.is_empty() { continue; }
            let model_key = info.model.clone();
            if !walk_cache.contains_key(&model_key) {
                let walk = match cache.get_or_load(&info.model, &mut vfs) {
                    Ok(nif) => {
                        let cd = fo3_nif::collision::extract_collision_data(&nif);
                        let mut classes: Vec<(String, u32)> = Vec::new();
                        for block in &nif.blocks {
                            let body_idx = match block {
                                NifBlock::BhkCollisionObject(co) | NifBlock::BhkSPCollisionObject(co) => co.body,
                                NifBlock::BhkBlendCollisionObject(bco) => bco.col.body,
                                _ => continue,
                            };
                            if body_idx < 0 || (body_idx as usize) >= nif.blocks.len() { continue; }
                            let (cls, layer) = match &nif.blocks[body_idx as usize] {
                                NifBlock::BhkRigidBody(rb) => ("RigidBody", rb.world_obj.havok_filter_layer as u32),
                                NifBlock::BhkRigidBodyT(rbt) => ("RigidBodyT", rbt.world_obj.havok_filter_layer as u32),
                                NifBlock::BhkSimpleShapePhantom(p) => ("Phantom", p.common.havok_filter_layer as u32),
                                _ => continue,
                            };
                            classes.push((cls.to_string(), layer));
                        }
                        let has_visible_geometry = nif.blocks.iter().any(|b| matches!(b, NifBlock::NiTriShape(_) | NifBlock::NiTriStrips(_)));
                        let desync = classes.len() != cd.bodies.len();
                        NifWalk { classes, bodies: cd.bodies, has_visible_geometry, desync }
                    }
                    Err(_) => NifWalk { classes: Vec::new(), bodies: Vec::new(), has_visible_geometry: false, desync: false },
                };
                walk_cache.insert(model_key.clone(), walk);
            }
            let walk = &walk_cache[&model_key];
            let skipped = fo3_engine::types::is_editor_marker_or_effect(&info.edid, &info.model);
            let world = fo3_gamebryo_core::NiTransform::from_euler_xyz(glam::Vec3::new(refr.position[0], refr.position[1], refr.position[2]), glam::Vec3::new(refr.rotation[0], refr.rotation[1], refr.rotation[2]), refr.scale).to_mat4();
            let mut refr_has_volume = false;
            for (i, body) in walk.bodies.iter().enumerate() {
                total_bodies += 1;
                let (cls, layer) = walk.classes.get(i).cloned().unwrap_or_else(|| ("?".into(), 999));
                *class_counts.entry(cls.clone()).or_default() += 1;
                *layer_by_class.entry((cls.clone(), layer)).or_default() += 1;
                let is_volume = cls == "Phantom" || QUERY_LAYERS.contains(&layer) || layer == 40;
                if is_volume {
                    volume_bodies += 1;
                    refr_has_volume = true;
                }
                if skipped || !walk.has_visible_geometry {
                    no_visible_bodies += 1;
                    *no_visible_by_class.entry(cls.clone()).or_default() += 1;
                }
                if let Some((lmn, lmx)) = shape_local_aabb(&body.shape) {
                    let bq = glam::Quat::from_array(body.rotation);
                    let corners = [
                        glam::Vec3::new(lmn.x, lmn.y, lmn.z), glam::Vec3::new(lmx.x, lmn.y, lmn.z),
                        glam::Vec3::new(lmn.x, lmx.y, lmn.z), glam::Vec3::new(lmn.x, lmn.y, lmx.z),
                        glam::Vec3::new(lmx.x, lmx.y, lmn.z), glam::Vec3::new(lmn.x, lmx.y, lmx.z),
                        glam::Vec3::new(lmx.x, lmn.y, lmx.z), glam::Vec3::new(lmx.x, lmx.y, lmx.z),
                    ];
                    let mut wmn = glam::Vec3::splat(f32::INFINITY);
                    let mut wmx = glam::Vec3::splat(f32::NEG_INFINITY);
                    for c in corners {
                        let p = bq * c + glam::Vec3::new(body.translation[0], body.translation[1], body.translation[2]);
                        let w = world.transform_point3(p);
                        wmn = wmn.min(w);
                        wmx = wmx.max(w);
                    }
                    let ext = wmx - wmn;
                    let max_ext = ext.x.max(ext.y).max(ext.z);
                    if max_ext > 900.0 {
                        offenders.push((max_ext, format!(
                            "refr=0x{:08X} base={} model={} class={} layer={} centre=({:.0},{:.0},{:.0}) ext=({:.0},{:.0},{:.0}) visible_geom={} skipped={}",
                            refr.form_id.0, info.edid, info.model, cls, layer,
                            (wmn.x + wmx.x) / 2.0, (wmn.y + wmx.y) / 2.0, (wmn.z + wmx.z) / 2.0,
                            ext.x, ext.y, ext.z, walk.has_visible_geometry, skipped)));
                    }
                }
            }
            if refr_has_volume { refrs_with_volume_bodies += 1; }
        }
    }

    println!("=== MEGATON VOLUME-CLASS CENSUS ===");
    println!("total bodies (placed instances): {}", total_bodies);
    let mut cc: Vec<_> = class_counts.iter().collect();
    cc.sort_by(|a, b| b.1.cmp(a.1));
    for (k, v) in &cc { println!("  class {}: {}", k, v); }
    println!("volume-class bodies (phantom or query/sensor layer): {}", volume_bodies);
    println!("refrs carrying >=1 volume body: {}", refrs_with_volume_bodies);
    println!("bodies with no visible object (name-filtered or geometry-less NIF): {}", no_visible_bodies);
    for (k, v) in &no_visible_by_class { println!("  no-visible class {}: {}", k, v); }
    let mut lb: Vec<_> = layer_by_class.iter().collect();
    lb.sort_by(|a, b| b.1.cmp(a.1));
    for ((cls, layer), v) in &lb { println!("  {} layer {}: {}", cls, layer, v); }
    let desyncs = walk_cache.values().filter(|w| w.desync).count();
    println!("nifs with class/body desync: {} / {}", desyncs, walk_cache.len());
    offenders.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    println!("--- largest bodies (max extent > 900) : {} ---", offenders.len());
    for (_, line) in offenders.iter().take(30) { println!("  {}", line); }
}

// ---- Single-NIF dump: MegatonRampTurn90Reg (wireframe offender) ----
#[test]
fn probe_ramp_nif_dump() {
    use fo3_nif::NifBlock;
    use std::collections::HashMap;
    if !Path::new(DATA_DIR).join("Fallout3.esm").exists() {
        return;
    }
    let mut vfs = initialize_vfs(DATA_DIR);
    let mut cache = NifCache::new();
    let nif = cache.get_or_load("Architecture\\Megaton\\MegatonRampTurn90Reg.NIF", &mut vfs).expect("load ramp nif");

    // parent map from node children
    let mut parent: HashMap<usize, usize> = HashMap::new();
    for (i, b) in nif.blocks.iter().enumerate() {
        let children: Vec<i32> = match b {
            NifBlock::NiNode(n) => n.children.clone(),
            _ => Vec::new(),
        };
        for c in children {
            if c >= 0 { parent.insert(c as usize, i); }
        }
    }
    let node_name = |i: usize| -> String {
        let idx = match &nif.blocks[i] {
            NifBlock::NiNode(n) => Some(n.av.net.name_index),
            NifBlock::NiTriShape(s) => Some(s.geom.av.net.name_index),
            NifBlock::NiTriStrips(s) => Some(s.geom.av.net.name_index),
            _ => None,
        };
        idx.and_then(|x| nif.get_string(x)).unwrap_or("").to_string()
    };
    let node_transform = |i: usize| -> Option<(glam::Vec3, f32)> {
        let av = match &nif.blocks[i] {
            NifBlock::NiNode(n) => Some(&n.av),
            NifBlock::NiTriShape(s) => Some(&s.geom.av),
            NifBlock::NiTriStrips(s) => Some(&s.geom.av),
            _ => None,
        };
        av.map(|a| (glam::Vec3::new(a.translation.x, a.translation.y, a.translation.z), a.scale))
    };

    println!("=== MegatonRampTurn90Reg.NIF: {} blocks ===", nif.blocks.len());
    for (i, b) in nif.blocks.iter().enumerate() {
        let ty = &nif.header.block_types[nif.header.block_type_indices[i] as usize];
        if ty.starts_with("bhk") || ty.starts_with("hk") || ty == "NiNode" || ty.starts_with("NiTri") {
            let mut chain = Vec::new();
            let mut cur = i;
            let mut scale_prod = 1.0f32;
            while let Some(&p) = parent.get(&cur) {
                if let Some((t, s)) = node_transform(p) {
                    chain.push(format!("#{} '{}' t=({:.1},{:.1},{:.1}) scale={:.3}", p, node_name(p), t.x, t.y, t.z, s));
                    scale_prod *= s;
                }
                cur = p;
            }
            println!("block #{} {} name='{}' parents(root-last): {:?} scale_prod={:.3}", i, ty, node_name(i), chain, scale_prod);
        }
        match b {
            NifBlock::HkPackedNiTriStripsData(d) => {
                let (mut mn, mut mx) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
                for v in &d.vertices {
                    for k in 0..3 { mn[k] = mn[k].min(v[k]); mx[k] = mx[k].max(v[k]); }
                }
                println!("  hkPackedNiTriStripsData #{}: {} verts raw bounds min=({:.2},{:.2},{:.2}) max=({:.2},{:.2},{:.2}) ext=({:.2},{:.2},{:.2})", i, d.vertices.len(), mn[0], mn[1], mn[2], mx[0], mx[1], mx[2], mx[0]-mn[0], mx[1]-mn[1], mx[2]-mn[2]);
            }
            NifBlock::NiTriStripsData(d) => {
                let (mut mn, mut mx) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
                for v in &d.common.vertices {
                    let p = [v.x, v.y, v.z];
                    for k in 0..3 { mn[k] = mn[k].min(p[k]); mx[k] = mx[k].max(p[k]); }
                }
                println!("  NiTriStripsData #{}: {} verts local bounds ext=({:.1},{:.1},{:.1})", i, d.common.vertices.len(), mx[0]-mn[0], mx[1]-mn[1], mx[2]-mn[2]);
            }
            NifBlock::NiTriShapeData(d) => {
                let (mut mn, mut mx) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
                for v in &d.common.vertices {
                    let p = [v.x, v.y, v.z];
                    for k in 0..3 { mn[k] = mn[k].min(p[k]); mx[k] = mx[k].max(p[k]); }
                }
                println!("  NiTriShapeData #{}: {} verts local bounds ext=({:.1},{:.1},{:.1})", i, d.common.vertices.len(), mx[0]-mn[0], mx[1]-mn[1], mx[2]-mn[2]);
            }
            _ => {}
        }
    }
    let cd = fo3_nif::collision::extract_collision_data(&nif);
    for (bi, body) in cd.bodies.iter().enumerate() {
        if let Some((mn, mx)) = shape_local_aabb(&body.shape) {
            println!("extracted body {}: layer={:?} shape AABB ext=({:.1},{:.1},{:.1}) centre=({:.1},{:.1},{:.1})", bi, body.layer, mx.x-mn.x, mx.y-mn.y, mx.z-mn.z, (mx.x+mn.x)/2.0, (mx.y+mn.y)/2.0, (mx.z+mn.z)/2.0);
            // Regression (2026-12-04): bhkNiTriStripsShape must NOT be inflated
            // by HAVOK_SCALE. The visible geometry of this NIF spans ~473 units;
            // any extracted body beyond 700 horizontal units is the x7 ghost bug.
            assert!(mx.x - mn.x < 700.0 && mx.y - mn.y < 700.0, "body {} inflated: ext=({:.1},{:.1})", bi, mx.x - mn.x, mx.y - mn.y);
        } else {
            println!("extracted body {}: layer={:?} shape AABB n/a", bi, body.layer);
        }
    }
    // REFR scale of the offender instance
    let mc = initialize_master_context(DATA_DIR);
    let _ = &mc;
    let target = ViewerTarget::World("MegatonWorld".to_string(), None);
    let (_r, cells, _g) = fo3_engine::loader::find_cells_for_target(DATA_DIR, &target);
    for (_cell, refrs, _land) in &cells {
        for refr in refrs {
            if refr.form_id.0 == 0x00014AAF {
                println!("offender REFR 0x00014AAF: pos=({:.1},{:.1},{:.1}) rot=({:.3},{:.3},{:.3}) scale={:.3}", refr.position[0], refr.position[1], refr.position[2], refr.rotation[0], refr.rotation[1], refr.rotation[2], refr.scale);
            }
        }
    }
}
