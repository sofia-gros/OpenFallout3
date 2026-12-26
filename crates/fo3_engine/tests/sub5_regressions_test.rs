//! Sub5 回帰テスト:
//! 1. V.A.T.S. BB ガン装備同期と原典 `to_hit_chance` 命中率算出 (`Head=75% / Torso=95%`)
//! 2. 生存クリーチャー (Radroach) に対する `E Talk` プロンプト抑止
//! 3. 英語 CP1252 字幕 (`you\x92re`) のデコード回帰防止

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_engine::types::GameTarget;
use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_vfs::VfsManager;
use glam::Vec3;

fn data_dir() -> String {
    std::env::var("FO3_DATA_DIR")
        .unwrap_or_else(|_| r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data".to_string())
}

fn open_vfs() -> Option<VfsManager> {
    let dd = data_dir();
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

#[test]
fn vats_bb_gun_sync_chance_and_radroach_talk_suppressed() {
    let dd = data_dir();
    let esm = format!("{dd}/Fallout3.esm");
    if !Path::new(&esm).exists() {
        return;
    }
    let Some(mut vfs) = open_vfs() else { return };
    let mut reader = EsmReader::open(Path::new(&esm)).expect("open esm");
    let master = Arc::new(EsmMasterContext::load_from_reader(&mut reader).expect("load master"));

    let bb_gun = master
        .weapon_map
        .values()
        .find(|w| w.editor_id.as_deref() == Some("CG02WeapBBGun"))
        .map(|w| w.form_id)
        .expect("CG02WeapBBGun");

    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = fo3_engine::combat::CombatResolver::from_master(&master);
    let radio_manager = fo3_engine::radio::RadioManager::new(&master);
    let anim = fo3_engine::anim::AnimState::new(
        &GameTarget::Cell("Vault101d".to_string()),
        &mut vfs,
    );
    let player = fo3_engine::player::PlayerController::new(
        1.0,
        Vec3::new(0.0, 0.0, 64.0),
        fo3_physics::RapierPhysicsWorld::new(),
    );
    let mut game = fo3_engine::GameState {
        vm,
        dispatcher,
        master_context: master,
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

    // スクリプト経由装備 (vm.equipped_items) のみを行い、V.A.T.S. 入場で同期されることを検証
    game.vm.equip_item(FormId(0x0000_0014), bb_gun);
    let pav = game
        .vm
        .actor_values_by_index
        .entry(FormId(0x0000_0014))
        .or_default();
    pav.insert(fo3_combat::av::SKILL_SMALL_GUNS as u16, 60.0);
    pav.insert(fo3_combat::av::AGILITY as u16, 6.0);
    pav.insert(fo3_combat::av::PERCEPTION as u16, 6.0);
    pav.insert(fo3_combat::av::PERCEPTION_CONDITION as u16, 100.0);
    pav.insert(fo3_combat::av::LEFT_ATTACK_CONDITION as u16, 100.0);
    pav.insert(fo3_combat::av::RIGHT_ATTACK_CONDITION as u16, 100.0);

    let alive_roach = fo3_engine::interact::InteractableObject {
        cell_id: None,
        form_id: 0x0005442F,
        base_id: 0x000569B2,
        edid: "CG02Radroach".into(),
        name: "Radroach".into(),
        position: Vec3::new(120.0, 0.0, 0.0),
        height: 40.0,
        radius: 30.0,
        kind: fo3_engine::interact::InteractableKind::Actor {
            form_id: 0x0005442F,
            base_form_id: 0x000569B2,
            is_dead: false,
        },
    };
    // 生存クリーチャーに "Talk" プロンプトを出さない
    game.focused_interactable = Some(alive_roach.clone());
    assert!(fo3_engine::hud_state::hud_info_prompt(&game).is_none());

    // 死亡クリーチャーには "Open" を維持する
    let mut dead_roach = alive_roach.clone();
    dead_roach.kind = fo3_engine::interact::InteractableKind::Actor {
        form_id: 0x0005442F,
        base_form_id: 0x000569B2,
        is_dead: true,
    };
    game.focused_interactable = Some(dead_roach);
    assert_eq!(
        fo3_engine::hud_state::hud_info_prompt(&game)
            .map(|p| p.label)
            .as_deref(),
        Some("Open Radroach")
    );

    game.interactables.push(alive_roach);
    let mut vats = fo3_engine::vats::VatsState::new();
    assert!(game.vats_enter(&mut vats));
    assert_eq!(game.combat.equipped_player_weapon(), Some(bb_gun));
    let target = vats.targets.first().expect("radroach target");
    let head = target
        .parts
        .iter()
        .find(|p| p.target.actor_value == 25)
        .expect("head part");
    let torso = target
        .parts
        .iter()
        .find(|p| p.target.actor_value == 26)
        .expect("torso part");
    assert!(
        (head.chance - 0.75).abs() < 0.01,
        "expected head chance ~0.75, got {}",
        head.chance
    );
    assert!(
        (torso.chance - 0.95).abs() < 0.01,
        "expected torso chance ~0.95, got {}",
        torso.chance
    );
}

struct NullSound;
impl fo3_engine::sound::SoundOutput for NullSound {
    fn play_sound_file(&mut self, _: &str, _: &mut VfsManager, _: bool) -> Option<(Option<f32>, fo3_engine::sound::SharedPlayback)> { None }
}

struct NoopScene {
    actors: Vec<fo3_render::RenderActorInstance>,
    meshes: Vec<fo3_render::RenderMesh>,
    ranges: Vec<std::ops::Range<usize>>,
}
impl fo3_engine::renderer_backend::RendererBackend for NoopScene {
    fn actors(&self) -> &[fo3_render::RenderActorInstance] { &self.actors }
    fn actors_mut(&mut self) -> &mut Vec<fo3_render::RenderActorInstance> { &mut self.actors }
    fn meshes(&self) -> &[fo3_render::RenderMesh] { &self.meshes }
    fn meshes_mut(&mut self) -> &mut Vec<fo3_render::RenderMesh> { &mut self.meshes }
    fn actors_and_meshes_mut(&mut self) -> (&mut Vec<fo3_render::RenderActorInstance>, &mut Vec<fo3_render::RenderMesh>) { (&mut self.actors, &mut self.meshes) }
    fn refr_mesh_ranges(&self) -> &[std::ops::Range<usize>] { &self.ranges }
    fn add_actor(&mut self, _: &wgpu::Device, _: &wgpu::Queue, _: &fo3_render::RenderContext, _: &mut VfsManager, _: u32, _: u32, _: &str, _: &fo3_gamebryo_core::NiTransform, _: Arc<fo3_nif::NifFile>, _: Vec<Arc<fo3_nif::NifFile>>, _: Option<Arc<fo3_nif::NifFile>>, _: Option<Arc<fo3_render::animation::AnimationClip>>, _: &mut HashMap<String, fo3_render::GpuTexture>, _: Option<[u8; 3]>, _: bool, _: Option<&fo3_render::GpuTexture>, _: Option<&fo3_render::GpuTexture>, _: Option<&fo3_render::GeometryMorph>, _: Option<&[f32]>, _: Option<&[f32]>, _: &[Option<Arc<fo3_render::TriModel>>], _: Option<u32>) -> usize { unimplemented!() }
    fn add_animated_static(&mut self, _: &wgpu::Device, _: &wgpu::Queue, _: &fo3_render::RenderContext, _: &mut VfsManager, _: u32, _: u32, _: &str, _: &fo3_gamebryo_core::NiTransform, _: Arc<fo3_nif::NifFile>, _: Option<Arc<fo3_render::animation::AnimationClip>>, _: &mut HashMap<String, fo3_render::GpuTexture>, _: Option<u32>) -> usize { unimplemented!() }
    fn append(&mut self, _: fo3_render::RenderScene) { unimplemented!() }
    fn unload_cell(&mut self, _: u32) -> Vec<usize> { unimplemented!() }
    fn update_animated_skins_multi_parts(&mut self, _: &wgpu::Device, _: &wgpu::Queue, _: &[&fo3_nif::NifFile], _: &HashMap<String, glam::Mat4>) { unimplemented!() }
    fn update_animated_rigid_meshes(&mut self, _: &wgpu::Queue, _: &HashMap<String, glam::Mat4>) { unimplemented!() }
}

#[test]
fn cg02_radroach_death_advances_stage_70_to_80() {
    let dd = data_dir();
    let esm = format!("{dd}/Fallout3.esm");
    if !Path::new(&esm).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(&esm)).expect("open esm");
    let master = Arc::new(EsmMasterContext::load_from_reader(&mut reader).expect("load master"));
    let (_, refrs, _) = reader
        .find_cell_by_edid("Vault101d")
        .expect("scan")
        .expect("Vault101d");
    let roach_refr = refrs
        .iter()
        .find(|r| r.edid.eq_ignore_ascii_case("CG02RadroachREF"))
        .expect("CG02RadroachREF");
    let dad_refr = refrs
        .iter()
        .find(|r| r.edid.eq_ignore_ascii_case("CG02DadREF"))
        .expect("CG02DadREF");
    let bb_gun = master
        .weapon_map
        .values()
        .find(|w| w.editor_id.as_deref() == Some("CG02WeapBBGun"))
        .map(|w| w.form_id)
        .expect("CG02WeapBBGun");

    let cg02 = FormId(0x00014E84);
    let roach_pos = Vec3::from(roach_refr.position);
    let dad_pos = Vec3::from(dad_refr.position);
    let shoot_pos = roach_pos + Vec3::new(0.0, -100.0, 0.0);

    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = fo3_engine::combat::CombatResolver::from_master(&master);
    let radio_manager = fo3_engine::radio::RadioManager::new(&master);
    let mut vfs = VfsManager::new();
    let anim = fo3_engine::anim::AnimState::new(
        &GameTarget::Cell("Vault101d".to_string()),
        &mut vfs,
    );
    let player = fo3_engine::player::PlayerController::new(
        1.0,
        shoot_pos,
        fo3_physics::RapierPhysicsWorld::new(),
    );
    let mut game = fo3_engine::GameState {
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
    game.setup_scripts_for_cell("Vault101d", &[]);
    game.ai.register_actor(dad_refr.form_id, dad_refr.base_object, &master);
    game.vm.set_stage(cg02, 60);
    game.vm.disabled_objects.remove(&roach_refr.form_id);
    game.vm.disabled_objects.remove(&dad_refr.form_id);
    game.interactables.push(fo3_engine::interact::InteractableObject {
        cell_id: Some(0x00028138),
        form_id: roach_refr.form_id.0,
        base_id: roach_refr.base_object.0,
        edid: roach_refr.edid.clone(),
        name: "Radroach".into(),
        position: roach_pos,
        height: 27.0,
        radius: 37.0,
        kind: fo3_engine::interact::InteractableKind::Actor {
            form_id: roach_refr.form_id.0,
            base_form_id: roach_refr.base_object.0,
            is_dead: false,
        },
    });
    game.inventory.add_item(bb_gun, 1, "BB Gun");
    assert!(game
        .combat
        .equip_player_weapon(&game.inventory, &game.master_context, bb_gun));
    game.vm
        .actor_values_by_index
        .entry(FormId(0x14))
        .or_default()
        .insert(fo3_combat::av::SKILL_SMALL_GUNS as u16, 100.0);

    let eye = shoot_pos + Vec3::new(0.0, 0.0, 20.0);
    let aim = (roach_pos + Vec3::new(0.0, 0.0, 10.0) - eye).normalize();
    for _ in 0..10 {
        if game.vm.world_state.dead_refs.contains(&roach_refr.form_id) {
            break;
        }
        fo3_engine::action::perform_player_attack_with_weapon(
            &mut game,
            eye,
            aim,
            false,
            Some(bb_gun),
        );
        game.update_scripts(0.016);
    }
    assert_eq!(game.vm.quest_manager.get_stage(cg02), 70);

    // プレイヤーがリアクター床 (0x00056A9B) 側で Dad に近づくと、
    // PACK 0x000306D0 -> GREETING (INFO 0x0001F9C6) の終了スクリプトで 80 へ進む。
    let mut actor_pos = HashMap::new();
    actor_pos.insert(FormId(0x14), dad_pos + Vec3::new(50.0, 0.0, 0.0));
    actor_pos.insert(dad_refr.form_id, dad_pos);
    let scene = NoopScene {
        actors: vec![],
        meshes: vec![],
        ranges: vec![],
    };
    let mut null_sound = NullSound;
    let mut dummy_vfs = VfsManager::new();
    for _ in 0..400 {
        game.ai
            .update(&mut game.vm, &master, &game.nav_graph, &actor_pos);
        game.dispatch_dialogue_starts(&scene);
        game.sound_engine
            .update(0.05, &mut game.vm, &master, &mut dummy_vfs, &mut null_sound);
        game.update_scripts(0.05);
        if game.vm.quest_manager.get_stage(cg02) >= 80 {
            break;
        }
    }
    assert_eq!(game.vm.quest_manager.get_stage(cg02), 80);
}
