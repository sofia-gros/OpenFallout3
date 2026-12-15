//! Step 13/14 残件の実データ検証: NPC 死亡の E2E 伝播。
//!
//! 本番経路をそのまま駆動する:
//! プレイヤー攻撃 (`action::perform_player_attack`) → 戦闘解決の体力蓄積
//! (`CombatResolver`) → 死亡反映 (`reflect_death`: 配置フラグ・
//! `AiManager::mark_dead`・OnDeath イベント発行) → ディスパッチャ消化
//! (`EventDispatcher::process_queue`、`GameState::update` が毎フレーム
//! 呼ぶのと同じ呼び出し) → 実スクリプトの OnDeath ブロック実行。
//!
//! 対象はすべて実 ESM の実レコード:
//! - TenpennyGuardTargetPractice1 (ベース 0x000156D2、実 ACHR
//!   0x00017A14、体力 70)。スクリプト TenpennyGuardScript の
//!   OnDeath は `set MS12.CountDead to MS12.CountDead + 1`。
//! - DoctorBanfield (ベース 0x000156D9、実 ACHR 0x00017A06、体力 70)。
//!   パッケージ Begin にトピック (DIALOGUETENPENNY*STARTTOPIC) を持ち、
//!   スケジュール切替が `vm.say_queue` で観測できる。スクリプト
//!   DoctorBanfieldScript の OnDeath は `set MS12.DB to 2` と
//!   `set MS12.CountDead to MS12.CountDead + 1`。
//!
//! 正典: GECK Wiki `Begin OnDeath [KillerRef]` (OnDeath は死亡時に
//! 1 回だけ発火する)。AI 側の停止は `AiManager::mark_dead` の契約
//! (死亡アクターは `update` の評価対象から外れる) に従う。
//!
//! 実 ESM が無い環境ではスキップする (step14/17b と同じ方式)。

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_engine::interact::{InteractableKind, InteractableObject};
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;
use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_vfs::VfsManager;
use glam::Vec3;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
/// TenpennyGuardNight1Ref (実 ACHR)。
const GUARD_REF: u32 = 0x00017A14;
/// TenpennyGuardTargetPractice1。
const GUARD_BASE: u32 = 0x000156D2;
/// DoctorBanfieldRef (実 ACHR)。
const BANFIELD_REF: u32 = 0x00017A06;
/// DoctorBanfield。
const BANFIELD_BASE: u32 = 0x000156D9;

fn build_game(master: EsmMasterContext) -> GameState {
    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = fo3_engine::combat::CombatResolver::from_master(&master);
    let radio_manager = fo3_engine::radio::RadioManager::new(&master);
    let mut vfs = VfsManager::new();
    let anim = fo3_engine::anim::AnimState::new(
        &GameTarget::Cell("TenpennyTower".into()),
        &mut vfs,
    );
    let player = fo3_engine::player::PlayerController::new(
        1.0,
        Vec3::ZERO,
        fo3_physics::RapierPhysicsWorld::new(),
    );
    GameState {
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
    }
}

fn actor_obj(ref_id: u32, base_id: u32, edid: &str, pos: Vec3) -> InteractableObject {
    InteractableObject {
        cell_id: None,
        form_id: ref_id,
        base_id,
        edid: edid.to_string(),
        name: edid.to_string(),
        position: pos,
        height: 125.0,
        radius: 20.0,
        kind: InteractableKind::Actor {
            form_id: ref_id,
            base_form_id: base_id,
            is_dead: false,
        },
    }
}

/// `setup_scripts_for_cell` §2 と同じ手順で、interactables の
/// ベーススクリプトをディスパッチャーへアタッチする (本番のセル
/// ロード時に各配置物へ行われる処理そのもの)。
fn attach_base_scripts(game: &mut GameState) {
    let master = game.master_context.clone();
    for o in &game.interactables {
        let obj_id = FormId(o.form_id);
        let base_id = FormId(o.base_id);
        game.vm.refr_base_map.insert(obj_id, base_id);
        if let Some(npc) = master.npc_map.get(&base_id) {
            if let Some(script_id) = npc.script {
                game.dispatcher.attach_script(obj_id, script_id);
                game.vm.attached_scripts.insert(obj_id, script_id);
            }
        }
    }
}

fn count_dead(game: &GameState, ms12: FormId) -> f64 {
    game.vm
        .get_quest_script_variable(ms12, "countdead")
        .unwrap_or(0.0)
}

/// フォーカス中のアクターを本番攻撃経路で死亡させる。
fn kill_focused(game: &mut GameState, ref_id: u32) {
    let pos = game
        .interactables
        .iter()
        .find(|o| o.form_id == ref_id)
        .map(|o| o.position)
        .expect("対象が配置されていること");
    let eye = pos + Vec3::new(0.0, -100.0, 60.0);
    let aim = Vec3::new(0.0, 1.0, 0.0);
    let mut attacks = 0;
    while !game.ai.is_dead(FormId(ref_id)) && attacks < 500 {
        fo3_engine::action::perform_player_attack(game, eye, aim, false);
        attacks += 1;
    }
    assert!(
        game.ai.is_dead(FormId(ref_id)),
        "攻撃 {} 回以内に死亡へ伝播すること",
        attacks
    );
}

fn actor_is_dead_flag(game: &GameState, ref_id: u32) -> bool {
    match game
        .interactables
        .iter()
        .find(|o| o.form_id == ref_id)
        .map(|o| &o.kind)
    {
        Some(InteractableKind::Actor { is_dead, .. }) => *is_dead,
        _ => false,
    }
}

#[test]
fn npc_death_propagates_and_ondeath_fires_exactly_once() {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
    let ms12 = *master.quest_edid_map.get("MS12").expect("MS12 quest");
    let mut game = build_game(master);

    let guard_pos = Vec3::new(2265.7166, 1716.1001, 2784.0);
    let banfield_pos = Vec3::new(1213.0862, 1416.5021, 3104.0);
    game.interactables.push(actor_obj(
        GUARD_REF,
        GUARD_BASE,
        "TenpennyGuardNight1Ref",
        guard_pos,
    ));
    game.interactables.push(actor_obj(
        BANFIELD_REF,
        BANFIELD_BASE,
        "DoctorBanfieldRef",
        banfield_pos,
    ));
    attach_base_scripts(&mut game);
    game.ai
        .register_actor(FormId(GUARD_REF), FormId(GUARD_BASE), &game.master_context);
    game.ai.register_actor(
        FormId(BANFIELD_REF),
        FormId(BANFIELD_BASE),
        &game.master_context,
    );

    // --- Banfield: 死亡前に AI 評価が実際に走ること ---
    // スケジュール駆動のパッケージ切替で Begin トピックが say_queue へ
    // 積まれるのが、パッケージ評価の外部観測可能な痕跡。
    let positions: HashMap<FormId, Vec3> = [
        (FormId(GUARD_REF), guard_pos),
        (FormId(BANFIELD_REF), banfield_pos),
    ]
    .into_iter()
    .collect();
    let banfield_says = |game: &GameState| {
        game.vm
            .say_queue
            .iter()
            .filter(|(actor, _)| *actor == Some(FormId(BANFIELD_REF)))
            .count()
    };
    let mut hours = 0;
    while banfield_says(&game) == 0 && hours < 48 {
        game.ai.update(
            &mut game.vm,
            &game.master_context,
            &game.nav_graph,
            &positions,
        );
        game.vm.advance_game_clock(3600.0);
        hours += 1;
    }
    assert!(
        banfield_says(&game) > 0,
        "死亡前の Banfield はスケジュールパッケージが評価され Begin トピックが発火すること"
    );
    assert_eq!(count_dead(&game, ms12), 0.0, "死亡前は CountDead は 0");

    // --- Guard: 本番攻撃経路で殺害 → 伝播 → OnDeath 1 回 ---
    game.focused_interactable = game
        .interactables
        .iter()
        .find(|o| o.form_id == GUARD_REF)
        .cloned();
    kill_focused(&mut game, GUARD_REF);
    assert!(actor_is_dead_flag(&game, GUARD_REF), "配置側の死亡フラグが立つこと");
    // イベントはキュー消化前は未実行 (発行と実行の分離も本番どおり)。
    assert_eq!(count_dead(&game, ms12), 0.0, "消化前は OnDeath 未実行");
    let _ = game.dispatcher.process_queue(&mut game.vm);
    assert_eq!(
        count_dead(&game, ms12),
        1.0,
        "Guard の OnDeath で MS12.CountDead が 1 増えること"
    );

    // --- Banfield: 殺害 → OnDeath 1 回 (DB=2, CountDead +1) ---
    game.focused_interactable = game
        .interactables
        .iter()
        .find(|o| o.form_id == BANFIELD_REF)
        .cloned();
    kill_focused(&mut game, BANFIELD_REF);
    assert!(actor_is_dead_flag(&game, BANFIELD_REF));
    let _ = game.dispatcher.process_queue(&mut game.vm);
    assert_eq!(
        game.vm.get_quest_script_variable(ms12, "db"),
        Some(2.0),
        "Banfield の OnDeath で MS12.DB が 2 になること"
    );
    assert_eq!(count_dead(&game, ms12), 2.0, "CountDead は 2 件分");

    // --- 死亡後: 更新・攻撃・キュー消化を繰り返しても何も起きない ---
    let says_at_death = game.vm.say_queue.len();
    for _ in 0..48 {
        game.ai.update(
            &mut game.vm,
            &game.master_context,
            &game.nav_graph,
            &positions,
        );
        game.vm.advance_game_clock(3600.0);
    }
    // 死体への追加攻撃はフォーカス判定 (is_dead) で早期 return する。
    fo3_engine::action::perform_player_attack(
        &mut game,
        banfield_pos + Vec3::new(0.0, -100.0, 60.0),
        Vec3::new(0.0, 1.0, 0.0),
        false,
    );
    let _ = game.dispatcher.process_queue(&mut game.vm);
    assert_eq!(
        game.vm.say_queue.len(),
        says_at_death,
        "死亡後の Banfield はスケジュールが回ってもパッケージが発火しないこと"
    );
    assert_eq!(count_dead(&game, ms12), 2.0, "OnDeath は二重発火しないこと");
    assert_eq!(
        game.vm.get_quest_script_variable(ms12, "db"),
        Some(2.0),
        "MS12.DB も変化しないこと"
    );
}
