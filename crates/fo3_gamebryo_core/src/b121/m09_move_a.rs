//! 007dc240〜007ddb90 区間: 移動まわりのベクトル書き出しと小物群の下書き。

use crate::b121::common::{CallLog, Vec3};

/// 行296: ベクトルの書き出し。x,y をそのまま、z の8バイトを2つの int として書く。
pub fn va007dc240_store(vector: Vec3, out: &mut [i32; 4]) {
    out[0] = vector.x as i32;
    out[1] = vector.y as i32;
    let tail = (vector.z as f64).to_bits();
    out[2] = (tail & 0xffff_ffff) as i32;
    out[3] = (tail >> 32) as i32;
}

/// 行297: 構築。初期化子のみ（本体は空）。
pub fn va007dc270_ctor(zero_vec: Vec3) -> (i32, i32, i32, i32, Vec3, i32, i32) {
    (0, 0, 0, 0, zero_vec, 0, 0)
}

/// 行299: クリア。保持値が第1引数と一致したら 0 にする（他の引数は使われない）。
pub fn va007dc330_clear(v: &mut i32, a: i32) {
    if *v == a {
        *v = 0;
    }
}

/// 行302: 再解決。基底シームの後、参照があれば再解決結果で置き換える。
pub fn va007dc400_resolve(reference: &mut i32, resolved: i32, log: &mut CallLog) {
    log.call("base_resolve_flags");
    if *reference != 0 {
        *reference = resolved;
    }
}

/// 行303: 参照の付け替え。異なる場合だけ旧を減算（0で解放）、新を加算する。
pub fn va007dc450_assign(object: &mut i32, new_object: i32, log: &mut CallLog) {
    let old = *object;
    if old != new_object {
        if old != 0 {
            log.call("dec_ref_maybe_release");
        }
        *object = new_object;
        if new_object != 0 {
            log.call("inc_ref");
        }
    }
}

/// 行306: 構築。所有者と false フラグの初期化子のみ。
pub fn va007dd5b0_ctor(owner: i32) -> (i32, bool) {
    (owner, false)
}

/// 行310: 構築。第1フィールドへ引数、第2へ 0。
pub fn va007dd790_ctor(x: i32) -> (i32, i32) {
    (x, 0)
}

/// 行314: 状態ビットの更新。保持が 0 でなければ、内部状態に応じて 0/1 を置く。
pub fn va007dd990_update(m24: i32, m75: &mut i32, inner_state: i32) {
    if m24 != 0 {
        if *m75 != 0 && inner_state == 0 {
            *m75 = 0;
        } else if inner_state != 0 {
            *m75 = 1;
        }
    }
}

/// 行315: 委譲。対象があれば設定シームを呼ぶ。
pub fn va007dd9d0_set(has_target: bool, v: i32, log: &mut CallLog) {
    if has_target {
        log.call1("target_set", v);
    }
}

/// 行316: 取得。内部保持があればその取得シーム結果、無ければ 0。
pub fn va007dd9f0_get(has_inner: bool, inner_value: i32) -> i32 {
    if has_inner {
        return inner_value;
    }
    0
}

/// 行317: 取得。保持があればその値シーム、無ければ 0.0。
pub fn va007dda10_get(has_p: bool, value: f32) -> f32 {
    if has_p {
        return value;
    }
    0.0
}

/// 行318: 行317と同形の別関数。
pub fn va007dda30_get(has_p: bool, value: f32) -> f32 {
    va007dda10_get(has_p, value)
}

/// 行319: 取得。内部保持があればその値、無ければ 0.0。
pub fn va007dda50_get(has_inner: bool, value: f32) -> f32 {
    va007dda10_get(has_inner, value)
}

/// 行320: 出力ベクトルの取得。保持があれば委譲シームで書き、無ければ代替保持を写す。
pub fn va007dda70_vec(has_m24: bool, delegated: Vec3, fallback: Vec3, out: &mut Vec3, log: &mut CallLog) {
    if has_m24 {
        log.call("delegate_vec");
        *out = delegated;
    } else {
        *out = fallback;
    }
}

/// 行321: 等値述語。保持値が 4 と等しいか。
pub fn va007ddac0_pred(v: i32) -> bool {
    v == 4
}

/// 行322: 選択。unk70 が 0 でなければ unk34 の上位バイト範囲、無ければ unk3c。
pub fn va007ddad0_get(unk70: i32, unk34: u32, unk3c: i32) -> i32 {
    if unk70 != 0 {
        return (unk34 & 0xff00) as i32;
    }
    unk3c
}

/// 行323: デルタの取り出し。保持フラグがあれば落として、保持デルタを写し真を返す。
pub fn va007ddaf0_take(has_delta: &mut bool, held: Vec3, delta: &mut Vec3) -> bool {
    let mut valid = false;
    if *has_delta {
        *has_delta = false;
        *delta = held;
        valid = true;
    }
    valid
}

/// 行324: フラグのクリア。マスクの補数と AND する。
pub fn va007ddb20_clear(flags: &mut u32, mask: u32) {
    *flags &= !mask;
}

/// 行325: 設定。フラグバイトを 1 にし、保持値へ引数を置く。
pub fn va007ddb30_set(flag_byte: &mut u8, held: &mut i32, x: i32) {
    *flag_byte = 1;
    *held = x;
}

/// 行326: クリア。フラグバイトを 0 にし、保持値を 0 にする。
pub fn va007ddb40_clear(flag_byte: &mut u8, held: &mut i32) {
    *flag_byte = 0;
    *held = 0;
}

/// 行327: 取り出し。フラグがあれば出力へ写して 1、無ければ 0。
pub fn va007ddb50_take(flag: bool, v: Vec3, out: &mut Vec3) -> i8 {
    if flag {
        *out = v;
        return 1;
    }
    0
}

/// 行328 (HELD, SET-ARGSTORE): 本体は引数の単純な格納のみで自明なため下書きに含める。
pub fn va007ddb80_store(v: &mut i8, c: i8) {
    *v = c;
}

/// 行329: 値の取り込み。引数があればその [3] を、無ければ 0 を保持へ置く。
pub fn va007ddb90_load(unk2c: &mut i32, value: Option<&[i32]>) {
    let result = match value {
        Some(v) => v[3],
        None => 0,
    };
    *unk2c = result;
}

/// 行330: ポインタ取得。bit1 が立っていなければ保持フィールドへの参照相当（添字0）、
/// 立っていれば無効（None）を返す。
pub fn va007ddbb0_ptr(b6a: u8) -> Option<usize> {
    if ((b6a & 2) as u32) > 0 {
        return None;
    }
    Some(0)
}

#[cfg(test)]
#[path = "m09_move_a_tests.rs"]
mod tests;
