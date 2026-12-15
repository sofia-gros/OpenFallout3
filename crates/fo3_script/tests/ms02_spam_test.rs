//! MS02Battle SayTo スパムの回帰テスト (オーナー実機 run3 ログで
//! 「[SoundEngine] 該当 Topic "MS02Battle" に有効な INFO が
//! 見つかりませんでした」が 679 回出現した不具合)。
//!
//! 連鎖: MS02QuestScript (SCPT 0x00037364) の GameMode が
//! `player.getDistance battleRef < 3500` で戦闘開始を判定する。
//! 旧実装では SCDA の GetDistance (idx 1) にアームが無く seam の
//! 既定値 0.0 が返り、テキスト経路も未記録座標を 0.0 と読んで
//! いたため、未ロードの xMS02BattleCenter との距離が 0 になり、
//! どこにいても `battle = 1` へ進んで毎フレーム SayTo が積まれた。
//!
//! 正典: FUN_0051e2f0 → FUN_0050eb80 → FUN_004edbf0。距離は
//! DAT_00dcdb90 = FLT_MAX で初期化され、両参照が比較可能な空間
//! に位置する場合にだけ実距離になる。位置の無い参照との距離は
//! FLT_MAX であって 0 ではない。
//!
//! 実 ESM が無い環境ではスキップする (他テストと同じ方式)。

use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_script::parser::Expr;
use fo3_script::{EventDispatcher, GameEvent, ScriptVm};
use std::path::Path;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const MS02: FormId = FormId(0x00014E95);
const PLAYER: FormId = FormId(0x00000014);
/// xMS02BattleCenter 相当の「位置の無い参照」 (実在しない ID でよい:
/// 位置が記録されていないことが本質)。
const UNLOADED_REF: FormId = FormId(0x00099999);

fn load_vm() -> Option<(ScriptVm, EventDispatcher)> {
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

#[test]
fn ms02_battle_gate_does_not_fire_when_battle_center_is_unloaded() {
    let Some((mut vm, mut dispatcher)) = load_vm() else {
        return;
    };
    assert!(
        vm.quest_manager.is_quest_running(MS02),
        "MS02 は開始時有効であること (前提)"
    );
    // プレイヤーも xMS02BattleCenter も位置が記録されていない状態
    // (新規ゲーム開始直後・Vault 101 内相当) で GameMode を回す。
    // 距離ゲートが誤発火しなければ battle は立たず、SayTo は
    // 一度も積まれない。
    for frame in 0..10 {
        vm.delta_time = 0.1;
        dispatcher.push_event(GameEvent::GameMode);
        dispatcher.process_queue(&mut vm).expect("process");
        assert!(
            vm.say_queue.is_empty(),
            "フレーム {} で SayTo が積まれてはならない (queue: {:?})",
            frame,
            vm.say_queue
        );
        assert_ne!(
            vm.get_quest_script_variable(MS02, "battle"),
            Some(1.0),
            "フレーム {} で battle が立ってはならない",
            frame
        );
    }
}

#[test]
fn text_getdistance_to_unloaded_ref_is_flt_max() {
    // テキスト経路 (functions::dispatch) の GetDistance:
    // 位置の無い参照との距離は FLT_MAX であり 0 ではない。
    let mut vm = ScriptVm::new();
    let got = fo3_script::functions::dispatch(
        "getdistance",
        &[Expr::Number(UNLOADED_REF.0 as f32)],
        Some(PLAYER),
        &mut vm,
    )
    .expect("dispatch");
    assert_eq!(got, Some(f32::MAX));

    // 両端点に位置があれば実距離 (3-4-5 三角形)。
    for (id, x, y, z) in [
        (PLAYER, 0.0, 0.0, 0.0),
        (UNLOADED_REF, 300.0, 400.0, 0.0),
    ] {
        vm.locals.insert(format!("{:08X}.pos.x", id.0), x);
        vm.locals.insert(format!("{:08X}.pos.y", id.0), y);
        vm.locals.insert(format!("{:08X}.pos.z", id.0), z);
    }
    let got = fo3_script::functions::dispatch(
        "getdistance",
        &[Expr::Number(UNLOADED_REF.0 as f32)],
        Some(PLAYER),
        &mut vm,
    )
    .expect("dispatch");
    assert_eq!(got, Some(500.0));
}
