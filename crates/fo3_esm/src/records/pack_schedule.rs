//! PACK スケジュール (PSDT) の評価。
//!
//! 実データ計測 (全 4,567 件): month は全件 255 (=Any)、date は全件 0 (=Any)、
//! day_of_week は 255=Any のほか 0..6 (日..土) と 7=平日 / 8=週末 /
//! 9=月水金 / 10=火木 の特殊値が使われる (CS 系エディタの並び)。
//! time は 255=Any、それ以外は開始時 (0..23)。duration は時間単位。

/// スケジュール評価用のゲーム内時刻。
/// `day_of_week` は 0=日曜..6=土曜、`month` は 0..11、`hour` は 0.0..24.0。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScheduleInstant {
    pub month: u8,
    pub day_of_week: u8,
    pub day_of_month: u8,
    pub hour: f32,
    /// 単調増加する通算日 (昨日窓の判定用)
    pub abs_day: i64,
}

impl ScheduleInstant {
    /// 通算時刻 (時間単位)
    pub fn abs_hours(&self) -> f64 {
        self.abs_day as f64 * 24.0 + self.hour as f64
    }
}

/// パッケージのスケジュールデータ (PSDT)。
/// 参照元: `references/openmw/components/esm4/loadpack.hpp:PSDT` (8バイト)
///
/// 実データ計測 (全 4,567 件): month は全件 255 (=Any)、date は全件 0 (=Any)、
/// day_of_week は 255=Any のほか 0..6 (日..土) と 7=平日 / 8=週末 /
/// 9=月水金 / 10=火木 の特殊値が使われる (CS 系エディタの並び)。
/// time は 255=Any、それ以外は開始時 (0..23)。duration は時間単位。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackSchedule {
    pub month: u8,
    pub day_of_week: u8,
    pub date: u8,
    pub time: u8,
    pub duration: u32,
}

impl PackSchedule {
    /// 月/日/曜日の暦ゲートが `month`/`dow`/`date` に一致するか。
    pub fn calendar_matches(&self, month: u8, dow: u8, date: u8) -> bool {
        if self.month != 255 && self.month != month {
            return false;
        }
        if self.date != 0 && self.date != date {
            return false;
        }
        match self.day_of_week {
            255 => true,
            7 => (1..=5).contains(&dow),
            8 => dow == 0 || dow == 6,
            9 => matches!(dow, 1 | 3 | 5),
            10 => matches!(dow, 2 | 4),
            d => d == dow,
        }
    }

    /// この瞬間にパッケージのスケジュールが有効か。
    ///
    /// モデル (TES 系エンジンのスケジュール意味論 + 実データ分布で検証):
    /// - time=Any, duration=0: 暦ゲートが合う日は終日有効 (実データ 3,393 件の既定形)。
    /// - time=Any, duration>0: 開始可能条件は暦ゲートのみ。開始後は
    ///   `started_abs_hours` から duration 時間で失効する (102 件)。
    /// - time=H, duration>0: [H, H+duration) の窓。深夜を跨ぐ場合は
    ///   前日の暦ゲートで開いた窓が翌日未明まで続く (1,036 件)。
    /// - time=H, duration=0: その日の H 時から当日終わりまで有効とみなす (36 件)。
    pub fn is_active(&self, now: &ScheduleInstant, started_abs_hours: Option<f64>) -> bool {
        if self.time == 255 {
            if !self.calendar_matches(now.month, now.day_of_week, now.day_of_month) {
                return false;
            }
            if self.duration == 0 {
                return true;
            }
            return match started_abs_hours {
                Some(s) => now.abs_hours() < s + self.duration as f64,
                None => true,
            };
        }
        let start = self.time as f64;
        let hour = now.hour as f64;
        if self.calendar_matches(now.month, now.day_of_week, now.day_of_month) && hour >= start {
            if self.duration == 0 {
                return true;
            }
            return hour < start + self.duration as f64;
        }
        // 前日に開いた窓の跨ぎ分
        if self.duration > 0 {
            let y_dow = (now.day_of_week + 6) % 7;
            let y_date = now.day_of_month.saturating_sub(1);
            if self.calendar_matches(now.month, y_dow, y_date) {
                let wrapped = hour + 24.0;
                return wrapped >= start && wrapped < start + self.duration as f64;
            }
        }
        false
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    fn sched(month: u8, dow: u8, date: u8, time: u8, duration: u32) -> PackSchedule {
        PackSchedule { month, day_of_week: dow, date, time, duration }
    }
    fn at(month: u8, dow: u8, date: u8, hour: f32, abs_day: i64) -> ScheduleInstant {
        ScheduleInstant { month, day_of_week: dow, day_of_month: date, hour, abs_day }
    }

    #[test]
    fn any_time_zero_duration_is_always_active() {
        let s = sched(255, 255, 0, 255, 0);
        for dow in 0..7 {
            assert!(s.is_active(&at(0, dow, 1, 3.0, dow as i64), None));
            assert!(s.is_active(&at(5, dow, 28, 23.5, 100 + dow as i64), None));
        }
    }

    #[test]
    fn night_window_wraps_past_midnight() {
        // Sleep-style: start 22:00, 8 hours -> active 22..24 and 0..6
        let s = sched(255, 255, 0, 22, 8);
        assert!(s.is_active(&at(0, 2, 10, 23.0, 40), None));
        assert!(s.is_active(&at(0, 3, 11, 5.0, 41), None));
        assert!(!s.is_active(&at(0, 3, 11, 7.0, 41), None));
        assert!(!s.is_active(&at(0, 2, 10, 12.0, 40), None));
        assert!(!s.is_active(&at(0, 2, 10, 21.0, 40), None));
    }

    #[test]
    fn dow_specific_and_special_values() {
        let mon = sched(255, 1, 0, 255, 0);
        assert!(mon.is_active(&at(0, 1, 3, 10.0, 1), None));
        assert!(!mon.is_active(&at(0, 2, 4, 10.0, 2), None));
        let weekdays = sched(255, 7, 0, 255, 0);
        assert!(weekdays.is_active(&at(0, 3, 5, 10.0, 3), None));
        assert!(!weekdays.is_active(&at(0, 6, 8, 10.0, 6), None));
        let weekends = sched(255, 8, 0, 255, 0);
        assert!(weekends.is_active(&at(0, 0, 2, 10.0, 0), None));
        assert!(!weekends.is_active(&at(0, 4, 6, 10.0, 4), None));
        let mwf = sched(255, 9, 0, 255, 0);
        assert!(mwf.is_active(&at(0, 5, 7, 10.0, 5), None));
        assert!(!mwf.is_active(&at(0, 4, 6, 10.0, 4), None));
        let tth = sched(255, 10, 0, 255, 0);
        assert!(tth.is_active(&at(0, 2, 4, 10.0, 2), None));
        assert!(!tth.is_active(&at(0, 1, 3, 10.0, 1), None));
    }

    #[test]
    fn month_and_date_gates() {
        let s = sched(7, 255, 17, 255, 0);
        assert!(s.is_active(&at(7, 2, 17, 10.0, 0), None));
        assert!(!s.is_active(&at(7, 2, 18, 10.0, 1), None));
        assert!(!s.is_active(&at(8, 2, 17, 10.0, 2), None));
    }

    #[test]
    fn any_time_with_duration_expires_from_start() {
        let s = sched(255, 255, 0, 255, 2);
        let now = at(0, 1, 3, 10.0, 10);
        assert!(s.is_active(&now, None)); // eligible to start
        let start_abs = 10.0 * 24.0 + 8.5; // started at 08:30 today, ends 10:30
        assert!(s.is_active(&now, Some(start_abs)));
        let old_start = 10.0 * 24.0 + 7.5; // 2.5h ago -> expired
        assert!(!s.is_active(&now, Some(old_start)));
    }

    #[test]
    fn specific_time_zero_duration_runs_to_day_end() {
        let s = sched(255, 255, 0, 8, 0);
        assert!(s.is_active(&at(0, 1, 3, 9.0, 10), None));
        assert!(!s.is_active(&at(0, 1, 3, 7.0, 10), None));
    }
}
