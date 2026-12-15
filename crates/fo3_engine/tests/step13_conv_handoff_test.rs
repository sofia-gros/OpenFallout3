//! Step 13 回帰テスト: CG00 ステージ 22 からの会話受け渡し連鎖。
//!
//! オーナー実機撮影 第3回 (2026-12-16, build 18d8115) で確定した
//! 「性別選択後に会話チェーンが止まり画面が凍結する」不具合の再現。
//! 実機ログの停止点: ステージ 22 Result Script が立てた Dad の
//! doTalk は発火し INFO 0x0001F386 が再生・終了したが、その INFO の
//! Result Script が書いた `CG00MomREF.doTalk = 1` の先で Mom の
//! INFO 選択が一切起きなかった。
//!
//! 本テストは本番ループと同じ順序 (SoundEngine → メニューポーリング
//! → スクリプト節) で実 ESM のチェーンを駆動し、Dad → Mom → Dad の
//! 交換を経て名前入力 (ステージ 40) へ到達することを保証する。
//! 付着は本番 setup_scripts_for_cell のアクター経路と同じ規則
//! (NPC ベース SCRI を配置参照へ) で行う。
//!
//! 実 ESM が無い環境ではスキップする (既存テストと同じ方式)。

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_vfs::VfsManager;
use glam::Vec3;

use fo3_engine::chargen_menu::ChargenMode;
use fo3_engine::sound::{SharedPlayback, SoundOutput};
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const CG00: FormId = FormId(0x0001F388);
const DAD_REF: FormId = FormId(0x000290A7);
const DAD_BASE: FormId = FormId(0x000290A6);
const MOM_REF: FormId = FormId(0x0005EDE0);
const MOM_BASE: FormId = FormId(0x0005EDDF);
const DAD_BOY_INFO: FormId = FormId(0x0001F386);
const MOM_SON_INFO: FormId = FormId(0x0005EDD7);

/// 音声を再生しないテスト用出力 (字幕はテキスト長由来の時間で進行)。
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

fn build_game() -> Option<GameState> {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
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
        data_dir: String::new(),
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

#[test]
fn cg00_stage22_conversation_chain_reaches_name_input() {
    let Some(mut game) = build_game() else { return };
    let master = game.master_context.clone();

    // 本番 setup_scripts_for_cell のアクター経路と同じ付着
    for (r, b) in [(DAD_REF, DAD_BASE), (MOM_REF, MOM_BASE)] {
        let script = master
            .npc_map
            .get(&b)
            .and_then(|npc| npc.script)
            .expect("ベース NPC にスクリプトがあること");
        game.dispatcher.attach_script(r, script);
        game.vm.attached_scripts.insert(r, script);
        game.vm.refr_base_map.insert(r, b);
    }
    game.vm.edid_map.insert("CG00DADREF".to_string(), DAD_REF);
    game.vm.edid_map.insert("CG00MOMREF".to_string(), MOM_REF);

    let mut output = NullOutput;
    let frame = |game: &mut GameState, output: &mut NullOutput, master: &EsmMasterContext| {
        game.sound_engine.update(0.1, &mut game.vm, master, &mut game.vfs, output);
        game.chargen_menu.poll_events(&mut game.vm);
        game.update_scripts(0.1);
    };

    // --- ステージ 20 → ボタン 0 → ステージ 22 ---
    game.vm.set_stage(CG00, 20);
    for _ in 0..5 {
        frame(&mut game, &mut output, &master);
    }
    // 本番入力経路と同じ: 先頭メッセージを取り除きボタン 0 を通知
    if !game.vm.show_messages.is_empty() {
        game.vm.show_messages.remove(0);
    }
    game.vm.set_button_pressed(0);
    let mut stage = 0;
    for _ in 0..200 {
        frame(&mut game, &mut output, &master);
        stage = game.vm.get_stage(CG00);
        if stage == 22 {
            break;
        }
    }
    assert_eq!(stage, 22, "ボタン 0 でステージ 22 へ進むこと");

    // --- 会話連鎖: Dad 0x0001F386 → Mom 0x0005EDD7 → … → ステージ 40 ---
    let mut saw_dad_boy = false;
    let mut saw_mom_son = false;
    let mut reached40 = false;
    for _ in 0..6000 {
        frame(&mut game, &mut output, &master);
        for (sub, _) in game.sound_engine.active_subtitles.values() {
            if sub.form_id == DAD_BOY_INFO {
                saw_dad_boy = true;
            }
            if sub.form_id == MOM_SON_INFO {
                saw_mom_son = true;
            }
        }
        // ゲート対象外のポップアップはプレイヤーが捌く前提で閉じる
        // (名前入力などの本命ゲートは chargen_menu 側なので触らない)
        if !matches!(game.chargen_menu.mode, ChargenMode::None) {
            // 名前入力が開いた = ステージ 40 到達と等価の到達点
            reached40 = true;
            break;
        }
        if game.vm.get_stage(CG00) >= 40 {
            reached40 = true;
            break;
        }
        if !game.vm.show_messages.is_empty() && game.chargen_menu.mode == ChargenMode::None {
            game.vm.show_messages.remove(0);
        }
    }
    eprintln!(
        "saw_dad_boy={} saw_mom_son={} stage={} mom_doTalk={:?} dad_doTalk={:?} say_queue={:?}",
        saw_dad_boy,
        saw_mom_son,
        game.vm.get_stage(CG00),
        game.vm.get_attached_script_variable(MOM_REF, "doTalk"),
        game.vm.get_attached_script_variable(DAD_REF, "doTalk"),
        game.vm.say_queue
    );
    assert!(saw_dad_boy, "Dad の INFO 0x0001F386 が選択されること");
    assert!(
        saw_mom_son,
        "Mom の INFO 0x0005EDD7 が選択されること (Dad→Mom 受け渡し)"
    );
    assert!(
        reached40,
        "会話連鎖が名前入力 (ステージ 40) へ到達すること (現在ステージ {})",
        game.vm.get_stage(CG00)
    );
}

