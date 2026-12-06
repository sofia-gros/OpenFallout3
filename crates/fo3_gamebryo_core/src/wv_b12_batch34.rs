//! バッチ34: VA 0077b3a0（照準とカメラ入力）。

pub type V3 = [f32; 3];

/// VA 0077b3a0 の静的状態。
#[derive(Default)]
pub struct AimUpdateState {
    pub stored_target: Option<usize>,
    pub stored_offset: f32,
    pub center: V3,
    pub last_z: f32,
    pub distance: f32,
    pub offset_heading: f32,
    pub offset_pitch: f32,
    pub aiming_pitch: f32,
    pub global_timer: f32,
}

/// VA 0077b3a0 の設定値。
pub struct AimSettings {
    pub height_factor: f32,
    pub head_distance_limit: f32,
    pub time_limit: f32,
    pub time_threshold: f32,
    pub screen_margin: f32,
    pub duration_mode1: f32,
    pub duration_same: f32,
    pub duration_new: f32,
    pub duration_other: f32,
    pub pi: f32,
    pub two_pi: f32,
    pub deadzone: i32,
    pub axis_divisor: f32,
    pub curve_minimum: f32,
    pub speed_x: f32,
    pub speed_y: f32,
    pub wheel_divisor: f32,
    pub wheel_scale: f32,
    pub zoom_in_rate: f32,
    pub zoom_out_rate: f32,
    pub min_first_person: f32,
    pub min_third_person: f32,
    pub max_distance: f32,
    pub look_rate_a: f32,
    pub look_rate_b: f32,
    pub look_const: f32,
    pub clamp_low_in: f32,
    pub clamp_low_out: f32,
    pub clamp_high_in: f32,
    pub clamp_high_out: f32,
    pub timer_const: f32,
    pub timer_divisor: f32,
}

/// 対象の部位情報。
#[derive(Clone, Copy)]
pub struct PartInfo {
    pub node: Option<usize>,
    pub pos: V3,
}

/// VA 0077b3a0: 照準とカメラ入力。モードで分岐し、対象への角度を補間するか、
/// 入力から視点を回す。
#[allow(clippy::too_many_arguments)]
pub fn update_aim(
    state: &mut AimUpdateState,
    delta: f32,
    force: bool,
    flags: Option<&mut u16>,
    settings: &AimSettings,
    clock_value: f32,
    mut mgr_mode: impl FnMut() -> i32,
    mut mgr_target: impl FnMut() -> Option<(usize, i32)>,
    mut mgr_consume: impl FnMut(),
    mut input_flags: impl FnMut() -> u16,
    mut global_target: impl FnMut() -> Option<usize>,
    mut global_part: impl FnMut() -> i32,
    mut update_fov: impl FnMut(f32),
    mut target_node: impl FnMut(usize) -> Option<usize>,
    mut target_is_actor: impl FnMut(usize) -> bool,
    mut target_position: impl FnMut(usize) -> V3,
    mut node_position: impl FnMut(usize) -> V3,
    mut node_owner_position: impl FnMut(usize) -> V3,
    mut body_parts: impl FnMut(usize) -> Option<usize>,
    mut part_by_index: impl FnMut(usize, i32) -> Option<PartInfo>,
    mut parts_present: impl FnMut(usize) -> [bool; 15],
    mut find_part_node: impl FnMut(usize, usize) -> Option<usize>,
    mut has_aim_offset: impl FnMut() -> bool,
    mut height_of: impl FnMut(V3) -> f64,
    mut aim_angles: impl FnMut(V3) -> V3,
    mut aim_angles_from: impl FnMut(V3) -> V3,
    mut camera_position: impl FnMut() -> V3,
    mut project_point: impl FnMut(V3) -> (f32, f32),
    mut fallback_target_node: impl FnMut(usize) -> Option<usize>,
    mut combat_check: impl FnMut() -> bool,
    mut combat_state: impl FnMut() -> (i32, i32),
    mut yaw: impl FnMut() -> f32,
    mut pitch: impl FnMut() -> f32,
    mut set_yaw: impl FnMut(f32),
    mut set_pitch: impl FnMut(f32),
    mut apply_yaw: impl FnMut(f32),
    mut apply_pitch: impl FnMut(f32),
    mut tween_ready: impl FnMut(i32) -> bool,
    mut tween_start: impl FnMut(i32, f32, f32, f32),
    mut tween_tick: impl FnMut(i32, f32),
    mut tween_value: impl FnMut(i32) -> f32,
    mut tween_duration: impl FnMut(i32) -> f32,
    mut notify_state: impl FnMut(bool),
    mut global_flag: impl FnMut() -> bool,
    mut player_node_pos: impl FnMut() -> V3,
    mut camera_locked: impl FnMut() -> bool,
    mut gamepad_active: impl FnMut() -> bool,
    mut pad_mode: bool,
    mut talking: bool,
    mut zoom_mode: bool,
    mut input_axis: impl FnMut(i32, i32) -> i32,
    mut input_mouse: impl FnMut(i32) -> i32,
    mut invert_y: bool,
    mut menu_open: impl FnMut(i32) -> bool,
    mut check_zoom_block: impl FnMut() -> bool,
    mut enter_first_person: impl FnMut(bool),
    mut first_person: impl FnMut() -> bool,
    mut mode64d: bool,
    mut mode64f: bool,
    mut camera_zoom: impl FnMut() -> f32,
    mut base_speed: f32,
    mut aim_constraint: impl FnMut() -> bool,
    mut input_mode_mouse: impl FnMut() -> bool,
    mut check_turn_block: impl FnMut() -> bool,
    mut turn_mode: impl FnMut() -> i32,
    mut movement_mode: impl FnMut() -> i32,
    mut sensitivity: f32,
    mut curve_count_x: impl FnMut() -> i32,
    mut curve_count_y: impl FnMut() -> i32,
    mut timer_curve: impl FnMut(f32) -> f32,
) -> bool {
    let mut handled = false;
    let mut flags = flags;
    match mgr_mode() {
        4 => {
            let mut target: Option<usize> = None;
            let mut part: i32 = -1;
            if let Some((t, p)) = mgr_target() {
                target = Some(t);
                part = p;
            }
            if let Some(t) = target {
                let node = target_node(t);
                let mut position: V3 = [0.0; 3];
                let mut found = false;
                if part != -1 && target_is_actor(t) {
                    if let Some(body) = body_parts(t) {
                        if let Some(selected) = part_by_index(body, part) {
                            if let (Some(n), Some(pn)) = (node, selected.node) {
                                let _ = n;
                                position = node_position(pn);
                                found = true;
                            }
                        }
                    }
                }
                if !found {
                    position = match node {
                        Some(n) => node_owner_position(n),
                        None => target_position(t),
                    };
                }
                if has_aim_offset() {
                    let height = height_of(position);
                    position[2] += height as f32 * settings.height_factor;
                }
                let angles = aim_angles(position);
                set_yaw(angles[2]);
                set_pitch(angles[0]);
            }
            mgr_consume();
            if let Some(f) = flags.as_deref_mut() {
                *f = input_flags() & 0xcc00;
            }
            handled = true;
        }
        1 | 2 | 3 => {
            let target = global_target();
            let part = global_part();
            update_fov(delta);
            if let Some(t) = target {
                let node = target_node(t);
                let mut position: V3;
                let mut changed = false;
                let mut old_offset = 0.0f32;
                let mut same_target = true;
                if state.stored_target != Some(t) {
                    state.stored_target = Some(t);
                    changed = true;
                    same_target = false;
                    if target_is_actor(t) {
                        old_offset = 0.0;
                        state.stored_offset = 0.0;
                    } else {
                        state.stored_offset = 0.0;
                    }
                }
                if let Some(n) = node {
                    position = node_position(n);
                    if target_is_actor(t) {
                        if changed {
                            if let Some(body) = body_parts(t) {
                                let present = parts_present(body);
                                let mut count = 0i32;
                                let mut sum: V3 = [0.0; 3];
                                let mut head: Option<usize> = None;
                                if present[1] {
                                    if let Some(hp) = part_by_index(body, 1) {
                                        head = hp.node;
                                    }
                                }
                                let mut use_head = false;
                                if let Some(hn) = head {
                                    let hp = node_position(hn);
                                    let pp = player_node_pos();
                                    let d = [hp[0] - pp[0], hp[1] - pp[1], hp[2] - pp[2]];
                                    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                                    if len < settings.head_distance_limit {
                                        use_head = true;
                                        count += 1;
                                        sum = [sum[0] + hp[0], sum[1] + hp[1], sum[2] + hp[2]];
                                    }
                                }
                                if !use_head {
                                    for i in 0..15 {
                                        if present[i] {
                                            if let Some(pi) = part_by_index(body, i as i32) {
                                                if let Some(pn) = pi.node {
                                                    count += 1;
                                                    let pp = node_position(pn);
                                                    sum = [sum[0] + pp[0], sum[1] + pp[1], sum[2] + pp[2]];
                                                }
                                            }
                                        }
                                    }
                                }
                                if count != 0 {
                                    let c = count as f32;
                                    state.center = [sum[0] / c, sum[1] / c, sum[2] / c];
                                }
                            }
                        }
                        position = state.center;
                        let mut adjusted = false;
                        if mgr_mode() == 2 && combat_check() && tween_ready(0) && tween_ready(1) {
                            let (_st, native_time) = combat_state();
                            if native_time >= 0 && (native_time as f32) <= settings.time_limit {
                                let fraction = native_time as f32 / settings.time_limit;
                                adjusted = true;
                                let mut low = 0.0f32;
                                let mut high = 0.0f32;
                                if let Some(body) = body_parts(t) {
                                    let present = parts_present(body);
                                    for i in 0..15 {
                                        if present[i] {
                                            if let Some(pi) = part_by_index(body, i as i32) {
                                                if let Some(pn) = pi.node {
                                                    let pp = node_position(pn);
                                                    let _ = project_point(pp);
                                                    let h = pp[2];
                                                    if low == 0.0 || h > low {
                                                        low = h;
                                                    }
                                                    if high == 0.0 || h < high {
                                                        high = h;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                let angles2 = aim_angles_from(position);
                                if fraction < settings.time_threshold {
                                    state.stored_offset = low - position[2];
                                } else if 1.0 - settings.time_threshold < fraction {
                                    state.stored_offset = high - position[2];
                                } else if (angles2[0] < pitch() && fraction < settings.time_threshold * 2.0)
                                    || (angles2[0] > pitch() && fraction > 1.0 - settings.time_threshold * 2.0)
                                {
                                    state.stored_offset = old_offset;
                                } else {
                                    adjusted = false;
                                }
                            }
                        }
                        if !adjusted
                            && mgr_mode() != 3
                            && mgr_mode() != 1
                            && global_flag()
                            && tween_ready(0)
                            && tween_ready(1)
                        {
                            if let Some(body) = body_parts(t) {
                                let selected = part_by_index(body, part);
                                let mut part_node: Option<usize> = None;
                                let mut fallback: Option<usize> = None;
                                if target_is_actor(t) {
                                    fallback = fallback_target_node(t);
                                }
                                match selected {
                                    Some(s) => part_node = s.node,
                                    None => part_node = fallback,
                                }
                                if let Some(pn) = part_node {
                                    let point = node_position(pn);
                                    let screen = project_point(point);
                                    let margin = settings.screen_margin;
                                    if screen.1 < margin * 2.0 || screen.1 > 1.0 - margin * 2.0 {
                                        state.stored_offset = point[2] - position[2];
                                    }
                                }
                            }
                        }
                        position[2] += state.stored_offset;
                    }
                } else {
                    position = target_position(t);
                }
                if state.last_z != position[2] && tween_ready(0) && tween_ready(1) {
                    state.last_z = position[2];
                    changed = true;
                }
                let angles = aim_angles_from(position);
                let mut yaw_delta = angles[2] - yaw();
                let mut pitch_delta = angles[0] - pitch();
                while yaw_delta > settings.pi {
                    yaw_delta -= settings.two_pi;
                }
                while yaw_delta < -settings.pi {
                    yaw_delta += settings.two_pi;
                }
                while pitch_delta > settings.pi {
                    pitch_delta -= settings.two_pi;
                }
                while pitch_delta < -settings.pi {
                    pitch_delta += settings.two_pi;
                }
                let target_yaw = yaw() + yaw_delta;
                let target_pitch = pitch() + pitch_delta;
                if changed {
                    let duration = match mgr_mode() {
                        1 => settings.duration_mode1,
                        2 => {
                            if same_target {
                                settings.duration_same
                            } else {
                                settings.duration_new
                            }
                        }
                        _ => settings.duration_other,
                    };
                    tween_start(0, yaw(), target_yaw, duration);
                    tween_start(1, pitch(), target_pitch, duration);
                }
                tween_tick(0, clock_value);
                tween_tick(1, clock_value);
                let pitch_value = tween_value(1);
                set_yaw(tween_value(0));
                set_pitch(pitch_value);
                if tween_duration(0) <= 0.0 && tween_ready(1) && global_flag() {
                    notify_state(true);
                } else {
                    notify_state(false);
                }
            }
        }
        0 => {
            if !camera_locked() {
                state.stored_target = None;
                state.stored_offset = 0.0;
                let mut horizontal: i32 = 0;
                let mut vertical: i32 = 0;
                let mut wheel: i32 = 0;
                if gamepad_active() {
                    if pad_mode {
                        let mut axis = input_axis(0, 10);
                        if axis.unsigned_abs() < settings.deadzone as u32 {
                            axis = 0;
                        }
                        wheel = (axis as f32 * settings.wheel_scale * delta) as i32;
                        horizontal = input_axis(0, 9);
                        if horizontal.unsigned_abs() < settings.deadzone as u32 {
                            horizontal = 0;
                        }
                        horizontal /= 5;
                        if horizontal != 0 || wheel != 0 {
                            if axis.unsigned_abs() > horizontal.unsigned_abs() {
                                horizontal = 0;
                            } else {
                                wheel = 0;
                            }
                        }
                    } else {
                        horizontal = input_axis(0, 9);
                        vertical = input_axis(0, 10);
                        if horizontal.unsigned_abs() < settings.deadzone as u32 {
                            horizontal = 0;
                        }
                        if vertical.unsigned_abs() < settings.deadzone as u32 {
                            vertical = 0;
                        }
                    }
                    if horizontal != 0 || vertical != 0 {
                        let mut negative_x = false;
                        if horizontal < 0 {
                            horizontal = -horizontal;
                            negative_x = true;
                        }
                        let mut positive_y = true;
                        if vertical < 0 {
                            vertical = -vertical;
                            positive_y = false;
                        }
                        let nx = horizontal as f32 / settings.axis_divisor;
                        let ny = vertical as f32 / settings.axis_divisor;
                        let mut magnitude = (nx * nx + ny * ny).sqrt();
                        if magnitude > 1.0 {
                            magnitude = 1.0;
                        }
                        let fraction_x = nx / magnitude;
                        let fraction_y = ny / magnitude;
                        let mut power_x = 1.0f32;
                        let mut power_y = 1.0f32;
                        let count_x = curve_count_x();
                        let mut i = 0;
                        while i < count_x {
                            power_x *= magnitude;
                            i += 1;
                        }
                        let count_y = curve_count_y();
                        let mut j = 0;
                        while j < count_y {
                            power_y *= magnitude;
                            j += 1;
                        }
                        if power_x < settings.curve_minimum {
                            power_x = settings.curve_minimum;
                        }
                        if power_y < settings.curve_minimum {
                            power_y = settings.curve_minimum;
                        }
                        horizontal = (power_x * fraction_x * settings.speed_x * delta) as i32;
                        vertical = (power_y * fraction_y * settings.speed_y * delta) as i32;
                        if negative_x {
                            horizontal = -horizontal;
                        }
                        if positive_y {
                            vertical = -vertical;
                        }
                    }
                } else {
                    horizontal = input_mouse(1);
                    vertical = input_mouse(2);
                    wheel = input_mouse(3);
                }
                if invert_y {
                    vertical = -vertical;
                }
                if menu_open(2) {
                    horizontal = 0;
                    vertical = 0;
                    wheel = 0;
                }
                let wheel_f = wheel as f32;
                if wheel_f != 0.0 && !check_zoom_block() {
                    if !talking {
                        handled = true;
                    }
                    if talking || zoom_mode {
                        if wheel > 0 {
                            state.distance -=
                                wheel_f / settings.wheel_divisor * state.distance * settings.zoom_in_rate;
                        } else {
                            state.distance -=
                                wheel_f / settings.wheel_divisor * state.distance * settings.zoom_out_rate;
                        }
                        if first_person() {
                            if state.distance < settings.min_first_person {
                                state.distance = settings.min_first_person;
                            }
                        } else if state.distance < settings.min_third_person {
                            if !camera_locked() && !talking && !mode64d && !menu_open(16) {
                                enter_first_person(true);
                            }
                            state.distance = settings.min_third_person;
                        }
                        if state.distance > settings.max_distance {
                            state.distance = settings.max_distance;
                        }
                    }
                    if !camera_locked() && !mode64f && !zoom_mode && wheel < 0 && !menu_open(16) {
                        enter_first_person(false);
                    }
                }
                let mut scale = 1.0f32;
                let zoom = camera_zoom();
                if zoom < base_speed {
                    scale = zoom / base_speed;
                }
                if (talking || pad_mode) && !aim_constraint() {
                    state.offset_heading +=
                        horizontal as f32 * settings.look_const * settings.look_rate_a * delta;
                    if !input_mode_mouse() {
                        state.offset_pitch +=
                            vertical as f32 * settings.look_const * settings.look_rate_b * delta;
                    }
                } else {
                    if horizontal != 0 || force {
                        let rotation = horizontal as f32 * sensitivity;
                        if let Some(f) = flags.as_deref_mut() {
                            if horizontal != 0 && rotation < 0.0 {
                                *f |= 16;
                            } else if horizontal != 0 {
                                *f |= 32;
                            }
                        }
                        if !check_turn_block() && turn_mode() != 10 && !camera_locked() {
                            match movement_mode() {
                                4 => {
                                    state.aiming_pitch += rotation;
                                    if state.aiming_pitch < settings.clamp_low_in {
                                        state.aiming_pitch = settings.clamp_low_out;
                                    } else if state.aiming_pitch > settings.clamp_high_in {
                                        state.aiming_pitch = settings.clamp_high_out;
                                    }
                                    if force {
                                        state.global_timer = settings.timer_const;
                                    }
                                }
                                0 => {
                                    state.global_timer =
                                        timer_curve(rotation) / (sensitivity * settings.timer_divisor);
                                    if state.global_timer > 1.5 {
                                        state.global_timer = 1.5;
                                    }
                                    apply_yaw(rotation * scale);
                                }
                                _ => {}
                            }
                        }
                    }
                    if vertical != 0 {
                        apply_pitch(vertical as f32 * sensitivity * scale);
                    }
                }
                if horizontal != 0 || vertical != 0 || wheel != 0 {
                    handled = true;
                }
            }
        }
        _ => {}
    }
    handled
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aim_state_defaults() {
        let s = AimUpdateState::default();
        assert_eq!(s.stored_offset, 0.0);
    }
}
