//! DLC 開始メッセージの発火タイミング (2026-12-17 実機報告) を
//! 本番フレーム経路で固定する回帰テスト。
//!
//! 事象: ニューゲーム直後の CG00 出生シーンで Anchorage の開始
//! メッセージ ("A new radio broadcast has been heard...") が
//! 表示された。原典では 5 つの DLC 開始クエストのスクリプトが
//! 全て `RadioEnclaveRef.GetDisabled == 0` を「プレイヤーが
//! Vault 101 を出た」合図としてポーリングし、有効化は CG04
//! (Vault 脱出) の CG04sunBlindSCRIPT が行う。RadioEnclaveREF
//! (Fallout3.esm REFR 0x0002248E) は Persistent + Initially
//! Disabled で荒野の未ロードセルに属するため、セル単位の種付け
//! だけでは VM に存在せず GetDisabled が有効 (0) を返していた。
//!
//! 検証:
//! - CG00 開始状態 (種付け後) で RadioEnclaveREF の GetDisabled が
//!   本番評価経路で 1 (無効) を返すこと。
//! - そのまま 100 秒分の本番フレームを回しても、5 つの DLC 開始
//!   クエストが全てステージ 0 のままで、開始メッセージが
//!   一つもキューに入らないこと。
//! - 原典の有効化行 `RadioEnclaveRef.Enable` を本番テキスト経路で
//!   実行した後は、60 秒タイマー経過で DLC02OA1 がステージ 10 へ
//!   進み DLC02StartMessage がキューに入ること (合図の意味論が
//!   生きていることの確認)。
//!
//! 実 ESM が無い環境ではスキップする (他テストと同じ方式)。

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_engine::interact::{InteractableKind, InteractableObject};
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;
use fo3_esm::{EsmMasterContext, EsmReader, FormId, LoadOrder};
use fo3_script::{EventDispatcher, ScriptVm};

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const CG00: FormId = FormId(0x0001F388);
/// RadioEnclaveREF (Fallout3.esm REFR、全体空間でも同値)。
const RADIO_ENCLAVE_REF: FormId = FormId(0x0002248E);
/// DLC02OA1 "Aiding the Outcasts" (Anchorage.esm、全体空間)。
const DLC02_OA1: FormId = FormId(0x010009BE);
/// 1 フレームの経過時間 (f32 で厳密に表せる値)。
const DT: f32 = 0.25;

/// 実機のニューゲーム初期化と同じ手順で GameState を構築する
/// (message_tnam_dismiss_test の構築手順と同一)。
fn build_new_game_state() -> Option<GameState> {
    let dir = Path::new(ESM_DIR);
    if !dir.join("Fallout3.esm").exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", dir);
        return None;
    }
    let order = LoadOrder::discover(dir).expect("load order discover");
    let master = EsmMasterContext::load_from_load_order(&order).expect("load merged");

    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = fo3_engine::combat::CombatResolver::from_master(&master);
    let radio_manager = fo3_engine::radio::RadioManager::new(&master);
    let mut vfs = fo3_vfs::VfsManager::new();
    let anim = fo3_engine::anim::AnimState::new(
        &GameTarget::Cell("Vault101d".to_string()),
        &mut vfs,
    );
    let player = fo3_engine::player::PlayerController::new(
        1.0,
        glam::Vec3::ZERO,
        fo3_physics::RapierPhysicsWorld::new(),
    );
    let mut game = GameState {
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
        screen_fade_alpha: 1.0,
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

    {
        let esm_path = dir.join("Fallout3.esm");
        let mut reader = EsmReader::open(&esm_path).expect("open esm");
        let cells = reader
            .find_cell_and_neighbors("Vault101d", 0)
            .expect("cell scan")
            .expect("Vault101d が見つかること");
        let mut objs = Vec::new();
        for (_, refrs, _) in cells {
            for refr in refrs {
                let is_actor = game.master_context.npc_map.contains_key(&refr.base_object)
                    || game.master_context.creature_map.contains_key(&refr.base_object);
                let kind = if is_actor {
                    InteractableKind::Actor {
                        form_id: refr.form_id.0,
                        base_form_id: refr.base_object.0,
                        is_dead: false,
                    }
                } else {
                    InteractableKind::Item {
                        form_id: refr.form_id.0,
                    }
                };
                objs.push(InteractableObject {
                    cell_id: None,
                    form_id: refr.form_id.0,
                    base_id: refr.base_object.0,
                    edid: refr.edid.clone(),
                    name: String::new(),
                    position: glam::Vec3::ZERO,
                    height: 0.0,
                    radius: 0.0,
                    kind,
                });
            }
        }
        game.interactables = objs;
    }

    game.setup_scripts_for_cell("Vault101d", &[]);
    game.vm.set_stage(CG00, 0);
    Some(game)
}

/// 本番の毎フレーム節のうちスクリプト節だけを回す。
fn run_frames(game: &mut GameState, frames: usize) {
    for _ in 0..frames {
        game.update_scripts(DT);
    }
}

/// DLC 開始メッセージ (MESG) の全体空間 FormID を EDID から引く
/// (EDID 索引は大文字キー)。キューへの積まれ方は経路によって
/// 16 進 FormID 文字列の場合と EDID 文字列の場合があるため、
/// 呼び出し側は両形式で照合する。
fn dlc_start_message_ids(game: &GameState) -> Vec<String> {
    [
        "DLC01DOWNLOADMESSAGE",
        "DLC02STARTMESSAGE",
        "DLC03STARTMESSAGE",
        "DLC05STARTMESSAGE",
    ]
    .iter()
    .filter_map(|edid| game.master_context.mesg_edid_map.get(*edid))
    .map(|id| format!("{:08X}", id.0))
    .collect()
}

/// DLC 開始メッセージの EDID 群 (テキスト経路の ShowMessage は
/// EDID 文字列のままキューへ積む)。
const DLC_START_MESSAGE_EDIDS: [&str; 4] = [
    "DLC01DownloadMessage",
    "DLC02StartMessage",
    "DLC03StartMessage",
    "DLC05StartMessage",
];

/// 5 つの DLC 開始クエストの全体空間 FormID を EDID から引く
/// (EDID 索引は大文字キー)。
fn dlc_start_quest_ids(game: &GameState) -> Vec<FormId> {
    [
        "DLC01QUEST01",
        "DLC02OA1",
        "DLC03CREATORQUEST",
        "DLC04MQ01",
        "DLC05MZ1",
    ]
    .iter()
    .filter_map(|edid| game.master_context.quest_edid_map.get(*edid).copied())
    .collect()
}

#[test]
fn dlc_start_messages_wait_for_vault_exit() {
    let Some(mut game) = build_new_game_state() else {
        return;
    };

    // 前提: 対象レコードが実データに揃っていること (引けない場合は
    // テスト自体が無意味になるため、黙って通さず失敗させる)。
    let quest_ids = dlc_start_quest_ids(&game);
    assert_eq!(quest_ids.len(), 5, "DLC 開始クエスト 5 件が引けること");
    let message_ids = dlc_start_message_ids(&game);
    assert_eq!(message_ids.len(), 4, "DLC 開始メッセージ 4 件が引けること");

    // CG00 開始状態: RadioEnclaveREF は初期無効のままであること。
    // (本番の関数ディスパッチ経路で GetDisabled を直接確認する。
    // クエストスクリプト側の SCDA 経路は後段のフレーム実行で
    // 振る舞いとして検証する。)
    assert!(
        game.vm.disabled_objects.contains(&RADIO_ENCLAVE_REF),
        "RadioEnclaveREF が種付けで初期無効として登録されること"
    );
    let disabled = fo3_script::functions::dispatch(
        "getdisabled",
        &[],
        Some(RADIO_ENCLAVE_REF),
        &mut game.vm,
    )
    .expect("GetDisabled がディスパッチできること")
    .expect("GetDisabled が値を返すこと");
    assert_eq!(disabled, 1.0, "GetDisabled は 1 (無効) を返すこと");

    // 100 秒分の本番フレーム: どの DLC 開始クエストも進まず、
    // 開始メッセージも出ないこと (最長タイマーは 60 秒)。
    run_frames(&mut game, 400);
    for quest in &quest_ids {
        assert_eq!(
            game.vm.get_stage(*quest),
            0,
            "DLC 開始クエスト {:?} はステージ 0 のままであること",
            quest
        );
    }
    for queued in &game.vm.show_messages {
        assert!(
            !message_ids.contains(queued)
                && !DLC_START_MESSAGE_EDIDS
                    .iter()
                    .any(|edid| edid.eq_ignore_ascii_case(queued)),
            "DLC 開始メッセージ {} が CG00 中に出ないこと",
            queued
        );
    }

    // 荒野入場の模擬: 原典の有効化行そのものを本番テキスト経路で
    // 実行する (CG04sunBlindSCRIPT の `RadioEnclaveREF.enable`)。
    game.vm
        .execute_statement("RadioEnclaveRef.Enable", None)
        .expect("Enable 行が実行できること");
    let disabled_after = fo3_script::functions::dispatch(
        "getdisabled",
        &[],
        Some(RADIO_ENCLAVE_REF),
        &mut game.vm,
    )
    .expect("GetDisabled がディスパッチできること")
    .expect("GetDisabled が値を返すこと");
    assert_eq!(disabled_after, 0.0, "Enable 後は GetDisabled が 0 になること");

    // 60 秒タイマー + 余裕分を回すと Anchorage の合図チェーンが
    // 完走すること: ステージ 10 へ進み、開始メッセージが出る。
    run_frames(&mut game, 400);
    assert_eq!(
        game.vm.get_stage(DLC02_OA1),
        10,
        "有効化後は DLC02OA1 がステージ 10 へ進むこと"
    );
    let anchorage_message = format!("{:08X}", {
        game.master_context
            .mesg_edid_map
            .get("DLC02STARTMESSAGE")
            .expect("DLC02StartMessage が引けること")
            .0
    });
    assert!(
        game.vm.show_messages.contains(&anchorage_message)
            || game
                .vm
                .show_messages
                .iter()
                .any(|q| q.eq_ignore_ascii_case("DLC02StartMessage")),
        "DLC02StartMessage がキューに入ること (キュー: {:?})",
        game.vm.show_messages
    );
}
