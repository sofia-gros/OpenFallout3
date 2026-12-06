//! バッチ33: VA 0077d670（カメラの更新）。

pub type V3 = [f32; 3];
pub type M3 = [[f32; 3]; 3];

const IDENTITY: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

fn vadd(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn vsub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn vmul(a: V3, s: f32) -> V3 { [a[0] * s, a[1] * s, a[2] * s] }
fn vlen(a: V3) -> f32 { (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt() }
fn vdot(a: V3, b: V3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }

/// VA 0077d670 の静的状態。
pub struct CameraUpdateState {
    pub heading_global: f32,
    pub pitch_global: f32,
    pub angle_adjust: f32,
    pub last_position: V3,
    pub last_direction: V3,
    pub last_grid: V3,
    pub offset_global: V3,
    pub pos_saved_a: V3,
    pub pos_saved_b: V3,
}

impl Default for CameraUpdateState {
    fn default() -> Self {
        Self {
            heading_global: 0.0,
            pitch_global: 0.0,
            angle_adjust: 0.0,
            last_position: [0.0; 3],
            last_direction: [0.0; 3],
            last_grid: [0.0; 3],
            offset_global: [0.0; 3],
            pos_saved_a: [0.0; 3],
            pos_saved_b: [0.0; 3],
        }
    }
}

/// VA 0077d670 の設定値。
pub struct CameraSettings {
    pub wrap_const: f32,
    pub blend_scale: f32,
    pub weight_divisor: f32,
    pub offset_a: V3,
    pub offset_b: V3,
    pub offset_initial: V3,
    pub fraction_divisor: f32,
    pub offset_factor: f32,
    pub height_threshold: f32,
}

/// VA 0077d670: カメラの更新。モードとフラグで 3 分岐して位置と回転を決め、
/// 揺れを合成し、音響とカリングの更新を行う。
#[allow(clippy::too_many_arguments)]
pub fn update_camera(
    state: &mut CameraUpdateState,
    force: bool,
    mgr_mode: i32,
    flag_aa: bool,
    flag_a8: bool,
    flag64: bool,
    timer_value: f32,
    ba88_flag: bool,
    look_target: V3,
    talking: bool,
    smoothed_pos: V3,
    self_pos: V3,
    self_xy: (f32, f32),
    node_pos: Option<V3>,
    node2_pos: Option<V3>,
    node_rotation: M3,
    extra_angles: V3,
    settings: &CameraSettings,
    height_value: f32,
    unit_value: f32,
    distance_value: f32,
    transition_extra: (f32, f32), // (角度補正 X, 距離)
    blend_amount: f32,
    result_angle: f32,
    mut heading_of: impl FnMut(i32) -> f32,
    mut pitch_of: impl FnMut() -> f32,
    mut camera_set_translate: impl FnMut(V3),
    mut camera_update: impl FnMut(),
    mut camera_look: impl FnMut(V3),
    mut camera_rotation: impl FnMut() -> M3,
    mut mgr_target: impl FnMut() -> Option<usize>,
    mut target_check: impl FnMut(usize) -> bool,
    mut mat_from_angle: impl FnMut(f32) -> M3,
    mut mat_x: impl FnMut(f32) -> M3,
    mut mat_z: impl FnMut(f32) -> M3,
    mut multiply: impl FnMut(M3, M3) -> M3,
    mut mat_apply: impl FnMut(M3, V3) -> V3,
    mut check_blend: impl FnMut() -> bool,
    mut transform_delta: impl FnMut(V3) -> V3,
    mut node3: Option<usize>,
    mut node3_get_local: impl FnMut(usize) -> V3,
    mut node3_combine: impl FnMut(V3, V3) -> V3,
    mut node3_set_local: impl FnMut(usize, V3),
    mut node3_update: impl FnMut(usize),
    mut text_ready: impl FnMut() -> bool,
    mut text_init: impl FnMut(i32),
    mut pre_call: impl FnMut(),
    mut camera_distance_update: impl FnMut(&mut V3, V3, bool),
    mut shake_amount: impl FnMut() -> (f32, M3),
    mut rotation_angles: impl FnMut(M3) -> (f32, f32, f32),
    mut make_rotation: impl FnMut(f32, f32, f32) -> M3,
    mut set_scaled: impl FnMut(f32),
    mut scene_set_translate: impl FnMut(V3),
    mut scene_set_rotate: impl FnMut(M3),
    mut scene_update: impl FnMut(),
    mut audio_set_position: impl FnMut(V3),
    mut audio_set_orientation: impl FnMut(),
    mut parent_cell: impl FnMut() -> Option<usize>,
    mut audio_height_check: impl FnMut(f32, usize) -> f32,
    mut audio_set_flag: impl FnMut(bool),
    mut camera_fov_values: impl FnMut() -> (f32, f32),
    mut camera_direction: impl FnMut() -> V3,
    mut normalize: impl FnMut(V3) -> V3,
    mut culling_update: impl FnMut(V3, V3, f32),
    mut base_sub: impl FnMut() -> Option<usize>,
    mut sub_flag: impl FnMut(usize) -> bool,
    mut sub_call: impl FnMut(usize, V3, i32),
    mut sub_call_b: impl FnMut(usize, V3),
    mut self_position: impl FnMut() -> V3,
    mut camera_world_pos: impl FnMut() -> V3,
    mut node_call: impl FnMut(V3),
    mut finish: impl FnMut(),
) {
    state.heading_global = heading_of(0);
    state.pitch_global = pitch_of();
    let mut position: V3 = [0.0; 3];
    let mut rotation: M3 = IDENTITY;
    if mgr_mode == 4 && flag_aa {
        position = smoothed_pos;
        camera_set_translate(position);
        camera_update();
        camera_look(look_target);
        let cam = camera_rotation();
        for r in 0..3 {
            let row = cam[r];
            rotation[r] = [row[2], row[0], row[1]];
        }
        let extra = make_rotation(extra_angles[0], extra_angles[1], extra_angles[2]);
        rotation = multiply(rotation, extra);
    } else if !flag_a8 && !talking && flag_aa == flag_a8 {
        rotation = mat_from_angle(state.heading_global);
        let temp = mat_x(state.pitch_global);
        rotation = multiply(rotation, temp);
        if !check_blend() {
            let rot = mat_x(-result_angle);
            rotation = multiply(node_rotation, rot);
        }
        if let Some(p) = node_pos {
            position = p;
        }
        if blend_amount < 1.0 {
            if let (Some(p2), Some(p1)) = (node2_pos, node_pos) {
                let mut delta = vsub(p2, p1);
                delta = vmul(delta, settings.blend_scale * blend_amount);
                position = vadd(position, delta);
                if let Some(n3) = node3 {
                    let local = node3_get_local(n3);
                    let transformed = transform_delta(delta);
                    node3_set_local(n3, node3_combine(local, transformed));
                    node3_update(n3);
                }
            }
        }
        if text_ready() && mgr_mode != 4 {
            text_init(0);
        }
    } else {
        let mut base = self_pos;
        if flag64 {
            // 角度補正を範囲へ寄せる経路。
            if state.angle_adjust < 0.0 {
                state.angle_adjust += settings.wrap_const;
            } else if state.angle_adjust > settings.wrap_const {
                state.angle_adjust -= settings.wrap_const;
            }
            rotation = mat_z(heading_of(0) + state.angle_adjust);
            let temp = mat_x(transition_extra.0);
            base[2] += unit_value * 100.0;
            let _ = temp;
            let rotation_full = multiply(rotation, temp);
            rotation = rotation_full;
        } else {
            rotation = mat_z(transition_extra.1 + state.heading_global);
            let temp = mat_x(transition_extra.0 + state.pitch_global);
            base[2] += (height_value * 1.0) * unit_value;
            if let (Some(p2), Some(p1)) = (node2_pos, node_pos) {
                base[2] += p1[2] - p2[2];
            }
            rotation = multiply(rotation, temp);
        }
        let mut weight = 1.0f32;
        if settings.weight_divisor > 0.0 {
            weight = 1.0 - distance_value / settings.weight_divisor;
            if weight < 0.0 {
                weight = 0.0;
            }
        }
        let offset = vmul([settings.offset_initial[0], 0.0, settings.offset_initial[2]], weight);
        let transition: i8 = (flag_aa as i8) - (flag_a8 as i8);
        let mut target = vadd(base, mat_apply(rotation, vadd([0.0, -distance_value, 0.0], offset)));
        pre_call();
        base = vadd(base, mat_apply(rotation, offset));
        let origin: V3 = [self_xy.0, self_xy.1, base[2]];
        camera_distance_update(&mut target, origin, force);
        base = vsub(base, mat_apply(rotation, offset));
        position = target;
        state.offset_global = mat_apply(rotation, offset);
        if weight > 0.0 {
            let heading = mat_z(state.heading_global);
            let mut offset1: V3;
            if timer_value > 0.0 {
                let mut fraction = timer_value / settings.fraction_divisor;
                if fraction > 1.0 {
                    fraction = 1.0;
                }
                offset1 = vadd(
                    vmul(settings.offset_b, fraction),
                    vmul(settings.offset_a, 1.0 - fraction),
                );
            } else if transition != 0 || (ba88_flag && !talking) {
                offset1 = settings.offset_a;
            } else {
                offset1 = settings.offset_b;
            }
            let temp = mat_x(state.pitch_global);
            offset1 = mat_apply(temp, offset1);
            offset1 = mat_apply(heading, offset1);
            base = vadd(base, vmul(offset1, 1.0 - settings.offset_factor));
        }
        camera_set_translate(position);
        camera_update();
        camera_look(base);
        let cam = camera_rotation();
        for r in 0..3 {
            let row = cam[r];
            rotation[r] = [row[2], row[0], row[1]];
        }
    }
    let apply_scene = mgr_mode != 4
        || match mgr_target() {
            Some(t) => target_check(t),
            None => false,
        };
    if apply_scene {
        let (amount, shake) = shake_amount();
        if amount > 0.0 {
            let (x, y, z) = rotation_angles(shake);
            let scaled = make_rotation(x * amount, y * amount, z * amount);
            rotation = multiply(rotation, scaled);
            set_scaled(amount);
        }
        scene_set_translate(position);
        scene_set_rotate(rotation);
        scene_update();
    }
    audio_set_position(position);
    audio_set_orientation();
    if let Some(cell) = parent_cell() {
        audio_set_flag(audio_height_check(position[2], cell) >= settings.height_threshold);
    }
    let flat = [position[0], position[1], 0.0];
    let distance_a = vlen(vsub(flat, state.last_position)).abs();
    let distance_b = vlen(vsub(flat, state.last_grid)).abs();
    let direction = normalize(camera_direction());
    let (frustum_right, ratio) = camera_fov_values();
    let fov = (frustum_right as f64).atan() as f32 / ratio;
    let scale = 1.0 - fov / 8.0;
    let dot = vdot(state.last_direction, direction);
    if distance_a > 64.0 || dot < scale || force {
        culling_update(position, direction, scale.acos());
        state.last_position = flat;
        state.last_direction = direction;
    }
    if let Some(sub) = base_sub() {
        let self_pos_value = self_position();
        if sub_flag(sub) {
            sub_call(sub, self_pos_value, 15);
        } else if distance_b > 512.0 || force {
            sub_call(sub, self_pos_value, 15);
            state.last_grid = flat;
        }
        sub_call_b(sub, self_pos_value);
    }
    if let Some(p) = node_pos {
        state.pos_saved_a = p;
    }
    state.pos_saved_b = camera_world_pos();
    let saved = state.pos_saved_b;
    node_call(saved);
    finish();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_state_defaults() {
        let s = CameraUpdateState::default();
        assert_eq!(s.last_position, [0.0; 3]);
    }
}
