//! 補完A: 007c1e80〜007cfb90 区間の未収録行（多くは外形のみの partial）。

use crate::b121::common::{CallLog, Vec3};

/// 行27: 保持位置をそのまま返す。
pub fn va007c2840_pos(position: Vec3) -> Vec3 {
    position
}

/// 行35: 状態レコードの組み立て。空でなければ2フィールドを置き、対象の条件で
/// 派生値を求め、最後に3つの計算シームを順に呼ぶ。
pub fn va007c32d0_setup(has_state: bool, a: i32, b: i32, actor_present: bool, actor_is_vo: bool, derived: f32, f: f32, fields: &mut [i32; 6], log: &mut CallLog) {
    if has_state {
        fields[0] = a;
        fields[1] = b;
        if actor_present && actor_is_vo {
            fields[2] = 1; // unk30 へ対象の派生参照を置く相当
            fields[3] = derived as i32;
        }
        fields[4] = f as i32;
        if fields[2] != 0 {
            log.call("notify(0)");
        }
        fields[5] = fields[4];
        log.call("calc_damage(1)");
        log.call("state_roll");
        log.call("calc_flags");
    }
}

/// 行36: 記録の組み立て。空でなければ基本フィールドを置き、位置の合成
/// （val.x への加算、y の加算、z の差し替え）を行い、解決シームと計算2件を呼ぶ。
pub fn va007c33c0_setup(has_rec: bool, obj_pos: Vec3, src_a: Vec3, src_b: Vec3, scaled: Vec3, f: f32, out: &mut [Vec3; 2], log: &mut CallLog) {
    if has_rec {
        let mut val = obj_pos;
        val.x += scaled.x;
        let mut rv = val;
        rv.y += scaled.y;
        val = rv;
        val.z = src_a.z;
        out[0] = val;
        out[1] = src_b;
        let _ = f;
        log.call("resolve_hit");
        log.call("calc_damage(1)");
        log.call("calc_flags");
    }
}

/// 行29（部分）: ダメージ減衰計算。対象ゲート、魔法ゲートの後に、回避率の上限適用、
/// 弾薬補正、対象側の確率計算、プレイヤー対象の倍率適用までを写す。
/// 内部の確率シーム結果は入力で受ける。
pub fn va007c2990_damage(
    s: &mut [f32; 6], // m14,m18,m1c,m20,m24,m28 の順
    has_target: bool,
    target_query_ok: bool,
    target_magic_active: bool,
    dr: f32,
    cap_const: f32,
    seam_x: f32,
    has_ammo: bool,
    ammo_av: f32,
    seam_m24: f32,
    is_player_target: bool,
    player_mult: f32,
    log: &mut CallLog,
) {
    if !has_target || !target_query_ok {
        return;
    }
    if target_magic_active {
        s[1] = 0.0;
        s[0] = 0.0;
        s[2] = 0.0;
        return;
    }
    s[1] = s[0];
    let (v, x) = va007c2990_core(dr, cap_const, s[0], s[2], seam_x);
    s[5] = x;
    s[0] = (1.0 - v) * s[0];
    if has_ammo {
        let y = ammo_av / 100.0;
        if y > 0.0 && y <= 1.0 {
            s[0] = (1.0 - y) * s[0];
        }
    }
    // flag=false 側の分岐（確率シーム結果で m24 を適用する部分）
    if seam_m24 > 0.0 {
        s[0] = (1.0 - seam_m24) * s[0];
    }
    log.call("notify(2)");
    if s[2] > 0.0 {
        let r = s[0] / s[1];
        s[2] = r * s[2];
    }
    if is_player_target {
        s[0] *= player_mult;
        s[1] *= player_mult;
        s[2] *= player_mult;
        s[3] *= player_mult;
        s[5] *= player_mult;
        s[4] *= player_mult;
    }
}

/// 行29の純計算部分: v = min(dr,100)/100 を上限 cap で切り、x を決める。
pub fn va007c2990_core(dr: f32, cap_const: f32, m14: f32, m1c: f32, seam_x: f32) -> (f32, f32) {
    let mut v = if dr < 100.0 { dr } else { 100.0 };
    v /= 100.0;
    let cap = cap_const / 100.0;
    if v > cap {
        v = cap;
    }
    let x = if m1c > 0.0 { 0.0 } else { seam_x };
    (v, x)
}

/// 行30（部分）: 状態ロール。早期帰還2件の後、条件値の算出（ceil と減算）、
/// 確率シーム、2回の通知、検出補正、乱数判定とボーナス加算の順序を写す。
pub fn va007c2d10_roll(
    blocked_early: bool,
    blocked: bool,
    has_unk30: bool,
    condition_raw: f32,
    chance_in: f32,
    has_unk54: bool,
    bonus_const: f32,
    scale_const: f32,
    detect_factor: Option<f32>,
    roll: u32,
    bonus: f64,
    unk14: &mut f64,
    log: &mut CallLog,
) -> f32 {
    if blocked_early {
        return chance_in;
    }
    if blocked {
        return chance_in;
    }
    let mut chance = chance_in;
    if has_unk30 {
        let mut scaled = condition_raw;
        scaled *= 0.1f32 as f64 as f32;
        scaled = scaled.ceil();
        let mut condition = scaled as i32;
        if condition > 1 {
            condition -= 1;
        }
        log.0.push(format!("chance_query(cond={})", condition));
    }
    log.call("notify(1)");
    log.call("notify(0x24)");
    if has_unk54 {
        chance += bonus_const;
    }
    chance *= scale_const;
    if let Some(factor) = detect_factor {
        chance *= factor;
        log.call("set_flag(0x400,true)");
    }
    if (roll as i32) < chance as i32 {
        log.call("set_flag(4,true)");
        if bonus > 0.0 {
            *unk14 += bonus;
        }
        log.call("set_flag(8)");
    }
    chance
}

/// 行31（部分）: 命中フラグ計算。倍率適用と部位分岐の骨格を写す。
pub fn va007c2fa0_flags(
    has_target: bool,
    target_is_actor: bool,
    target_dead: bool,
    mult: f32,
    flags: &mut u32,
    damage: &mut f32,
    limb: i32,
    health: f32,
    count_extra: f32,
) {
    if !has_target || !target_is_actor {
        return;
    }
    if target_dead {
        return;
    }
    if mult > 0.0 {
        if mult >= 1.0 && ((*flags >> 10) & 1) == 1 {
            // 倍率定数シームで mult を差し替える分岐（値はシーム側）
        }
        *damage = mult * *damage;
    }
    let count = if count_extra > 1.0 { count_extra } else { 1.0 };
    if health - *damage * count <= 0.0 {
        *flags |= 0x10;
        let _ = limb;
    }
}

#[cfg(test)]
#[path = "m11_rest_a_tests.rs"]
mod tests;
