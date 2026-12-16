//! テキスト経路 (AST / execute_statement) スクリプトコマンド・センサスの
//! 修正に対する回帰テスト (TEXTPATH-CENSUS-REPORT 参照)。
//!
//! 対象:
//! - 字句解析: 数字始まり変数名 (`MQ07.90Follow`) と 0x7F 制御バイトで
//!   スクリプト全体がパースエラーで死んでいた問題。
//! - 式位置の関数呼び出しが 0.0 に落ちていた問題 (GetItemCount 等)。
//! - 無言消失していたコマンドの実装: AddToFaction / RemoveFromFaction /
//!   RewardKarma / SetPlayerTagSkill / メニュー記録スタブ。
//! - actor.rs の println スタブが ai_combat.rs の実実装を到達不能に
//!   していたシャドウ (StartCombat / StopCombat / GetDetected /
//!   GetDetectionLevel / GetShouldAttack)。
//! - EquipItem / UnequipItem / GetEquipped の装備ストア配線。
//! - 未実装コマンドの記録 (dropped_text_commands) と、残シーム一覧が
//!   実データ語彙と一致することのガード。

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use fo3_esm::reader::EsmReader;
use fo3_esm::{EsmMasterContext, FormId, LoadOrder};
use fo3_script::parser::{Parser, Statement};
use fo3_script::{ScriptError, ScriptVm};

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const FALLOUT3_ESM: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const ALL_ESMS: [&str; 6] = [
    "Fallout3.esm",
    "Anchorage.esm",
    "BrokenSteel.esm",
    "PointLookout.esm",
    "ThePitt.esm",
    "Zeta.esm",
];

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
// 字句解析の修正 (実データ)
// ---------------------------------------------------------------------------

/// INFO 0x0003174E の終了スクリプトは `set MQ07.90Follow to 1` を含み、
/// 数字始まり変数名のためスクリプト全体がパースエラーで死んでいた。
/// 修正後は全文が実行され、クエスト変数が実際に書かれること。
#[test]
fn digit_leading_variable_info_script_executes() {
    let Some((master, mut vm)) = load_fallout3_vm() else {
        return;
    };
    let info = master.info_map.get(&FormId(0x0003174E)).expect("INFO 0x0003174E");
    let text = info
        .end_script
        .as_ref()
        .and_then(|d| d.source.as_ref())
        .expect("end script source")
        .clone();
    assert!(text.contains("90Follow"), "前提: 実テキストに 90Follow を含む");

    let mq07 = master
        .quest_map
        .iter()
        .find(|(_, q)| q.editor_id == "MQ07")
        .map(|(id, _)| *id)
        .expect("MQ07 quest");

    vm.execute_result_script(&text, None)
        .expect("数字始まり変数名を含むスクリプトが実行できること");
    assert_eq!(
        vm.get_quest_script_variable(mq07, "90Follow"),
        Some(1.0),
        "MQ07.90Follow が 1 に設定されること"
    );
}

/// INFO 0x0002E719 の終了スクリプトは 0x7F バイトで始まり、字句解析で
/// Operator 化されてスクリプト全体が死んでいた。修正後は全文が実行され、
/// SetStage と `Set MS03.standard to MS03.standard + 1` (変数参照の
/// 式読み取りを含む) が効くこと。
#[test]
fn control_byte_info_script_executes() {
    let Some((master, mut vm)) = load_fallout3_vm() else {
        return;
    };
    let info = master.info_map.get(&FormId(0x0002E719)).expect("INFO 0x0002E719");
    let text = info
        .end_script
        .as_ref()
        .and_then(|d| d.source.as_ref())
        .expect("end script source")
        .clone();
    assert!(text.contains('\u{7f}'), "前提: 実テキストに 0x7F を含む");

    let ms03 = master
        .quest_map
        .iter()
        .find(|(_, q)| q.editor_id == "MS03")
        .map(|(id, _)| *id)
        .expect("MS03 quest");

    vm.execute_result_script(&text, None)
        .expect("0x7F を含むスクリプトが実行できること");
    assert_eq!(vm.get_stage(ms03), 40, "SetStage MS03 40 が効くこと");
    assert_eq!(
        vm.get_quest_script_variable(ms03, "standard"),
        Some(1.0),
        "MS03.standard が 0 + 1 で 1 になること (式位置の変数参照も解決される)"
    );
}

/// 字句解析の単体検証 (ESM 不要)。
#[test]
fn lexer_accepts_digit_leading_identifiers_and_control_bytes() {
    let mut p = Parser::new("set MQ07.90Follow to 1");
    let stmts = p.parse_statements().expect("数字始まり変数名がパースできる");
    assert_eq!(stmts.len(), 1);
    match &stmts[0] {
        Statement::Set { target, .. } => {
            assert!(
                target.to_ascii_lowercase().contains("90follow"),
                "対象に 90Follow が一体で残ること: {}",
                target
            );
        }
        other => panic!("Set 文であること: {:?}", other),
    }

    // 数値そのものは数値のままであること (回帰防止)。
    let mut p = Parser::new("set x to 90");
    assert!(p.parse_statements().is_ok());

    // 0x7F はコメント行頭でも文の途中でも読み飛ばされる。
    let mut vm = ScriptVm::new();
    vm.execute_result_script("\u{7f}; comment\nset x to 3", None)
        .expect("0x7F を含むスクリプトが実行できる");
    assert_eq!(vm.locals.get("x"), Some(&3.0));
}

// ---------------------------------------------------------------------------
// 式位置の関数呼び出し
// ---------------------------------------------------------------------------

/// 式位置の関数呼び出しがディスパッチ経由で評価されること。
/// 旧実装では `player.getitemcount 0000000F` が所持数に関わらず 0.0 で、
/// それを使う if 条件も常に不成立だった (プローブで実測)。
#[test]
fn expression_function_calls_dispatch() {
    let mut vm = ScriptVm::new();
    vm.execute_result_script("player.additem 0000000F 100", None)
        .unwrap();
    vm.execute_result_script("set mycount to player.getitemcount 0000000F", None)
        .unwrap();
    assert_eq!(
        vm.locals.get("mycount"),
        Some(&100.0),
        "GetItemCount が式位置で実所持数を返すこと"
    );

    vm.execute_result_script(
        "if player.getitemcount 0000000F > 50\n set myflag to 1\nendif",
        None,
    )
    .unwrap();
    assert_eq!(
        vm.locals.get("myflag"),
        Some(&1.0),
        "関数呼び出しを含む if 条件が成立すること"
    );

    // 装備状態も式位置で読めること (EquipItem -> GetEquipped)。
    vm.execute_result_script("player.equipitem 0x00012345", None)
        .unwrap();
    vm.execute_result_script("set e to player.getequipped 0x00012345", None)
        .unwrap();
    assert_eq!(vm.locals.get("e"), Some(&1.0));
    vm.execute_result_script("player.unequipitem 0x00012345", None)
        .unwrap();
    vm.execute_result_script("set e to player.getequipped 0x00012345", None)
        .unwrap();
    assert_eq!(vm.locals.get("e"), Some(&0.0));
}

/// `Quest.Var` 形式の変数参照が、式位置でも関数ディスパッチより
/// 優先して変数として解決されること (優先順位の回帰防止)。
#[test]
fn expression_quest_variable_wins_over_dispatch() {
    let mut vm = ScriptVm::new();
    vm.edid_map.insert("TQ".to_string(), FormId(0x1111));
    vm.set_quest_script_variable(FormId(0x1111), "timer", 7.0);
    vm.execute_result_script("set y to TQ.timer", None).unwrap();
    assert_eq!(vm.locals.get("y"), Some(&7.0));
}

// ---------------------------------------------------------------------------
// 新規実装コマンド
// ---------------------------------------------------------------------------

#[test]
fn faction_add_remove_both_paths() {
    let player = FormId(0x14);
    let faction = 0x00012345u32;

    // AST 経路
    let mut vm = ScriptVm::new();
    vm.execute_result_script("player.addtofaction 0x00012345 2", None)
        .unwrap();
    assert_eq!(
        vm.locals.get("00000014.faction.00012345"),
        Some(&1.0),
        "所属キーが立つこと (GetInFaction が読むキー)"
    );
    assert_eq!(
        vm.locals.get("00000014.factionrank.00012345"),
        Some(&2.0),
        "ランクが書かれること"
    );
    let in_faction = fo3_script::functions::dispatch(
        "getinfaction",
        &[fo3_script::parser::Expr::Number(faction as f32)],
        Some(player),
        &mut vm,
    )
    .unwrap();
    assert_eq!(in_faction, Some(1.0), "GetInFaction が加入を読むこと");

    vm.execute_result_script("player.removefromfaction 0x00012345", None)
        .unwrap();
    assert_eq!(
        vm.locals.get("00000014.faction.00012345"),
        None,
        "離脱で所属キーが消えること"
    );

    // 引数なし = 全派閥離脱
    vm.execute_result_script("player.addtofaction 0x00012345 0", None)
        .unwrap();
    vm.execute_result_script("player.addtofaction 0x00023456 0", None)
        .unwrap();
    vm.execute_result_script("player.removefromfaction", None)
        .unwrap();
    assert_eq!(vm.locals.get("00000014.faction.00012345"), None);
    assert_eq!(vm.locals.get("00000014.faction.00023456"), None);

    // execute_statement 経路
    let mut vm2 = ScriptVm::new();
    vm2.execute_statement("player.addtofaction 0x00012345 1", None)
        .unwrap();
    assert_eq!(vm2.locals.get("00000014.factionrank.00012345"), Some(&1.0));
    vm2.execute_statement("player.removefromfaction 0x00012345", None)
        .unwrap();
    assert_eq!(vm2.locals.get("00000014.faction.00012345"), None);
}

#[test]
fn reward_karma_both_paths_and_variable_amount() {
    let mut vm = ScriptVm::new();
    vm.execute_result_script("RewardKarma 50", None).unwrap();
    assert_eq!(
        vm.actor_values_by_index
            .get(&FormId(0x14))
            .and_then(|m| m.get(&23)),
        Some(&50.0),
        "SCDA 経路が読む AV ストア (index 23) へ加算されること"
    );
    assert_eq!(
        vm.locals.get("00000014.av.karma"),
        Some(&50.0),
        "テキスト経路 GetAV が読む locals ミラーへも加算されること"
    );
    // 変数を金額に使う形 (出荷データに実在)
    vm.execute_result_script("set amt to 5", None).unwrap();
    vm.execute_result_script("RewardKarma amt", None).unwrap();
    assert_eq!(vm.locals.get("00000014.av.karma"), Some(&55.0));
    vm.execute_result_script("RewardKarma -25", None).unwrap();
    assert_eq!(vm.locals.get("00000014.av.karma"), Some(&30.0));

    // execute_statement 経路 (ドット変数金額は eval_expr が解決する)
    let mut vm2 = ScriptVm::new();
    vm2.execute_statement("RewardKarma 10", None).unwrap();
    assert_eq!(vm2.locals.get("00000014.av.karma"), Some(&10.0));
}

#[test]
fn set_player_tag_skill_both_paths() {
    // AST 経路: Medicine=37 / Science=40 / Speech=43 (AV index)
    let mut vm = ScriptVm::new();
    vm.execute_result_script("setPlayerTagSkill Medicine 0", None)
        .unwrap();
    vm.execute_result_script("setPlayerTagSkill Speech 2", None)
        .unwrap();
    assert_eq!(vm.player_tag_skills, vec![37, 0, 43]);

    // execute_statement 経路
    vm.execute_statement("setPlayerTagSkill Science 1", None)
        .unwrap();
    assert_eq!(vm.player_tag_skills, vec![37, 40, 43]);
}

/// 実データ: クラス決定会話 INFO 0x0008D514 の開始スクリプトは
/// Medicine 0 / Science 1 / Speech 2 を組で設定する。
#[test]
fn set_player_tag_skill_real_info_script() {
    let Some((master, mut vm)) = load_fallout3_vm() else {
        return;
    };
    let info = master.info_map.get(&FormId(0x0008D514)).expect("INFO 0x0008D514");
    let text = info
        .begin_script
        .as_ref()
        .and_then(|d| d.source.as_ref())
        .expect("begin script source")
        .clone();
    vm.execute_result_script(&text, None)
        .expect("実 INFO 開始スクリプトが実行できること");
    assert_eq!(
        vm.player_tag_skills,
        vec![37, 40, 43],
        "Medicine / Science / Speech がスロット 0,1,2 に入ること"
    );
}

#[test]
fn menu_commands_record_instead_of_vanishing() {
    let mut vm = ScriptVm::new();
    vm.execute_result_script("ShowBarberMenu", None).unwrap();
    vm.execute_result_script("ShowPlasticSurgeonMenu", None).unwrap();
    vm.execute_result_script("OpenTeammateContainer 1", None).unwrap();
    vm.execute_result_script("ShowTutorialMenu HelpHealingLimbsXBox", None)
        .unwrap();
    for label in [
        "[BarberMenu]",
        "[PlasticSurgeonMenu]",
        "[TeammateContainer]",
        "[TutorialMenu]",
    ] {
        assert!(
            vm.show_messages.iter().any(|m| m == label),
            "表示キューに {} が記録されること: {:?}",
            label,
            vm.show_messages
        );
    }
}

// ---------------------------------------------------------------------------
// シャドウ除去 (actor.rs スタブ -> ai_combat.rs 実実装)
// ---------------------------------------------------------------------------

#[test]
fn startcombat_reaches_state_writing_implementation() {
    use fo3_script::functions::dispatch;
    use fo3_script::parser::Expr;
    let actor = FormId(0x0002EA3B);
    let player = FormId(0x14);
    let mut vm = ScriptVm::new();

    dispatch(
        "startcombat",
        &[Expr::Number(player.0 as f32)],
        Some(actor),
        &mut vm,
    )
    .unwrap();
    assert_eq!(
        dispatch("isincombat", &[], Some(actor), &mut vm).unwrap(),
        Some(1.0),
        "StartCombat が incombat 状態を書くこと (旧スタブでは書かれなかった)"
    );
    assert_eq!(
        dispatch(
            "getshouldattack",
            &[Expr::Number(player.0 as f32)],
            Some(actor),
            &mut vm
        )
        .unwrap(),
        Some(100.0),
        "戦闘中は GetShouldAttack が正典どおり 100 を返すこと"
    );
    dispatch("stopcombat", &[], Some(actor), &mut vm).unwrap();
    assert_eq!(
        dispatch("isincombat", &[], Some(actor), &mut vm).unwrap(),
        Some(0.0),
        "StopCombat が状態を解除すること"
    );
}

// ---------------------------------------------------------------------------
// 未実装の記録と残シームのガード
// ---------------------------------------------------------------------------

/// 未実装の正典コマンドは無言で消えず dropped_text_commands に残ること。
/// (ShowMap は S-TP-1 で実装済みになったため、残シームの PlaceAtMe で代表する。)
#[test]
fn unimplemented_canon_command_is_recorded() {
    let mut vm = ScriptVm::new();
    vm.execute_result_script("player.placeatme 0x00012345", None)
        .unwrap();
    assert_eq!(
        vm.dropped_text_commands.get("placeatme"),
        Some(&1),
        "PlaceAtMe が記録されること"
    );
}

/// 残シームとして登録したコマンド一覧。これ以外のテキスト経路コマンドが
/// 落ちるようになったら (新規コマンドの追加・既存実装の喪失) 失敗する。
const SEAM_COMMANDS: &[&str] = &[
    "addachievement",
    "addtagskills",
    "autodisplayobjectives",
    "autosave",
    "castimmediateonself",
    "clearnoactivationsound",
    "disablenavmesh",
    "enablefasttravel",
    "enablenavmesh",
    "fireweapon",
    "forcesave",
    "forceradiostationupdate",
    "ignorecrime",
    "killquestupdates",
    "pipboyradiooff",
    "placeatme",
    "placeleveledactoratme",
    "playidle",
    "playsound3d",
    "resetinterior",
    "scaonactor",
    "sendassaultalarm",
    "setactorfullname",
    "setbroadcaststate",
    "setcellfullname",
    "setcellownership",
    "setcombatstyle",
    "setitemvalue",
    "setlastextdooractivated",
    "setlocationspecificloadscreensonly",
    "setmerchantcontainer",
    "setnoactivationsound",
    "setownership",
    "setpccanusepowerarmor",
    "settalkingactivatoractor",
    "setzonerespawns",
    "stopwaiting",
    "useweapon",
    "wait",
];

/// 宣言 (short/float/int/ref/long) はテキスト VM では no-op が正しい
/// (ローカル変数は set で動的に作られる)。
const DECLARATION_COMMANDS: &[&str] = &["short", "float", "int", "ref", "long"];

fn collect_call_commands(stmts: &[Statement], out: &mut BTreeSet<String>) {
    for st in stmts {
        match st {
            Statement::Call { command, .. } => {
                out.insert(command.to_ascii_lowercase());
            }
            Statement::If {
                then_block,
                else_ifs,
                else_block,
                ..
            } => {
                collect_call_commands(then_block, out);
                for (_, body) in else_ifs {
                    collect_call_commands(body, out);
                }
                if let Some(e) = else_block {
                    collect_call_commands(e, out);
                }
            }
            _ => {}
        }
    }
}

/// 実データのテキスト経路コーパス (INFO 開始/終了・QUST ステージ結果・
/// TERM 項目) で使われる全コマンドが、実装済みか登録済みシームの
/// どちらかであることを検証するガード。落ちたコマンドは
/// dropped_text_commands への記録で検出する。
#[test]
fn census_guard_no_unregistered_drops() {
    let paths: Vec<PathBuf> = ALL_ESMS
        .iter()
        .map(|f| PathBuf::from(ESM_DIR).join(f))
        .collect();
    if paths.iter().any(|p| !p.exists()) {
        eprintln!("ESM 一式が無いためスキップ");
        return;
    }
    let order = LoadOrder::from_paths(&paths).expect("load order");
    let master = EsmMasterContext::load_from_load_order(&order).expect("merged master");

    let mut texts: Vec<String> = Vec::new();
    for info in master.info_map.values() {
        if let Some(s) = info.begin_script.as_ref().and_then(|d| d.source.as_ref()) {
            texts.push(s.clone());
        }
        if let Some(s) = info.end_script.as_ref().and_then(|d| d.source.as_ref()) {
            texts.push(s.clone());
        }
    }
    for q in master.quest_map.values() {
        for st in &q.stages {
            if let Some(s) = &st.script_source {
                texts.push(s.clone());
            }
        }
    }
    // TERM 項目スクリプトはプラグイン単位の走査でしか得られないため、
    // ここでは代表として forceterminalback を個別に検証する
    // (TERM 項目 90 件の実使用はセンサスで計数済み)。
    let mut commands = BTreeSet::new();
    let mut parse_failures = 0u32;
    for text in &texts {
        let mut p = Parser::new(text);
        match p.parse_statements() {
            Ok(stmts) => collect_call_commands(&stmts, &mut commands),
            Err(_) => parse_failures += 1,
        }
    }
    assert_eq!(
        parse_failures, 0,
        "テキスト経路コーパスにパース失敗があってはならない"
    );
    assert!(
        commands.len() >= 130,
        "語彙の前提が崩れている: {} 件",
        commands.len()
    );

    let mut unregistered: Vec<String> = Vec::new();
    for cmd in &commands {
        if DECLARATION_COMMANDS.contains(&cmd.as_str())
            || SEAM_COMMANDS.contains(&cmd.as_str())
        {
            continue;
        }
        let mut vm = ScriptVm::new();
        let line = format!("player.{} 0", cmd);
        let _ = vm.execute_result_script(&line, None);
        if vm.dropped_text_commands.contains_key(cmd) {
            unregistered.push(cmd.clone());
        }
    }
    assert!(
        unregistered.is_empty(),
        "登録されていないコマンドがテキスト経路で落ちている: {:?}",
        unregistered
    );

    // 登録済みシームは実際に記録される側であること (代表: placeatme)。
    let mut vm_seam = ScriptVm::new();
    let _ = vm_seam.execute_result_script("player.placeatme 0", None);
    assert!(vm_seam.dropped_text_commands.contains_key("placeatme"));

    // S-TP-1 / S-TP-2 で実装済みになったコマンドは記録されず、
    // 実行効果が立つこと (ShowMap は表示集合へ、ForceTerminalBack は
    // 要求カウンタへ)。
    let mut vm = ScriptVm::new();
    let _ = vm.execute_result_script("player.showmap 0x00012345", None);
    assert!(!vm.dropped_text_commands.contains_key("showmap"));
    assert!(vm.shown_map_markers.contains(&FormId(0x00012345)));
    let _ = vm.execute_result_script("forceterminalback", None);
    assert!(!vm.dropped_text_commands.contains_key("forceterminalback"));
    assert_eq!(vm.terminal_back_requests, 1);
}
