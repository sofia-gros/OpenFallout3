//! CG02 写真撮影 (80 -> 90 -> 100) 本番トリガー通貫・GetHeadingAngle 方位整合・ダイナー座席/カウンター経路の回帰テスト。
//!
//! 手動 `fire_block` を一切使わず、`setup_scripts_for_cell` が登録した XPRM トリガーと
//! 本番 `update_triggers(&scene)`・`sync_script_ref_positions(&scene)` のみで検証する。

use std::collections::HashMap;
use std::io::Cursor;
use std::path::Path;
use std::sync::Arc;

use fo3_engine::renderer_backend::RendererBackend;
use fo3_engine::sound::{SharedPlayback, SoundOutput};
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;
use fo3_esm::{EsmMasterContext, EsmReader, FormId, GmstValue};
use fo3_nif::{NifBlock, NifFile};
use fo3_vfs::VfsManager;
use glam::{Mat3, Vec3};

fn data_dir() -> String {
    std::env::var("FO3_DATA_DIR")
        .unwrap_or_else(|_| r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data".to_string())
}

fn open_vfs(dd: &str) -> Option<VfsManager> {
    if !Path::new(&format!("{dd}/Fallout - Meshes.bsa")).exists() {
        return None;
    }
    let mut vfs = VfsManager::new();
    for name in [
        "Fallout - Meshes.bsa",
        "Fallout - Textures.bsa",
        "Fallout - Misc.bsa",
    ] {
        vfs.add_bsa(fo3_bsa::BsaArchive::open(Path::new(&format!("{dd}/{name}"))).ok()?);
    }
    Some(vfs)
}

struct NullSound;
impl SoundOutput for NullSound {
    fn play_sound_file(
        &mut self,
        _: &str,
        _: &mut VfsManager,
        _: bool,
    ) -> Option<(Option<f32>, SharedPlayback)> {
        None
    }
}

struct NoopScene {
    actors: Vec<fo3_render::RenderActorInstance>,
    meshes: Vec<fo3_render::RenderMesh>,
    ranges: Vec<std::ops::Range<usize>>,
}
impl RendererBackend for NoopScene {
    fn actors(&self) -> &[fo3_render::RenderActorInstance] { &self.actors }
    fn actors_mut(&mut self) -> &mut Vec<fo3_render::RenderActorInstance> { &mut self.actors }
    fn meshes(&self) -> &[fo3_render::RenderMesh] { &self.meshes }
    fn meshes_mut(&mut self) -> &mut Vec<fo3_render::RenderMesh> { &mut self.meshes }
    fn actors_and_meshes_mut(&mut self) -> (&mut Vec<fo3_render::RenderActorInstance>, &mut Vec<fo3_render::RenderMesh>) {
        (&mut self.actors, &mut self.meshes)
    }
    fn refr_mesh_ranges(&self) -> &[std::ops::Range<usize>] { &self.ranges }
    fn add_actor(&mut self, _: &wgpu::Device, _: &wgpu::Queue, _: &fo3_render::RenderContext, _: &mut VfsManager, _: u32, _: u32, _: &str, _: &fo3_gamebryo_core::NiTransform, _: Arc<NifFile>, _: Vec<Arc<NifFile>>, _: Option<Arc<NifFile>>, _: Option<Arc<fo3_render::animation::AnimationClip>>, _: &mut HashMap<String, fo3_render::GpuTexture>, _: Option<[u8; 3]>, _: bool, _: Option<&fo3_render::GpuTexture>, _: Option<&fo3_render::GpuTexture>, _: Option<&fo3_render::GeometryMorph>, _: Option<&[f32]>, _: Option<&[f32]>, _: &[Option<Arc<fo3_render::TriModel>>], _: Option<u32>) -> usize { unimplemented!() }
    fn add_animated_static(&mut self, _: &wgpu::Device, _: &wgpu::Queue, _: &fo3_render::RenderContext, _: &mut VfsManager, _: u32, _: u32, _: &str, _: &fo3_gamebryo_core::NiTransform, _: Arc<NifFile>, _: Option<Arc<fo3_render::animation::AnimationClip>>, _: &mut HashMap<String, fo3_render::GpuTexture>, _: Option<u32>) -> usize { unimplemented!() }
    fn append(&mut self, _: fo3_render::RenderScene) { unimplemented!() }
    fn unload_cell(&mut self, _: u32) -> Vec<usize> { unimplemented!() }
    fn update_animated_skins_multi_parts(&mut self, _: &wgpu::Device, _: &wgpu::Queue, _: &[&NifFile], _: &HashMap<String, glam::Mat4>) { unimplemented!() }
    fn update_animated_rigid_meshes(&mut self, _: &wgpu::Queue, _: &HashMap<String, glam::Mat4>) { unimplemented!() }
}

fn gmst_f(master: &EsmMasterContext, key: &str) -> f32 {
    match master
        .gmst_map
        .get(&key.to_ascii_uppercase())
        .or_else(|| master.gmst_map.get(key))
    {
        Some(GmstValue::Float(v)) => *v,
        _ => 0.0,
    }
}

#[test]
fn cg02_photo_advances_via_real_trigger_and_diner_booth_seats_resolve_inward() {
    let dd = data_dir();
    let esm = format!("{dd}/Fallout3.esm");
    if !Path::new(&esm).exists() {
        return;
    }
    let Some(mut vfs) = open_vfs(&dd) else { return };
    let mut reader = EsmReader::open(Path::new(&esm)).expect("open esm");
    let master = Arc::new(EsmMasterContext::load_from_reader(&mut reader).expect("load master"));
    let (_, refrs, _) = reader
        .find_cell_by_edid("Vault101d")
        .expect("scan")
        .expect("Vault101d");

    let cg02 = FormId(0x00014E84);
    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = fo3_engine::combat::CombatResolver::from_master(&master);
    let radio_manager = fo3_engine::radio::RadioManager::new(&master);
    let anim = fo3_engine::anim::AnimState::new(&GameTarget::Cell("Vault101d".to_string()), &mut vfs);
    let player = fo3_engine::player::PlayerController::new(
        1.0,
        Vec3::ZERO,
        fo3_physics::RapierPhysicsWorld::new(),
    );
    let mut game = GameState {
        vm,
        dispatcher,
        master_context: master.clone(),
        vfs,
        data_dir: dd,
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
    };
    for (_, nm) in &master.navm_map {
        if nm.cell_form_id == Some(FormId(0x00028138)) {
            game.nav_graph.add_navmesh(nm);
        }
    }
    let placements: Vec<_> = refrs
        .iter()
        .map(|r| (r.form_id.0, r.position, r.rotation, r.base_object.0))
        .collect();
    game.ai.replace_refr_details(&placements);
    let positions: Vec<_> = refrs.iter().map(|r| (r.form_id.0, r.position)).collect();
    game.ai.replace_refr_positions(&positions);
    game.refrs_by_cell
        .insert(0x00028138, refrs.iter().map(|r| r.form_id.0).collect());
    game.setup_scripts_for_cell("Vault101d", &[]);

    assert!(game.ai.trigger_volumes.iter().any(|t| t.refr == FormId(0x00060C81)));
    assert!(game.ai.trigger_volumes.iter().any(|t| t.refr == FormId(0x000C6DE2)));

    // GetHeadingAngle 整合: Jonas 方向は ~0°、逆方向は ~±180°
    let trig_pos = Vec3::new(1653.6594, -12603.804, 7100.0);
    let jonas_pos = Vec3::new(1436.0415, -12680.383, 7040.0);
    let to_jonas = jonas_pos - trig_pos;
    let yaw_facing = to_jonas.y.atan2(to_jonas.x);
    let scene = NoopScene { actors: vec![], meshes: vec![], ranges: vec![] };
    game.player.character_controller.position =
        trig_pos + Vec3::new(0.0, 0.0, game.player.character_controller.feet_offset());
    game.player.player_camera.yaw = yaw_facing;
    game.sync_script_ref_positions(&scene);
    let bearing = (jonas_pos.x - trig_pos.x).atan2(jonas_pos.y - trig_pos.y).to_degrees();
    let cur_z = game.vm.world_state.ref_angles[&FormId(0x14)][2];
    assert!((bearing - cur_z).abs() < 0.5, "bearing={bearing} cur_z={cur_z}");

    // CG02 80 -> 90 -> 100 (手動 fire_block なし、本番 update_triggers のみ)
    let dad_refr = refrs.iter().find(|r| r.edid.eq_ignore_ascii_case("CG02DadREF")).expect("dad");
    let jonas_refr = refrs.iter().find(|r| r.edid.eq_ignore_ascii_case("CG02JonasREF")).expect("jonas");
    let dad_wait = Vec3::new(1644.8309, -12669.219, 7040.0);
    game.ai.register_actor(dad_refr.form_id, dad_refr.base_object, &master);
    game.ai.register_actor(jonas_refr.form_id, jonas_refr.base_object, &master);
    game.vm.disabled_objects.remove(&dad_refr.form_id);
    game.vm.disabled_objects.remove(&jonas_refr.form_id);
    game.vm.set_stage(cg02, 80);

    // NavMesh 終端補正: 三角形重心 (tri 229: 1674.7, -12656.0) ではなくマーカー座標へ届くこと
    let mut nav_pos = HashMap::new();
    nav_pos.insert(dad_refr.form_id, Vec3::new(1438.7, -12631.7, 7040.0));
    nav_pos.insert(jonas_refr.form_id, jonas_pos);
    nav_pos.insert(FormId(0x14), trig_pos);
    game.ai.update(&mut game.vm, &master, &game.nav_graph, &nav_pos);
    let dad_last = game.ai.actors[&dad_refr.form_id]
        .current_path
        .as_ref()
        .and_then(|p| p.points.last().copied())
        .expect("dad nav path");
    assert!(
        (dad_last.x - dad_wait.x).hypot(dad_last.y - dad_wait.y) <= 2.0,
        "dad final waypoint must reach marker: got={dad_last:?} expected={dad_wait:?}"
    );
    // テスト後半のトリガー検証へ戻るため、経路算出アンカーを待機マーカー位置でリセットする
    if let Some(st) = game.ai.actors.get_mut(&dad_refr.form_id) {
        st.current_path = None;
        st.path_for = None;
    }

    // 10歳スケール (0.80) の実物理カプセルで、XSCL=0.5 適用済みの CrateLarge01 群が
    // 両 CG02PlayerPictureTrigger (0x00060C81 / 0x000C6DE2) を塞がないことを確認する
    let crate_bytes = game
        .vfs
        .read(r"meshes\clutter\crate\cratelarge01.nif")
        .expect("CrateLarge01.NIF");
    let crate_nif = NifFile::read(&mut Cursor::new(&crate_bytes)).expect("parse crate nif");
    let crate_col = fo3_nif::collision::extract_collision_data(&crate_nif);
    let mut phys = fo3_physics::RapierPhysicsWorld::new();
    let crate_ids = [FormId(0x0009DA14), FormId(0x0009DA1A), FormId(0x0009DA17)];
    for cid in crate_ids {
        let r = refrs.iter().find(|r| r.form_id == cid).expect("crate refr");
        assert!((r.scale - 0.5).abs() < 1e-3, "expected XSCL=0.5 for {cid:?}, got {}", r.scale);
        let xf = fo3_gamebryo_core::NiTransform::from_euler_xyz(
            Vec3::from_array(r.position),
            Vec3::from_array(r.rotation),
            r.scale,
        );
        let scaled = crate_col.scaled(xf.scale);
        phys.add_nif_collision(
            &scaled,
            xf.translation,
            glam::Quat::from_mat3(&xf.rotation),
        );
    }
    let mut unscaled_phys = fo3_physics::RapierPhysicsWorld::new();
    for cid in crate_ids {
        let r = refrs.iter().find(|r| r.form_id == cid).expect("crate refr");
        let xf = fo3_gamebryo_core::NiTransform::from_euler_xyz(
            Vec3::from_array(r.position),
            Vec3::from_array(r.rotation),
            r.scale,
        );
        unscaled_phys.add_nif_collision(
            &crate_col,
            xf.translation,
            glam::Quat::from_mat3(&xf.rotation),
        );
    }
    for (tv_id, target) in [
        (FormId(0x00060C81), Vec3::new(1653.6594, -12603.804, 7040.0)),
        (FormId(0x000C6DE2), Vec3::new(1651.609, -12748.505, 7040.0)),
    ] {
        let tv = game.ai.trigger_volumes.iter().find(|t| t.refr == tv_id).expect("tv");
        let mut cc = fo3_physics::RapierCharacterController::new(Vec3::new(1644.8, -12669.2, 7104.0));
        cc.resize_to_scale(0.80);
        cc.position.z = 7040.0 + cc.feet_offset();
        let step_dir = Vec3::new(target.x - cc.position.x, target.y - cc.position.y, 0.0).normalize();
        let dist = (target.x - cc.position.x).hypot(target.y - cc.position.y);
        let steps = (dist / 4.0).ceil() as usize + 5;
        for _ in 0..steps {
            let delta = step_dir * 4.0;
            fo3_engine::physics_backend::PhysicsBackend::move_character(&phys, &mut cc, 0.02, delta);
        }
        assert!(
            tv.intersects(cc.feet_position(), 2.0 * cc.feet_offset(), cc.radius),
            "age-10 player must reach trigger 0x{:08X} with XSCL=0.5 crates: feet={:?}",
            tv_id.0,
            cc.feet_position()
        );

        let mut blocked_cc = fo3_physics::RapierCharacterController::new(Vec3::new(1644.8, -12669.2, 7104.0));
        blocked_cc.resize_to_scale(0.80);
        blocked_cc.position.z = 7040.0 + blocked_cc.feet_offset();
        for _ in 0..steps {
            let delta = step_dir * 4.0;
            fo3_engine::physics_backend::PhysicsBackend::move_character(
                &unscaled_phys,
                &mut blocked_cc,
                0.02,
                delta,
            );
        }
        assert!(
            !tv.intersects(
                blocked_cc.feet_position(),
                2.0 * blocked_cc.feet_offset(),
                blocked_cc.radius
            ),
            "sanity: unscaled crate colliders must block trigger 0x{:08X}",
            tv_id.0
        );
    }

    // LooseTakePhotoA (0x00059C6F) が 2 つの ANIO (aoCamera.NIF + CameraFlash.NIF) を持ち、
    // 両方の Prn ボーンが Bip01 L Hand であること
    let photo_idle = FormId(0x00059C6F);
    let anios = master.anio_by_idle.get(&photo_idle).expect("photo idle anios");
    assert!(
        anios.iter().any(|p| p.eq_ignore_ascii_case(r"AnimObjects\aoCamera.NIF")),
        "missing aoCamera.NIF in {anios:?}"
    );
    assert!(
        anios.iter().any(|p| p.eq_ignore_ascii_case(r"AnimObjects\CameraFlash.NIF")),
        "missing CameraFlash.NIF in {anios:?}"
    );
    for rel in [r"meshes\animobjects\aocamera.nif", r"meshes\animobjects\cameraflash.nif"] {
        let bytes = game.vfs.read(rel).expect("anio nif");
        let nif = NifFile::read(&mut Cursor::new(&bytes)).expect("parse anio nif");
        assert_eq!(
            fo3_render::find_attach_bone_name(&nif).as_deref(),
            Some("Bip01 L Hand"),
            "unexpected Prn bone for {rel}"
        );
    }

    // 実機同等の床面 Z=7040.0 + 10歳スケール (0.80) で 80 -> 90 -> 95 -> 98 -> 100 を確認
    game.player.character_controller.resize_to_scale(0.80);
    game.player.character_controller.position = Vec3::new(
        trig_pos.x,
        trig_pos.y,
        7040.0 + game.player.character_controller.feet_offset(),
    );
    let mut actor_pos = HashMap::new();
    actor_pos.insert(dad_refr.form_id, dad_wait);
    actor_pos.insert(jonas_refr.form_id, jonas_pos);
    actor_pos.insert(FormId(0x14), Vec3::new(trig_pos.x, trig_pos.y, 7040.0));
    let mut null_sound = NullSound;
    let mut dummy_vfs = VfsManager::new();
    let mut saw_photo_idle = false;
    for _ in 0..400 {
        game.sync_script_ref_positions(&scene);
        game.vm.world_state.ref_positions.insert(jonas_refr.form_id, actor_pos[&jonas_refr.form_id].to_array());
        game.vm.world_state.ref_positions.insert(dad_refr.form_id, actor_pos[&dad_refr.form_id].to_array());
        game.ai.update(&mut game.vm, &master, &game.nav_graph, &actor_pos);
        game.dispatch_package_completions();
        game.update_triggers(&scene);
        game.sound_engine.update(0.05, &mut game.vm, &master, &mut dummy_vfs, &mut null_sound);
        if game
            .vm
            .idle_play_requests
            .iter()
            .any(|(fid, edid)| *fid == jonas_refr.form_id && edid.eq_ignore_ascii_case("LooseTakePhotoA"))
        {
            saw_photo_idle = true;
        }
        game.update_scripts(0.05);
        if game.vm.quest_manager.get_stage(cg02) >= 100 {
            break;
        }
    }
    assert!(saw_photo_idle, "Stage 90 SayTo must enqueue LooseTakePhotoA for CG02JonasREF");
    assert_eq!(game.vm.quest_manager.get_stage(cg02), 100);

    // ダイナーブース (CG02ButchChairREF 0x000960D1) の m[0] 着席座標が進入点より内側にあること
    let booth = refrs.iter().find(|r| r.form_id == FormId(0x000960D1)).expect("booth");
    let model = &master.model_map[&booth.base_object].model;
    let path = format!("meshes\\{}", model.replace('/', "\\"));
    let bytes = game.vfs.read(&path).expect("booth nif");
    let nif = NifFile::read(&mut Cursor::new(&bytes)).expect("parse booth");
    let bsm = nif
        .blocks
        .iter()
        .find_map(|b| match b {
            NifBlock::BSFurnitureMarker(m) => Some(m),
            _ => None,
        })
        .expect("BSFurnitureMarker");
    let m0 = bsm.positions[0];
    let base_rot = fo3_gamebryo_core::NiTransform::from_euler_xyz(
        Vec3::from(booth.position),
        Vec3::from(booth.rotation),
        1.0,
    )
    .rotation;
    let entry_pos = Vec3::from(booth.position) + base_rot * Vec3::new(m0.offset.x, m0.offset.y, m0.offset.z);
    let entry_rot = base_rot * Mat3::from_rotation_z(-m0.orientation_radians());
    let dx = gmst_f(&master, &format!("fFurnitureMarker{:02}DeltaX", m0.position_ref_1));
    let dy = gmst_f(&master, &format!("fFurnitureMarker{:02}DeltaY", m0.position_ref_1));
    let dz = gmst_f(&master, &format!("fFurnitureMarker{:02}DeltaZ", m0.position_ref_1));
    let seat_adult = entry_pos + entry_rot * Vec3::new(dx, dy, 0.0);
    let seat_child = entry_pos + entry_rot * Vec3::new(dx, dy, (0.7 - 1.0) * dz);
    let center = Vec3::from(booth.position);
    assert!(
        (seat_adult.x - center.x).abs() < (entry_pos.x - center.x).abs(),
        "adult seat must be inward from entry: entry={entry_pos:?} seat={seat_adult:?} center={center:?}"
    );
    assert!(seat_child.z > seat_adult.z, "child scale=0.7 seat Z must be raised above adult");
}
