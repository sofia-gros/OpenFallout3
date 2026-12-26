//! CG03 (Future Imperfect / GOAT 試験当日) ステージ 6 父親会話終了後の進行・操作復帰回帰テスト。
//!
//! 根拠: 実データ `Fallout3.esm`
//! - `CG03` (`0x00014E85`) ステージ 5 が `DisablePlayerControls` を実行し、
//!   ステージ 6 で Dad (`0x0001CE38` / `0x0001CE3A`) が `CG03DadTalktoPlayer` (`0x000341FC`) で強制挨拶する。
//! - `GOODBYE` (`0x000000D4`) 応答 `INFO 0x0001CE14` (男性) / `0x0001CE9E` (女性) が
//!   `run_on = Target` の `GetIsID(0x00000007)` 条件を持ち、`SCTX` で `SetStage CG03 10`
//!   (-> `EnablePlayerControls`) を実行する。

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_engine::renderer_backend::RendererBackend;
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;
use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_nif::NifFile;
use fo3_vfs::VfsManager;
use glam::Vec3;

fn data_dir() -> String {
    std::env::var("FO3_DATA_DIR")
        .unwrap_or_else(|_| r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data".to_string())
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

fn build_game_state(dd: &str, master: Arc<EsmMasterContext>, is_female: bool) -> GameState {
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
    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(&master);
    vm.player_is_female = is_female;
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
    GameState {
        vm,
        dispatcher,
        master_context: master,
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
    }
}

#[test]
fn cg03_dad_goodbye_advances_to_stage10_and_enables_controls() {
    let dd = data_dir();
    let esm = format!("{dd}/Fallout3.esm");
    if !Path::new(&esm).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(&esm)).expect("open esm");
    let master = Arc::new(EsmMasterContext::load_from_reader(&mut reader).expect("load master"));

    let cg03 = FormId(0x00014E85);
    let dad_base = FormId(0x0001CE38);
    let dad_ref = FormId(0x0001CE3A);
    let force_greet_pack = FormId(0x000341FC);
    let scene = NoopScene { actors: vec![], meshes: vec![], ranges: vec![] };

    for (is_female, expected_info) in [
        (false, FormId(0x0001CE14)),
        (true, FormId(0x0001CE9E)),
    ] {
        let mut game = build_game_state(&dd, master.clone(), is_female);
        game.setup_scripts_for_cell("Vault101d", &[]);
        game.vm.set_stage(cg03, 6);
        let _ = game.vm.execute_result_script("DisablePlayerControls", None);
        assert!(
            !game.vm.player_controls.movement,
            "movement must be disabled before Dad goodbye"
        );

        game.ai.register_actor(dad_ref, dad_base, &master);
        if let Some(st) = game.ai.actors.get_mut(&dad_ref) {
            st.current_package = Some(force_greet_pack);
        }
        game.ai.dialogue_events.push((dad_ref, FormId(0x0000_0014)));
        game.dispatch_dialogue_starts(&scene);
        let mut dialog = game.take_pending_dialog().expect("CG03 Dad forced dialog");

        // 挨拶を閉じてトピック選択フェーズへ進める
        assert!(!dialog.advance_with_vm(&mut game.vm));
        let goodbye_idx = dialog
            .choices
            .iter()
            .position(|c| c.is_goodbye)
            .expect("GOODBYE choice");
        let chosen = &dialog.choices[goodbye_idx];
        assert_eq!(
            chosen.info_form_id,
            Some(expected_info),
            "is_female={is_female} must select CG03 GOODBYE INFO 0x{:08X}, got {:?}",
            expected_info.0,
            chosen.info_form_id
        );

        dialog.selected_index = goodbye_idx;
        // トピック決定 -> 応答表示
        assert!(!dialog.advance_with_vm(&mut game.vm));
        // 応答終了 -> end_script (SetStage CG03 10) -> 会話クローズ
        assert!(dialog.advance_with_vm(&mut game.vm));
        game.update_scripts(0.05);

        assert_eq!(
            game.vm.quest_manager.get_stage(cg03),
            10,
            "is_female={is_female}: CG03 must advance to Stage 10"
        );
        assert!(
            game.vm.player_controls.movement,
            "is_female={is_female}: movement must be re-enabled by CG03 Stage 10"
        );
    }
}
