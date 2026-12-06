//! 007c3540〜007c6800 区間: 重み抽選・配列・発射体の衝突処理の下書き。

use crate::b121::common::{CallLog, Vec3};

/// 行38: 重み付き抽選。残量を引数シームで得て、重みを順に差し引きながら
/// 残量が重み未満になった要素を選ぶ。
pub fn va007c3540_pick(weights: &[i32], entries: &[i32], mut remaining: i32) -> i32 {
    let mut result = 0;
    let mut found = false;
    let mut i = 0usize;
    while i < entries.len() && !found {
        if remaining < weights[i] {
            result = entries[i];
            found = true;
        }
        remaining -= weights[i];
        i += 1;
    }
    result
}

/// 行39: 含有判定は検索シームの結果が -1 でないこと。
pub fn va007c35b0_contains(find_result: i32) -> bool {
    find_result != -1
}

/// 行41: 構築。unk20 を 0 にするだけの本体。
pub fn va007c3640_ctor() -> i32 {
    0
}

/// 行43: 合計へ加算し、サイズ一覧と要素一覧へ順に追記する。
pub fn va007c3730_append(total: &mut i32, sizes: &mut Vec<i32>, items: &mut Vec<i32>, item: i32, size: i32) {
    *total += size;
    sizes.push(size);
    items.push(item);
}

/// 行48: 分岐ディスパッチ。第6引数があれば行46系、なければ行45系を呼ぶ。
pub fn va007c4300_dispatch(has_proj: bool, log: &mut CallLog) {
    if has_proj {
        log.call("dispatch_with_proj");
    } else {
        log.call("dispatch_without_proj");
    }
}

/// 行50: 構築。基底構築シームの後、種別に 0x3d を置く（2値は初期化子で 0）。
pub fn va007c44c0_ctor(log: &mut CallLog) -> (f32, bool, u32) {
    log.call("base8280");
    (0.0, false, 0x3d)
}

/// 行51: 保存。基底保存の後に value140 を4バイト書く。
pub fn va007c4530_save(log: &mut CallLog) {
    log.call("base_save");
    log.call("write(value140,4,0)");
}

/// 行52: 読込。基底読込の後に value140 を4バイト読む。
pub fn va007c4560_load(log: &mut CallLog) {
    log.call("base_load");
    log.call("read(value140,4)");
}

/// 行53: 基底シームへ引数を渡し、unk140 を 0 にする。
pub fn va007c4590_reset(unk140: &mut i32, a: i32, log: &mut CallLog) {
    log.call1("base_reset_arg", a);
    *unk140 = 0;
}

/// 行54: 述語。状態が4でなく登録照会が当たれば 0、他は 1。
pub fn va007c45b0_pred(state: i32, key_registered: bool) -> i32 {
    if state != 4 && key_registered {
        return 0;
    }
    1
}

/// 行55: 2つの引数それぞれ、存在すればその field8 を、なければ 0 を写す。
pub fn va007c45e0_copy(a: Option<i32>, b: Option<i32>) -> (i32, i32) {
    (a.unwrap_or(0), b.unwrap_or(0))
}

/// 行57の入力。
pub struct ModeCtx {
    pub mode: i32,
    pub chance: bool,
    pub flag60_bit0: bool,
    pub flag17: bool,
    pub pos_query: bool,
}

/// 行57: モードと抽選結果から8つのフラグ設定シームを順に呼び、flagsC0 へ 0x100 を足す。
pub fn va007c46f0_flags(c: &ModeCtx, flags_c0: &mut u32, log: &mut CallLog) {
    let cc = if c.mode == 4 { false } else { c.flag60_bit0 };
    let mut b = c.flag17 || c.pos_query;
    if !b {
        b = false;
    }
    log.call1("set_flag(0x10)", c.chance);
    log.call1("set_flag(1)", cc);
    log.call1("set_flag(8)", cc);
    log.call1("set_flag(0x20)", c.chance && cc);
    log.call1("set_flag(2)", !c.chance && cc);
    log.call1("set_flag(0x40)", b && !cc);
    *flags_c0 |= 0x100;
    log.call1("set_flag(0x8000)", !cc);
    log.call1("set_flag(0x2000)", cc);
    log.call("recalc_refresh");
}

/// 行59: 状態遷移。状態3なら4にして帰る。84/80 のどちらも無ければ帰る。
/// 基底フラグで3、bit0 のみで0、bit0 無しで基底フラグ4か 13c があれば2へ。
pub fn va007c4a10_state(state: &mut i32, m84: bool, m80: bool, base_flag8: bool, bit0: bool, bit1: bool, base_flag4: bool, m13c: bool) {
    if *state == 3 {
        *state = 4;
        return;
    }
    if !m84 && !m80 {
        return;
    }
    *state = 1;
    if base_flag8 {
        *state = 3;
    }
    if bit0 && !bit1 {
        *state = 0;
    }
    if !bit0 && (base_flag4 || m13c) {
        *state = 2;
    }
}

/// 行61: 衝突応答の可否。適格かつゲート通過で、結果3かつ対象外レイヤなら false、
/// 登録シーム成功で状態更新シームを呼んで true。
pub fn va007c4ea0_respond(
    impacts_empty: bool,
    head_unk28: bool,
    layer: u32,
    gate: bool,
    impact_result: u32,
    register_ok: bool,
    log: &mut CallLog,
) -> bool {
    let eligible = impacts_empty || head_unk28;
    if eligible && gate {
        if impact_result == 3 && ![1, 2, 9, 17, 13, 20].contains(&layer) {
            return false;
        }
        if register_ok {
            log.call("on_registered");
            return true;
        }
    }
    false
}

/// 行62: 空の構築（文なし）。
pub fn va007c4f60_ctor() {}

/// 行65: 種別ディスパッチ。種別4/3 で要素の参照が有効なら処理シーム、
/// 種別4 では追加で衝突シームを呼ぶ。
pub fn va007c63d0_dispatch(kind: i32, entry_ref_valid: bool, list_head_valid: bool, log: &mut CallLog) {
    if kind == 4 || kind == 3 {
        let valid = if kind == 4 { list_head_valid } else { entry_ref_valid };
        if valid {
            log.call("process_impacts");
        }
    }
    if kind == 4 {
        log.call("collide");
    }
}

/// 行67（部分）: 衝突ディスパッチの外形。未衝突かつリスト非空のときだけ進み、
/// 範囲ガードを通過したら結果シームを呼び、衝突結果種別で分岐する。
/// 内部の詳細計算はシーム側に残るため partial とする。
pub fn va007c6800_dispatch(
    impacted: bool,
    list_empty: bool,
    flags_c0: u32,
    val_d8: f32,
    dist: f32,
    range: f32,
    step: f32,
    resolve: &mut dyn FnMut() -> bool,
    impact_result: u32,
    is_self_a: bool,
    is_self_b: bool,
    log: &mut CallLog,
) -> bool {
    let mut res = false;
    if !impacted && !list_empty {
        if flags_c0 & 1 != 0 {
            let step_total = step * 0.0333;
            if !(val_d8 <= 0.0) && !(dist > range - step_total.abs()) {
                return res;
            }
        }
        res = resolve();
        if res {
            if is_self_a {
                log.call("vats_clear_a(0)");
            }
            if is_self_b {
                log.call("vats_clear_b(0)");
            }
            match impact_result {
                1 => log.call("finish_tick"),
                2 => log.call("bounce"),
                3 => log.call("attach"),
                4 => log.call("collide"),
                _ => {}
            }
        }
    }
    res
}

/// 行58（部分）: ノードの可視制御。本体の分岐順序のみ写し、詳細はシームに残す。
pub fn va007c4820_cull(
    has_object: bool,
    is_node_kind: bool,
    radius: f32,
    flag4: bool,
    child0: bool,
    child1: bool,
    value_a: f32,
    value_b: f32,
    log: &mut CallLog,
) {
    if has_object && is_node_kind {
        log.call("set_app_culled(false)");
        if radius > 0.0 {
            if child0 {
                log.call1("child0_set_app_culled", flag4);
            }
            if child1 {
                log.call1("child1_set_app_culled", !flag4);
            }
        }
        if flag4 {
            log.call("place_and_update");
            if value_a > value_b {
                log.call("set_app_culled(true)");
            }
        }
    }
}

/// 行60（部分）: 跳ね返り処理の外形。3D があり衝突が残っている場合に進む。
/// 反射ベクトルの計算は Vec3 の純計算として写し、残りはシーム順序で表す。
pub fn va007c4aa0_bounce_prep(
    has_3d: bool,
    impacts_empty: bool,
    log: &mut CallLog,
) -> bool {
    if has_3d && !impacts_empty {
        log.call("set_impact_flag(4,true)");
        log.call("va2a4");
        log.call("notify_collision");
        log.call("place_at_impact");
        log.call("attach_system");
        log.call("reflect_velocity");
        return true;
    }
    false
}

/// 反射ベクトル: vton + 2*(dot*normal - vton)。行60内の純計算部分。
pub fn reflect(vton: Vec3, normal: Vec3) -> Vec3 {
    let d = normal.dot(vton);
    vton.add(normal.scale(d).sub(vton).scale(2.0))
}

#[cfg(test)]
#[path = "m02_proj_b_tests.rs"]
mod tests;
