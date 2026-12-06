//! 補完分割モジュール（400行制限のための分割）。

use crate::b121::common::{CallLog, Vec3};
use crate::b121::m01_proj_a::Proj;

/// 行11のリストセル。
pub struct ListCell {
    pub item: i32,
    pub next: Option<Box<ListCell>>,
}

/// 行11: 先頭セルの item/next を繰り上げながら全要素を破棄し、
/// 後処理シームを呼んでフラグを下ろす。
pub fn va007c1640_clear(head: &mut ListCell, log: &mut CallLog) -> bool {
    loop {
        let empty = head.next.is_none() && head.item == 0;
        if empty {
            break;
        }
        if head.item != 0 {
            log.call1("delete_item", head.item);
        }
        if let Some(mut next) = head.next.take() {
            head.next = next.next.take();
            head.item = next.item;
            log.call("delete_cell");
        } else {
            head.item = 0;
        }
    }
    log.call("after_clear");
    false
}

/// 行13: 手榴弾発射体の構築。基底構築の後 unk140=0、種別タグに 0x3e。
pub fn va007c1c80_ctor(log: &mut CallLog, arg: i32) -> Proj {
    log.call1("projectile_ctor", arg);
    Proj { f140: 0.0, f144: 0.0, type_tag: 0x3e, flags: 0 }
}

/// 行14: 6引数構築（手榴弾系）。flag140=false、種別 0x3e。
pub fn va007c1cb0_ctor(log: &mut CallLog) -> (bool, u32) {
    log.call("base8280");
    (false, 0x3e)
}

/// 行15: flagsC0 の bit9 を取り出し、反転してスロット設定シームへ渡す。
pub fn va007c1d10_apply(flags_c0: u32, log: &mut CallLog) {
    let bit = ((flags_c0 >> 9) & 1) as u8;
    log.call1("set_slot_flag", bit == 0);
}

/// 行16: 判定シームの結果を保存し、終了シームを呼んでからその結果を返す。
pub fn va007c1d40_finish(value: i32, flag: bool, seam_result: bool, log: &mut CallLog) -> bool {
    log.0.push(format!("judge({},{})", value, flag));
    log.call("finish");
    seam_result
}

/// 行17: 基底シーム呼び出しの後、オフセット 0x140 のバイトを 0 にする。
pub fn va007c1d90_reset(byte140: &mut u8, log: &mut CallLog) {
    log.call("base_reset");
    *byte140 = 0;
}

/// 行18: 述語。自身の照会が失敗したらキー側へ移り、登録照会が当たれば 0、他は 1。
pub fn va007c1db0_pred(self_query_ok: bool, key_registered: bool) -> i32 {
    if !self_query_ok {
        if key_registered {
            return 0;
        }
    }
    1
}

/// 行19: フラグ群の再計算。分岐に応じてビットを立て下げし、最後に再計算シーム。
pub fn va007c1e00_flags(flags: &mut u32, tenth: bool, second: bool, third: bool, log: &mut CallLog) {
    *flags |= 4;
    if tenth {
        *flags &= !0x100;
        *flags |= 2;
    } else {
        *flags |= 0x100;
    }
    if second && !third {
        *flags |= 0x2000;
    } else {
        *flags &= !0x2000;
    }
    *flags |= 0x48000;
    log.call("recalc_refresh");
}

/// 行24: 条件がそろえばアタッチシームを呼ぶ。
pub fn va007c2710_attach(flag_word: u32, value: f32, log: &mut CallLog) {
    if (flag_word & 2) != 0 && value > 0.0 {
        log.call("attach(7,1,0,1)");
    }
}

/// 行25: bit2 が立ち値が正なら 1、そうでなければ 0。
pub fn va007c2750_pred(flags: u32, value: f32) -> i32 {
    if ((flags >> 2) as u8) & 1 == 1 && value > 0.0 {
        return 1;
    }
    0
}

/// 行26: 発射可否。準備完了かつ2段のゲートを通過したら、アクターなら配置シーム、
/// 再装填時間が 0 なら初期化シームを呼んで発射中フラグを立て、true を返す。
pub fn va007c2780_fire(
    ready: bool,
    gate1: bool,
    gate2: bool,
    target_is_actor: bool,
    reload_time: f64,
    log: &mut CallLog,
) -> (bool, bool) {
    let mut firing = false;
    if ready && gate1 && gate2 {
        if target_is_actor {
            log.call("place_at_target");
        } else if reload_time == 0.0 {
            log.call("init_fire");
            firing = true;
        }
        return (true, firing);
    }
    (false, firing)
}

/// 行28: 命中データの全フィールドコピー（トレース記載の順序どおり）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HitData {
    pub aggressor: i32,
    pub target: i32,
    pub source_ref: i32,
    pub hit_location: u32,
    pub hit_flags: u32,
    pub damage: f32,
    pub armor_damage: f32,
    pub health_damage: f32,
    pub limb_damage: f32,
    pub fatigue_damage: f32,
    pub sneak_mult: f32,
    pub crit_mult: f32,
    pub offset1: Vec3,
    pub offset2: Vec3,
    pub weapon: i32,
    pub weapon_damage: f32,
    pub obj50: i32,
    pub obj54: i32,
    pub ui_flags: u32,
    pub hit_value_5c: f32,
}

/// 行28本体: src の全フィールドを同順でコピーする。
pub fn va007c28f0_copy(dst: &mut HitData, src: &HitData) {
    dst.aggressor = src.aggressor;
    dst.target = src.target;
    dst.source_ref = src.source_ref;
    dst.hit_location = src.hit_location;
    dst.hit_flags = src.hit_flags;
    dst.damage = src.damage;
    dst.armor_damage = src.armor_damage;
    dst.health_damage = src.health_damage;
    dst.limb_damage = src.limb_damage;
    dst.fatigue_damage = src.fatigue_damage;
    dst.sneak_mult = src.sneak_mult;
    dst.crit_mult = src.crit_mult;
    dst.offset1 = src.offset1;
    dst.offset2 = src.offset2;
    dst.weapon = src.weapon;
    dst.weapon_damage = src.weapon_damage;
    dst.obj50 = src.obj50;
    dst.obj54 = src.obj54;
    dst.ui_flags = src.ui_flags;
    dst.hit_value_5c = src.hit_value_5c;
}

/// 行32: 最大値の保持。入力が保持値を上回るときだけ更新する。
pub fn va007c3260_keep_max(held: &mut f32, v: f32) {
    if v > *held {
        *held = v;
    }
}

/// 行33 (HELD): 本体は自明（補助シーム呼び出し後に自身を返す）ため下書きに含める。
pub fn va007c3280_self(log: &mut CallLog) -> &'static str {
    log.call("helper_init");
    "self"
}

/// 行34の対象モデル。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShotState {
    pub f00: i32,
    pub f04: i32,
    pub f08: i32,
    pub f14: f32,
    pub f18: f32,
}

/// 行34: 空なら何もしない。3つのフィールドへ b,c,b を置き、f14/f18 に値を入れ、
/// 2つの計算シームを順に呼ぶ。
pub fn va007c3290_setup(a: Option<&mut ShotState>, b: i32, c: i32, value: f32, log: &mut CallLog) {
    if let Some(a) = a {
        a.f00 = b;
        a.f04 = c;
        a.f08 = b;
        a.f14 = value;
        a.f18 = value;
        log.call("calc_damage(0)");
        log.call("calc_flags");
    }
}

