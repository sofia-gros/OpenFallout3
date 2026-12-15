//! ゲーム時計の実 ESM 統合テスト (Step 13)。
//!
//! 正典: Fallout3.esm の GLOB 実レコード (全 156 件中の時計 6 件) と
//! 原典 GameClock (FUN_006e28b0 / FUN_004750c0, f3blk_006e0000_o2.cpp)。
//! 実測した初期値: GameYear(0x35)=2277, GameMonth(0x36)=7,
//! GameDay(0x37)=17, GameHour(0x38)=12, GameDaysPassed(0x39)=5,
//! TimeScale(0x3A)=30。
//!
//! 実 ESM が無い環境ではスキップする (cg00_progression_test と同じ方式)。

use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_script::ScriptVm;
use std::path::Path;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

#[test]
fn real_esm_globs_load_and_clock_advances() {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");

    // マスター側に GLOB が収集されていること。ファイル内の GLOB
    // レコードは 156 件だが FormID キーのマップでは 155 件になる
    // (重複 FormID の存在が疑われるが未確定 — STEP13-REPORT 参照)。
    assert_eq!(master.glob_map.len(), 155, "Fallout3.esm の GLOB ユニーク件数");

    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);

    // 初期値は GLOB 実レコードそのもの (発明した種値ではない)。
    assert_eq!(vm.globals.get("GameYear"), Some(&2277.0));
    assert_eq!(vm.globals.get("GameMonth"), Some(&7.0));
    assert_eq!(vm.globals.get("GameDay"), Some(&17.0));
    assert_eq!(vm.globals.get("GameHour"), Some(&12.0));
    assert_eq!(vm.globals.get("GameDaysPassed"), Some(&5.0));
    assert_eq!(vm.globals.get("TimeScale"), Some(&30.0));
    // SCDA 経路 (FormID キー) にも同じ値が入る。
    assert_eq!(vm.globals_by_id.get(&FormId(0x38)), Some(&12.0));
    assert_eq!(vm.globals_by_id.get(&FormId(0x3A)), Some(&30.0));
    // 時計が束縛されていること。
    assert!(vm.clock_binding.is_some());

    // TimeScale 30: 実 120 秒で 1 ゲーム時進む (12 → 13 時、同日)。
    vm.advance_game_clock(120.0);
    assert_eq!(vm.globals.get("GameHour"), Some(&13.0));
    assert_eq!(vm.globals.get("GameDay"), Some(&17.0));
    assert_eq!(vm.globals_by_id.get(&FormId(0x38)), Some(&13.0));

    // 実 13 時間分進めると日跨ぎする (13 + 13 = 26 → 2 時、18 日)。
    vm.advance_game_clock(120.0 * 13.0);
    assert_eq!(vm.globals.get("GameHour"), Some(&2.0));
    assert_eq!(vm.globals.get("GameDay"), Some(&18.0));
}
