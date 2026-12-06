//! 007d74e0〜007daa40 区間: 乱数範囲・保存列・カバー手続きの下書き。

use crate::b121::common::CallLog;

/// 行253: 範囲乱数。乱数シーム値 r に対し a + (b-a) * r * 2^-32 相当定数を返す。
pub fn va007d78b0_range(lo: f32, hi: f32, rand_raw: u32) -> f32 {
    lo + (hi - lo) * (rand_raw as f32) * 2.3283064365386963e-10
}

/// 行254: 範囲乱数（別系統の乱数シーム、除数は 4294967296.0）。
pub fn va007d7910_range(lo: f32, hi: f32, frac_raw: u32) -> f32 {
    lo + (hi - lo) * (frac_raw as f32) * (1.0 / 4294967296.0)
}

/// 行255: 範囲乱数（行253と同形の別関数）。
pub fn va007d7970_range(lo: f32, hi: f32, rand_raw: u32) -> f32 {
    va007d78b0_range(lo, hi, rand_raw)
}

/// 行256: カバー位置の有効判定。3条件の論理和。
pub fn va007d79d0_valid(flag62: bool, dir_blocked: bool, flag74: bool) -> bool {
    (flag62 && !dir_blocked) || dir_blocked || flag74
}

/// 行257: 構築。4つの 0 と所有者で初期化される（本体は空）。
pub fn va007d7a10_ctor(owner: i32) -> (i32, i32, i32, i32, i32) {
    (0, 0, 0, 0, owner)
}

/// 行263: 構築。初期化子の値群を返す（本体は空）。
pub fn va007d87e0_ctor(zero_vec: crate::b121::common::Vec3) -> (i32, f32, f32, f32, bool, bool, bool, bool, crate::b121::common::Vec3) {
    (0, 0.0, 0.0, 0.0, false, false, false, true, zero_vec)
}

/// 行265: 距離述語。非活性なら false、二乗距離が 65536 未満なら false、他は true。
pub fn va007d88a0_far(active: bool, len_sq: f32) -> bool {
    if !active {
        return false;
    }
    if len_sq < 65536.0 {
        return false;
    }
    true
}

/// 行282: 状態別の倍率。6/7 は定数シーム値、8 は 0.5、他は 1.0。
pub fn va007da8b0_factor(state: i32, const_seam: f32) -> f32 {
    match state {
        6 | 7 => const_seam,
        8 => 0.5,
        _ => 1.0,
    }
}

/// 行283: クリア。保持値が引数と一致したら保持を落とし、文言トークンとフラグを置く。
pub fn va007da8e0_clear(held: &mut i32, x: i32, token: &mut u32, flag: &mut i32) {
    if *held == x {
        *held = 0;
        *token = 0x00e1d010;
        *flag = 1;
    }
}

/// 行284: 保持フラグがあれば委譲シームを呼んでフラグを落とす。
pub fn va007da910_flush(flag: &mut bool, value: i32, log: &mut CallLog) {
    if *flag {
        log.call1("apply_value", value);
        *flag = false;
    }
}

/// 行285: 状態が 2/3 のときだけ委譲シームを呼び、フラグを立てる。
pub fn va007da940_mark(state: i32, value: i32, flag: &mut bool, log: &mut CallLog) {
    if state == 2 || state == 3 {
        log.call1("apply_value", value);
        *flag = true;
    }
}

/// 行261: 状態別タイマー開始。状態1では待機タイマー系、状態2では発射タイマー系を
/// 現在時刻と乱数範囲シームで設定し、状態2では対象の後始末も呼ぶ。
pub fn va007d84f0_on_state(kind: i32, now: f32, t_wait: f32, t_fire: f32, out: &mut [f32; 4], log: &mut CallLog) {
    match kind {
        1 => {
            out[0] = now;
            out[1] = t_wait;
        }
        2 => {
            log.call("actor_stop");
            log.call("finish_proc");
            out[2] = now;
            out[3] = t_fire;
        }
        _ => {}
    }
}

/// 行262: デバッグ表示。状態名と各タイマーの経過/制限を順に出力シームへ渡す。
pub fn va007d8570_debug(state: i32, now: f32, starts: [f32; 5], times: [f32; 5], reevaluate: (f32, f32), cover: [f32; 3], fire: [f32; 3], out: &mut Vec<String>) {
    let name = match state {
        0 => "INITIALIZING",
        1 => "WAITING_BEHIND_COVER",
        2 => "MOVING_OUT",
        3 => "WAITING_OUT_OF_COVER",
        4 => "FIRING_OUT_OF_COVER",
        5 => "MOVING_IN",
        6 => "MOVING_IN_AND_ROTATE",
        7 => "HOLDING_GROUND",
        _ => "",
    };
    if !name.is_empty() {
        out.push(name.to_string());
    }
    match state {
        1 => out.push(format!("Wait Timer: {:.2}/{:.2}", now - starts[0], times[0])),
        3 => {
            out.push(format!("Waiting Timer: {:.2}/{:.2}", now - starts[1], times[1]));
            if times[4] != 0.0 {
                out.push(format!("Target Blocked Timer: {:.2}/{:.2}", now - starts[4], times[4]));
            }
        }
        4 => out.push(format!("Firing Timer: {:.2}/{:.2}", now - starts[2], times[2])),
        7 => out.push(format!("Holding Ground Timer: {:.2}/{:.2}", now - starts[3], times[3])),
        _ => {}
    }
    if reevaluate.1 != 0.0 {
        out.push(format!("Reevaluate Cover Timer: {:.2}/{:.2}", now - reevaluate.0, reevaluate.1));
    }
    out.push(format!("Cover Location: {:.2}, {:.2}, {:.2}", cover[0], cover[1], cover[2]));
    out.push(format!("Fire Location: {:.2}, {:.2}, {:.2}", fire[0], fire[1], fire[2]));
}

/// 行258: 保存列。同一フラグを計算して書き、3位置と6つの部分保存が続く。
pub fn va007d7a80_save_ops() -> Vec<&'static str> {
    vec!["base_save", "write(unk10,4,0)", "write(same,1,0)", "write(unk18,12,0)", "write(unk24,12,0)", "write(unk30,12,0)", "save_part3c", "save_part44", "save_part4c", "save_part54", "save_part5c", "save_part64"]
}

/// 行259: 読込列。基底読込→値と分岐フィールド→3位置→6つの部分読込。
pub fn va007d7b30_load_ops(same: bool) -> Vec<String> {
    let mut v: Vec<String> = vec!["base_load".into(), "read(unk10,4)".into(), "read(value,1)".into()];
    v.push(format!("unk14_source={}", if same { "unkE0" } else { "unkDC" }));
    v.extend(["read(unk18,12)", "read(unk24,12)", "read(unk30,12)", "load_part3c", "load_part44", "load_part4c", "load_part54", "load_part5c", "load_part64"].iter().map(|s| s.to_string()));
    v
}

/// 行266: 保存列（オフセット順）。基底保存の後に各オフセットを書く。
pub fn va007d8970_save_ops() -> Vec<&'static str> {
    vec!["base_save", "write(+0x10,4,0)", "write(+0x14,4,0)", "write(+0x18,4,0)", "write(+0x1c,4,0)", "save_timer+0x20", "save_timer+0x28", "write(+0x30,1,0)", "write(+0x31,1,0)", "write(+0x32,1,0)", "write(+0x34,12,0)", "save_triple+0x40", "save_triple+0x50", "write(+0x33,1,0)", "save_timestamp+0x60"]
}

/// 行267: 読込列（版分岐つき）。版14未満では +0x1c へ定数シーム値を置く。
pub fn va007d8a40_load_ops(version: u32) -> Vec<String> {
    let mut v: Vec<String> = vec!["base_load".into(), "read(+0x10,4)".into(), "read(+0x14,4)".into(), "read(+0x18,4)".into()];
    if version >= 14 {
        v.push("read(+0x1c,4)".into());
    } else {
        v.push("set(+0x1c,const_seam)".into());
    }
    v.extend(["load_timer+0x20", "load_timer+0x28", "read(+0x30,1)", "read(+0x31,1)", "read(+0x32,1)", "read(+0x34,12)", "load_triple+0x40", "load_triple+0x50"].iter().map(|s| s.to_string()));
    if version >= 10 {
        v.push("read(+0x33,1)".into());
        v.push("load_timestamp+0x60".into());
    }
    v
}

/// 行286: 読込列（版分岐つき）。
pub fn va007da970_load_ops(version: u32) -> Vec<&'static str> {
    let mut v = vec!["base_load", "read(unk10,4)", "load_part14", "load_part24", "read(unk34,4)", "read_ref(unk38)", "read(unk3c,4)", "read(unk60,4)", "load_part64", "load_part40", "load_part6c"];
    if version >= 8 {
        v.push("load_part74");
    }
    v.push("read(v48,12)");
    v.push("read(unk54,1)");
    if version >= 0xc {
        v.push("read(unk5c,1)");
    }
    v
}

/// 行276: 構築。引数をビット再解釈して写す（f32 は a2 のビット、文字は a3/a4 の下位バイト）。
pub fn va007da220_ctor(a1: i32, a2_bits: u32, a3_byte: u8, a4_byte: u8) -> (u32, f32, u8, u8, i32) {
    (0x00e1e014, f32::from_bits(a2_bits), a3_byte, a4_byte, a1)
}

/// 行287: 構築。源があれば区間と値を写し、フラグ1が立てば値を反転する。
pub fn va007daa40_ctor(src: Option<(i32, i32, bool)>, v: f32, n: i32) -> (f32, i32, i32, bool) {
    let mut value = v;
    let mut seg = 0;
    let mut unk38 = 0;
    if let Some((s, u, flag1)) = src {
        seg = s;
        let _ = s;
        unk38 = u;
        if flag1 {
            value = -value;
        }
    }
    (value, n, unk38, seg != 0 && false)
}

#[cfg(test)]
#[path = "m08_combat_c_tests.rs"]
mod tests;
