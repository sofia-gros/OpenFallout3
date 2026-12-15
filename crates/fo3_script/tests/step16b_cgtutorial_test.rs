//! Step 16B 回帰テスト: 出産シーンで CGTutorial がステージ 210 へ
//! 跳ぶ不具合 (オーナー実機確認 2026-12-15)。
//!
//! 正典: Fallout3.esm の CGTutorialSCRIPT (SCPT 0x00059C86) 実物。
//! GameMode の負傷チュートリアル分岐は
//!   `if getStageDone CGTutorial 210 == 0`
//!   `  if player.getav PerceptionCondition <= 0 || ... (6 部位) ...`
//!   `    setstage CGTutorial 210`
//! であり、クエストステージ等のゲートは無い。発火条件は部位
//! コンディション AV (25..30) のいずれかが 0 以下であることだけ。
//! 部位コンディション AV は百分率 (0=負傷不能化, 100=無傷) で、
//! 実データの裏付け: MS03script (0x0002D271) が同じ 6 値の
//! `== 0 / != 0` を負傷判定に使い、MS14PowerArmorScript
//! (0x0007836F) が `<= 25` の閾値で参照する。BPTD の BPND は
//! 部位ごとに AV 25..31 を割り当てる (PlayerBodyPartData
//! 0x0000001C)。GetActorValue の原典 worker FUN_0050ef90 は
//! アクター自身の AV 状態を読むため、無傷のアクターでは
//! コンディション AV は常に定義され正の値になる。
//!
//! 旧実装の相違: SCDA の GetActorValue (fn 14) は VM の疎な
//! ストア `actor_values_by_index` にエントリが無い AV を一律
//! 0.0 と読んでいた。部位コンディションは誰も書き込まないため
//! 新生児プレイヤーでも全 6 値が 0 になり、`<= 0` が成立して
//! 出産直後に setstage 210 が発火していた。
//!
//! 実 ESM が無い環境ではスキップする (他テストと同じ方式)。

use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_script::{EventDispatcher, GameEvent, ScriptVm};
use std::path::Path;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const CG_TUTORIAL: FormId = FormId(0x00059C85);
const PLAYER: FormId = FormId(0x00000014);
/// LeftMobilityCondition の AV インデックス (実データ AV 表で確定)。
const AV_LEFT_MOBILITY_CONDITION: u16 = 29;

fn setup() -> Option<(ScriptVm, EventDispatcher)> {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return None;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    Some((vm, dispatcher))
}

fn run_frames(vm: &mut ScriptVm, dispatcher: &mut EventDispatcher, frames: u32) {
    for _ in 0..frames {
        vm.delta_time = 0.1;
        dispatcher.push_event(GameEvent::GameMode);
        dispatcher.process_queue(vm).expect("process");
    }
}

#[test]
fn cgtutorial_does_not_jump_to_210_for_uninjured_player() {
    let Some((mut vm, mut dispatcher)) = setup() else {
        return;
    };
    assert!(
        vm.quest_manager.is_quest_running(CG_TUTORIAL),
        "CGTutorial は開始時有効 (QUST DATA bit0) であること"
    );
    // 新規ゲーム開始直後を模す: どの AV も書き込まれていない
    // プレイヤーで GameMode を回しても、無傷なら負傷チュートリアル
    // (ステージ 210) は発火しない。
    run_frames(&mut vm, &mut dispatcher, 30);
    assert_ne!(
        vm.get_stage(CG_TUTORIAL),
        210,
        "無傷のプレイヤーでステージ 210 へ跳んではいけない"
    );
    assert!(
        !vm.quest_manager.get_stage_done(CG_TUTORIAL, 210),
        "ステージ 210 が到達済みになってはいけない"
    );
}

#[test]
fn cgtutorial_jumps_to_210_when_a_limb_is_actually_crippled() {
    let Some((mut vm, mut dispatcher)) = setup() else {
        return;
    };
    // 左脚が実際に負傷不能化した状態 (コンディション AV = 0 が
    // ストアに記録されている) では、正典どおりステージ 210 へ進む。
    vm.actor_values_by_index
        .entry(PLAYER)
        .or_default()
        .insert(AV_LEFT_MOBILITY_CONDITION, 0.0);
    run_frames(&mut vm, &mut dispatcher, 30);
    assert!(
        vm.quest_manager.get_stage_done(CG_TUTORIAL, 210),
        "部位が実際に 0 ならステージ 210 へ進むこと (現在ステージ: {})",
        vm.get_stage(CG_TUTORIAL)
    );
}
