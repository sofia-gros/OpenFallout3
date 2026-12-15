//! Step 13B 回帰テスト: CG00 の性別選択 (ShowMessage /
//! GetButtonPressed / SexChange の SCDA チェーン)。
//!
//! オーナー実機 (2026-12-15, build 1b9f856) で確認された「男/女の
//! 選択肢が出ず、キャラクターが自動で男性になる」不具合の回帰防止。
//!
//! 正典 (すべて Fallout3.esm 実データ):
//! - SCPT 0x0003A17C (CG00SCRIPT) GameMode: ステージ 18 のタイマー
//!   満了で `setstage CG00 20 / set chooseSex to 1 /
//!   ShowMessage CG00ChooseSexMessage`。
//! - 以後毎フレーム `if chooseSex == 1` で
//!   `set button to GetButtonPressed` を読み、button > -1 で初めて
//!   button == 0 → `player.sexChange male 1`、
//!   button == 1 → `player.sexChange female 1` を実行する。
//! - MESG 0x0005AD5C (CG00ChooseSexMessage): 本文 "Choose sex"、
//!   ボタン ["Boy", "Girl"]。
//! - 実 SCDA センサス: GetButtonPressed に対応する式内呼び出しは
//!   関数 idx 31 (引数なし・値返し)。SexChange は idx 487 で、
//!   male が args [0, 1]、female が [1, 1]。
//!
//! 修正前の不具合: SCDA ディスパッチに idx 31 / 487 のアームが無く、
//! GetButtonPressed が seam 既定値 0.0 を返したため、メッセージを
//! 表示した同じフレームに「ボタン 0 (Boy) が押された」と誤読され、
//! 選択の機会なく男性に確定していた。
//!
//! 実 ESM が無い環境ではスキップする (既存テストと同じ方式)。

use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_script::{EventDispatcher, GameEvent, ScriptVm};
use std::path::Path;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

const CG00: FormId = FormId(0x0001F388);
const CG00_SCRIPT: FormId = FormId(0x0003A17C);
const CHOOSE_SEX_MESSAGE_HEX: &str = "0005AD5C";

fn slot_of(vm: &ScriptVm, script: FormId, name: &str) -> u16 {
    vm.scripts[&script]
        .local_vars
        .iter()
        .find(|v| v.name.eq_ignore_ascii_case(name))
        .unwrap_or_else(|| panic!("変数 {} がスクリプト {:?} に無い", name, script))
        .index as u16
}

fn quest_var(vm: &ScriptVm, name: &str) -> f64 {
    let slot = slot_of(vm, CG00_SCRIPT, name);
    vm.scda_instances
        .get(&(CG00_SCRIPT, CG00))
        .map(|inst| inst.get(slot).as_num())
        .unwrap_or(f64::NAN)
}

fn run_frames(vm: &mut ScriptVm, dispatcher: &mut EventDispatcher, frames: u32) {
    for _ in 0..frames {
        vm.delta_time = 0.5;
        dispatcher.push_event(GameEvent::GameMode);
        dispatcher.process_queue(vm).expect("process");
    }
}

#[test]
fn cg00_sex_choice_waits_for_a_real_button_press() {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");

    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);

    // ステージ 18 (Result Script がタイマーを再装填する) から開始。
    vm.set_stage(CG00, 18);

    // タイマー満了でステージ 20 を通過し (そのまま 22 まで進んでよい)、
    // chooseSex が立ち、CG00ChooseSexMessage が表示キューへ積まれること。
    run_frames(&mut vm, &mut dispatcher, 40);
    assert!(
        vm.get_stage(CG00) >= 20,
        "ステージ 18 のタイマーで 20 以降へ進むこと (現在 {})",
        vm.get_stage(CG00)
    );
    assert_eq!(
        quest_var(&vm, "chooseSex"),
        1.0,
        "chooseSex が立ち、ボタン入力待ちになること"
    );
    assert!(
        vm.show_messages.iter().any(|m| m == CHOOSE_SEX_MESSAGE_HEX),
        "CG00ChooseSexMessage (0005AD5C) が表示キューへ積まれること: {:?}",
        vm.show_messages
    );

    // ボタンを押さない限り、選択は確定しない (GetButtonPressed = -1)。
    run_frames(&mut vm, &mut dispatcher, 10);
    assert_eq!(
        quest_var(&vm, "chooseSex"),
        1.0,
        "未押下では chooseSex が 1 のまま (自動確定しない) こと"
    );
    assert!(
        !vm.player_is_female,
        "未押下では性別が変わらないこと"
    );

    // ボタン 1 (Girl) を押すと SexChange female が効くこと。
    vm.set_button_pressed(1);
    run_frames(&mut vm, &mut dispatcher, 10);
    assert_eq!(
        quest_var(&vm, "chooseSex"),
        2.0,
        "ボタン押下で chooseSex が 2 へ進むこと"
    );
    assert!(
        vm.player_is_female,
        "ボタン 1 で player.sexChange female が反映されること"
    );
}
