//! 007c6920〜007c93e0 区間: 読込・所有者まわり・述語群の下書き。

use crate::b121::common::{CallLog, Vec3};

/// 行68: 読込シームの後、準備完了なら処理シーム、でなければ byte144 に 1 を置く。
pub fn va007c6920_load(byte144: &mut u8, ready: bool, log: &mut CallLog) {
    log.call("base_load_projectile");
    if ready {
        log.call("process_impacts");
    } else {
        *byte144 = 1;
    }
}

/// 行69: field04 が 0 以下なら2つのフラグを立て、interval の長さを field08 へ写す。
pub fn va007c6960_interval(field04: f32, flag00: &mut u8, flag02: &mut u8, field08: &mut f32, interval_len: f32) {
    if field04 <= 0.0 {
        *flag00 = 1;
        *flag02 = 1;
        *field08 = interval_len;
    }
}

/// 行70: 所有者と参照のどちらか欠ければ帰る。VO 照会が真なら手続き側の
/// スロット比較・差し替え・呼び出しを、偽なら管理シームへ委ねる。
pub fn va007c6980_bind(has_owner: bool, has_ref: bool, is_vo: bool, has_proc: bool, slot_match: bool, has_slot: bool, log: &mut CallLog) {
    if !has_owner || !has_ref {
        return;
    }
    if is_vo {
        if !has_proc {
            return;
        }
        if !slot_match {
            log.call("proc_clear_slot");
            log.call("proc_bind");
        }
        if has_slot {
            log.call("slot_interval");
        }
    } else {
        log.call("manager_bind");
    }
}

/// 行72: unk10 がある場合のみ進み、unk00 の有無で値を決めてカウンタを進める。
pub fn va007c6d70_bump(has10: bool, has00: bool, unk_a8: &mut i32, unk_c4: &mut f32, log: &mut CallLog) {
    if has10 {
        if has00 {
            log.call("registry_contains");
        }
        let v = if has00 { 1.0 } else { 0.0 };
        *unk_a8 += 1;
        *unk_c4 = v;
    }
}

/// 行76: 構築。2ポインタを 0、情報と追加情報を源から写し、数値を初期化して
/// 最後に初期化シームを呼ぶ。f8 は情報の値（情報が無い場合の原典挙動は未定義寄りのため
/// 情報ありの場合のみ写す）。
pub fn va007c7160_ctor(src: Option<(i32, i32, f32)>, a: i32, log: &mut CallLog) -> (i32, i32, i32, i32, f32, bool) {
    let (info, extra, f8) = match src {
        Some((i, e, v)) => (i, e, v),
        None => (0, 0, 0.0),
    };
    log.call1("post_init", a);
    (info, extra, a, 0, f8, false)
}

/// 行77: 位置をオフセット 0xec の点へそのまま代入する。
pub fn va007c7240_set_pos(slot: &mut Vec3, position: Vec3) {
    *slot = position;
}

/// 行78: 参照があれば破棄シームを呼び、その後 0 にする。
pub fn va007c7270_clear(reference: &mut i32, log: &mut CallLog) {
    if *reference != 0 {
        log.call("release_reference");
    }
    *reference = 0;
}

/// 行82: 引数の登録照会結果を真偽として返す。
pub fn va007c7480_query(registered: bool) -> bool {
    registered
}

/// 行84: フラグ7が立っていなければ委譲シームを呼ぶ。
pub fn va007c7600_maybe(flag7: bool, f: f32, log: &mut CallLog) {
    if !flag7 {
        log.call1("delegate", f);
    }
}

/// 行85: フラグ7が立っていれば委譲シームを呼び、常時 0 を返す。
pub fn va007c7630_maybe(flag7: bool, f: f32, log: &mut CallLog) -> i8 {
    if flag7 {
        log.call1("delegate", f);
    }
    0
}

/// 行90: 補間式 ((1-b)*定数シーム値 + a*b) * c。
pub fn va007c7960_lerp(a: f32, b: f32, c: f32, const_seam: f32) -> f32 {
    ((1.0 - b) * const_seam + a * b) * c
}

/// 行91: 円環状の点列生成。t = i/count * 定数シーム値(2π相当) + phase とし、
/// sin/cos の合成方向へ radius を掛けて center に足す。
pub fn va007c7990_ring(out: &mut [Vec3], center: Vec3, a6: f32, a7: f32, a8: f32, radius: f32, phase: f32, tau_const: f32) {
    let count = out.len() as f32;
    for i in 0..out.len() {
        let t = i as f32 / count * tau_const + phase;
        let u = t.sin() * a8 + a7;
        let v = t.cos() * a8 + a6;
        let c = u.cos();
        let dir = Vec3::new(v.sin() * c, v.cos() * c, -u.sin());
        out[i] = center.add(dir.scale(radius));
    }
}

/// 行100: ベクトルの各成分へ定数 6.999040126800537 を掛ける（f64 経由）。
pub fn va007c8020_scale(v: Vec3) -> Vec3 {
    const K: f64 = 6.999040126800537;
    Vec3::new(
        (v.x as f64 * K) as f32,
        (v.y as f64 * K) as f32,
        (v.z as f64 * K) as f32,
    )
}

/// 行101: 参照フィールドの付け替え。異なる場合だけ、旧を減算・新を加算する。
pub fn va007c8050_swap(field: &mut i32, object: i32, log: &mut CallLog) {
    if *field != object {
        if *field != 0 {
            log.call("dec_ref");
        }
        *field = object;
        if *field != 0 {
            log.call("inc_ref");
        }
    }
}

/// 行105: 配列線形探索。条件に合う要素が見つかるまで走査し、見つけた要素を返す。
pub fn va007c8730_find(items: &[(bool, i32, i32)], a: i32, b: i32) -> i32 {
    let mut result = 0;
    let mut i = 0usize;
    loop {
        if i >= items.len() {
            break;
        }
        let (valid, k1, k2) = items[i];
        if valid && k2 == b && k1 == a {
            result = 1; // 要素の同一性は呼び出し側モデルで表す（ここでは発見を 1 で示す）
        }
        i += 1;
        if result != 0 {
            break;
        }
    }
    result
}

/// 行110: 対象可否の判定。基底の種別チェックと対象モードの組み合わせで決まる。
pub fn va007c8ac0_check(
    has_base: bool,
    has_shape: bool,
    shape_is_special: bool,
    shape_type: u32,
    has_owner: bool,
    has_target: bool,
    has_effect: bool,
    effect_type: u32,
    target_mode: u32,
    target_bit0: bool,
    target_bit9: bool,
) -> bool {
    if has_base && has_shape {
        if shape_is_special || shape_type != 0x1e || has_owner {
            return false;
        }
    }
    if has_target && has_effect {
        if effect_type == 0x1a || effect_type == 0x1c {
            if target_mode != 0x20000 {
                if target_mode != 0x10000 {
                    return false;
                }
                if target_bit0 {
                    return false;
                }
                if target_bit9 {
                    return false;
                }
            }
        }
    }
    true
}

/// 行116: 番兵リストのキー検索。空セルで止まり、キーが合えばその要素を返す。
pub fn va007c9260_lookup(list: &[(i32, i32)], key: u32) -> i32 {
    // list は (要素キー, 要素ID) の連鎖。要素ID 0 は空セルとして扱う。
    for &(k, id) in list {
        if id == 0 {
            break;
        }
        if k as u32 != key {
            continue;
        }
        return id;
    }
    0
}

/// 行89: 陣営判定。複数ゲートを順に通った場合だけ結果が立つ。
pub fn va007c78e0_faction(
    threshold_global: i32,
    self_ref: i32,
    other: i32,
    other_blocked: bool,
    has_item: bool,
    item_check: i32,
    has_faction: bool,
    faction_result: i32,
) -> bool {
    let mut result = false;
    if threshold_global > 0 || other != self_ref {
        if !other_blocked {
            if !has_item || item_check != -1 {
                if has_faction {
                    if faction_result == 0 || faction_result == 1 {
                        result = true;
                    }
                } else {
                    result = true;
                }
            }
        }
    }
    result
}

/// 行115: 対象の変化カウンタと透明度を、フラグ bit5 が立つ場合にだけ更新する。
pub fn va007c91f0_apply(has_target: bool, flags: u32, alpha_clamped: f32, changes: &mut i32, alpha: &mut f32) {
    if has_target && ((flags >> 5) as u8) & 1 == 1 {
        *changes += 1;
        *alpha = alpha_clamped;
    }
}

#[cfg(test)]
#[path = "m03_proj_c_tests.rs"]
mod tests;
