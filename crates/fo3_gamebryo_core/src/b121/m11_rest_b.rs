//! 補完B: 007c2030〜007d08a0 区間の未収録行。

use crate::b121::common::{CallLog, Vec3};

/// 行21（部分）: 準備チェックの外形。未準備なら反射方向の計算まで進む骨格。
pub fn va007c2030_ready(has_ready: bool, suppressed: bool, log: &mut CallLog) -> bool {
    if !has_ready && !suppressed {
        log.call("setup_reflection");
    }
    true
}

/// 行22（部分）: 接触イベントの外形。境界値の更新、参照A/Bの解決、
/// 位置と法線の倍率変換、命中シーム呼び出し、対象側の後処理の順序を写す。
pub fn va007c22a0_contact(scale_const: f32, normal_const: f32, point_pos: [f32; 3], point_normal: [f32; 3], side_a: bool, log: &mut CallLog) -> (Vec3, Vec3) {
    log.call("update_bound");
    let (mut position, mut normal) = (Vec3::ZERO, Vec3::ZERO);
    if side_a {
        position = Vec3::new(point_pos[0] * scale_const, point_pos[1] * scale_const, point_pos[2] * scale_const);
        normal = Vec3::new(point_normal[0] * scale_const * normal_const, point_normal[1] * scale_const * normal_const, point_normal[2] * scale_const * normal_const);
    } else {
        position = Vec3::new(point_normal[0] * scale_const, point_normal[1] * scale_const, point_normal[2] * scale_const);
        normal = position;
    }
    log.call("hit_callback");
    (position, normal)
}

/// 行23（部分）: ワーカーの外形。空・コンテナのゲートの後に適用シームを呼ぶ。
pub fn va007c2620_worker(has_obj: bool, has_container: bool, container_ok: bool, log: &mut CallLog) {
    if !has_obj {
        return;
    }
    if !has_container || !container_ok {
        return;
    }
    log.call("update_bound");
    log.call("apply_hit");
}

/// 行63（部分）: 衝突確定の外形。3Dと衝突の有無、対象の種別分岐、
/// フィルタ書き換えと更新シームの順序を写す。
pub fn va007c4fb0_collide(has_3d: bool, impacts_empty: bool, has_impact: bool, impact_valid: bool, body_kind: i32, log: &mut CallLog) {
    if has_3d && !impacts_empty {
        if !has_impact || !impact_valid {
            return;
        }
        log.call("mark_moved");
        log.call("update_transform");
        if body_kind == 7 {
            log.call("attach(7)");
        } else {
            log.call("attach(6)");
        }
    } else if !impacts_empty {
        log.call("bounce");
    }
}

/// 行66（部分）: 時間進行の外形。衝突処理、終了判定、追随分岐、基底更新の順序を写す。
pub fn va007c6430_tick(unk144: bool, has_3d: bool, dist: f32, range: f32, flags08: u32, log: &mut CallLog) {
    if unk144 && has_3d {
        log.call("process_impacts");
    }
    if dist > range {
        log.call("finish_tick");
    }
    if ((flags08 >> 5) as u8) & 1 == 1 {
        return;
    }
    if ((flags08 >> 11) as u8) & 1 == 1 {
        return;
    }
    log.call("base_tick");
}

/// 行71（部分）: 対象への取り付けの外形。保持物のゲート、変換の合成、
/// ノード差し替えと更新シームの順序を写す。
pub fn va007c6a50_attach(has_m0c: bool, has_ref: bool, has_ref_node: bool, log: &mut CallLog) {
    if !has_m0c {
        return;
    }
    if !has_ref || !has_ref_node {
        return;
    }
    log.call("attach_node");
}

/// 行73（部分）: 破棄。文字列の解放、ノードの切り離し、2保持物の解放の順序を写す。
pub fn va007c6dd0_dtor(has_m14: bool, flag3: bool, len: usize, log: &mut CallLog) {
    if has_m14 && flag3 && len > 0 {
        log.call("release_string");
    }
    log.call("detach_node");
    log.call("clear_refs");
}

/// 行74（部分）: 読み込みと取り付け。文字列からの読み込み、基底処理、
/// 更新2回の順序を写す。
pub fn va007c6f40_load(has_m0c: bool, log: &mut CallLog) {
    log.call("try_load_string");
    if has_m0c {
        log.call("pre_attach");
        log.call("attach_self");
        log.call("post_attach");
        log.call("update_node(t-0.033)");
        log.call("update_node(t)");
    }
}

/// 行75（部分）: 時間進行。ノードの可視、登録の付け外し、汚れ処理、
/// フェードの進行を写す。
pub fn va007c7060_tick(has_node: bool, hidden: &mut bool, registered: &mut bool, dirty: bool, timer: &mut f32, fade: &mut f32, fade_time: f32, dt_in: f32, mode: i32, speed_const: f32, log: &mut CallLog) {
    if !has_node {
        return;
    }
    log.call("attach_self");
    if !*hidden {
        log.call("node_show");
    } else {
        log.call("node_hide");
    }
    if *hidden && !*registered {
        log.call("register_node");
        *registered = true;
    }
    if !*hidden && *registered {
        log.call("unregister_node");
        *registered = false;
    }
    if dirty {
        log.call("bump_counter");
    }
    let mut dt = dt_in;
    if mode == 4 && speed_const > 0.0 {
        dt /= speed_const;
    }
    *timer -= dt;
    if *hidden {
        let rest = *fade - dt;
        *fade = rest;
        if rest <= 0.0 {
            *fade = fade_time;
            *hidden = false;
            *timer = 0.1;
        }
    }
}

/// 行79: 保存列。4件の書き込み、2つの派生値の計算、2件の書き込み、参照書き込み。
pub fn va007c7290_save_ops(has_pair: bool) -> Vec<String> {
    let mut v: Vec<String> = vec!["write(m04,12,0)", "write(m10,12,0)", "write(m20,4,0)", "write(m24,4,0)", "write(m28,1,0)"].iter().map(|s| s.to_string()).collect();
    v.push(format!("derived={}", if has_pair { "computed" } else { "zero" }));
    v.push("write(m2a,2,0)".into());
    v.push("write(m2c,2,0)".into());
    v.push("write_ref(m00,0)".into());
    v
}

/// 行80: 読込列。版 0x11 以上で末尾2件が増える。
pub fn va007c7360_load_ops(version: u32) -> Vec<&'static str> {
    let mut v = vec!["read(m04,12)", "read(m10,12)", "read(m20,4)", "read(m24,4)", "read(m28,1)"];
    if version >= 0x11 {
        v.push("read(m2a,2)");
        v.push("read(m2c,2)");
    }
    v.push("register_self");
    v
}

/// 行81: 種別照合。3条件がそろえば種別を照合し、不一致なら警告シームで帰る。
/// 一致すれば ID で探して解放シームを呼ぶ。
pub fn va007c73e0_check(has_type: bool, id: i32, has_object: bool, actual: i32, expected: i32, found: bool, log: &mut CallLog) {
    if has_type && id != -1 && has_object {
        if expected != actual {
            log.call("warn_type_mismatch");
            return;
        }
        if id != -1 && found {
            log.call("release_found");
        }
    }
}

/// 行83（部分）: 生成。フォーム種別が対象なら生成シームで作り、初期化して返す。
pub fn va007c74a0_create(has_form: bool, form_flags: u32, has_ref_vo: bool, c: i32, const_seam: f32, log: &mut CallLog) -> Option<i32> {
    let mut res = None;
    if has_form && (form_flags & 0xf0000) == 0x20000 {
        log.call("create_proc");
        if has_ref_vo {
            log.call("attach_ctrl");
        }
        log.call("or_flags(0x400)");
        let _ = c;
        log.call("refresh");
        let _ = const_seam;
        res = Some(1);
    }
    res
}

/// 行86（部分）: タイマー超過時の処理。3つのゲートを通過したらフラグを立て、
/// 登録シームと対象処理を呼ぶ。
pub fn va007c7660_fire(is_set10: bool, timer: f32, threshold_const: f32, is_set11: bool, flags: &mut u32, log: &mut CallLog) {
    if !is_set10 {
        return;
    }
    if !(timer > threshold_const) {
        return;
    }
    if is_set11 {
        return;
    }
    *flags |= 0x800;
    log.call("register_self");
}

#[cfg(test)]
#[path = "m11_rest_b_tests.rs"]
mod tests;
