//! スクリプト被覆拡大 (S-TP / blk52 バーンダウン + S-CG01DAD-4/5) の
//! 回帰テスト (SCRIPT-COVERAGE-REPORT 参照)。
//!
//! - 新規実装コマンドの保持状態・要求キューを、テキスト経路
//!   (execute_result_script / execute_statement) と名前ディスパッチ
//!   の両方で検証する。
//! - S-CG01DAD-4: ステージ鏡像がマネージャの単調増加に追従すること。
//! - 実データ: CG01 のステージ後退試行と、SetActorFullName の
//!   MESG テキスト解決。

use std::path::Path;

use fo3_esm::reader::EsmReader;
use fo3_esm::records::quest::{QuestRecord, QuestStage};
use fo3_esm::{EsmMasterContext, FormId};
use fo3_script::functions::dispatch;
use fo3_script::parser::Expr;
use fo3_script::ScriptVm;

const FALLOUT3_ESM: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const PLAYER: FormId = FormId(0x14);
const ACTOR: FormId = FormId(0x0002EA3B);

fn num(v: u32) -> Expr {
    Expr::Number(v as f32)
}

fn load_fallout3_vm() -> Option<(EsmMasterContext, ScriptVm)> {
    let path = Path::new(FALLOUT3_ESM);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return None;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);
    Some((master, vm))
}

// ---------------------------------------------------------------------------
// アクター / AI 状態系 (coverage.rs)
// ---------------------------------------------------------------------------

#[test]
fn set_combat_style_records_and_clears() {
    let mut vm = ScriptVm::new();
    let style = FormId(0x00012345);
    dispatch("setcombatstyle", &[num(style.0)], Some(ACTOR), &mut vm).unwrap();
    assert_eq!(vm.combat_style_of(ACTOR), Some(style));
    // 0 の設定は上書き解除
    dispatch("setcombatstyle", &[num(0)], Some(ACTOR), &mut vm).unwrap();
    assert_eq!(vm.combat_style_of(ACTOR), None);
    // テキスト経路 (ドット記法)
    vm.execute_result_script("player.setcombatstyle 0x00023456", None)
        .unwrap();
    assert_eq!(vm.combat_style_of(PLAYER), Some(FormId(0x00023456)));
    assert!(!vm.dropped_text_commands.contains_key("setcombatstyle"));
}

#[test]
fn execute_statement_bridge_reaches_new_commands() {
    // execute_statement を直接叩く経路でも橋渡しで実装へ届くこと。
    let mut vm = ScriptVm::new();
    vm.execute_statement("player.setcombatstyle 0x00012345", None)
        .unwrap();
    assert_eq!(vm.combat_style_of(PLAYER), Some(FormId(0x00012345)));
    assert!(vm.dropped_text_commands.is_empty());
}

#[test]
fn crime_and_alarm_commands() {
    let mut vm = ScriptVm::new();
    dispatch("ignorecrime", &[num(1)], Some(ACTOR), &mut vm).unwrap();
    assert!(vm.ignores_crime(ACTOR));
    dispatch("ignorecrime", &[num(0)], Some(ACTOR), &mut vm).unwrap();
    assert!(!vm.ignores_crime(ACTOR));

    dispatch("scaonactor", &[], Some(ACTOR), &mut vm).unwrap();
    assert_eq!(vm.combat_alarm_stops, vec![ACTOR]);

    // 引数なし = プレイヤーが襲撃者 (assaulter None)
    dispatch("sendassaultalarm", &[], Some(ACTOR), &mut vm).unwrap();
    assert_eq!(vm.assault_alarm_events.len(), 1);
    assert_eq!(vm.assault_alarm_events[0].reporter, ACTOR);
    assert_eq!(vm.assault_alarm_events[0].assaulter, None);
    // 引数アクター指定
    dispatch(
        "sendassaultalarm",
        &[num(0x00023456)],
        Some(ACTOR),
        &mut vm,
    )
    .unwrap();
    assert_eq!(
        vm.assault_alarm_events[1].assaulter,
        Some(FormId(0x00023456))
    );
}

#[test]
fn wait_stop_waiting_and_play_idle() {
    let mut vm = ScriptVm::new();
    dispatch("wait", &[num(0x00012345)], Some(ACTOR), &mut vm).unwrap();
    assert_eq!(vm.wait_requests, vec![(ACTOR, FormId(0x00012345))]);
    dispatch("stopwaiting", &[num(0x00012345)], Some(ACTOR), &mut vm).unwrap();
    assert_eq!(vm.stop_waiting_requests, vec![(ACTOR, FormId(0x00012345))]);
    // 引数なしは原典の抽出失敗どおり no-op
    dispatch("wait", &[], Some(ACTOR), &mut vm).unwrap();
    assert_eq!(vm.wait_requests.len(), 1);

    dispatch(
        "playidle",
        &[Expr::String("LooseIdle".to_string())],
        Some(ACTOR),
        &mut vm,
    )
    .unwrap();
    assert_eq!(
        vm.idle_play_requests,
        vec![(ACTOR, "LooseIdle".to_string())]
    );
}

#[test]
fn pc_faction_flag_family_roundtrip() {
    let mut vm = ScriptVm::new();
    let faction = 0x00012345u32;
    // (派閥, 値) 形式
    dispatch("setpcexpelled", &[num(faction), num(1)], None, &mut vm).unwrap();
    assert_eq!(
        dispatch("getpcexpelled", &[num(faction)], None, &mut vm).unwrap(),
        Some(1.0)
    );
    dispatch("setpcexpelled", &[num(faction), num(0)], None, &mut vm).unwrap();
    assert_eq!(
        dispatch("getpcexpelled", &[num(faction)], None, &mut vm).unwrap(),
        Some(0.0)
    );
    // ビットが独立していること (攻撃 32 / 殺人 64 / 敵対 16)
    dispatch("setpcfactionattack", &[num(faction), num(1)], None, &mut vm).unwrap();
    dispatch("setpcfactionmurder", &[num(faction), num(1)], None, &mut vm).unwrap();
    assert_eq!(
        dispatch("getpcfactionattack", &[num(faction)], None, &mut vm).unwrap(),
        Some(1.0)
    );
    assert_eq!(
        dispatch("getpcfactionmurder", &[num(faction)], None, &mut vm).unwrap(),
        Some(1.0)
    );
    assert_eq!(
        dispatch("getpcenemyoffaction", &[num(faction)], None, &mut vm).unwrap(),
        Some(0.0)
    );
    // subject = 派閥の形式
    dispatch("setpcenemyoffaction", &[num(1)], Some(FormId(faction)), &mut vm).unwrap();
    assert_eq!(
        dispatch("getpcenemyoffaction", &[num(faction)], None, &mut vm).unwrap(),
        Some(1.0)
    );
}

#[test]
fn amount_sold_stolen_and_is_swimming() {
    let mut vm = ScriptVm::new();
    vm.amount_sold_stolen = 1234;
    assert_eq!(
        dispatch("getamountsoldstolen", &[], Some(PLAYER), &mut vm).unwrap(),
        Some(1234.0)
    );
    vm.locals.insert("0002EA3B.isswimming".to_string(), 1.0);
    assert_eq!(
        dispatch("isswimming", &[], Some(ACTOR), &mut vm).unwrap(),
        Some(1.0)
    );
    assert_eq!(
        dispatch("isswimming", &[], Some(PLAYER), &mut vm).unwrap(),
        Some(0.0)
    );
}

// ---------------------------------------------------------------------------
// ワールド状態系 (worldcmds.rs)
// ---------------------------------------------------------------------------

#[test]
fn place_at_me_allocates_and_records() {
    let mut vm = ScriptVm::new();
    let base = FormId(0x00012345);
    let r1 = dispatch("placeatme", &[num(base.0)], Some(PLAYER), &mut vm).unwrap();
    let id1 = vm.spawn_requests[0].new_ref;
    assert_eq!(r1, Some(id1.0 as f32), "戻り値は新規参照 ID");
    assert_eq!(id1, FormId(0xFF00_0000));
    assert_eq!(vm.spawn_requests[0].count, 1, "Count 既定 1");
    // 2 回目は別の ID (f32 で正確に往復できる刻み)
    let r2 = dispatch(
        "placeatme",
        &[num(base.0), num(3), num(10), num(1)],
        Some(PLAYER),
        &mut vm,
    )
    .unwrap();
    let id2 = vm.spawn_requests[1].new_ref;
    assert_ne!(id1, id2);
    assert_eq!(r2, Some(id2.0 as f32));
    assert_eq!(vm.spawn_requests[1].count, 3);
    assert_eq!(vm.spawn_requests[1].distance, 10);
    assert_eq!(vm.spawn_requests[1].direction, 1);
    // leveled 版
    dispatch("placeleveledactoratme", &[num(base.0), num(2)], Some(PLAYER), &mut vm).unwrap();
    assert!(vm.spawn_requests[2].leveled);
    assert_eq!(vm.spawn_requests[2].level_modifier, 2);
}

#[test]
fn ownership_defaults_to_player_base() {
    let mut vm = ScriptVm::new();
    let refr = FormId(0x0002EA50);
    dispatch("setownership", &[], Some(refr), &mut vm).unwrap();
    assert_eq!(
        vm.ownership.get(&refr),
        Some(&FormId(0x00000007)),
        "引数省略時はプレイヤーベースフォームが所有者"
    );
    dispatch("setownership", &[num(0x00012345)], Some(refr), &mut vm).unwrap();
    assert_eq!(vm.ownership.get(&refr), Some(&FormId(0x00012345)));
    // セル所有も同じ省略規則
    dispatch("setcellownership", &[num(0x00011111)], Some(refr), &mut vm).unwrap();
    assert_eq!(
        vm.cell_ownership.get(&refr),
        Some(&FormId(0x00011111))
    );
}

#[test]
fn world_state_commands() {
    let mut vm = ScriptVm::new();
    // SetCellPublicFlag (セル, 値) 形式
    dispatch("setcellpublicflag", &[num(0x00011111), num(1)], None, &mut vm).unwrap();
    assert_eq!(vm.cell_public_flags.get(&FormId(0x00011111)), Some(&true));
    // SetZoneRespawns: 0 で無効化
    dispatch("setzonerespawns", &[num(0x00012222), num(0)], None, &mut vm).unwrap();
    assert_eq!(vm.zone_respawn_flags.get(&FormId(0x00012222)), Some(&false));
    dispatch("setzonerespawns", &[num(0x00012222), num(1)], None, &mut vm).unwrap();
    assert_eq!(vm.zone_respawn_flags.get(&FormId(0x00012222)), Some(&true));
    // SetItemValue はベースフォームへ書く
    vm.refr_base_map.insert(ACTOR, FormId(0x00013333));
    dispatch("setitemvalue", &[num(77)], Some(ACTOR), &mut vm).unwrap();
    assert_eq!(vm.item_value_overrides.get(&FormId(0x00013333)), Some(&77));
    // 商人コンテナ
    dispatch("setmerchantcontainer", &[num(0x00014444)], Some(ACTOR), &mut vm).unwrap();
    assert_eq!(
        vm.merchant_containers.get(&ACTOR),
        Some(&FormId(0x00014444))
    );
    // 話者・最終ドア・リセット要求
    dispatch("settalkingactivatoractor", &[num(0x00015555)], Some(ACTOR), &mut vm).unwrap();
    assert_eq!(vm.talking_activator_actor, Some(FormId(0x00015555)));
    dispatch("setlastextdooractivated", &[], Some(ACTOR), &mut vm).unwrap();
    assert_eq!(vm.last_ext_door_activated, Some(ACTOR));
    dispatch("resetinterior", &[num(0x00016666)], None, &mut vm).unwrap();
    assert_eq!(vm.interior_reset_requests, vec![FormId(0x00016666)]);
    dispatch("resetinventory", &[], Some(ACTOR), &mut vm).unwrap();
    assert_eq!(vm.reset_inventory_requests, vec![ACTOR]);
}

#[test]
fn navmesh_hex_string_commands() {
    let mut vm = ScriptVm::new();
    dispatch(
        "disablenavmesh",
        &[Expr::String("000123AB".to_string())],
        None,
        &mut vm,
    )
    .unwrap();
    assert!(vm.navmesh_disabled.contains(&FormId(0x000123AB)));
    dispatch(
        "enablenavmesh",
        &[Expr::String("000123AB".to_string())],
        None,
        &mut vm,
    )
    .unwrap();
    assert!(!vm.navmesh_disabled.contains(&FormId(0x000123AB)));
}

// ---------------------------------------------------------------------------
// 要求キュー系 (requests.rs)
// ---------------------------------------------------------------------------

#[test]
fn request_counter_commands() {
    let mut vm = ScriptVm::new();
    dispatch("autosave", &[], None, &mut vm).unwrap();
    dispatch("autosave", &[], None, &mut vm).unwrap();
    assert_eq!(vm.autosave_requests, 2);
    dispatch("forcesave", &[], None, &mut vm).unwrap();
    assert_eq!(vm.force_save_requests, 1);
    dispatch("pipboyradiooff", &[], None, &mut vm).unwrap();
    assert_eq!(vm.pipboy_radio_off_requests, 1);
    dispatch("forceradiostationupdate", &[], None, &mut vm).unwrap();
    assert_eq!(vm.radio_station_update_requests, 1);
    dispatch("setpcsleephours", &[num(8)], None, &mut vm).unwrap();
    assert_eq!(vm.pc_sleep_hours, Some(8));
    dispatch("enablefasttravel", &[num(0)], None, &mut vm).unwrap();
    assert!(!vm.fast_travel_enabled);
    dispatch("enablefasttravel", &[num(1)], None, &mut vm).unwrap();
    assert!(vm.fast_travel_enabled);
    dispatch("setpccanusepowerarmor", &[num(1)], None, &mut vm).unwrap();
    assert!(vm.pc_can_use_power_armor);
    dispatch("autodisplayobjectives", &[num(1)], None, &mut vm).unwrap();
    assert!(vm.auto_display_objectives);
    dispatch("setlocationspecificloadscreensonly", &[num(1)], None, &mut vm).unwrap();
    assert!(vm.location_specific_load_screens_only);
    dispatch("killquestupdates", &[], None, &mut vm).unwrap();
    assert!(vm.quest_updates_killed);
}

#[test]
fn sound_and_weapon_requests() {
    let mut vm = ScriptVm::new();
    dispatch("playsound3d", &[num(0x00012345)], Some(ACTOR), &mut vm).unwrap();
    assert_eq!(vm.sound3d_queue, vec![(FormId(0x00012345), ACTOR)]);
    dispatch("setbroadcaststate", &[num(1)], Some(ACTOR), &mut vm).unwrap();
    assert_eq!(vm.broadcast_states.get(&ACTOR), Some(&true));
    dispatch("setnoactivationsound", &[num(0x00012346)], None, &mut vm).unwrap();
    assert_eq!(vm.no_activation_sound, Some(FormId(0x00012346)));
    dispatch("clearnoactivationsound", &[], None, &mut vm).unwrap();
    assert_eq!(vm.no_activation_sound, None);
    dispatch("castimmediateonself", &[num(0x00012347)], Some(ACTOR), &mut vm).unwrap();
    assert_eq!(vm.cast_requests, vec![(ACTOR, FormId(0x00012347))]);
    dispatch("fireweapon", &[num(0x00012348)], Some(ACTOR), &mut vm).unwrap();
    assert_eq!(vm.weapon_fire_requests, vec![(ACTOR, FormId(0x00012348))]);
    // UseWeapon の省略時既定: CrouchToReload / HoldFire = 1
    dispatch("useweapon", &[num(0x00012349)], Some(ACTOR), &mut vm).unwrap();
    let req = &vm.weapon_use_requests[0];
    assert!(req.crouch_to_reload && req.hold_fire);
    assert!(!req.always_hit && !req.do_no_damage);
}

#[test]
fn add_tag_skills_forms() {
    let mut vm = ScriptVm::new();
    // 出荷データの実使用 (引数なし) は原典でも抽出失敗で no-op
    vm.execute_result_script("AddTagSkills", None).unwrap();
    assert!(vm.chargen_events.is_empty());
    assert!(!vm.dropped_text_commands.contains_key("addtagskills"));
    // 引数ありは SetTagSkills と同じ chargen_events 形式で記録される
    dispatch("addtagskills", &[num(3)], None, &mut vm).unwrap();
    assert_eq!(vm.chargen_events, vec!["addtagskills:3".to_string()]);
}

// ---------------------------------------------------------------------------
// コンソール系 (console_cmds.rs)
// ---------------------------------------------------------------------------

#[test]
fn console_toggles_and_gates() {
    let mut vm = ScriptVm::new();
    dispatch("toggletrees", &[], None, &mut vm).unwrap();
    assert!(vm.console_flag("trees"));
    dispatch("toggletrees", &[], None, &mut vm).unwrap();
    assert!(!vm.console_flag("trees"));
    // ToggleRefractionDebug はゲート不成立では反転しない
    dispatch("togglerefractiondebug", &[], None, &mut vm).unwrap();
    assert!(!vm.console_flag("refraction_debug"));
    vm.refraction_debug_master = true;
    vm.refraction_debug_level = 2;
    dispatch("togglerefractiondebug", &[], None, &mut vm).unwrap();
    assert!(vm.console_flag("refraction_debug"));
    // ClearAdaptedLight もゲート制
    dispatch("clearadaptedlight", &[], None, &mut vm).unwrap();
    assert_eq!(vm.clear_adapted_light_requests, 0);
    vm.adapted_light_active = true;
    dispatch("clearadaptedlight", &[], None, &mut vm).unwrap();
    assert_eq!(vm.clear_adapted_light_requests, 1);
    // 要求系
    dispatch("resetallterminals", &[], None, &mut vm).unwrap();
    assert_eq!(vm.reset_all_terminals_requests, 1);
    dispatch("dumpniupdates", &[], None, &mut vm).unwrap();
    assert!(vm.console_flag("dump_ni_updates"));
    dispatch("deletereference", &[], Some(ACTOR), &mut vm).unwrap();
    assert_eq!(vm.delete_reference_requests, vec![ACTOR]);
    dispatch("testracesexterminal", &[], None, &mut vm).unwrap();
    assert!(vm.show_messages.iter().any(|m| m == "[RaceSexMenu]"));
}

// ---------------------------------------------------------------------------
// S-CG01DAD-4: ステージ鏡像の単調性
// ---------------------------------------------------------------------------

#[test]
fn stage_mirror_never_regresses() {
    let quest = FormId(0x00019999);
    let mut vm = ScriptVm::new();
    let record = QuestRecord {
        form_id: quest,
        editor_id: "TStageMirror".to_string(),
        stages: vec![
            QuestStage { index: 10, ..Default::default() },
            QuestStage { index: 16, ..Default::default() },
            QuestStage { index: 20, ..Default::default() },
        ],
        ..Default::default()
    };
    vm.quest_manager.register_quest(record);

    vm.set_stage(quest, 16);
    assert_eq!(vm.get_stage(quest), 16);
    assert_eq!(vm.quest_stages.get(&quest), Some(&16));
    // 後退指定: マネージャも鏡像も 16 のまま (旧実装は鏡像だけ 10 へ後退した)
    vm.set_stage(quest, 10);
    assert_eq!(vm.get_stage(quest), 16, "マネージャは単調増加");
    assert_eq!(
        vm.quest_stages.get(&quest),
        Some(&16),
        "鏡像もマネージャの現在値に同期すること (S-CG01DAD-4)"
    );
    vm.set_stage(quest, 20);
    assert_eq!(vm.quest_stages.get(&quest), Some(&20));
}

/// 実データ: CG01 で同じ後退試行をしても鏡像がマネージャと一致すること。
/// (ステージ 16 の Result Script 自体の副作用でステージが進む可能性が
/// あるため、不変条件は「後退試行で現在値が下がらず、鏡像が常に
/// マネージャの現在値と一致する」こととする。)
#[test]
fn stage_mirror_matches_manager_on_real_cg01() {
    let Some((master, mut vm)) = load_fallout3_vm() else {
        return;
    };
    let cg01 = master
        .quest_map
        .iter()
        .find(|(_, q)| q.editor_id == "CG01")
        .map(|(id, _)| *id)
        .expect("CG01 quest");
    vm.set_stage(cg01, 16);
    let current = vm.get_stage(cg01);
    assert!(current >= 16, "ステージ 16 へ進んでいること: {}", current);
    assert_eq!(
        vm.quest_stages.get(&cg01),
        Some(&current),
        "鏡像がマネージャの現在値と一致すること"
    );
    vm.set_stage(cg01, 10);
    assert_eq!(
        vm.get_stage(cg01),
        current,
        "後退試行で現在値が下がらないこと"
    );
    assert_eq!(vm.quest_stages.get(&cg01), Some(&current));
}

// ---------------------------------------------------------------------------
// 実データ: SetActorFullName の MESG テキスト解決
// ---------------------------------------------------------------------------

#[test]
fn set_actor_full_name_uses_real_mesg_text() {
    let Some((master, mut vm)) = load_fallout3_vm() else {
        return;
    };
    let (mesg_id, text) = master
        .mesg_map
        .iter()
        .find(|(_, m)| !m.text.is_empty())
        .map(|(id, m)| (*id, m.text.clone()))
        .expect("テキストを持つ MESG");
    dispatch("setactorfullname", &[num(mesg_id.0)], Some(ACTOR), &mut vm).unwrap();
    assert_eq!(
        vm.actor_name_overrides.get(&ACTOR),
        Some(&text),
        "引数 MESG の本文が表示名になること"
    );
}
