//! ロックピック (LockPickMenu) の挙動モデル。
//!
//! 根拠 (Fallout3.exe v1.7.0.3):
//! - バンド判定 `FUN_0041cda0` / 逆引き `FUN_0041cdf0` (iLockLevelMax* GMST)
//! - メニュー開始 `FUN_0065be50` (スキルゲート、Force Lock 表示)
//! - Force Lock 確率 `FUN_005851e0` (リスティングで確定)
//! - 甘い位置の抽選 `FUN_0065b860`、ピック移動と停止角 `FUN_0065aef0`
//! - 毎フレーム処理 `FUN_0065c280` (状態機械: 回転 90 度/秒、拘束時の
//!   ピック体力ドレイン、破損、リセット)
//!
//! ピック位置はタイル空間ではなく [0, 1] に正規化したモデルで表す
//! (原典のタイル空間 2 分岐式との対応は seam S1)。

use crate::conv;
use crate::rng::UiRng;
use crate::settings::UiSettings;

/// 錠前レベル (0..=255) から難易度バンド (0=Very Easy .. 5=Impossible) を引く。
/// `FUN_0041cda0`: 各バンドの上限 GMST との比較。
pub fn lock_band(level: i32, settings: &UiSettings) -> u8 {
    if level <= settings.get_int("iLockLevelMaxVeryEasy") {
        0
    } else if level <= settings.get_int("iLockLevelMaxEasy") {
        1
    } else if level <= settings.get_int("iLockLevelMaxAverage") {
        2
    } else if level <= settings.get_int("iLockLevelMaxHard") {
        3
    } else if level > settings.get_int("iLockLevelMaxVeryHard") {
        5
    } else {
        4
    }
}

/// バンドからそのバンドの最大レベルを引く。`FUN_0041cdf0`。
/// 範囲外のバンドは 0。
pub fn band_max_level(band: u8, settings: &UiSettings) -> i32 {
    match band {
        0 => settings.get_int("iLockLevelMaxVeryEasy"),
        1 => settings.get_int("iLockLevelMaxEasy"),
        2 => settings.get_int("iLockLevelMaxAverage"),
        3 => settings.get_int("iLockLevelMaxHard"),
        4 => settings.get_int("iLockLevelMaxVeryHard"),
        5 => settings.get_int("iLockLevelMaxImpossible"),
        _ => 0,
    }
}

/// メニューが使うバンド。`FUN_0065be50` のクランプ:
/// 1 未満は 0、3 超は 4 (Impossible も Very Hard バンドで開く)。
pub fn menu_band(band: u8) -> u8 {
    if band < 1 {
        0
    } else if band > 3 {
        4
    } else {
        band
    }
}

/// バンドに必要な Lockpick スキル。原典は実行時テーブル
/// `DAT_01076b5c[band]` を引くが、その値は `FUN_0041cdf0` の
/// バンド最大レベルと一致する {0, 25, 50, 75, 100} (band 0..=4)。
pub fn required_skill(band: u8, settings: &UiSettings) -> i32 {
    band_max_level(menu_band(band), settings)
}

/// スキルゲートの結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockGate {
    /// メニューを開ける。band は錠前のバンド、menu_band は表示バンド。
    Allowed { band: u8, menu_band: u8 },
    /// スキル不足。原典は "You need a lockpick skill of %d to pick this
    /// lock." を表示してメニューを開かない。
    SkillTooLow { band: u8, required: i32 },
}

/// 錠前レベルとプレイヤーの Lockpick スキルからゲートを判定する。
pub fn gate(level: i32, skill: i32, settings: &UiSettings) -> LockGate {
    let band = lock_band(level, settings);
    let required = required_skill(band, settings);
    if skill < required {
        LockGate::SkillTooLow { band, required }
    } else {
        LockGate::Allowed {
            band,
            menu_band: menu_band(band),
        }
    }
}

/// Force Lock の成功率 (%)。`FUN_005851e0` のリスティングそのまま:
/// `clamp(trunc(fLockSkillBase) + skill - required, 0, 100)`。
pub fn force_lock_chance(skill: i32, required: i32, settings: &UiSettings) -> i32 {
    let v = conv::ftol_trunc(settings.get("fLockSkillBase")) + skill - required;
    if v >= 100 {
        100
    } else if v <= 0 {
        0
    } else {
        v
    }
}

/// Force Lock の成否ロール (百分率ロール。% 値そのものは原典確定、
/// ロールの実装はモデル側)。
pub fn force_lock_roll(chance_percent: i32, rng: &mut impl UiRng) -> bool {
    if chance_percent <= 0 {
        return false;
    }
    if chance_percent >= 100 {
        return true;
    }
    (rng.below(100) as i32) < chance_percent
}

/// 解錠時の経験値 (iXPRewardPickLock)。
pub fn xp_reward(settings: &UiSettings) -> i32 {
    settings.get_int("iXPRewardPickLock")
}

/// ロックピック中の状態。原典 `FUN_0065c280` の状態機械に対応する。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockpickState {
    /// ピック位置の調整中 (原典 state 2)。
    Positioning,
    /// トルクを掛けてシリンダ回転中 (原典 state 3)。
    Turning,
    /// 拘束 (バインド) 状態: トルクを掛け続けるとピックが摩耗する (原典 state 4)。
    Bound,
    /// ピック破損 (原典 state 5)。
    Broken,
    /// 解錠 (原典 state 6 経由で終了)。
    Opened,
}

/// セッションイベント。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockpickEvent {
    /// 停止角が 90 度に達して解錠した。
    Opened,
    /// シリンダが拘束された。
    BoundStarted,
    /// ピック体力が尽きて破損した。
    PickBroke,
    /// トルクを離してピック位置調整に戻った。
    Released,
}

/// 1 回のロックピック試行。
///
/// 位置はピックの可動域を [0, 1] に正規化した値。原典では甘い位置は
/// 可動域全体への一様乱数 (rand_u32 x 2^-32) を [centre, range-centre] に
/// クランプして決まる。ここでは centre/range を正規化した `margin` で表す。
#[derive(Clone, Debug)]
pub struct LockpickSession {
    /// 甘い位置 (正規化)。
    pub sweet_spot: f32,
    /// 甘い範囲の半幅 (正規化)。この範囲内では停止角が 90 度になる。
    pub sweet_half_width: f32,
    /// 現在のピック位置 (正規化)。
    pub pick_position: f32,
    /// シリンダ回転角 (度)。
    pub cylinder_deg: f32,
    /// ピック体力 (1.0 = 100%)。
    pub pick_health: f32,
    /// 状態。
    pub state: LockpickState,
    /// 破損までの持続トルク秒数 (fPickBreakSecs のスナップショット)。
    break_secs: f32,
}

impl LockpickSession {
    /// 新しい試行を開始する。甘い位置を原典の規則で抽選する。
    pub fn new(rng: &mut impl UiRng, margin: f32, sweet_half_width: f32, settings: &UiSettings) -> Self {
        let raw = rng.next_unit();
        let margin = margin.clamp(0.0, 0.5);
        let sweet_spot = raw.clamp(margin, 1.0 - margin);
        Self {
            sweet_spot,
            sweet_half_width: sweet_half_width.max(0.0),
            pick_position: 0.5,
            cylinder_deg: 0.0,
            pick_health: 1.0,
            state: LockpickState::Positioning,
            break_secs: settings.get("fPickBreakSecs"),
        }
    }

    /// 現在のピック位置に対するシリンダ停止角 (度)。
    ///
    /// 原典 `FUN_0065aef0` はタイル空間の 2 分岐式で決める
    /// (中心内: セグメント段、中心外: 線形フォールオフ)。本モデルは
    /// 正規化空間で同じ決定構造を再現する: 甘い範囲内では 90 度
    /// (解錠)、外では距離に応じて 90 度から線形に下がる (seam S1)。
    pub fn stop_angle_deg(&self) -> f32 {
        let dist = (self.pick_position - self.sweet_spot).abs();
        if dist <= self.sweet_half_width {
            return 90.0;
        }
        let span = 1.0 - self.sweet_half_width;
        if span <= 0.0 {
            return 0.0;
        }
        (90.0 * (1.0 - (dist - self.sweet_half_width) / span)).clamp(0.0, 90.0)
    }

    /// ピック位置を動かす (位置調整中のみ意味を持つ)。
    pub fn set_pick_position(&mut self, pos: f32) {
        self.pick_position = pos.clamp(0.0, 1.0);
    }

    /// ピック体力の表示値 (%)。原典は `FUN_0047ca30(health * 100, 1.0)`
    /// で丸めて "PICK HEALTH: %d%%" と表示する。
    pub fn pick_health_percent(&self) -> i32 {
        conv::round_half_up(self.pick_health * 100.0)
    }

    /// 毎フレーム更新。`torque` はトルク入力の有無。
    ///
    /// 原典の規則:
    /// - トルク中は 90 度/秒で回転し、停止角で止まる。停止角 >= 90 度なら解錠。
    /// - 拘束状態でトルクを掛け続けると体力が `dt / fPickBreakSecs` ずつ減り、
    ///   0 以下で破損する。
    /// - トルクを離すとシリンダは 0 度に戻り位置調整に戻る。
    pub fn update(&mut self, dt_secs: f32, torque: bool) -> Option<LockpickEvent> {
        match self.state {
            LockpickState::Positioning | LockpickState::Turning => {
                if !torque {
                    if self.state == LockpickState::Turning {
                        self.cylinder_deg = 0.0;
                        self.state = LockpickState::Positioning;
                        return Some(LockpickEvent::Released);
                    }
                    return None;
                }
                self.state = LockpickState::Turning;
                let stop = self.stop_angle_deg();
                self.cylinder_deg = (self.cylinder_deg + 90.0 * dt_secs).min(stop);
                if self.cylinder_deg >= stop {
                    if stop >= 90.0 {
                        self.state = LockpickState::Opened;
                        return Some(LockpickEvent::Opened);
                    }
                    self.state = LockpickState::Bound;
                    return Some(LockpickEvent::BoundStarted);
                }
                None
            }
            LockpickState::Bound => {
                if !torque {
                    self.cylinder_deg = 0.0;
                    self.state = LockpickState::Positioning;
                    return Some(LockpickEvent::Released);
                }
                // 拘束下の持続トルクでピックが摩耗する (seam S2: 除数は
                // FUN_00401eb0 の指す float。名前と値から fPickBreakSecs)。
                let divisor = if self.break_secs != 0.0 {
                    self.break_secs
                } else {
                    1.0
                };
                self.pick_health -= dt_secs / divisor;
                if self.pick_health <= 0.0 {
                    self.pick_health = 0.0;
                    self.state = LockpickState::Broken;
                    return Some(LockpickEvent::PickBroke);
                }
                None
            }
            LockpickState::Broken | LockpickState::Opened => None,
        }
    }

    /// 破損後のリセット (原典 state 5 -> 6 -> 1)。
    /// ボビーピン 1 本の消費は呼び出し側の責務 (原典はプレイヤーの
    /// インベントリから消費する)。体力は 1.0 に戻り、甘い位置を引き直す。
    pub fn reset_after_break(&mut self, rng: &mut impl UiRng, margin: f32) {
        let raw = rng.next_unit();
        let margin = margin.clamp(0.0, 0.5);
        self.sweet_spot = raw.clamp(margin, 1.0 - margin);
        self.cylinder_deg = 0.0;
        self.pick_health = 1.0;
        self.state = LockpickState::Positioning;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::ScriptedRng;

    fn settings() -> UiSettings {
        UiSettings::with_static_defaults()
    }

    #[test]
    fn band_boundaries() {
        let s = settings();
        assert_eq!(lock_band(0, &s), 0);
        assert_eq!(lock_band(1, &s), 1);
        assert_eq!(lock_band(25, &s), 1);
        assert_eq!(lock_band(26, &s), 2);
        assert_eq!(lock_band(50, &s), 2);
        assert_eq!(lock_band(51, &s), 3);
        assert_eq!(lock_band(75, &s), 3);
        assert_eq!(lock_band(76, &s), 4);
        assert_eq!(lock_band(100, &s), 4);
        assert_eq!(lock_band(101, &s), 5);
        assert_eq!(lock_band(255, &s), 5);
    }

    #[test]
    fn gate_uses_band_max_as_required() {
        let s = settings();
        assert_eq!(
            gate(30, 20, &s),
            LockGate::SkillTooLow {
                band: 2,
                required: 50
            }
        );
        assert!(matches!(gate(30, 50, &s), LockGate::Allowed { .. }));
        assert!(matches!(gate(0, 0, &s), LockGate::Allowed { .. }));
    }

    #[test]
    fn force_lock_formula() {
        let s = settings();
        // clamp(10 + skill - required, 0, 100)
        assert_eq!(force_lock_chance(0, 0, &s), 10);
        assert_eq!(force_lock_chance(50, 25, &s), 35);
        assert_eq!(force_lock_chance(100, 100, &s), 10);
        assert_eq!(force_lock_chance(100, 0, &s), 100);
        assert_eq!(force_lock_chance(0, 100, &s), 0);
    }

    #[test]
    fn session_opens_at_sweet_spot() {
        let s = settings();
        let mut rng = ScriptedRng::new(&[0x8000_0000]); // unit = 0.5
        let mut sess = LockpickSession::new(&mut rng, 0.0, 0.05, &s);
        assert!((sess.sweet_spot - 0.5).abs() < 1e-6);
        sess.set_pick_position(0.5);
        let ev = sess.update(1.0, true);
        assert_eq!(ev, Some(LockpickEvent::Opened));
        assert_eq!(sess.state, LockpickState::Opened);
    }

    #[test]
    fn session_binds_and_breaks() {
        let s = settings();
        let mut rng = ScriptedRng::new(&[0x8000_0000]);
        let mut sess = LockpickSession::new(&mut rng, 0.0, 0.05, &s);
        sess.set_pick_position(0.0); // far from the sweet spot
        let ev = sess.update(1.0, true);
        assert_eq!(ev, Some(LockpickEvent::BoundStarted));
        // fPickBreakSecs = 1: one more second of torque breaks the pick
        let ev = sess.update(1.0, true);
        assert_eq!(ev, Some(LockpickEvent::PickBroke));
        assert_eq!(sess.pick_health_percent(), 0);
        sess.reset_after_break(&mut ScriptedRng::new(&[0]), 0.0);
        assert_eq!(sess.state, LockpickState::Positioning);
        assert_eq!(sess.pick_health, 1.0);
    }

    #[test]
    fn release_resets_cylinder() {
        let s = settings();
        let mut rng = ScriptedRng::new(&[0x8000_0000]);
        let mut sess = LockpickSession::new(&mut rng, 0.0, 0.05, &s);
        sess.set_pick_position(0.0);
        let _ = sess.update(0.1, true);
        let ev = sess.update(0.1, false);
        assert_eq!(ev, Some(LockpickEvent::Released));
        assert_eq!(sess.cylinder_deg, 0.0);
    }
}
