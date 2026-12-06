//! 補完分割モジュール（400行制限のための分割）。

use crate::b121::common::{CallLog, Vec3};

/// 行20（部分）: 更新の外形。bit5 早期帰還、出現処理、制限値判定、追加処理、基底更新の順。
pub fn va007c1e80_update(flags: u32, has_f140: bool, fd0: f32, counter: &mut u16, log: &mut CallLog) {
    if ((flags >> 5) as u8) & 1 == 1 {
        return;
    }
    if !has_f140 && fd0 > 1.0 {
        *counter = counter.wrapping_add(1) & 0xffff;
        if *counter == 0 {
            *counter = 10;
        }
        log.call("spawn_effect");
    }
    log.call("base_tick");
}

/// 行45（部分）: 命中データの初期化。空チェック、対象/武器の決定、倍率とダメージの
/// 計算分岐、最後の3計算シーム呼び出し順序を写す。
pub fn va007c3f00_init(has_data: bool, scale: bool, log: &mut CallLog) {
    if !has_data {
        return;
    }
    if scale {
        log.call("calc_damage_scaled");
    }
    log.call("finalize_hit(0)");
    if scale {
        log.call("calc_flags");
    }
}

/// 行46（部分）: データ組み立て。空でなければ各フィールドを置き、通知と
/// 4つの計算シームを順に呼ぶ。
pub fn va007c41c0_setup(has_data: bool, log: &mut CallLog) {
    if has_data {
        log.call("notify(0)");
        log.call("state_roll");
        log.call("calc_damage(true)");
        log.call("finalize_hit");
        log.call("calc_flags");
    }
}

/// 行47: メニュー適用。3条件がそろえば情報を写し、フラグを計算して適用シームを呼ぶ。
pub fn va007c4280_apply(has_menu: bool, has_info: bool, has_ref: bool, log: &mut CallLog) {
    if has_menu && has_info && has_ref {
        log.call("apply_hit_menu");
    }
}

/// 行49: 一時状態での評価。フラグを退避して 1 にし、適用シームの結果を読み、
/// フラグを復元して結果を返す。
pub fn va007c4350_eval(has_obj: bool, saved: i32, result: f32, flag: &mut i32, log: &mut CallLog) -> f32 {
    if !has_obj {
        return 0.0;
    }
    log.call("helper_init");
    let _ = saved;
    *flag = 1;
    log.call("apply_menu");
    *flag = saved;
    result
}

/// 行124（部分）: 照準計算の外形。差分ベクトルの正規化、ピッチ/ヨーの算出分岐、
/// 適用条件を写す。
pub fn va007c9b90_aim(d: Vec3, bit17: bool, f64_value: f32, yaw_now: f32, log: &mut CallLog) {
    let len = d.length();
    let _unit = if len != 0.0 { d.scale(1.0 / len) } else { d };
    log.call("clear_angles");
    let mut scale = if bit17 { 1.0 } else { f64_value };
    if scale == 0.0 {
        log.call("pitch_from_dz");
    }
    let yaw = yaw_now;
    if scale == 0.0 || (yaw - yaw_now).abs() <= 2.5 {
        log.call("apply_yaw");
    }
    if scale == 0.0 {
        scale = 0.0;
    }
    let _ = scale;
    log.call("apply_pitch");
}

/// 行131（部分）: 衝突登録の外形。対象分岐で命中レコードを組み立て、
/// 検証とデバッグ表示の後、一覧へ追加して true を返す流れを写す。
pub fn va007ca9f0_register(target_mode: bool, valid: bool, log: &mut CallLog) -> bool {
    if target_mode {
        log.call("build_hit_from_target");
    } else {
        log.call("build_hit_from_buffer");
    }
    if !valid {
        log.call("vats_check_failed");
    }
    log.call("append_hit");
    true
}

/// 行133（部分）: 爆発タイマーの外形。基底条件、タイマー減算、間隔再設定、
/// 爆発生成と後処理の順序を写す。
pub fn va007cb030_timer(
    base_flag1: bool,
    has_explosion: bool,
    flag9: bool,
    base_flag2: bool,
    timer: &mut f32,
    elapsed: f32,
    interval: &mut f32,
    impacts_empty: bool,
    log: &mut CallLog,
) {
    if !(base_flag1 && has_explosion && !flag9) {
        return;
    }
    let mut detonate = false;
    if base_flag2 {
        *timer -= elapsed;
        if *timer <= 0.0 {
            detonate = true;
        } else {
            *interval -= elapsed;
            if *interval <= 0.0 {
                log.call("update_interval");
            }
        }
    } else if !impacts_empty {
        detonate = true;
    }
    if detonate {
        log.call("explode");
    }
}

/// 行143（部分）: 衝撃の飛散処理の外形。飛散可否の判定と非アクター分岐の
/// 呼び出し順序のみを写し、デカール生成の詳細はシームに残す。
pub fn va007cce80_splatter(dist: f32, dist_const: f32, in_view: bool, has_flag: bool, has_target: bool, target_is_actor: bool, log: &mut CallLog) {
    let mut splatter = true;
    if has_flag || dist > dist_const || !in_view {
        splatter = false;
    }
    if !has_target || !target_is_actor {
        if has_target {
            log.call("mark_extra(0x80)");
            log.call("mark_impacts_extra(0x100)");
        }
        log.call("place_decal");
        if splatter {
            log.call("place_splatter");
        }
        log.call("notify_process");
    }
}

/// 行147（部分）: 衝突済み処理の外形。一覧走査と命中ごとの分岐骨格を写す。
pub fn va007ce6e0_process(impacted: bool, hits: usize, log: &mut CallLog) -> bool {
    let mut processed = false;
    if !impacted && hits > 0 {
        for _ in 0..hits {
            log.call("process_hit");
            processed = true;
        }
    }
    processed
}

/// 行161（部分）: 現在要素の前進。リストから現在要素を探し、次要素へ進める。
pub fn va007cf4a0_advance(list: &[(i32, i32)], cur: i32, cur58: &mut i32, held18: &mut i32, log: &mut CallLog) -> bool {
    let mut result = false;
    let mut found: Option<usize> = None;
    for (i, &(item, _next)) in list.iter().enumerate() {
        if item == cur {
            found = Some(i);
            break;
        }
    }
    if let Some(i) = found {
        if i + 1 < list.len() {
            let next_item = list[i + 1].0;
            if cur != 0 {
                log.call("release_cur");
            }
            *cur58 = next_item;
            if next_item != 0 && next_item > *held18 {
                *held18 = next_item;
            }
            if next_item != 0 {
                log.call("check_cur_flag3");
            }
            result = true;
        }
    }
    if !result && cur != 0 {
        log.call("release_cur_tail");
    }
    result
}

/// 行162: 参照の設定。フラグがあれば保持参照を落とし、対象があれば生成シーム結果を置く。
pub fn va007cf550_set(flag: bool, has_object: bool, stored: &mut i32, new_value: i32, log: &mut CallLog) {
    if flag && *stored != 0 {
        *stored = 0;
    }
    if has_object {
        *stored = new_value;
        log.call("visit_object");
    }
}

/// 行165（部分）: カメラ位置の補間。記録の選択、対象位置の解決、
/// 差分の scale と 0.01 の積での前進を写す。
pub fn va007cf9b0_cam(out_base: Vec3, has_target: bool, target: Vec3, scale: f32) -> Vec3 {
    let mut out = out_base;
    if has_target {
        let d = target.sub(out);
        let len = d.length();
        out = out.add(d.scale(len * scale * 0.01));
    }
    out
}

