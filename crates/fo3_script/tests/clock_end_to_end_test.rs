//! ゲーム時計のエンドツーエンド検証 (Step 13 残件: 実機確認項目
//! 「時刻の進行」のヘッドレス化)。
//!
//! 検証対象の連鎖: エンジン毎フレーム dt → `ScriptVm::advance_game_clock`
//! (FUN_006e28b0) → GLOB 両ストアへの発行 → スクリプト側の読み取り
//! (GetGlobalValue / GetCurrentTime / GetDayOfWeek)。
//!
//! 正典根拠:
//! - 進行量は `TimeScale × delta秒 / 3600` ゲーム時 (FUN_006e28b0、
//!   f3blk_006e0000_o2.cpp)。TimeScale は GLOB レコード (0x0000003A)
//!   の実値 30 であり、INI / GMST による上書き経路は原典にも移植側にも
//!   存在しない (時計は 6 つの GLOB へのポインタだけを保持する)。
//! - 曜日は FUN_006e2b60 = `(unsigned)GameDaysPassed % 7`。暦の日付
//!   (年月日) からは導出されない。番号の意味は PACK PSDT の曜日
//!   エンコーディングと同一暦 (0=日曜..6=土曜)。
//! - 初期値 (Fallout3.esm 実測): 2277 年 / GameMonth 7 (8 月) /
//!   GameDay 17 / GameHour 12 / GameDaysPassed 5 / TimeScale 30。
//!   グレゴリオ暦で 2277-08-17 は金曜 (= 5) であり、初期カウンタ
//!   5 % 7 = 5 と一致する。旧実装にあった「開始日は火曜」という
//!   位相仮定 (監査 A7) は発明であり、この実値整合が正典である。
//!
//! 実 ESM が無い環境ではスキップする (clock_glob_test と同じ方式)。

use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_script::functions::dispatch;
use fo3_script::parser::Expr;
use fo3_script::ScriptVm;
use std::path::Path;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

/// 実 ESM から初期化した VM。ESM が無ければ None (テストはスキップ)。
fn real_vm() -> Option<ScriptVm> {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return None;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&master);
    assert!(vm.clock_binding.is_some(), "時計 GLOB が束縛されていること");
    Some(vm)
}

fn glob(vm: &ScriptVm, edid: &str) -> f32 {
    vm.globals.get(edid).copied().unwrap_or(f32::NAN)
}

/// テキストスクリプト経路の関数ディスパッチ (実スクリプトが踏む経路)。
fn call(vm: &mut ScriptVm, cmd: &str, args: &[Expr]) -> f32 {
    dispatch(cmd, args, None, vm)
        .expect("dispatch")
        .expect("関数が実装されていること")
}

/// Sakamoto 法によるグレゴリオ暦の曜日 (0=日曜..6=土曜)。
/// 実装側 (月の日数表 DAT_00f4c6d4) とは独立の照合基準。
fn gregorian_weekday(year: i64, month1: i64, day: i64) -> u32 {
    const T: [i64; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month1 < 3 { year - 1 } else { year };
    ((y + y / 4 - y / 100 + y / 400 + T[(month1 - 1) as usize] + day) % 7) as u32
}

/// Hinnant の days-from-civil (グレゴリオ暦の絶対日番号)。
/// 実装側とは独立に期待日付を数えるための照合基準。
fn days_from_civil(year: i64, month1: i64, day: i64) -> i64 {
    let y = if month1 <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (month1 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// days-from-civil の逆変換 (year, month1, day)。
fn civil_from_days(z0: i64) -> (i64, i64, i64) {
    let z = z0 + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// (a) フレーム刻みの実時間で GameHour が TimeScale どおり進む。
/// 実 120 秒 (60 fps × 7200 フレーム) = 1 ゲーム時 (TimeScale 30)。
#[test]
fn frame_sliced_real_time_advances_game_hour_at_timescale() {
    let Some(mut vm) = real_vm() else { return };
    assert_eq!(glob(&vm, "TimeScale"), 30.0);
    assert_eq!(glob(&vm, "GameHour"), 12.0);

    let frame_dt = 1.0f32 / 60.0;
    for _ in 0..7200 {
        vm.advance_game_clock(frame_dt);
    }
    let hour = glob(&vm, "GameHour");
    assert!(
        (hour - 13.0).abs() < 0.01,
        "実 120 秒で GameHour は 12→13 (実測 {hour})"
    );
    assert_eq!(glob(&vm, "GameDay"), 17.0, "同日内であること");
    let passed = glob(&vm, "GameDaysPassed");
    assert!(
        (passed - (5.0 + 1.0 / 24.0)).abs() < 0.005,
        "GameDaysPassed は +1/24 (実測 {passed})"
    );

    // ジッタのある dt 列 (合計は同じ実 120 秒) でも総量は変わらない。
    let Some(mut vm2) = real_vm() else { return };
    let pattern = [0.008f32, 0.025, 0.016, 0.033, 0.012, 0.021, 0.017, 0.028];
    let mut fed = 0.0f32;
    let mut i = 0usize;
    while fed < 120.0 {
        let dt = pattern[i % pattern.len()].min(120.0 - fed);
        vm2.advance_game_clock(dt);
        fed += dt;
        i += 1;
    }
    let hour2 = glob(&vm2, "GameHour");
    assert!(
        (hour2 - 13.0).abs() < 0.01,
        "ジッタ dt でも実 120 秒 = 1 ゲーム時 (実測 {hour2})"
    );
}

/// (b) 曜日導出が暦と一致し続ける: 開始日 (金曜) から 200 日分を
/// 1 日ずつ進め、月跨ぎ (8/31→9/1)・年跨ぎ (12/31→1/1)・
/// 2 月末 (2/28→3/1) を含む全日で、暦フィールドと GetDayOfWeek が
/// 独立計算のグレゴリオ暦と一致すること。
#[test]
fn weekday_tracks_gregorian_calendar_across_rollovers() {
    let Some(mut vm) = real_vm() else { return };

    // 開始日 2277-08-17: グレゴリオ暦では金曜 (5)。
    assert_eq!(gregorian_weekday(2277, 8, 17), 5);
    assert_eq!(call(&mut vm, "getdayofweek", &[]), 5.0);

    let start = days_from_civil(2277, 8, 17);
    for n in 1..=200i64 {
        // 正午開始のため、24 ゲーム時 = 実 2880 秒を 1 回で進めると
        // 翌日正午に着地し、GameDaysPassed はちょうど +1.0 になる。
        vm.advance_game_clock(2880.0);
        let (ey, em, ed) = civil_from_days(start + n);
        assert_eq!(glob(&vm, "GameYear"), ey as f32, "+{n} 日の年");
        assert_eq!(glob(&vm, "GameMonth"), (em - 1) as f32, "+{n} 日の月");
        assert_eq!(glob(&vm, "GameDay"), ed as f32, "+{n} 日の日");
        let hour = glob(&vm, "GameHour");
        assert!((hour - 12.0).abs() < 0.01, "+{n} 日の時刻 (実測 {hour})");
        let dow = call(&mut vm, "getdayofweek", &[]);
        assert_eq!(
            dow,
            gregorian_weekday(ey, em, ed) as f32,
            "+{n} 日 ({ey}-{em}-{ed}) の曜日"
        );
        assert_eq!(dow, ((5 + n) % 7) as f32, "+{n} 日のカウンタ規則");
    }
}

/// (b') 日跨ぎの位相: GameDay は真夜中 (hour が 24 を超えた瞬間) に
/// 進むが、曜日カウンタ GameDaysPassed は初期位相 (正午 = 整数値)
/// の都合で正午に切り替わる。これは初期 GLOB 実値と FUN_006e2b60 /
/// FUN_006e28b0 の組が原典でも生む位相であり、是正対象ではない。
#[test]
fn weekday_phase_follows_days_passed_counter() {
    let Some(mut vm) = real_vm() else { return };
    // 1 ゲーム時ずつ (実 120 秒) 13 回進めると暦は 18 日になるが、
    // GameDaysPassed は 5 + 13/24 で、曜日はまだ 5 (金曜)。
    for _ in 0..13 {
        vm.advance_game_clock(120.0);
    }
    assert_eq!(glob(&vm, "GameDay"), 18.0);
    assert_eq!(call(&mut vm, "getdayofweek", &[]), 5.0);
    // 規則そのもの (trunc(GameDaysPassed) % 7) と常時一致すること。
    let days = glob(&vm, "GameDaysPassed");
    assert_eq!(call(&mut vm, "getdayofweek", &[]), (days as u32 % 7) as f32);
    // カウンタが 6.0 を明確に超えたら (25 ゲーム時経過) 曜日は 6。
    // ちょうど 6.0 の境界は f32 蓄積の量子化に依存するため踏まない
    // (原典も GLOB を float で保持し、同じ量子化を持つ)。
    for _ in 0..12 {
        vm.advance_game_clock(120.0);
    }
    assert_eq!(call(&mut vm, "getdayofweek", &[]), 6.0);
}

/// (c) スクリプト側の読み取りが進行済みの値を見る:
/// GetGlobalValue / GetCurrentTime / 変数解決 / SCDA ストア (FormID キー)。
#[test]
fn script_reads_observe_advanced_clock() {
    let Some(mut vm) = real_vm() else { return };
    vm.advance_game_clock(120.0); // 実 120 秒 = 1 ゲーム時

    let via_global = call(
        &mut vm,
        "getglobalvalue",
        &[Expr::Variable("GameHour".to_string())],
    );
    assert_eq!(via_global, 13.0, "GetGlobalValue GameHour");
    assert_eq!(call(&mut vm, "getcurrenttime", &[]), 13.0, "GetCurrentTime");
    assert_eq!(vm.resolve_value("GameHour", None), 13.0, "変数解決");
    // SCDA 経路のストア (FormID キー) にも同じ値が発行される。
    assert_eq!(vm.globals_by_id.get(&FormId(0x38)), Some(&13.0));
    let passed_by_id = vm.globals_by_id.get(&FormId(0x39)).copied().unwrap_or(0.0);
    assert!(
        (passed_by_id - (5.0 + 1.0 / 24.0)).abs() < 1e-5,
        "SCDA ストアの GameDaysPassed (実測 {passed_by_id})"
    );

    // 丸 1 日進めたら曜日読み取りも進む (境界の量子化を避け +1 日で踏む)。
    vm.advance_game_clock(2880.0);
    assert_eq!(call(&mut vm, "getdayofweek", &[]), 6.0);
    let day_via_global = call(
        &mut vm,
        "getglobalvalue",
        &[Expr::Variable("GameDay".to_string())],
    );
    assert_eq!(day_via_global, 18.0, "GetGlobalValue GameDay");
}
