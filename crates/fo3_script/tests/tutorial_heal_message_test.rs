//! チュートリアル回復メッセージ (CGTutorialHeal) の誤発火に対する
//! 回帰テスト (2026-12-16 実機撮影で確認された相違の切り分け)。
//!
//! 正典: Fallout3.esm の CGTutorialSCRIPT (SCPT 0x00059C86) の
//! GameMode には、クエストステージを介さず直接
//! `ShowMessage CGTutorialHeal` (MESG 0x000ABC59) を呼ぶ分岐がある:
//!
//! ```text
//! if getStageDone CGTutorial 200 == 0 && getStage CG04 > 0
//!     if player.getHealthPercentage < .5
//!         setstage CGTutorial 200
//! else
//!     if healTimer > 0 ... else
//!         set healTimer to CGHealTimer
//!         if GetStage CG04 < 200
//!             if player.getHealthPercentage < .5
//!                 ShowMessage CGTutorialHeal
//! ```
//!
//! 新規ゲーム開始直後は CG04 未開始 (ステージ 0) のため else 側へ
//! 入り、healTimer の初期値 0 により最初の GameMode フレームで
//! 体力割合の判定がそのまま実行される。ガードは
//! `player.getHealthPercentage < .5` のみ。原典の
//! GetHealthPercentage (ハンドラ FUN_005221a0 → worker
//! FUN_0050f190 → アクターの FUN_006f65e0() = 現在/最大体力) は
//! 生存アクターでは常に定義済みで、無傷なら 1.0 になる。
//!
//! 旧実装の相違: SCDA の GetHealthPercentage (fn 431) には
//! ディスパッチのアームが無く、シームの既定値 0.0 が返っていた。
//! 0.0 < .5 が成立するため、満タンの新生児でも最初のフレームで
//! メッセージがキューに入り、モーダル表示 (MenuMode 凍結) に
//! なっていた。ShowMessage (fn 89) の SCDA アームはログを出さず、
//! ステージ変化も伴わないため、ゲームログには痕跡が残らない
//! (2026-12-15 のオーナー報告を「旧ビルドのもの」と誤って
//! 片付けたのはこのため)。
//!
//! 実 ESM が無い環境ではスキップする (他テストと同じ方式)。

use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_script::{EventDispatcher, GameEvent, ScriptVm};
use std::path::Path;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const CG_TUTORIAL: FormId = FormId(0x00059C85);
const PLAYER: FormId = FormId(0x00000014);
/// CGTutorialHeal (MESG) の FormID。SCDA の ShowMessage は
/// FormID の 16 進文字列をキューへ積む。
const CG_TUTORIAL_HEAL: &str = "000ABC59";
/// Health の AV インデックス (実データ AV 表で確定)。
const AV_HEALTH: u16 = 16;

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
fn heal_tutorial_is_not_shown_for_a_full_health_newborn() {
    let Some((mut vm, mut dispatcher)) = setup() else {
        return;
    };
    assert!(
        vm.quest_manager.is_quest_running(CG_TUTORIAL),
        "CGTutorial は開始時有効 (QUST DATA bit0) であること"
    );
    // 新規ゲーム開始直後: どの AV も書き込まれていない = 無傷の
    // 新生児。この状態で GameMode を回しても回復チュートリアルは
    // 表示されてはいけない。
    run_frames(&mut vm, &mut dispatcher, 30);
    assert!(
        !vm.show_messages.iter().any(|m| m == CG_TUTORIAL_HEAL),
        "満タンの新生児に CGTutorialHeal が表示されてはいけない (キュー: {:?})",
        vm.show_messages
    );
    // ステージ 200 (初回負傷) へも進んでいないこと。
    assert!(
        !vm.quest_manager.get_stage_done(CG_TUTORIAL, 200),
        "ステージ 200 が到達済みになってはいけない"
    );
}

#[test]
fn heal_tutorial_is_shown_when_health_is_actually_low() {
    let Some((mut vm, mut dispatcher)) = setup() else {
        return;
    };
    // 体力が実際に低下した状態 (VM の AV ストアに現在体力 40 が
    // 記録されている = 割合 0.4 < 0.5) では、正典どおり回復
    // チュートリアルが表示される。このケースが発火すること自体が、
    // ハーネス内で CGTutorialSCRIPT の GameMode が実際に評価され、
    // かつ体力割合のガードが機能している証拠になる。
    vm.actor_values_by_index
        .entry(PLAYER)
        .or_default()
        .insert(AV_HEALTH, 40.0);
    run_frames(&mut vm, &mut dispatcher, 30);
    assert!(
        vm.show_messages.iter().any(|m| m == CG_TUTORIAL_HEAL),
        "体力低下時は CGTutorialHeal が表示されること (キュー: {:?})",
        vm.show_messages
    );
}
