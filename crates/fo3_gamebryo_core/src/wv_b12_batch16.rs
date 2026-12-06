//! バッチ16: VA 00773570（照準方向の計算）。

pub type V3 = [f32; 3];

fn vsub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn vadd(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn vlen(a: V3) -> f32 { (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt() }

/// VA 00773570 の射手の見え方。
#[derive(Clone, Copy)]
pub struct ShooterView {
    pub token: usize,
    pub ty: i32,
    pub process: usize,
    pub spread_x: f32,
    pub spread_y: f32,
}

/// VA 00773570 の設定値。
pub struct AimSettings {
    pub rand_a: f32,
    pub rand_b: f32,
    pub vats_angle: f32,
    pub flag_angle_a: f32,
    pub flag_angle_b: f32,
    pub normal_angle: f32,
    pub miss_angle: f32,
    pub spread_factor: f32,
    pub gravity: f32,
    pub up_column: V3,
    pub player: usize,
}

/// VA 00773570: 照準のヨー/ピッチ増分を計算して加える。
/// 対象の決定（VATS/戦闘対象/指定点）、方向の正規化、投射物の探索、
/// 角度制限と拡散の加算までを原典の順序で行う。
#[allow(clippy::too_many_arguments)]
pub fn compute_aim(
    yaw: &mut f32,
    pitch: &mut f32,
    shooter: Option<ShooterView>,
    camera: Option<(V3, [f32; 9])>, // (位置, 回転)
    from: Option<V3>,
    cur_yaw: f32,
    cur_pitch: f32,
    settings: &AimSettings,
    mgr_mode: i32,
    vats: Option<usize>,
    self_center: V3,
    self_rot: [f32; 9],
    point_value: V3,
    flag_field: bool,
    mut vats_object: impl FnMut(usize) -> Option<usize>,
    mut object_3d: impl FnMut(usize) -> usize,
    mut in_vats: impl FnMut() -> bool,
    mut object_check: impl FnMut(usize) -> bool,
    mut object_list: impl FnMut(usize) -> Option<usize>,
    mut list_entry: impl FnMut(usize, i32) -> Option<String>,
    mut vats_part: impl FnMut(usize) -> i32,
    mut find_node: impl FnMut(usize, &str) -> Option<usize>,
    mut vats_melee: impl FnMut(usize) -> bool,
    mut node_touch: impl FnMut(usize),
    mut compute_local: impl FnMut(usize) -> V3,
    mut shooter_track: impl FnMut(usize) -> Option<usize>,
    mut track_set: impl FnMut(usize, usize, usize, V3),
    mut world_transform: impl FnMut(usize, V3) -> V3,
    mut aim_ref: impl FnMut(usize) -> V3,
    mut bound_radius: impl FnMut(usize) -> f32,
    mut rand_range: impl FnMut(f32, f32) -> f32,
    mut fallback_object: impl FnMut() -> Option<usize>,
    mut bound_center: impl FnMut(usize) -> V3,
    mut point_valid: impl FnMut(V3) -> bool,
    mut combat_target: impl FnMut() -> Option<usize>,
    mut normalize_vec: impl FnMut(V3) -> V3,
    mut rot_inverse_apply: impl FnMut([f32; 9], V3) -> V3,
    mut global_apply: impl FnMut(V3) -> V3,
    mut heading_of: impl FnMut(V3) -> f32,
    mut process_flight_time: impl FnMut(usize) -> f32,
    mut shooter_max_time: impl FnMut(usize) -> f32,
    mut simulate_end: impl FnMut(V3, V3, f32) -> V3,
    mut hit_test: impl FnMut(usize, f32, V3, V3) -> Option<Option<usize>>,
    mut elevation_calc: impl FnMut(usize, V3) -> f32,
    mut shooter_set_found: impl FnMut(usize, f32),
    mut normalize_angle: impl FnMut(f32) -> f32,
    mut clamp_angle: impl FnMut(f32, f32) -> f32,
    mut shooter_base_yaw: impl FnMut(usize) -> f32,
    mut shooter_base_pitch: impl FnMut(usize) -> f32,
    mut get_process: impl FnMut() -> Option<usize>,
    mut process_extra: impl FnMut(usize) -> i32,
) {
    let zero: V3 = [0.0; 3];
    let mut delta: V3 = zero;
    let mut target: Option<usize> = None;
    let mut has_target = false;
    let origin: V3 = match from {
        Some(f) => f,
        None => match camera {
            Some((trans, _)) => trans,
            None => zero,
        },
    };
    if mgr_mode == 4 {
        if let Some(v) = vats {
            if let Some(obj) = vats_object(v) {
                has_target = true;
                target = Some(object_3d(obj));
                let _ = obj;
            }
        }
    }
    let mut miss_x = 0.0f32;
    let mut miss_y = 0.0f32;
    if camera.is_some() && in_vats() {
        if has_target {
            let v = vats.unwrap();
            let obj = vats_object(v).unwrap();
            if object_check(obj) && (shooter.is_none() || shooter.unwrap().ty != 0x3e) {
                if let Some(list) = object_list(obj) {
                    let part = vats_part(v);
                    let entry = list_entry(list, part);
                    if entry.is_some() || part == -1 {
                        let name = if part == -1 { "Weapon".to_string() } else { entry.unwrap() };
                        if let Some(node) = find_node(object_3d(obj), &name) {
                            target = Some(node);
                        }
                    }
                }
            }
            if target.is_none() || target == Some(0) {
                return;
            }
            let t = target.unwrap();
            let pos: V3;
            if vats_melee(v) {
                node_touch(t);
                let mut local = zero;
                if shooter.is_none() || shooter.unwrap().ty != 0x3e {
                    local = compute_local(t);
                }
                if let Some(sh) = shooter {
                    if let Some(track) = shooter_track(sh.token) {
                        track_set(track, obj, t, local);
                    }
                }
                pos = world_transform(t, local);
            } else {
                pos = aim_ref(t);
            }
            delta = vsub(pos, origin);
            if !vats_melee(v) {
                let mut radius = bound_radius(t);
                if radius == 0.0 {
                    radius = 16.0;
                }
                radius *= rand_range(settings.rand_a, settings.rand_b);
                let length = vlen(delta);
                let dist = (radius * radius + length * length).sqrt();
                let angle = rand_range(0.0, 6.2831855);
                miss_x = angle.cos() * (radius / dist);
                miss_y = angle.sin() * (radius / dist);
            }
        } else if let Some(obj) = fallback_object() {
            delta = vsub(bound_center(object_3d(obj)), origin);
        } else if point_valid(zero) {
            delta = vsub(point_value, origin);
        }
    } else if let Some(combat) = combat_target() {
        delta = vsub(bound_center(object_3d(combat)), self_center);
    } else if point_valid(zero) {
        delta = vsub(point_value, self_center);
    }

    let use_current = shooter.is_some()
        || (cur_pitch != f32::MIN_POSITIVE && cur_yaw != f32::MIN_POSITIVE);
    if delta == zero {
        return;
    }
    let heading: f32;
    let elevation: f32;
    {
        let mut dir = normalize_vec(delta);
        if !use_current {
            let rot = match camera {
                Some((_, r)) => r,
                None => self_rot,
            };
            dir = rot_inverse_apply(rot, dir);
            if !has_target {
                dir = global_apply(dir);
            }
        }
        if dir[1] == 0.0 {
            heading = 0.0;
            elevation = 0.0;
        } else if has_target
            && shooter.is_some()
            && process_flight_time(shooter.unwrap().process) > 0.0
        {
            let sh = shooter.unwrap();
            if sh.ty == 0x3e {
                let min_time = (vlen(delta) * settings.gravity).sqrt();
                let max_time = shooter_max_time(sh.token) * 1.25;
                let mut found = 0.0f32;
                let mut pass = 1;
                while found == 0.0 && pass < 2 {
                    let mut time = min_time;
                    while found == 0.0 && time <= max_time {
                        delta[2] += 10.0;
                        let aim = vadd(delta, origin);
                        let end = simulate_end(origin, aim, time);
                        match hit_test(sh.process, time, origin, end) {
                            None => {
                                found = time / shooter_max_time(sh.token);
                            }
                            Some(hit) => {
                                if hit == vats_object(vats.unwrap()) {
                                    found = time / shooter_max_time(sh.token);
                                }
                            }
                        }
                        time += (max_time - min_time) * 0.1;
                    }
                    pass += 1;
                }
                if found != 0.0 {
                    shooter_set_found(sh.token, found);
                }
            }
            if use_current {
                heading = heading_of(dir);
                elevation = -elevation_calc(sh.token, delta);
            } else {
                heading = (dir[0] / dir[1]).atan();
                elevation = -elevation_calc(sh.token, delta) - *pitch;
            }
        } else {
            if use_current {
                heading = heading_of(dir);
            } else {
                heading = (dir[0] / dir[1]).atan();
            }
            elevation = -dir[2].asin();
        }
    }
    let mut d_yaw: f32;
    let mut d_pitch: f32;
    if use_current {
        let heading = normalize_angle(heading);
        let elevation = clamp_angle(elevation, 1.5533430576324463);
        let (base_yaw, base_pitch) = match shooter {
            Some(sh) => (shooter_base_yaw(sh.token), shooter_base_pitch(sh.token)),
            None => (cur_yaw, cur_pitch),
        };
        let base_yaw = normalize_angle(base_yaw);
        let base_pitch = clamp_angle(base_pitch, 1.5533430576324463);
        d_yaw = heading - base_yaw;
        d_pitch = elevation - base_pitch;
    } else {
        d_yaw = heading;
        d_pitch = elevation;
    }
    d_yaw = normalize_angle(d_yaw);
    if !in_vats() {
        if d_yaw < 0.0 {
            d_yaw = 0.0;
        }
        d_pitch = 0.0;
    }
    let mut max_angle = if in_vats() {
        if has_target {
            settings.vats_angle
        } else if flag_field {
            settings.flag_angle_a
        } else {
            settings.flag_angle_b
        }
    } else {
        settings.normal_angle
    };
    max_angle *= 0.01745329238474369;
    d_yaw = clamp_angle(d_yaw, max_angle);
    d_pitch = clamp_angle(d_pitch, max_angle);
    let process = get_process();
    if use_current {
        if !has_target {
            let up = settings.up_column;
            d_yaw += heading_of(up);
            d_pitch -= up[2].asin();
            d_yaw += shooter.map(|s| s.spread_x).unwrap_or(0.0);
            d_pitch += shooter.map(|s| s.spread_y).unwrap_or(0.0);
        } else if let Some(p) = process {
            if process_extra(p) > 1 {
                d_yaw += settings.spread_factor * shooter.map(|s| s.spread_x).unwrap_or(0.0);
                d_pitch += settings.spread_factor * shooter.map(|s| s.spread_y).unwrap_or(0.0);
            }
        }
    }
    if has_target && !vats_melee(vats.unwrap()) {
        let max_miss = settings.miss_angle * 0.01745329238474369;
        miss_x = clamp_angle(miss_x, max_miss);
        miss_y = clamp_angle(miss_y, max_miss);
        d_yaw += miss_x;
        d_pitch += miss_y;
    }
    *yaw += d_yaw;
    *pitch += d_pitch;
    *yaw = normalize_angle(*yaw);
    *pitch = clamp_angle(*pitch, 1.5533430576324463);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> AimSettings {
        AimSettings {
            rand_a: 1.0, rand_b: 1.0, vats_angle: 10.0, flag_angle_a: 5.0,
            flag_angle_b: 5.0, normal_angle: 10.0, miss_angle: 5.0,
            spread_factor: 1.0, gravity: 1.0, up_column: [0.0, 1.0, 0.0],
            player: 99,
        }
    }

    #[test]
    fn zero_delta_returns() {
        let (mut yaw, mut pitch) = (0.5f32, 0.2f32);
        compute_aim(&mut yaw, &mut pitch, None, None, None, 0.0, 0.0, &settings(),
            0, None, [0.0; 3], [0.0; 9], [0.0; 3], false,
            |_| None, |_| 0, || false, |_| false, |_| None, |_, _| None, |_| 0,
            |_, _| None, |_| false, |_| {}, |_| [0.0; 3], |_| None, |_, _, _, _| {},
            |_, l| l, |_| [0.0; 3], |_| 0.0, |a, _| a, || None, |_| [0.0; 3],
            |_| false, || None, |v| v, |_, v| v, |v| v, |v| v[0].atan2(v[1]),
            |_| 0.0, |_| 1.0, |o, _, _| o, |_, _, _, _| None, |_, _| 0.0,
            |_, _| {}, |v| v, |v, m| v.clamp(-m, m), |_| 0.0, |_| 0.0,
            || None, |_| 0);
        assert_eq!((yaw, pitch), (0.5, 0.2));
    }
}
