//! バッチ42: VA 00767f10（移動）。

pub type V3 = [f32; 3];

fn vadd(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn vsub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn sqr_len(a: V3) -> f32 { a[0] * a[0] + a[1] * a[1] + a[2] * a[2] }

const FLT_MAX_F: f32 = 3.4028234663852886e+38;

/// VA 00767f10 のフレーム状態。
#[derive(Default)]
pub struct MoveFrameState {
    pub interval: u32,
    pub last_frame: u32,
    pub phase_flag: bool,
    pub extra_height: f32,
}

/// 移動ポーズの見え方。
#[derive(Clone, Copy)]
pub struct MovePose {
    pub elapsed: f32,
    pub angle: V3,
    pub delta: V3,
    pub dir: u32,
    pub flag: bool,
    pub speed: f32,
}

/// VA 00767f10: 移動。角度の妥当性を確認し、間引き経路・ナビメッシュ経路・
/// 通常経路のいずれかで位置を進める。
#[allow(clippy::too_many_arguments)]
pub fn move_object(
    frame: &mut MoveFrameState,
    delta_time: f32,
    delta_move: &mut V3,
    move_dir: u32,
    self_token: usize,
    player: usize,
    is_actor: bool,
    is_projectile: bool,
    angle: V3,
    start_pos: V3,
    sit_state: u32,
    dynamic_motion: bool,
    distance_limit: f32,
    frame_counter: u32,
    rate_setting: f32,
    clock_value: f32,
    mut controller: impl FnMut() -> Option<usize>,
    mut report_invalid_angle: impl FnMut(),
    mut reset_angle: impl FnMut(),
    mut controller_flag: impl FnMut(usize, i32) -> bool,
    mut controller_set_flag: impl FnMut(usize, u32, bool),
    mut angle_z: impl FnMut(bool) -> f32,
    mut mat_z: impl FnMut(f32) -> [[f32; 3]; 3],
    mut mat_x: impl FnMut(f32) -> [[f32; 3]; 3],
    mut mat_apply: impl FnMut([[f32; 3]; 3], V3) -> V3,
    mut mat_inverse: impl FnMut([[f32; 3]; 3]) -> [[f32; 3]; 3],
    mut node_translate: impl FnMut() -> V3,
    mut node_set_translate: impl FnMut(V3),
    mut get_pos: impl FnMut() -> V3,
    mut set_pos: impl FnMut(V3),
    mut velocity_near_zero: impl FnMut(usize) -> bool,
    mut camera_pos: impl FnMut() -> V3,
    mut is_dead: impl FnMut() -> bool,
    mut check_a: impl FnMut(bool) -> bool,
    mut check_b: impl FnMut() -> bool,
    mut check_c: impl FnMut() -> bool,
    mut navmesh_height: impl FnMut(V3) -> Option<f32>,
    mut controller_state: impl FnMut(usize) -> i32,
    mut water_height_at: impl FnMut(V3) -> f32,
    mut relevant_water_height: impl FnMut() -> f32,
    mut check_water: impl FnMut() -> bool,
    mut set_support_state: impl FnMut(usize, i32),
    mut support_check: impl FnMut(usize) -> bool,
    mut support_apply: impl FnMut(usize, f32),
    mut fade_within: impl FnMut() -> Option<bool>,
    mut movement_flags: impl FnMut() -> u32,
    mut movement_speed: impl FnMut() -> f32,
    mut controller_move: impl FnMut(usize, &MovePose, bool, bool),
    mut controller_position: impl FnMut(usize) -> V3,
    mut lift_setting: impl FnMut(usize) -> f32,
    mut set_angle_z: impl FnMut(f32),
    mut interior: impl FnMut() -> bool,
    mut land_height: impl FnMut(V3) -> f32,
    mut process_targets: impl FnMut(),
    mut set_location: impl FnMut(V3),
) -> Option<usize> {
    let pcon = controller();
    let mut pos = start_pos;
    if angle[0] == FLT_MAX_F
        || angle[0].is_nan()
        || !angle[0].is_finite()
        || angle[1] == FLT_MAX_F
        || angle[1].is_nan()
        || !angle[1].is_finite()
        || angle[2] == FLT_MAX_F
        || angle[2].is_nan()
        || !angle[2].is_finite()
    {
        report_invalid_angle();
        reset_angle();
    }
    if frame.interval != 0 {
        if frame.last_frame != frame_counter {
            if frame_counter % (frame.interval + 1) != 0 {
                frame.phase_flag = true;
            } else {
                frame.phase_flag = false;
            }
            frame.last_frame = frame_counter;
        }
        let con = pcon.unwrap_or(0);
        if frame.phase_flag && pcon.is_some() && controller_flag(con, 8) {
            let rot = mat_z(angle_z(self_token == player));
            *delta_move = mat_apply(rot, *delta_move);
            pos = vadd(node_translate(), *delta_move);
            node_set_translate(pos);
            return pcon;
        } else {
            let large = vsub(node_translate(), get_pos());
            let rot = mat_z(angle_z(self_token == player));
            let inv = mat_inverse(rot);
            *delta_move = vadd(*delta_move, mat_apply(inv, large));
        }
    }
    let sit_support = sit_state != 0
        && pcon.is_some()
        && velocity_near_zero(pcon.unwrap());
    let should_update = sit_state == 0 || sit_support;
    let diff = vsub(get_pos(), camera_pos());
    let length_sqr = sqr_len(diff);
    let immobile = is_actor && (is_dead() || check_a(false) || check_b() || check_c());
    if length_sqr > distance_limit && !is_projectile && !dynamic_motion && !immobile && self_token != player {
        let mut tmp_loc = pos;
        {
            let rot = mat_z(angle_z(self_token == player));
            let tmp_move = mat_apply(rot, *delta_move);
            tmp_loc = vadd(tmp_loc, tmp_move);
        }
        if let Some(nav_height) = navmesh_height(tmp_loc) {
            if pcon.is_some() && controller_state(pcon.unwrap()) == 5 {
                if frame.extra_height == -FLT_MAX_F {
                    frame.extra_height = water_height_at(get_pos());
                }
                let water = relevant_water_height();
                if water == -FLT_MAX_F {
                    if check_water() {
                        set_support_state(pcon.unwrap(), 2);
                    } else {
                        set_support_state(pcon.unwrap(), 0);
                    }
                    tmp_loc[2] = nav_height;
                } else if tmp_loc[2] > water {
                    tmp_loc[2] = water;
                } else if tmp_loc[2] < nav_height && nav_height < water {
                    tmp_loc[2] = nav_height;
                }
            } else if sit_state == 0 && !sit_support {
                tmp_loc[2] = nav_height;
            }
            if pcon.is_some() && support_check(pcon.unwrap()) {
                support_apply(pcon.unwrap(), angle[2]);
            }
            set_pos(tmp_loc);
            if pcon.is_some() && controller_state(pcon.unwrap()) == 2 {
                // 状態 2 のフィールド消去は継ぎ目側で行う。
            }
            return pcon;
        }
    }
    if should_update {
        if self_token == player {
            if let Some(con) = pcon {
                controller_set_flag(con, 0x8000000, dynamic_motion);
            }
        }
        if pcon.is_some() && !check_a(true) {
            let con = pcon.unwrap();
            let mut pose = MovePose {
                elapsed: delta_time,
                angle,
                delta: *delta_move,
                dir: move_dir,
                flag: true,
                speed: 0.0,
            };
            if self_token != player && is_actor {
                pose.flag = fade_within().unwrap_or(true);
            }
            if controller_flag(con, 11) && !sit_support {
                let rot = mat_z(angle_z(self_token == player));
                *delta_move = mat_apply(rot, *delta_move);
                pos = vadd(pos, *delta_move);
                let old = controller_position(con);
                *delta_move = vsub(pos, old);
                pose.delta = mat_apply(mat_inverse(rot), *delta_move);
            }
            if controller_flag(con, 25) || controller_flag(con, 26) {
                // フラグ消去と時刻記録は継ぎ目側で行う。
                let _ = clock_value * rate_setting;
            }
            if is_actor && movement_flags() & 0x3f != 0 {
                pose.speed = movement_speed();
            }
            controller_move(con, &pose, dynamic_motion, self_token == player);
            if controller_flag(con, 5) {
                let mut new_pos = controller_position(con);
                let lift = lift_setting(con) * 2.0;
                new_pos[2] += lift;
                set_pos(new_pos);
            }
            if !controller_flag(con, 11) {
                pos = controller_position(con);
                if controller_flag(con, 0) && !dynamic_motion {
                    set_angle_z(pose.angle[2]);
                }
                if sqr_len(vsub(pos, get_pos())) > 67108864.0 {
                    pos = get_pos();
                    set_pos(pos);
                }
                if !interior() {
                    let h = land_height(pos);
                    if h - pos[2] > 30.0 {
                        pos[2] = h;
                        set_pos(pos);
                    }
                }
            }
            if is_actor {
                process_targets();
            }
        } else {
            let mut rot = mat_z(0.0);
            if is_projectile {
                rot = mat_x(angle[0]);
                *delta_move = mat_apply(rot, *delta_move);
            }
            rot = mat_z(angle_z(self_token == player));
            *delta_move = mat_apply(rot, *delta_move);
            pos = vadd(pos, *delta_move);
        }
    } else if check_a(false) && !dynamic_motion {
        let rot = mat_z(angle_z(self_token == player));
        *delta_move = mat_apply(rot, *delta_move);
        pos = vadd(pos, *delta_move);
    }
    if sit_state != 0 || sit_support {
        let con = pcon.unwrap_or(0);
        let pose = MovePose {
            elapsed: delta_time,
            angle,
            delta: *delta_move,
            dir: move_dir,
            flag: true,
            speed: 0.0,
        };
        if !sit_support {
            controller_move(con, &pose, true, false);
        }
        if sit_support {
            // フラグ設定とフィールド消去は継ぎ目側で行う。
        }
        let rot = mat_z(angle_z(self_token == player));
        *delta_move = mat_apply(rot, *delta_move);
        pos = vadd(pos, *delta_move);
    }
    set_location(pos);
    pcon
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_frame_defaults() {
        let f = MoveFrameState::default();
        assert_eq!(f.interval, 0);
    }
}
