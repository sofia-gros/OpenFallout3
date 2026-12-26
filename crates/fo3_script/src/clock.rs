//! ゲーム内時計 (GameClock) — 原典 FUN_006e28b0 のふるまい移植 (Step 13)。
//!
//! 正典根拠:
//! - `f3blk_006e0000_o2.cpp` の FUN_006e28b0 (GameClock::Advance): 時計は
//!   6 つの GLOB レコード (GameYear / GameMonth / GameDay / GameHour /
//!   GameDaysPassed / TimeScale) へのポインタを保持し、値本体は GLOB の
//!   +0x24 にある。進行量は `timeScale * delta_seconds / 3600.0` ゲーム時。
//! - 月の日数表は FUN_004750c0 が読む DAT_00f4c6d4 (exe から実測):
//!   {31,28,31,30,31,30,31,31,30,31,30,31} (うるう年なし、月は 0 始まり)。
//!   month >= 12 の場合は 0 を返す。
//! - メインループの呼び出しは f3blk_006e0000_o2.cpp の主ループ内
//!   (非ポーズ区間) で毎フレーム `Advance(GetDelta())`。
//! - 時刻取得 FUN_006e2a90 のフォールバックは DAT_00db99e8 = 12.0f、
//!   曜日 FUN_006e2b60 = (unsigned)GameDaysPassed % 7 (ソース不在時 1.0)。
//!
//! 原典クセの再現: 日跨ぎは `hour > 24.0` の厳密比較 (24.0 ちょうどでは
//! 跨がない)。月跨ぎ判定は 1 回だけ (複数月ジャンプでも day から引くのは
//! 当月の日数のみで、翌月の日数で再判定しない)。年跨ぎ時のみ year を書く。

use fo3_esm::{FormId, GlobRecord};
use std::collections::HashMap;

use crate::vm::ScriptVm;

/// 時計が束縛する 6 つの GLOB (FormID と ESM 実 EDID の組)。
#[derive(Clone, Debug)]
pub struct ClockBinding {
    /// GameYear (例: 2277)
    pub year: (FormId, String),
    /// GameMonth (0 始まり)
    pub month: (FormId, String),
    /// GameDay (1 始まり)
    pub day: (FormId, String),
    /// GameHour (0.0-24.0 の float)
    pub hour: (FormId, String),
    /// GameDaysPassed (累積日数 float)
    pub days_passed: (FormId, String),
    /// TimeScale (ゲーム時 / 実時間の倍率)
    pub time_scale: (FormId, String),
}

impl ClockBinding {
    /// GLOB マップから EDID (大文字小文字を区別しない) で 6 つを束縛する。
    /// 1 つでも欠ければ None (時計は未束縛 = 進行しない)。
    pub fn from_glob_map(glob_map: &HashMap<FormId, GlobRecord>) -> Option<Self> {
        let find = |name: &str| -> Option<(FormId, String)> {
            glob_map
                .values()
                .find(|g| g.edid.eq_ignore_ascii_case(name))
                .map(|g| (g.form_id, g.edid.clone()))
        };
        Some(Self {
            year: find("GameYear")?,
            month: find("GameMonth")?,
            day: find("GameDay")?,
            hour: find("GameHour")?,
            days_passed: find("GameDaysPassed")?,
            time_scale: find("TimeScale")?,
        })
    }
}

/// FUN_004750c0: 月の日数。month >= 12 (および負値) では 0。
pub fn days_in_month(month: i32) -> f32 {
    /// DAT_00f4c6d4 (exe .rdata 実測値)
    const TABLE: [f32; 12] = [
        31.0, 28.0, 31.0, 30.0, 31.0, 30.0, 31.0, 31.0, 30.0, 31.0, 30.0, 31.0,
    ];
    if (0..12).contains(&month) {
        TABLE[month as usize]
    } else {
        0.0
    }
}

impl ScriptVm {
    /// GLOB を FormID キー / EDID キーの両ストアから読む (SCDA 経路が
    /// globals_by_id、テキスト経路が globals を使う二重ストア橋渡し)。
    fn clock_get(&self, slot: &(FormId, String)) -> f32 {
        if let Some(v) = self.globals_by_id.get(&slot.0) {
            return *v as f32;
        }
        self.globals.get(&slot.1).copied().unwrap_or(0.0)
    }

    /// GLOB を両ストアへ書く (Step 12 のクエスト変数橋渡しと同じ方針)。
    fn clock_set(&mut self, slot: &(FormId, String), value: f32) {
        self.globals_by_id.insert(slot.0, value as f64);
        self.globals.insert(slot.1.clone(), value);
    }

    /// FUN_006e28b0: 実時間 delta_seconds だけゲーム時計を進める。
    /// 時計が未束縛 (GLOB 未ロード) なら何もしない。
    pub fn advance_game_clock(&mut self, delta_seconds: f32) {
        let Some(b) = self.clock_binding.clone() else {
            return;
        };
        let time_scale = self.clock_get(&b.time_scale);
        let step = time_scale * delta_seconds / 3600.0;
        let mut hour = self.clock_get(&b.hour) + step;
        if hour > 24.0 {
            let mut day = self.clock_get(&b.day);
            while hour > 24.0 {
                hour -= 24.0;
                day += 1.0;
            }
            let mut month = self.clock_get(&b.month);
            let dim = days_in_month(month as i32);
            if day > dim {
                day -= dim;
                month += 1.0;
                if month >= 12.0 {
                    month -= 12.0;
                    let year = self.clock_get(&b.year) + 1.0;
                    self.clock_set(&b.year, year);
                }
                self.clock_set(&b.month, month);
            }
            self.clock_set(&b.day, day);
            // 01節 U-3 是正: 原典 FUN_006e28b0 の日跨ぎ内部ロールオーバーカウンタを +1 する。
            self.clock_rollover_count = self.clock_rollover_count.wrapping_add(1);
        }
        let days_passed = self.clock_get(&b.days_passed) + step / 24.0;
        self.clock_set(&b.days_passed, days_passed);
        self.clock_set(&b.hour, hour);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bound_vm() -> ScriptVm {
        let mut vm = ScriptVm::new();
        let mut map = HashMap::new();
        let mut add = |id: u32, edid: &str, ty: u8, value: f32| {
            map.insert(
                FormId(id),
                GlobRecord {
                    form_id: FormId(id),
                    edid: edid.to_string(),
                    value_type: ty,
                    value,
                },
            );
        };
        add(0x35, "GameYear", b's', 2277.0);
        add(0x36, "GameMonth", b's', 7.0);
        add(0x37, "GameDay", b's', 17.0);
        add(0x38, "GameHour", b's', 12.0);
        add(0x39, "GameDaysPassed", b'f', 5.0);
        add(0x3A, "TimeScale", b's', 30.0);
        vm.load_globs(&map);
        vm
    }

    fn hour(vm: &ScriptVm) -> f32 {
        vm.globals.get("GameHour").copied().unwrap_or(-1.0)
    }
    fn day(vm: &ScriptVm) -> f32 {
        vm.globals.get("GameDay").copied().unwrap_or(-1.0)
    }
    fn month(vm: &ScriptVm) -> f32 {
        vm.globals.get("GameMonth").copied().unwrap_or(-1.0)
    }
    fn year(vm: &ScriptVm) -> f32 {
        vm.globals.get("GameYear").copied().unwrap_or(-1.0)
    }
    fn passed(vm: &ScriptVm) -> f32 {
        vm.globals.get("GameDaysPassed").copied().unwrap_or(-1.0)
    }

    /// TimeScale 30 では実 120 秒 = 1 ゲーム時。
    #[test]
    fn advance_one_game_hour() {
        let mut vm = bound_vm();
        vm.advance_game_clock(120.0);
        assert_eq!(hour(&vm), 13.0);
        assert_eq!(day(&vm), 17.0);
        assert!((passed(&vm) - (5.0 + 1.0 / 24.0)).abs() < 1e-6);
    }

    /// hour == 24.0 ちょうどは跨がない (厳密 >)。
    #[test]
    fn exact_24_does_not_roll_over() {
        let mut vm = bound_vm();
        vm.globals.insert("GameHour".to_string(), 23.0);
        vm.globals_by_id.insert(FormId(0x38), 23.0);
        vm.advance_game_clock(120.0);
        assert_eq!(hour(&vm), 24.0);
        assert_eq!(day(&vm), 17.0);
    }

    /// 日跨ぎ: 25 時 → 1 時 + 翌日。
    #[test]
    fn day_rollover() {
        let mut vm = bound_vm();
        vm.advance_game_clock(120.0 * 13.0);
        assert_eq!(hour(&vm), 1.0);
        assert_eq!(day(&vm), 18.0);
    }

    /// 月跨ぎ: 8 月 (31 日) の 31 日 + 1 日 → 9 月 1 日。
    #[test]
    fn month_rollover() {
        let mut vm = bound_vm();
        vm.globals.insert("GameDay".to_string(), 31.0);
        vm.globals_by_id.insert(FormId(0x37), 31.0);
        vm.advance_game_clock(120.0 * 13.0);
        assert_eq!(day(&vm), 1.0);
        assert_eq!(month(&vm), 8.0);
        assert_eq!(year(&vm), 2277.0);
    }

    /// 年跨ぎ: 12 月 31 日 → 翌年 1 月 1 日 (month は 0 へ)。
    #[test]
    fn year_rollover() {
        let mut vm = bound_vm();
        vm.globals.insert("GameMonth".to_string(), 11.0);
        vm.globals_by_id.insert(FormId(0x36), 11.0);
        vm.globals.insert("GameDay".to_string(), 31.0);
        vm.globals_by_id.insert(FormId(0x37), 31.0);
        vm.advance_game_clock(120.0 * 13.0);
        assert_eq!(day(&vm), 1.0);
        assert_eq!(month(&vm), 0.0);
        assert_eq!(year(&vm), 2278.0);
    }

    /// 複数日ジャンプでも月判定は 1 回だけ (原典クセ):
    /// 1 月 (31 日) 30 日から +5 日 → day=35 → 35-31=4 で 2 月 4 日。
    /// (35 日分を 2 月の日数で再判定しない)
    #[test]
    fn multi_day_jump_single_month_check() {
        let mut vm = bound_vm();
        vm.globals.insert("GameMonth".to_string(), 0.0);
        vm.globals_by_id.insert(FormId(0x36), 0.0);
        vm.globals.insert("GameDay".to_string(), 30.0);
        vm.globals_by_id.insert(FormId(0x37), 30.0);
        vm.advance_game_clock(120.0 * 24.0 * 5.0);
        assert_eq!(day(&vm), 4.0);
        assert_eq!(month(&vm), 1.0);
    }

    #[test]
    fn days_in_month_table() {
        assert_eq!(days_in_month(0), 31.0);
        assert_eq!(days_in_month(1), 28.0);
        assert_eq!(days_in_month(11), 31.0);
        assert_eq!(days_in_month(12), 0.0);
        assert_eq!(days_in_month(-1), 0.0);
    }

    /// 未束縛 VM では進行しない。
    #[test]
    fn unbound_clock_does_not_advance() {
        let mut vm = ScriptVm::new();
        vm.advance_game_clock(3600.0);
        assert!(vm.clock_binding.is_none());
    }
}
