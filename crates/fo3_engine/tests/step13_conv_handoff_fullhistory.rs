//! Step 13 回帰テスト (再現): CG00 全履歴 + 全プラグイン統合マスターで
//! ステージ 22 の Dad→Mom 会話受け渡しが DLC の ShowMessage に
//! 詰まらないこと。
//!
//! オーナー実機撮影 第3回 (2026-12-16, build 18d8115) の進行フリーズの
//! 再現テスト。実機の停止点は会話システムではなく、その直後に
//! ThePitt のクエストスクリプト DLC01Quest01SCRIPT が出す
//! ShowMessage (DLC01DownloadMessage) だった:
//!
//! - 統合マスターではレコードのキーはロードオーダー空間へ変換される
//!   が、SCPT の ref_objects (レコード内部参照) はファイル空間
//!   (自プラグイン = 1) のまま残る (master.rs のマージ方針として
//!   明記された既知の継ぎ目)。
//! - そのため ShowMessage はファイル空間の FormID "010009A8" を
//!   積むが、MESG 実体は統合空間の 0x020009A8 にあるため、描画側も
//!   入力側 (ボタン数解決) もレコードを引けず、不可視のまま
//!   モーダルゲート (update_scripts の MenuMode 判定) が永久に
//!   保持され、Mom の GameMode ポーリングが starvation する。
//! - Mom の doTalk 書き込み自体は SCDA インスタンスへ届いている
//!   (本テストでも Some(1.0) を観測する)。
//!
//! 修正は fo3_esm マージ側 (load_from_load_order に
//! globalize_package_refs と同型のスクリプト参照変換パスを追加) が
//! 本筋であり、本テストはその修正が入るまで「メッセージが統合空間で
//! 解決できること」のアサーションで失敗するのが正しい状態。
//!
//! 実 ESM が無い環境ではスキップする。

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_vfs::VfsManager;
use glam::Vec3;

use fo3_engine::interact::{InteractableKind, InteractableObject};
use fo3_engine::sound::{SharedPlayback, SoundEngine, SoundOutput};
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const CG00: FormId = FormId(0x0001F388);
const MOM_REF: FormId = FormId(0x0005EDE0);
const DAD_BOY_INFO: FormId = FormId(0x0001F386);
const MOM_SON_INFO: FormId = FormId(0x0005EDD7);
const CHOOSE_SEX_HEX: &str = "0005AD5C";
const DT: f32 = 0.05;

/// 一定回数の is_empty 照会の後に終了する疑似ボイス Sink。
struct FakeSink {
    calls_left: Mutex<i32>,
}

impl fo3_engine::sound::PlaybackHandle for FakeSink {
    fn is_empty(&self) -> bool {
        let mut n = self.calls_left.lock().unwrap();
        *n -= 1;
        *n <= 0
    }
    fn stop(&self) {}
    fn set_volume(&self, _volume: f32) {}
}

/// ボイス終了経路 (Sink の is_empty) を再現するテスト用出力。
struct VoiceOutput;

impl SoundOutput for VoiceOutput {
    fn play_sound_file(
        &mut self,
        _rel_path: &str,
        _vfs: &mut VfsManager,
        is_voice: bool,
    ) -> Option<(Option<f32>, SharedPlayback)> {
        if is_voice {
            Some((
                None,
                Arc::new(FakeSink {
                    calls_left: Mutex::new(40),
                }),
            ))
        } else {
            None
        }
    }
}

fn build_game() -> Option<GameState> {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return None;
    }
    // 本番と同じ全プラグイン統合マスター (load_from_load_order)
    let order = fo3_esm::LoadOrder::discover(Path::new(ESM_DIR)).expect("load order");
    let master = EsmMasterContext::load_from_load_order(&order).expect("load master");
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
        sound_engine: SoundEngine::new(),
        music_manager: fo3_engine::music::MusicManager::new(),
        radio_manager,
        chargen_menu: fo3_engine::chargen_menu::ChargenMenu::new(),
        current_cell: None,
    })
}

/// 描画側 (fo3_game render.rs) と同じ規則でメッセージ ID を MESG へ
/// 解決できるか。
fn message_resolves(game: &GameState, msg_id: &str) -> bool {
    let master = &game.master_context;
    master
        .mesg_edid_map
        .get(&msg_id.to_ascii_uppercase())
        .and_then(|fid| master.mesg_map.get(fid))
        .or_else(|| {
            let hex_str = msg_id.trim_start_matches("0x").trim_start_matches("0X");
            u32::from_str_radix(hex_str, 16)
                .ok()
                .and_then(|val| master.mesg_map.get(&FormId(val)))
        })
        .is_some()
}

#[test]
fn cg00_chain_survives_dlc_download_message() {
    let Some(mut game) = build_game() else { return };
    let master = game.master_context.clone();

    // ローダ相当: Vault101d 実セル走査の全 REFR を interactables 化し、
    // 本番の登録経路 (setup_scripts_for_cell) を通す
    {
        let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm 2");
        let cells = reader
            .find_cell_and_neighbors("Vault101d", 0)
            .expect("cell scan")
            .expect("Vault101d exists");
        for (cell, refrs, _) in &cells {
            for refr in refrs {
                game.interactables.push(InteractableObject {
                    cell_id: Some(cell.form_id.0),
                    form_id: refr.form_id.0,
                    base_id: refr.base_object.0,
                    edid: refr.edid.clone(),
                    name: String::new(),
                    position: Vec3::ZERO,
                    height: 0.0,
                    radius: 0.0,
                    kind: InteractableKind::Item { form_id: refr.form_id.0 },
                });
            }
        }
    }
    game.setup_scripts_for_cell("Vault101d", &[]);

    let mut output = VoiceOutput;
    let mut pressed = false;
    let mut saw_dad_boy = false;
    let mut saw_mom_son = false;
    let mut download_msg_seen: Option<String> = None;
    game.vm.set_stage(CG00, 0);
    for _frame in 0..20000u32 {
        // 性別メッセージ: 本番入力経路と同じ捌き (先頭除去 + ボタン通知)
        if !pressed && game.vm.show_messages.first().map(|s| s.as_str()) == Some(CHOOSE_SEX_HEX) {
            game.vm.show_messages.remove(0);
            game.vm.set_button_pressed(0);
            pressed = true;
        }
        // 性別以外のメッセージ (DLC 通知等): まず「統合空間で解決できる
        // こと」を確認し、本番のボタンなしメッセージ閉じ (決定キーで
        // 先頭除去) と同じ捌きで閉じる。実機フリーズの再現条件は
        // この解決が失敗することにある。
        if let Some(front) = game.vm.show_messages.first().cloned() {
            if front != CHOOSE_SEX_HEX {
                assert!(
                    message_resolves(&game, &front),
                    "表示中メッセージ {} が統合マスターの MESG へ解決できること \
                     (解決できないメッセージは不可視のままモーダルゲートを \
                     保持し続け、会話ポーリングを starvation させる)",
                    front
                );
                download_msg_seen = Some(front);
                game.vm.show_messages.remove(0);
            }
        }
        game.sound_engine.update(DT, &mut game.vm, &master, &mut game.vfs, &mut output);
        game.chargen_menu.poll_events(&mut game.vm);
        game.update_scripts(DT);
        for (sub, _) in game.sound_engine.active_subtitles.values() {
            if sub.form_id == DAD_BOY_INFO {
                saw_dad_boy = true;
            }
            if sub.form_id == MOM_SON_INFO {
                saw_mom_son = true;
            }
        }
        if game.vm.get_stage(CG00) >= 40 {
            break;
        }
    }
    assert!(pressed, "性別選択メッセージへ到達しボタンが押されること");
    assert!(
        download_msg_seen.is_some(),
        "DLC01DownloadMessage が会話連鎖の途中で表示されること (実機経過)"
    );
    assert!(saw_dad_boy, "Dad の INFO 0x0001F386 が選択されること");
    assert!(
        saw_mom_son,
        "Mom の INFO 0x0005EDD7 が選択されること (Dad→Mom 受け渡し)"
    );
    assert_eq!(
        game.vm.get_stage(CG00),
        40,
        "会話連鎖が名前入力 (ステージ 40) へ到達すること"
    );
    assert_eq!(
        game.vm.get_attached_script_variable(MOM_REF, "doTalk"),
        Some(0.0),
        "Mom の doTalk は発話開始時に Begin スクリプトで下ろされること"
    );
}
