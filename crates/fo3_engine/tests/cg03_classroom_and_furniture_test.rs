//! CG03 (GOAT 試験当日) 教室進行・家具マーカー・プロジェクター壁・発話停止の回帰テスト。
//!
//! 根拠: 実データ `Fallout3.esm` + `Fallout - Meshes.bsa` + `OpenFallout3-source`:
//! - `FUN_00527950` (`DisablePlayerControls` 既定 `[1,1,1,0,0,0,0]`)
//! - `FUN_00527870` (`EnablePlayerControls` 既定 `[1,1,1,1,1,1,1]`)
//! - `VRmWallScreen01.NIF` (`0x000705A7`): ルート `BSFadeNode` 変換を REFR 変換で置換
//! - `WallMarker.NIF` (`0x0007E495`, `ref1=19`): 椅子着席対象外
//! - `VaultSchoolDesk01.NIF` (`0x0002B793`): `m[0]` (`ref1=11`) 選択と `FUN_004ae080`/`FUN_004ae130` 座標・向き
//! - `CG03` 生徒 `PACK` (`PackType::Find`, `PTDT type=2, object_type=0x0B (Furniture)`)

use std::collections::{HashMap, HashSet};
use std::io::Cursor;
use std::path::Path;
use std::sync::Arc;

use fo3_engine::types::GameTarget;
use fo3_engine::GameState;
use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_gamebryo_core::NiTransform;
use fo3_nif::NifFile;
use fo3_render::animation::SkeletonPose;
use fo3_render::{collect_bone_world_transforms, recompute_bone_world_maps_with_pose};
use fo3_vfs::VfsManager;
use glam::{Mat3, Vec3};

fn data_dir() -> String {
    std::env::var("FO3_DATA_DIR")
        .unwrap_or_else(|_| r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data".to_string())
}

fn open_vfs(dd: &str) -> VfsManager {
    let mut vfs = VfsManager::new();
    for name in [
        "Fallout - Meshes.bsa",
        "Fallout - Textures.bsa",
        "Fallout - Misc.bsa",
    ] {
        let p = format!("{dd}/{name}");
        if Path::new(&p).exists() {
            if let Ok(bsa) = fo3_bsa::BsaArchive::open(Path::new(&p)) {
                vfs.add_bsa(bsa);
            }
        }
    }
    vfs
}

#[test]
fn cg03_controls_wall_furniture_find_and_speech_hold() {
    let dd = data_dir();
    let esm_path = format!("{dd}/Fallout3.esm");
    if !Path::new(&esm_path).exists() {
        eprintln!("SKIP: Fallout3.esm not found at {esm_path}");
        return;
    }

    // 1. DisablePlayerControls 0 0 1 (CG03 Stage 40/50) は戦闘のみ無効化し、
    //    Looking / POV / Sneaking / Menu を維持する (FUN_00527950)。
    let mut vm = fo3_script::ScriptVm::new();
    vm.apply_player_controls(&[0.0, 0.0, 1.0], false);
    assert!(vm.player_controls.movement);
    assert!(vm.player_controls.pipboy);
    assert!(!vm.player_controls.fight);
    assert!(vm.player_controls.pov);
    assert!(vm.player_controls.looking);
    assert!(vm.player_controls.sneaking);
    assert!(vm.player_controls.menu);

    // 0 引数 DisablePlayerControls (CG03 Stage 60) も Looking / POV を維持する。
    let mut vm2 = fo3_script::ScriptVm::new();
    vm2.apply_player_controls(&[], false);
    assert!(!vm2.player_controls.movement);
    assert!(!vm2.player_controls.pipboy);
    assert!(!vm2.player_controls.fight);
    assert!(vm2.player_controls.pov);
    assert!(vm2.player_controls.looking);

    let mut vfs = open_vfs(&dd);

    // 2. VRmWallScreen01 (0x000705A7, rot=(-PI, 0, 2*PI)) の animated static ルート置換検証。
    //    REFR 変換 * bone_world["baseVRmWallScreen01"] がほぼ単位行列となり床下に反転しない。
    let wall_bytes = vfs
        .read(r"meshes\dungeons\vault\room\vrmwallscreen01.nif")
        .expect("VRmWallScreen01.NIF must exist in BSA");
    let wall_nif = NifFile::read(&mut Cursor::new(&wall_bytes)).expect("parse VRmWallScreen01");
    let refr_xform = NiTransform::from_euler_xyz(
        Vec3::new(4352.0, -9088.0, 7616.0),
        Vec3::new(-std::f32::consts::PI, 0.0, std::f32::consts::TAU),
        1.0,
    );
    let mut bmap = HashMap::new();
    collect_bone_world_transforms(0, &refr_xform, &wall_nif, &mut bmap);
    let mut fmap = HashMap::new();
    let mut fname_map = HashMap::new();
    recompute_bone_world_maps_with_pose(&wall_nif, &SkeletonPose::default(), &mut fmap, &mut fname_map);
    let base_mat = fname_map
        .get("baseVRmWallScreen01")
        .copied()
        .expect("baseVRmWallScreen01 bone must exist");
    let world_mat = refr_xform.to_mat4() * base_mat;
    let world_up = world_mat.transform_vector3(Vec3::Z);
    assert!(
        world_up.z > 0.99,
        "VRmWallScreen01 must remain upright (+Z up), got {world_up:?}"
    );
    // 同じ変換が collect_bone_world_transforms(0, &refr_xform) でも一致する。
    let base_idx = wall_nif
        .blocks
        .iter()
        .position(|b| match b {
            fo3_nif::NifBlock::NiNode(n) => {
                wall_nif.get_string(n.av.net.name_index) == Some("baseVRmWallScreen01")
            }
            _ => false,
        })
        .expect("baseVRmWallScreen01 block") as i32;
    let static_up = bmap[&base_idx].transform_vector3(Vec3::Z);
    assert!(
        static_up.z > 0.99,
        "collect_bone_world_transforms must keep VRmWallScreen01 upright, got {static_up:?}"
    );
    // 2b. VRmWallScreen01 の物理コリジョンも祖先 NiNode (baseVRmWallScreen01 rot_x=-PI) を
    //     合成して正立 (床 Z=7616 以上) することを検証する。
    let col = fo3_nif::collision::extract_collision_data(&wall_nif);
    assert!(!col.bodies.is_empty(), "VRmWallScreen01 must have collision");
    let refr_q = glam::Quat::from_mat3(&refr_xform.rotation);
    let body = &col.bodies[0];
    let body_q = refr_q * glam::Quat::from_array(body.rotation);
    let body_up = body_q * Vec3::Z;
    assert!(
        body_up.z > 0.99,
        "VRmWallScreen01 collision must remain upright (+Z up), got {body_up:?}"
    );

    // 3. Real Fallout3.esm で CG03 生徒の PackType::Find 家具予約 & 発話停止 & WallMarker 非着席を確認。
    let mut reader = EsmReader::open(Path::new(&esm_path)).expect("open Fallout3.esm");
    let master = Arc::new(EsmMasterContext::load_from_reader(&mut reader).expect("load master"));
    let mut vm_game = fo3_script::ScriptVm::new();
    vm_game.initialize_from_master(&master);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = fo3_engine::combat::CombatResolver::from_master(&master);
    let radio_manager = fo3_engine::radio::RadioManager::new(&master);
    let anim = fo3_engine::anim::AnimState::new(&GameTarget::Cell("Vault101d".to_string()), &mut vfs);
    let player = fo3_engine::player::PlayerController::new(
        1.0,
        Vec3::new(4365.3, -8866.9, 7616.0),
        fo3_physics::RapierPhysicsWorld::new(),
    );
    let mut game = GameState {
        vm: vm_game,
        dispatcher,
        master_context: master.clone(),
        vfs,
        data_dir: dd.to_string(),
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
    // 教室の机・椅子 8 脚 + Mr. Brotch の椅子 (所有者 0x0001CFB7) + WallMarker を登録。
    let classroom_desks: &[(u32, u32, [f32; 3], Option<u32>)] = &[
        (0x00034209, 0x00075334, [4499.2, -8891.9, 7650.6], None),
        (0x00021425, 0x00075334, [4498.5, -8795.4, 7650.6], None),
        (0x0002B793, 0x000908F5, [4207.0, -8896.4, 7650.3], None),
        (0x0002B790, 0x000908F5, [4207.3, -8602.3, 7650.3], None),
        (0x0002B78D, 0x000874EB, [4497.2, -8601.1, 7650.6], None),
        (0x0002B765, 0x000874EB, [4497.8, -8698.2, 7650.6], None),
        (0x0002B5C8, 0x000908F5, [4207.4, -8800.4, 7650.3], None),
        (0x0002B5C7, 0x000908F5, [4207.9, -8702.1, 7650.3], None),
        (0x00033D51, 0x00079A73, [4576.5, -9148.1, 7650.6], Some(0x0001CFB7)),
    ];
    for &(rfid, base, p, owner) in classroom_desks {
        let pos = Vec3::from_array(p);
        game.ai.refr_positions.insert(FormId(rfid), pos);
        game.ai.refr_details.insert(
            FormId(rfid),
            fo3_engine::ai::RefrPlacement {
                position: pos,
                rotation: Vec3::new(0.0, 0.0, std::f32::consts::PI),
                base_object: FormId(base),
            },
        );
        if let Some(o) = owner {
            game.ai.refr_owners.insert(FormId(rfid), (FormId(o), 0));
        }
    }
    game.ai.refr_positions.insert(
        FormId(0x0001EFFF),
        Vec3::new(4365.3, -8866.9, 7616.0),
    );
    game.ai.refr_positions.insert(
        FormId(0x0007E495),
        Vec3::new(4687.9, -8390.2, 7616.7),
    );

    // CG03 Stage 40 で生徒 5 名 (Find Furniture パッケージ持ち) を登録して評価。
    let cg03 = FormId(0x00014E85);
    game.vm.set_stage(cg03, 40);
    let students: &[(u32, u32)] = &[
        (0x0001CE25, 0x0001CE24), // Amata
        (0x0001CE27, 0x0001CE26), // Butch
        (0x0001CE29, 0x0001CE28), // Paul
        (0x0001CE2B, 0x0001CE2A), // Wally
        (0x0002B795, 0x00034202), // Christine
    ];
    let mut actor_positions = HashMap::new();
    for &(rfid, base) in students {
        game.ai.register_actor(FormId(rfid), FormId(base), &master);
        actor_positions.insert(FormId(rfid), Vec3::new(4365.3, -8866.9, 7616.0));
    }
    let nav = fo3_navigation::NavGraph::new();
    game.ai.update(&mut game.vm, &master, &nav, &actor_positions);

    let mut reserved = HashSet::new();
    for &(rfid, _) in students {
        let st = game.ai.actors.get(&FormId(rfid)).expect("student registered");
        let (_, chair) = st
            .find_furniture_target
            .unwrap_or_else(|| panic!("student 0x{rfid:08X} must reserve a desk/chair"));
        assert_ne!(
            chair,
            FormId(0x00033D51),
            "student 0x{rfid:08X} must not take Mr. Brotch's owned chair"
        );
        assert!(
            reserved.insert(chair),
            "two students must not reserve the same 1-seat desk 0x{:08X}",
            chair.0
        );
    }

    // 4. SoundEngine::is_speaking は .lip が None でも active_subtitles にあれば true。
    let speaker = FormId(0x0001CE25);
    assert!(!game.sound_engine.is_speaking(speaker));
    game.sound_engine.active_subtitles.insert(
        speaker,
        (
            fo3_engine::sound::Subtitle {
                form_id: FormId(0x0000_0001),
                speaker: "Amata".to_string(),
                text: "Hello".to_string(),
                remaining: 2.0,
                on_complete_script: None,
                topic: None,
                lip: None,
                elapsed: 0.0,
            },
            None,
        ),
    );
    assert!(game.sound_engine.is_speaking(speaker));

    // 5. WallMarker.NIF のマーカー種別 19 が椅子着席マーカーでないことを確認。
    let wm_bytes = game
        .vfs
        .read(r"meshes\furniture\wallmarker.nif")
        .expect("WallMarker.NIF must exist in BSA");
    let wm_nif = NifFile::read(&mut Cursor::new(&wm_bytes)).expect("parse WallMarker");
    let wm_ref1 = wm_nif
        .blocks
        .iter()
        .find_map(|b| match b {
            fo3_nif::NifBlock::BSFurnitureMarker(m) => m.positions.first().map(|p| p.position_ref_1),
            _ => None,
        })
        .expect("WallMarker BSFurnitureMarker");
    assert_eq!(wm_ref1, 19);

    // 6. VaultSchoolDesk01.NIF m[0] の座席位置・向き (-Y 方向 = プロジェクター方向) を確認。
    let desk_bytes = game
        .vfs
        .read(r"meshes\furniture\vaultschooldesk01.nif")
        .expect("VaultSchoolDesk01.NIF must exist");
    let desk_nif = NifFile::read(&mut Cursor::new(&desk_bytes)).expect("parse VaultSchoolDesk01");
    let m0 = desk_nif
        .blocks
        .iter()
        .find_map(|b| match b {
            fo3_nif::NifBlock::BSFurnitureMarker(m) => m.positions.first().copied(),
            _ => None,
        })
        .expect("VaultSchoolDesk01 m[0]");
    let desk_rot = NiTransform::from_euler_xyz(
        Vec3::new(4207.0, -8896.4, 7650.3),
        Vec3::new(0.0, 0.0, std::f32::consts::PI),
        1.0,
    )
    .rotation;
    let entry_rot = desk_rot * Mat3::from_rotation_z(-m0.orientation_radians());
    let dx: f32 = match master.gmst_map.get("FFURNITUREMARKER11DELTAX") {
        Some(fo3_esm::GmstValue::Float(v)) => *v,
        _ => 0.0,
    };
    let dy: f32 = match master.gmst_map.get("FFURNITUREMARKER11DELTAY") {
        Some(fo3_esm::GmstValue::Float(v)) => *v,
        _ => 0.0,
    };
    let hd: f32 = match master.gmst_map.get("FFURNITUREMARKER11HEADINGDELTA") {
        Some(fo3_esm::GmstValue::Float(v)) => *v,
        _ => 0.0,
    };
    let seat_pos = Vec3::new(4207.0, -8896.4, 7650.3)
        + desk_rot * Vec3::new(m0.offset.x, m0.offset.y, m0.offset.z)
        + entry_rot * Vec3::new(dx, dy, 0.0);
    let seat_fwd = (entry_rot * Mat3::from_rotation_z(-hd)) * Vec3::Y;
    assert!(
        (seat_pos.z - 7616.4).abs() < 1.0,
        "desk seat Z must sit on classroom floor (~7616), got {}",
        seat_pos.z
    );
    assert!(
        seat_fwd.y < -0.99,
        "desk seat must face projector screen (-Y), got {seat_fwd:?}"
    );
}
