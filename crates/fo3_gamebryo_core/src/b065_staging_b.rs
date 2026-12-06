//! staging ブロックの描画・光源系 (G346 後半)。
use crate::b065_common::{EventLog, Vec3};

/// 効果の描画: テクスチャをソースで設定し、効果があれば
/// 設定→描画 (代替対象か主対象か)→設定解除、の順に呼ぶ。
pub fn render_effect_with_source(
    has_effect: bool,
    use_alt_target: bool,
    log: &mut EventLog,
) -> &'static str {
    log.push("texture.set_texture_source");
    if has_effect {
        log.push("effect.setup_textures_source");
        let target = if use_alt_target { "alt_target" } else { "main_target" };
        log.push("effect.render");
        log.push("effect.setup_textures_clear");
        return target;
    }
    "none"
}

/// テクスチャ2枚での描画: 蓄積器へは順序を入れ替えて (0←第2, 1←第1) 設定し、
/// 描画後に両方を解除する。
pub fn render_with_two_textures(has_shader: bool, use_alt: bool, log: &mut EventLog) -> &'static str {
    log.push("texture0.init_from_source0");
    log.push("texture1.init_from_source1");
    if has_shader {
        log.push("shader.set_accumulator_0_tex1");
        log.push("shader.set_accumulator_1_tex0");
        let geo = if use_alt { "alt_geometry" } else { "geometry" };
        log.push("shader.render");
        log.push("shader.set_accumulator_0_clear");
        log.push("shader.set_accumulator_1_clear");
        return geo;
    }
    "none"
}

/// 文脈値の設定: 現在の文脈を保存し、フィールドへ書いてから文脈を復元する。
pub fn set_value_with_context(this_field: &mut i32, value: i32, context: &mut i32) {
    let old = *context;
    *this_field = value;
    *context = old;
}

/// 成分値の蓄積: 文脈を 39 に切り替え、2回だけ mode 別の宛先へ
/// values[index] * scale を加算し (宛先は毎回 38 要素進む)、文脈を復元する。
pub fn accumulate_component_values(
    base: &mut [f32; 128],
    component: usize,
    mode: i32,
    values: &[f32],
    scale: f32,
    context: &mut i32,
) {
    let previous = *context;
    *context = 39;
    let mut index = 0usize;
    // 宛先の要素位置 = component + 0xb4/4 (=45)
    let mut pos = component + 45;
    loop {
        let slot = match mode {
            0 => pos + 15,
            1 => pos,
            3 => pos + 25,
            _ => usize::MAX,
        };
        if slot != usize::MAX && slot < base.len() {
            base[slot] += values[index] * scale;
        }
        index += 1;
        pos += 38;
        if !(index < 2) {
            break;
        }
    }
    *context = previous;
}

/// フレーム末尾効果の描画計画: 効果がなければ番号 34 の単独描画。
/// 1件なら宛先は最終宛先、複数なら交換対象、3件超で一時対象を取得する。
/// 各効果の後に source と dest を入れ替え、最後に一時対象を解放する。
pub fn plan_end_of_frame_effects(
    last_effect: i32,
    num_active: i32,
    active: &[bool],
    log: &mut EventLog,
) -> Vec<(i32, &'static str, &'static str)> {
    log.push("prepare_effects");
    let mut plan = Vec::new();
    if last_effect == -1 {
        log.push("render_effect_34");
        plan.push((34, "source", "dest"));
        return plan;
    }
    let mut source = "source";
    let mut dest = if num_active == 1 { "dest" } else { "swap" };
    let has_temp = num_active > 2;
    if has_temp {
        log.push("get_temp_target_3");
    }
    let mut rendered = 0;
    for i in 0..=last_effect {
        if rendered == 1 && has_temp {
            dest = "temp";
        }
        if i == last_effect {
            dest = "dest";
        }
        if active.get(i as usize).copied().unwrap_or(false) {
            plan.push((i, source, dest));
            rendered += 1;
            std::mem::swap(&mut source, &mut dest);
        }
    }
    if has_temp {
        log.push("release_temp_target");
    }
    plan
}

/// 効果タイマーの再設定: 値が変わった場合だけ、リセット時は 1.0、
/// それ以外は比率を 0..1 に収めて duration * (1 - ratio) にする。
pub fn retime_effect(
    current: &mut f32,
    timer: &mut f32,
    value: f32,
    reset: bool,
    duration: f32,
    lower_bound: f32,
) {
    if *current != value {
        if reset {
            *timer = 1.0;
        } else {
            let ratio = *timer / duration;
            let clamped_hi = if 1.0 < ratio { 1.0 } else { ratio };
            let clamped = if clamped_hi < lower_bound { 0.0 } else { clamped_hi };
            *timer = duration * (1.0 - clamped);
        }
        *current = value;
    }
}

/// 球のフラスタム判定: 有効な6平面について、距離が -半径 以下なら外。
/// 半径が距離以上ならその平面を無効化する (シームとして記録)。
pub fn test_sphere_frustum(
    planes: &[(bool, crate::b065_common::Plane)],
    center: Vec3,
    radius: f32,
    disabled: &mut Vec<usize>,
) -> bool {
    let mut inside = true;
    for (i, (active, plane)) in planes.iter().enumerate() {
        if *active {
            let dist = plane.distance(center);
            if dist <= -radius {
                inside = false;
                break;
            }
            if radius <= dist {
                disabled.push(i);
            }
        }
    }
    inside
}

/// 影光源の寄与: 対象外条件なら 0。影あり時は距離比の二乗で減衰し、
/// 方向内積を 0..1 に収め、スケール最大成分を掛ける。
#[allow(clippy::too_many_arguments)]
pub fn shadow_light_contribution(
    is_other: bool,
    disabled_flag: bool,
    flags_blocked: bool,
    casts_shadows: bool,
    pos: Vec3,
    target: Vec3,
    light_pos: Vec3,
    light_radius: f32,
    scale_vec: Vec3,
    lower_bound: f32,
) -> f32 {
    if is_other || disabled_flag || flags_blocked {
        return 0.0;
    }
    let mut fade = 1.0f32;
    let mut to_light = pos - light_pos;
    if casts_shadows {
        let mut d = to_light.length() / light_radius;
        d = if 1.0 < d { 1.0 } else { d };
        d = if d < 0.0 { 0.0 } else { d };
        fade = 1.0 - d * d;
    }
    let mut dir = target - pos;
    dir.unitize();
    to_light.unitize();
    let dot = -dir.dot(to_light);
    let hi = if 1.0 < dot { 1.0 } else { dot };
    let clamped = if hi < lower_bound { 0.0 } else { hi };
    let m = scale_vec.x.max(scale_vec.y.max(scale_vec.z));
    fade * clamped * m
}

/// シーン物体の間引き: 無効フラグなら即 true。各物体について種類 1..=5 は
/// パス A (0x5c/0x58)、0x11 はパス B (0x1ca/0x1c8) を選び、それ以外は飛ばす。
pub fn cull_scene_objects(
    owner_disabled: bool,
    objects: &[(bool, i32, bool)],
    renderer_busy: bool,
    log: &mut EventLog,
) -> bool {
    if owner_disabled {
        return true;
    }
    for (has_geom, kind, unk) in objects {
        if !has_geom {
            continue;
        }
        log.push("notify_object");
        if *kind >= 1 && *kind <= 5 {
            if !renderer_busy {
                log.push(if *unk { "set_pass_a_5c" } else { "set_pass_a_58" });
                log.push("prop34.reset");
                log.push("prop30.reset");
            }
        } else if *kind == 0x11 {
            if !renderer_busy {
                log.push(if *unk { "set_pass_b_1ca" } else { "set_pass_b_1c8" });
                log.push("prop34.reset");
                log.push("prop30.reset");
            }
        } else {
            continue;
        }
        log.push("object.cull");
    }
    true
}

/// フェード計算: カメラ位置 + オフセットと境界中心の距離から
/// (距離 - 境界半径) / フェード範囲 を求めて保持する。
pub fn compute_fade(
    camera_pos: Vec3,
    offset: Vec3,
    bound_center: Vec3,
    bound_radius: f32,
    fade_range: f32,
) -> f32 {
    let pos = offset + camera_pos;
    let diff = pos - bound_center;
    (diff.length() - bound_radius) / fade_range
}

/// スロット別の逆数スケール書込: スロット < 3 のときだけ、許可された
/// スロットへ (定数 / 引数) の2成分と 0, 0 を4要素分に書く。
/// 定数はトレース上の共有定数を引数で受ける。
pub fn write_slot_reciprocals(
    output: &mut [f32],
    slot: i32,
    arg1: u32,
    arg2: u32,
    allowed: &[bool; 3],
    numerator: f64,
) {
    if slot < 3 {
        let zero = 0.0f32;
        let (v0, v1) = if slot == 0 || allowed[slot as usize] {
            (
                (numerator / arg1 as f64) as f32,
                (numerator / arg2 as f64) as f32,
            )
        } else {
            (zero, zero)
        };
        let base = (slot as usize) << 2;
        output[base] = v0;
        output[base + 1] = v1;
        output[base + 2] = zero;
        output[base + 3] = zero;
    }
}

/// 出力光源の重み収集 (G346:392 の中核): 40件上限、無効でない光源について
/// 重み = 1 - (距離 - 半径) / 減衰x を 0..1 に収めて集める。
pub fn collect_light_weights(
    position: Vec3,
    radius: f32,
    lights: &[(bool, bool, f32, Vec3, f32)],
) -> (Vec<f32>, f32, usize) {
    let mut weights = Vec::new();
    let mut total = 0.0f32;
    let mut count = 0usize;
    for (disabled, flag_blocked, active, light_pos, attenuation_x) in lights {
        if count >= 40 {
            break;
        }
        if !disabled {
            if !flag_blocked && *active > 0.0 {
                let delta = *light_pos - position;
                let weight = 1.0 - (delta.length() - radius) / attenuation_x;
                let clipped = weight.clamp(0.0, 1.0);
                weights.push(clipped);
                count += 1;
                total += clipped;
            }
        }
    }
    (weights, total, count)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fade_calc() {
        let f = compute_fade(Vec3::new(0.0, 0.0, 0.0), Vec3::new(3.0, 4.0, 0.0), Vec3::default(), 1.0, 2.0);
        assert_eq!(f, 2.0);
    }
    #[test]
    fn slot_reciprocals() {
        let mut out = [9.0f32; 12];
        write_slot_reciprocals(&mut out, 1, 2, 4, &[false, true, false], 8.0);
        assert_eq!(&out[4..8], &[4.0, 2.0, 0.0, 0.0]);
        write_slot_reciprocals(&mut out, 5, 2, 4, &[true; 3], 8.0);
        assert_eq!(out[0], 9.0);
    }
    #[test]
    fn retime() {
        let (mut cur, mut timer) = (0.0f32, 0.5f32);
        retime_effect(&mut cur, &mut timer, 1.0, false, 2.0, 0.0);
        assert_eq!(timer, 1.5);
        assert_eq!(cur, 1.0);
        retime_effect(&mut cur, &mut timer, 1.0, true, 2.0, 0.0);
        assert_eq!(timer, 1.5);
    }
    #[test]
    fn frustum_and_shadow() {
        let planes = [(true, crate::b065_common::Plane { normal: Vec3::new(1.0, 0.0, 0.0), constant: 0.0 })];
        let mut dis = Vec::new();
        assert!(test_sphere_frustum(&planes, Vec3::new(2.0, 0.0, 0.0), 1.0, &mut dis));
        assert_eq!(dis, vec![0]);
        assert!(!test_sphere_frustum(&planes, Vec3::new(-2.0, 0.0, 0.0), 1.0, &mut Vec::new()));
        let v = shadow_light_contribution(false, false, false, false, Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, -5.0), 10.0, Vec3::new(1.0, 2.0, 0.5), 0.0);
        assert_eq!(v, 2.0);
        assert_eq!(shadow_light_contribution(true, false, false, false, Vec3::default(), Vec3::default(), Vec3::default(), 1.0, Vec3::new(1.0, 1.0, 1.0), 0.0), 0.0);
    }
    #[test]
    fn end_of_frame_plan() {
        let mut log = Vec::new();
        let plan = plan_end_of_frame_effects(-1, 0, &[], &mut log);
        assert_eq!(plan, vec![(34, "source", "dest")]);
        let mut log2 = Vec::new();
        let plan2 = plan_end_of_frame_effects(1, 1, &[true, true], &mut log2);
        assert_eq!(plan2.len(), 2);
        assert_eq!(plan2[1].2, "dest");
    }
    #[test]
    fn weights_and_cull() {
        let lights = [(false, false, 1.0, Vec3::new(1.0, 0.0, 0.0), 2.0), (true, false, 1.0, Vec3::default(), 2.0)];
        let (w, total, count) = collect_light_weights(Vec3::default(), 0.0, &lights);
        assert_eq!(count, 1);
        assert_eq!(w, vec![0.5]);
        assert_eq!(total, 0.5);
        let mut log = Vec::new();
        assert!(cull_scene_objects(false, &[(true, 3, true), (true, 9, false), (false, 1, false)], false, &mut log));
        assert!(log.contains(&"set_pass_a_5c"));
        assert!(log.contains(&"object.cull"));
    }
    #[test]
    fn accumulate_modes() {
        let mut buf = [0.0f32; 128];
        let mut ctx = 7;
        accumulate_component_values(&mut buf, 0, 1, &[2.0, 3.0], 3.0, &mut ctx);
        assert_eq!(ctx, 7);
        assert_eq!(buf[45], 6.0);
        assert_eq!(buf[83], 9.0);
    }
}
