//! B106: 知覚・到達・角度まわりの計算群 (台帳 G018)。
//! 定数値が特定できない GMST 等は名前つきシーム引数で受ける。
//! テストの期待値は台帳トレースだけから先に決めた。

/// 3 次元点 (原典 NiPoint3 相当)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pt3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Pt3 {
    pub fn sub(self, o: Pt3) -> Pt3 {
        Pt3 { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z }
    }
    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
}

/// VA 00700fc0: 入力値への割合スケーリング。
/// input < 0 のときだけリンク経由の値へ差し替える (差し替え規則は
/// シーム)。ratio が閾値未満でない場合は既定 ratio に差し替える。
/// 閾値と比較定数は原典 .rdata 由来で値はシームで受ける。
pub fn scaled_value(
    mut input: f32,
    link_value: Option<f32>,
    fallback_value: f32,
    base_av: f32,
    percent: f64,
    ratio_threshold: f32,
    ratio_default: f32,
) -> f32 {
    if input < 0.0 {
        input = link_value.unwrap_or(fallback_value);
    }
    let mut ratio = (percent / 100.0) as f32;
    if !(ratio < ratio_threshold) {
        ratio = ratio_default;
    }
    let adjusted = base_av / (1.0f32 - ratio);
    input * adjusted
}

/// VA 007028d0 のシーム群。
pub struct ReachSeams {
    /// 保持者 (原典 FUN_00764ea0) があるか。
    pub has_holder: bool,
    /// 保持者のサブ判定 (原典 FUN_00919ef0)。
    pub holder_sub_active: bool,
    /// 高さ (原典 FUN_006f5de0)。0.0 のとき 128.0 に差し替わる。
    pub height: f32,
    /// 到達半径の元値 (原典 FUN_008ea150)。保持者が無い場合は使わない。
    pub reach_base: f32,
    /// 保持者フラグ (ビット 0 で到達半径が 2 倍になる)。
    pub holder_flags: u32,
    /// 距離判定 (原典 FUN_00476720)。0 以下で到達。
    pub dist_cmp: fn(&Pt3, f32) -> i32,
}

/// VA 007028d0: 対象へ届くかの判定。
pub fn within_reach(
    pos: Pt3,
    target: Pt3,
    mut radius: f32,
    add_reach: bool,
    full: bool,
    s: &ReachSeams,
) -> bool {
    let mut d = pos.sub(target);
    if !full && s.has_holder && s.holder_sub_active {
        d.z = 0.0;
    } else {
        let mut height = s.height;
        if height == 0.0 {
            height = 128.0;
        }
        let low = pos.z - 30.0;
        let high = pos.z + height + 30.0;
        if target.z > low && target.z < high {
            d.z = 0.0;
        }
    }
    if add_reach {
        let mut r = if s.has_holder {
            let mut r = s.reach_base * 6.99904f32;
            if s.holder_flags & 1 != 0 {
                r += r;
            }
            r
        } else {
            32.0
        };
        if r < 32.0 {
            r = 32.0;
        }
        radius += r;
    }
    (s.dist_cmp)(&d, radius) <= 0
}

/// VA 00704d80 のシーム値群。start/lower/upper は原典
/// FUN_005819e0 / FUN_00581a50 / FUN_00581a80 の戻り値、
/// max/min は special で切り替わる GMST 値、weight は
/// 原典 DAT_00f5ef34 の値、tail_const は DAT_00dc13c0。
pub struct PerceptionScale {
    pub start: f32,
    pub lower: f32,
    pub upper: f32,
    pub amount: f32,
    pub maximum: f32,
    pub minimum: f32,
    pub weight: f32,
    pub tail_const: f64,
}

/// VA 00704d80: 観測量に応じた知覚値の補正。*result を書き換える。
/// same_group でない場合は何もしない。clamp は原典 FUN_004c4bd0
/// (min/max への丸め) として末尾に常時適用される。
pub fn perception_scale(result: &mut f32, observation_in: f32, same_group: bool, s: &PerceptionScale, special: bool) {
    if !same_group {
        return;
    }
    let mut observation = observation_in;
    let maximum = s.maximum * *result;
    let minimum = s.minimum * *result;
    if observation < s.lower {
        observation -= s.start;
        let clamped = observation.max(0.0);
        observation = s.lower - s.start;
        let factor = clamped / observation;
        *result = (*result).min(s.amount) * factor;
    } else if observation >= s.upper && special {
        *result = (s.amount as f64 * s.tail_const) as f32;
    } else {
        let elapsed = observation - s.lower;
        let range = s.upper - s.lower;
        *result = s.amount * (1.0 + elapsed / range * s.weight);
    }
    if *result < minimum {
        *result = minimum;
    }
    if *result > maximum {
        *result = maximum;
    }
}

/// VA 00701790: 位置と向きの算出。pos_out と dir_out を書き換える。
/// height は保持者経由/仮想呼び出しのどちらかで得た高さ (シーム)。
/// angle は原典 vfn 0x2bc の戻り値、player_angle はプレイヤー時のみ
/// 使う第 2 角度 (原典 FUN_00765430)。sin/cos は原典 fnv_SinCos。
pub fn facing_position(
    base_pos: Pt3,
    height: f32,
    player_override: Option<Pt3>,
    player_extra_offset: Option<Pt3>,
    angle: f32,
    player_angle: Option<f32>,
) -> (Pt3, Pt3) {
    let mut out = match player_override {
        Some(p) => p,
        None => {
            let mut p = base_pos;
            p.z += height;
            p
        }
    };
    if let Some(off) = player_extra_offset {
        out.x += off.x;
        out.y += off.y;
        out.z += off.z;
    }
    let (s, c) = angle.sin_cos();
    // m は Z 回転 (m11=c, m12=s, m21=-s, m22=c, m33=1)。
    let (mut m12, mut m22, mut m32) = (s, c, 0.0f32);
    if let Some(a2) = player_angle {
        // t は X 回転。m = m * t の第 2 列だけが必要。
        let (s2, c2) = a2.sin_cos();
        // (m*t) の列 2 = m の列ベクトルと t 列 2 (0, c2, -s2) の合成:
        // 列2 = c2 * m列2 + (-s2) * m列3。m列3 = (0,0,1)。
        m12 = c2 * m12;
        m22 = c2 * m22;
        m32 = c2 * m32 - s2;
    }
    let mut dir = Pt3 { x: m12, y: m22, z: m32 };
    let len = dir.length();
    if len != 0.0 {
        dir.x /= len;
        dir.y /= len;
        dir.z /= len;
    }
    (out, dir)
}

/// VA 00709080 のシーム群 (距離と検知は別行のシーム)。
pub struct AngleSeams {
    pub distance: f32,
    pub max_distance: f32,
    pub is_combat_target: bool,
    pub detect: fn() -> i32,
}

/// VA 00709080: 対象が前方範囲内かの判定の中核 (角度部分)。
/// 角度差は ±π へ丸め、対象が戦闘目標なら制限 π、それ以外は
/// 2.0943952 (120 度) を使う。前段の単純な棄却条件は呼び出し側で
/// 済んでいるものとし、ここでは delta/rot_z からの判定を行う。
pub fn angle_within(delta: Pt3, rot_z: f32, seams: &AngleSeams) -> bool {
    if seams.distance > seams.max_distance {
        return false;
    }
    let mut value = delta.y.atan2(delta.x) - rot_z;
    if value > 3.1415927410125732f32 {
        value -= 6.2831854820251465f32;
    }
    if value < -3.1415927410125732f32 {
        value += 6.2831854820251465f32;
    }
    let limit = if seams.is_combat_target { 3.1415927f32 } else { 2.0943952f32 };
    if value.abs() > limit {
        return false;
    }
    true
}

/// VA 00708fa0: 対象への評価値。
/// dist は原典 FUN_004edbf0、const_1000 は DAT_00f5e8b4、
/// visible は原典 FUN_00705930 の結果 (対象が指定されていない
/// 場合は true 扱いではなく、呼び出し側で ok を渡す)。
pub fn target_rating(
    dist: f32,
    ok: bool,
    is_current_target: bool,
    current_bonus: f32,
    target_hidden: bool,
    const_1000: f32,
) -> f32 {
    let mut v = (1000.0 - dist) / (1000.0 - const_1000);
    if !ok {
        v *= 0.5;
    }
    if is_current_target {
        v = (current_bonus + 1.0) * v;
    }
    if target_hidden {
        v *= 0.5;
    }
    v
}

/// VA 00701c60: 値種別ごとのキャッシュつき評価の中核。
/// キャッシュは種別 0..3 に対応し、負値が未計算印。
/// base/mult/source の取得はシーム。種別 1 は専用経路 (シーム)。
pub struct ValueCalcSeams<'a> {
    pub type1_value: &'a dyn Fn() -> f32,
    pub base_value: &'a dyn Fn() -> f32,
    pub mult_source: &'a dyn Fn() -> f32,
    pub flags_word: &'a dyn Fn() -> u32,
    pub flag_b: &'a dyn Fn() -> bool,
    pub mode: u32,
    /// 種別 3 の後段スケール (原典 DAT_00f5f594 の指す値)。
    pub type3_scale: f32,
    pub compute: &'a dyn Fn(f32, f32, i32, bool, bool) -> f32,
    pub perk_hook: &'a dyn Fn(&mut f32),
}

/// VA 00701c60 本体。cache は [種別0, 種別1, 種別2, 種別3] と
/// mult キャッシュをまとめた構造体で受ける。
pub struct ValueCaches {
    pub by_type: [f32; 4],
    pub mult: f32,
}

pub fn cached_value(kind: i32, caches: &mut ValueCaches, s: &ValueCalcSeams) -> f32 {
    if kind == 1 {
        if caches.by_type[1] >= 0.0 {
            return caches.by_type[1];
        }
        let result = (s.type1_value)();
        caches.by_type[1] = result;
        return result;
    }
    // 種別 0/2/3 以外はキャッシュ確認をせず計算へ進む (原典の構造)。
    let idx: Option<usize> = match kind {
        2 => Some(2),
        0 => Some(0),
        3 => Some(3),
        _ => None,
    };
    if let Some(idx) = idx {
        if caches.by_type[idx] >= 0.0 {
            return caches.by_type[idx];
        }
    }
    let base = (s.base_value)();
    let mut mult = 1.0f32;
    if kind != 2 {
        let m = caches.mult;
        if m < 0.0 {
            mult = (s.mult_source)() / 100.0;
            caches.mult = mult;
        } else {
            mult = m;
        }
    }
    let mut flag_a = false;
    let mut flag_b = false;
    if kind != 3 {
        let flags = (s.flags_word)();
        flag_a = (flags >> 8) & 1 != 0;
        flag_b = if flags & 0xf != 0 { (s.flag_b)() } else { false };
    }
    let mode_arg = if s.mode == 2 || s.mode == 3 { 1 } else { 0 };
    let mut result = (s.compute)(mult, base, mode_arg, flag_a, flag_b);
    (s.perk_hook)(&mut result);
    match kind {
        2 => caches.by_type[2] = result,
        0 => caches.by_type[0] = result,
        3 => {
            // 原典: result = scale * result; result += base (base は
            // process->v428() の再取得だが、本モデルでは同じ base)。
            result = s.type3_scale * result + base;
            caches.by_type[3] = result;
        }
        _ => {}
    }
    result
}

/// VA 00710d70: 閾値跨ぎでの向き切り替え通知。
/// low = b - a、high = a + c。low < 0 で high==2 かつ b==0 のとき
/// (true,false)、low > 0 かつ high < 2 かつ b!=0 かつ c>0 のとき
/// (false,false) を通知する。それ以外は何もしない。
pub fn threshold_flip(a: f32, b: f32, c: f32, notify: &mut dyn FnMut(bool, bool)) {
    let low = b - a;
    let high = a + c;
    if low < 0.0 {
        if high == 2.0 && b == 0.0 {
            notify(true, false);
        }
    } else if low > 0.0 && high < 2.0 && b != 0.0 && c > 0.0 {
        notify(false, false);
    }
}

/// VA 00703f10: 対象への disposition 修飾。
/// 対象がプレイヤーでない場合は何もしない。リスト内に同じ対象の
/// エントリがあれば amount を [0,100] の範囲へ収まるよう調整して
/// modifier へ加算し、true を返す。無ければ新規エントリ作成の
/// 印として false を返し、amount はそのまま新規値に使われる。
pub fn disposition_apply(
    entries: &mut [(usize, i32)],
    target: usize,
    is_player_target: bool,
    amount_in: f32,
    disposition_of: &dyn Fn(usize) -> i32,
) -> (bool, f32) {
    let mut amount = amount_in;
    if !is_player_target {
        return (false, amount);
    }
    for e in entries.iter_mut() {
        if e.0 == target {
            let val = disposition_of(target);
            if (val as f32) + amount < 0.0 {
                amount -= val as f32 + amount;
            } else if (val as f32) + amount > 100.0 {
                let sum = amount as i32 + val;
                let diff = sum - 100;
                if amount > diff as f32 {
                    amount -= diff as f32;
                } else {
                    amount = 0.0;
                }
            }
            e.1 += amount as i32;
            return (true, amount);
        }
    }
    (false, amount)
}

#[cfg(test)]
#[path = "nw_b106_perception_tests.rs"]
mod tests;
