//! CG00 名前入力の本番経路リグレッション (2026-12-16 GUI レーン)。
//!
//! 実データ (Fallout3.esm) + 本番の登録経路
//! (`GameState::setup_scripts_for_cell`) + 本番フレーム順序
//! (音声 → chargen poll → スクリプト) で、ステージ 22 の両親の
//! 会話連鎖がステージ 40 まで進み、名前入力メニュー
//! (TextEditMenu) が開いて保持され、入力・確定でプレイヤー名が
//! 確定して連鎖がステージ 42 へ進むことを固定する。
//!
//! 原典の連鎖 (実 ESM の SCTX 実測、Step 13B):
//! - ステージ 22 結果: Dad doTalk=1 → Dad `SayTo player
//!   CG00DadSpeech` → INFO 0x0001F386 の結果で Mom doTalk=1 →
//!   Mom `Say CG00MomSpeech` → INFO 0x0005EDD7 → Dad 再度発話 →
//!   INFO 0x0001F37E の結果で `setstage CG00 38`
//! - ステージ 38 結果: タイマー → 40。ステージ 40 結果:
//!   `GetPlayerName` (名前入力を開く) + タイマー → 42
//! - 名前入力メニューの定義は出荷データ
//!   menus\dialog\texteditmenu.xml (Fallout - Misc.bsa):
//!   入力欄 textedit_text の初期文字列は空。

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_vfs::VfsManager;
use glam::Vec3;

use fo3_engine::chargen_menu::ChargenMode;
use fo3_engine::interact::{InteractableKind, InteractableObject};
use fo3_engine::sound::{SharedPlayback, SoundOutput};
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;
use fo3_render::RenderActorInstance;

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const CG00: FormId = FormId(0x0001F388);
const DAD_REF: FormId = FormId(0x000290A7);
const MOM_REF: FormId = FormId(0x0005EDE0);
const DAD_BASE: u32 = 0x000290A6;
const MOM_BASE: u32 = 0x0005EDDF;

struct NullOutput;

impl SoundOutput for NullOutput {
    fn play_sound_file(
        &mut self,
        _rel_path: &str,
        _vfs: &mut VfsManager,
        _is_voice: bool,
    ) -> Option<(Option<f32>, SharedPlayback)> {
        None
    }
}

/// setup_scripts_for_cell が読むのは form_id / base_id だけなので、
/// スケルトンの中身は空でよい (登録経路の再現が目的)。
fn fake_actor(form_id: u32, base_id: u32) -> RenderActorInstance {
    RenderActorInstance {
        form_id,
        base_id,
        cell_id: None,
        name: String::new(),
        world_transform: fo3_gamebryo_core::NiTransform::default(),
        skeleton_nif: Arc::new(fo3_nif::NifFile {
            header: fo3_nif::NifHeader {
                header_string: String::new(),
                version: 0x1402_0007,
                endian_type: 0,
                user_version: 11,
                num_blocks: 0,
                bs_header: fo3_nif::header::BSStreamHeader {
                    bs_version: 34,
                    author: fo3_nif::header::ExportString { value: String::new() },
                    process_script: None,
                    export_script: fo3_nif::header::ExportString { value: String::new() },
                },
                block_types: Vec::new(),
                block_type_indices: Vec::new(),
                block_sizes: Vec::new(),
                strings: Vec::new(),
                groups: Vec::new(),
            },
            blocks: Vec::new(),
        }),
        parts: Vec::new(),
        anim_player: None,
        kf_nif: None,
        sequence_manager: None,
        blend_from: None,
        blend_total: 0.3,
        anim_pose: fo3_render::SkeletonPose::default(),
        post_head_override: None,
        anim_skin_meshes: Vec::new(),
        anim_rigid_meshes: Vec::new(),
        face_weights: fo3_render::FaceMorphWeights::default(),
    }
}

fn build_game() -> Option<GameState> {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ");
        return None;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = fo3_engine::combat::CombatResolver::from_master(&master);
    let radio_manager = fo3_engine::radio::RadioManager::new(&master);
    let mut vfs = VfsManager::new();
    let anim = fo3_engine::anim::AnimState::new(&GameTarget::Cell("Vault101d".to_string()), &mut vfs);
    let player = fo3_engine::player::PlayerController::new(
        1.0,
        Vec3::new(-5275.8867, -7148.175, 7542.536 + 64.0),
        fo3_physics::RapierPhysicsWorld::new(),
    );
    Some(GameState {
        vm,
        dispatcher,
        master_context: Arc::new(master),
        vfs,
        data_dir: ESM_DIR.to_string(),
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
    })
}

/// 本番フレーム順序 (音声 → chargen poll → スクリプト) で 1 フレーム進める。
fn step_frame(game: &mut GameState, output: &mut NullOutput) {
    let master = game.master_context.clone();
    game.sound_engine
        .update(0.1, &mut game.vm, &master, &mut game.vfs, output);
    game.chargen_menu.poll_events(&mut game.vm);
    game.update_scripts(0.1);
}

#[test]
fn cg00_name_entry_end_to_end() {
    let Some(mut game) = build_game() else { return };
    let master = game.master_context.clone();

    // ローダーが作る interactables を実セル走査で再現する
    {
        let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
        let cells = reader
            .find_cell_and_neighbors("Vault101d", 0)
            .expect("cell scan")
            .expect("Vault101d");
        let mut objs = Vec::new();
        for (_, refrs, _) in cells {
            for refr in refrs {
                let is_actor = master.npc_map.contains_key(&refr.base_object)
                    || master.creature_map.contains_key(&refr.base_object);
                let kind = if is_actor {
                    InteractableKind::Actor {
                        form_id: refr.form_id.0,
                        base_form_id: refr.base_object.0,
                        is_dead: false,
                    }
                } else {
                    InteractableKind::Item { form_id: refr.form_id.0 }
                };
                objs.push(InteractableObject {
                    cell_id: None,
                    form_id: refr.form_id.0,
                    base_id: refr.base_object.0,
                    edid: refr.edid.clone(),
                    name: String::new(),
                    position: Vec3::ZERO,
                    height: 0.0,
                    radius: 0.0,
                    kind,
                });
            }
        }
        game.interactables = objs;
    }

    // 両親のシーンアクター (実ローダーと同じ form_id / base_id) を
    // 本番の登録経路へ通す
    let actors = vec![fake_actor(DAD_REF.0, DAD_BASE), fake_actor(MOM_REF.0, MOM_BASE)];
    game.setup_scripts_for_cell("Vault101d", &actors);
    assert!(
        game.dispatcher.instances.contains_key(&DAD_REF),
        "Dad のスクリプトインスタンスが登録されていない"
    );
    assert!(
        game.dispatcher.instances.contains_key(&MOM_REF),
        "Mom のスクリプトインスタンスが登録されていない"
    );

    let mut output = NullOutput;

    // ステージ 22 から会話連鎖を駆動する (性別選択はステージ 20 の
    // 責務で、スクリプト層の cg00_conv_handoff_test がカバーする)
    game.vm.set_stage(CG00, 22);
    let mut mom_subtitle_seen = false;
    let mut menu_opened = false;
    for _ in 0..4000 {
        step_frame(&mut game, &mut output);
        if game.sound_engine.active_subtitles.contains_key(&MOM_REF) {
            mom_subtitle_seen = true;
        }
        if matches!(game.chargen_menu.mode, ChargenMode::NameInput { .. }) {
            menu_opened = true;
            break;
        }
    }
    assert!(mom_subtitle_seen, "Mom の台詞 (字幕) が一度も有効にならなかった");
    assert_eq!(game.vm.get_stage(CG00), 40, "ステージ 40 に到達していない");
    assert!(menu_opened, "名前入力メニューが開かなかった");

    // 初期文字列は空 (texteditmenu.xml の textedit_text が根拠)
    match &game.chargen_menu.mode {
        ChargenMode::NameInput { name } => {
            assert_eq!(name, "", "名前入力の初期文字列は空でなければならない");
        }
        other => panic!("NameInput ではない: {:?}", other),
    }

    // メニューが開いている間は MenuMode で時計が止まり、
    // ステージは 40 のまま保持される
    for _ in 0..50 {
        step_frame(&mut game, &mut output);
        assert_eq!(game.vm.get_stage(CG00), 40, "名前入力中にステージが進んだ");
        assert!(
            matches!(game.chargen_menu.mode, ChargenMode::NameInput { .. }),
            "名前入力メニューが勝手に閉じた"
        );
    }

    // 文字入力 → Backspace → 確定
    for c in "Ava".chars() {
        assert!(game.chargen_menu.push_input_char(c));
    }
    game.chargen_menu.input_backspace();
    assert!(game.chargen_menu.push_input_char('a'));
    game.chargen_menu.input_confirm_name();
    assert_eq!(game.chargen_menu.player_name, "Ava");
    assert_eq!(game.chargen_menu.mode, ChargenMode::None);

    // 確定後は GameMode が再開し、連鎖がステージ 42 へ進む
    let mut reached_42 = false;
    for _ in 0..1000 {
        step_frame(&mut game, &mut output);
        if game.vm.get_stage(CG00) >= 42 {
            reached_42 = true;
            break;
        }
    }
    assert!(reached_42, "名前確定後にステージ 42 へ進まなかった");
}
