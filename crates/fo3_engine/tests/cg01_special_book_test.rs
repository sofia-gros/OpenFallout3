//! CG01 SPECIAL ブックの本番経路リグレッション (2026-12-16 GUI レーン)。
//!
//! 実データ (Fallout3.esm) + 本番の登録経路
//! (`GameState::setup_scripts_for_cell`) + 本番の作動経路
//! (`EventDispatcher::dispatch_activate`) + 本番フレーム順序
//! (音声 → chargen poll → スクリプト) で、以下を固定する:
//!
//! - CG01 ステージ 30 以上で CG01SpecialBookREF を作動させると、
//!   その OnActivate (CG01SpecialBookSCRIPT 0x0002ECB9) が
//!   ステージを 50 に進め、`ssbmp 40` で SPECIAL ブック
//!   (SPECIALBookMenu) が開く。
//! - ブック表示中は MenuMode で CG01 のタイマー連鎖が止まり、
//!   ステージは 50 のまま保持される。
//! - 未配分の間は確定できず、全 40 点を配分すると確定できて
//!   プレイヤーの SPECIAL が AV ストアへ書かれる。
//! - 確定後は GameMode が再開し、ステージ 50 の結果スクリプトが
//!   張ったタイマー (10 秒) が満了してステージ 70 へ進む。
//!
//! 原典の連鎖 (実 ESM の SCTX 実測):
//! - CG01SpecialBookSCRIPT OnActivate: `getStage CG01 >= 30 &&
//!   getStageDone CG01 50 == 0` のとき `setstage CG01 50` →
//!   `ssbmp 40`。
//! - CG01 ステージ 50 結果: `set CG01.timer to 10` +
//!   `set CG01.runTimer to 1`。CG01SCRIPT GameMode: タイマー満了で
//!   `getstageDone CG01 50 == 1 && getstageDone CG01 70 == 0` なら
//!   `setstage CG01 70`。
//! - メニュー定義は出荷データ menus\specialbookmenu.xml
//!   (Fallout - Misc.bsa)。メニュー種別 1060 は fo3_ui
//!   SpecialBookMenuState の実証定数。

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

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const CG01: FormId = FormId(0x00014E83);
/// CG01SpecialBookREF (Vault101d 配置、ベース BabyBookActivator
/// 0x00061215、スクリプト CG01SpecialBookSCRIPT 0x0002ECB9)。
const BOOK_REF: FormId = FormId(0x0002ECC0);
const PLAYER: FormId = FormId(0x00000014);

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
fn cg01_special_book_end_to_end() {
    let Some(mut game) = build_game() else { return };

    // 本番の登録経路: セル内の配置 (本の REFR を含む) のスクリプトを
    // ディスパッチャへ登録する。
    game.setup_scripts_for_cell("Vault101d", &[]);
    assert!(
        game.dispatcher.instances.contains_key(&BOOK_REF),
        "CG01SpecialBookREF のスクリプトインスタンスが登録されていない"
    );

    let mut output = NullOutput;

    // ステージ 30 (本が読める段階) まで進めた状態で本を作動させる。
    game.vm.set_stage(CG01, 30);
    let handled = game
        .dispatcher
        .dispatch_activate(BOOK_REF, PLAYER, &mut game.vm)
        .expect("dispatch_activate");
    assert!(handled, "本の OnActivate が処理されなかった");
    assert_eq!(
        game.vm.get_stage(CG01),
        50,
        "OnActivate でステージ 50 に進んでいない"
    );

    // 次フレームの chargen poll でブックが開く。
    step_frame(&mut game, &mut output);
    match &game.chargen_menu.mode {
        ChargenMode::SpecialBook(dist) => {
            assert_eq!(dist.target_total, 40, "ssbmp の引数 40 が目標になっていない");
            assert_eq!(dist.values, [5; 7], "初期 SPECIAL は基礎値 5 でない");
            assert_eq!(dist.remaining(), 5);
        }
        other => panic!("SPECIAL ブックが開いていない: {:?}", other),
    }

    // ブック表示中は MenuMode でタイマーが止まる。タイマーは
    // 10 秒 = dt 0.1 で 100 フレーム相当なので、150 フレーム回しても
    // ステージは 50 のままのはず。
    for _ in 0..150 {
        step_frame(&mut game, &mut output);
        assert_eq!(
            game.vm.get_stage(CG01),
            50,
            "ブック表示中にステージが進んだ"
        );
        assert!(
            matches!(game.chargen_menu.mode, ChargenMode::SpecialBook(_)),
            "ブックが勝手に閉じた"
        );
    }

    // 未配分の間は確定できない。
    game.chargen_menu.activate(&mut game.vm);
    assert!(
        matches!(game.chargen_menu.mode, ChargenMode::SpecialBook(_)),
        "未配分なのに確定できてしまった"
    );

    // Strength (選択初期位置) へ 5 点を配分して全点消化する。
    for _ in 0..5 {
        game.chargen_menu.value_right();
    }
    match &game.chargen_menu.mode {
        ChargenMode::SpecialBook(dist) => {
            assert!(dist.is_complete(), "全点配分したのに完了にならない");
            assert_eq!(dist.values[0], 10);
        }
        other => panic!("ブックが閉じている: {:?}", other),
    }
    game.chargen_menu.activate(&mut game.vm);
    assert_eq!(game.chargen_menu.mode, ChargenMode::None, "確定で閉じていない");

    // 確定値がプレイヤーの AV ストア (SCDA インデックスキー) へ
    // 書かれている。
    let avs = &game.vm.actor_values_by_index[&PLAYER];
    assert_eq!(avs[&5], 10.0, "Strength が 10 になっていない");
    assert_eq!(avs[&6], 5.0, "Perception が 5 のままになっていない");
    assert_eq!(avs[&11], 5.0, "Luck が 5 のままになっていない");

    // GameMode 再開後、タイマー満了でステージ 70 へ進む。
    let mut reached_70 = false;
    for _ in 0..400 {
        step_frame(&mut game, &mut output);
        if game.vm.get_stage(CG01) >= 70 {
            reached_70 = true;
            break;
        }
    }
    assert!(reached_70, "ブック確定後にステージ 70 へ進まなかった");
}
