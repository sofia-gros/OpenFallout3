//! ゲーム時計 → スケジュール瞬間の発行の検証 (Step 13 残件)。
//!
//! エンジン側の曜日・時刻の消費者は `schedule_instant_from_vm`
//! (PACK スケジュール評価と CTDA `GetDayOfWeek` の文脈供給源、
//! ai.rs / action/package.rs) であり、その導出はスクリプト側と
//! 同一規則でなければならない:
//! - 曜日: FUN_006e2b60 = `(unsigned)GameDaysPassed % 7` (0=日曜..6=土曜)
//! - 月 / 日 / 時刻: GameMonth / GameDay / GameHour GLOB 実値
//!
//! 実 ESM の初期値 (2277-08-17 12:00、GameDaysPassed 5) から時計を
//! 進め、両経路が暦 (グレゴリオ暦、独立計算) と一致し続けることを見る。
//!
//! 実 ESM が無い環境ではスキップする (step14 と同じ方式)。

use fo3_engine::ai::schedule_instant_from_vm;
use fo3_esm::{EsmMasterContext, EsmReader};
use fo3_script::ScriptVm;
use std::path::Path;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

/// Sakamoto 法によるグレゴリオ暦の曜日 (0=日曜..6=土曜)。独立照合用。
fn gregorian_weekday(year: i64, month1: i64, day: i64) -> u32 {
    const T: [i64; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month1 < 3 { year - 1 } else { year };
    ((y + y / 4 - y / 100 + y / 400 + T[(month1 - 1) as usize] + day) % 7) as u32
}

#[test]
fn schedule_instant_tracks_advanced_clock() {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);

    // 開始時点: 2277-08-17 (金曜 = 5) 12:00。
    let now = schedule_instant_from_vm(&vm);
    assert_eq!(now.month, 7);
    assert_eq!(now.day_of_month, 17);
    assert_eq!(now.day_of_week, 5);
    assert_eq!(now.day_of_week as u32, gregorian_weekday(2277, 8, 17));
    assert!((now.hour - 12.0).abs() < 1e-6);

    // +1 日 (実 2880 秒 = 24 ゲーム時): 8/18 土曜。
    vm.advance_game_clock(2880.0);
    let now = schedule_instant_from_vm(&vm);
    assert_eq!(now.day_of_month, 18);
    assert_eq!(now.day_of_week, 6);
    assert_eq!(now.day_of_week as u32, gregorian_weekday(2277, 8, 18));

    // 累計 +137 日: 年跨ぎで 2278-01-01 (火曜 = 2)。
    for _ in 0..136 {
        vm.advance_game_clock(2880.0);
    }
    let now = schedule_instant_from_vm(&vm);
    assert_eq!(now.month, 0);
    assert_eq!(now.day_of_month, 1);
    assert_eq!(now.day_of_week, 2);
    assert_eq!(now.day_of_week as u32, gregorian_weekday(2278, 1, 1));
    assert_eq!(now.abs_day, 5 + 137);
}
