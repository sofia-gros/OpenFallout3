//! Module b02: look-at / rotation handler (v007e1aa0).

/// Persistent fields of the handler, in body order of first use.
#[derive(Default)]
pub struct Handler1aa0 {
    pub state: i32,
    pub move_mode: u32,
    pub delta: [f32; 3],
    pub last_delta: f32,
    pub zero_point: [f32; 3],
    pub computed: bool,
    pub waiting: bool,
    pub ignore_look: bool,
    pub ignore_timer: f32,
    pub rotate_timer: f32,
}

/// Seam inputs for one call. Angle helpers and global settings are seams:
/// `wrap_angle` normalizes an angle, `angle_between` returns the signed
/// delta and writes the direction, `angle_of_vec` measures a flat vector,
/// `settings` holds the four turn multipliers in body order
/// (non-player combat, non-player calm, player combat, player calm), and
/// `rotate_setting` is the rotate-timer reset value.
pub struct Seams1aa0<'a> {
    pub immobile: bool,
    pub mover70: bool,
    pub mover71: bool,
    pub mover73: bool,
    pub mover_mode: u32,
    pub heading_step: f32,
    pub zero_point: [f32; 3],
    pub look_target: Option<[f32; 3]>,
    pub look_blocked: bool,
    pub current_angle: f32,
    pub firing_pos: [f32; 3],
    pub actor_pos: [f32; 3],
    pub range: f32,
    pub rotation: [f32; 3],
    pub turn_speed: f32,
    pub is_player: bool,
    pub combat: bool,
    pub settings: [f32; 4],
    pub rotate_setting: f32,
    pub wrap_angle: &'a dyn Fn(f32) -> f32,
    pub angle_between: &'a dyn Fn(f32, f32) -> (f32, f32),
    pub angle_of_vec: &'a dyn Fn([f32; 3]) -> f32,
}

const DEG: f32 = 0.01745329238474369;
const LOOK_LIMIT: f32 = 1.535889744758606;

pub fn v007e1aa0(h: &mut Handler1aa0, dt: f32, s: &Seams1aa0, log: &mut Vec<String>) -> i32 {
    let mut result: i32 = -1;
    let immobile = s.immobile;
    if !immobile && !s.mover70 && !s.mover71 {
        match h.state {
            3 => {
                log.push("update".into());
                result = 0;
            }
            7 => {
                log.push("to_five".into());
                h.state = 5;
                result = 5;
            }
            6 => {
                log.push(format!("heading:{}", s.heading_step));
                h.delta = s.zero_point;
                h.last_delta = 0.0;
                h.zero_point = s.zero_point;
                h.computed = true;
                log.push("mover_reset".into());
                if !h.waiting {
                    h.state = 7;
                }
                result = 0;
            }
            5 | 0 | 4 => {
                if !s.mover73 {
                    h.move_mode = s.mover_mode & 0xff00;
                    result = 5;
                }
            }
            _ => {}
        }
    }
    let mut looking_angle: f32 = 0.0;
    if result == -1 {
        if h.ignore_look {
            h.ignore_timer -= dt;
            if h.ignore_timer < 0.0 {
                h.ignore_look = false;
                result = 0;
            }
        }
        if result == -1 {
            if let Some(look) = s.look_target {
                if !s.look_blocked {
                    let mut current = (s.wrap_angle)(s.current_angle);
                    let firing = s.firing_pos;
                    let dx = firing[0] - look[0];
                    let dy = firing[1] - look[1];
                    if dx * dx + dy * dy < s.range * s.range * 0.25 {
                        result = 0;
                    }
                    if result == -1 {
                        let rot = s.rotation;
                        let goal_angle = (s.wrap_angle)(rot[2]);
                        let goal_look = rot[0];
                        let angle_delta: f32;
                        let dir: f32;
                        if s.range >= 100.0 {
                            let mut d = [
                                look[0] - s.actor_pos[0],
                                look[1] - s.actor_pos[1],
                                look[2] - s.actor_pos[2],
                            ];
                            d[2] = 0.0;
                            let (v, dr) = (s.angle_between)(current, (s.angle_of_vec)(d));
                            angle_delta = v.abs();
                            dir = dr;
                        } else {
                            let (v, dr) = (s.angle_between)(current, goal_angle);
                            angle_delta = v.abs();
                            dir = dr;
                        }
                        rotate(h, dt, s, &mut current, angle_delta, dir, goal_look, &mut looking_angle, log);
                    }
                }
            }
        }
        result = 0;
    }
    if !immobile {
        log.push("post".into());
    }
    result
}

#[allow(clippy::too_many_arguments)]
fn rotate(
    h: &mut Handler1aa0,
    dt: f32,
    s: &Seams1aa0,
    current: &mut f32,
    angle_delta: f32,
    dir: f32,
    goal_look: f32,
    looking_angle: &mut f32,
    log: &mut Vec<String>,
) {
    let mut rotate_max = (s.turn_speed as f64 * 0.01745329238474369 * dt as f64) as f32;
    let mult = if !s.is_player {
        if s.combat { s.settings[0] } else { s.settings[1] }
    } else if s.combat {
        s.settings[2]
    } else {
        s.settings[3]
    };
    rotate_max *= mult;
    let mut clamped = angle_delta;
    if clamped > rotate_max {
        clamped = rotate_max;
    }
    let mut new_mode = h.move_mode;
    if !s.immobile && h.rotate_timer > 0.0 {
        h.rotate_timer -= dt;
        *current += clamped * dir;
    } else if angle_delta > DEG {
        if !s.immobile {
            h.rotate_timer = s.rotate_setting - dt;
        }
        if dir == 1.0 {
            new_mode = (s.mover_mode & 0xff00) | 0x20;
            *current += clamped;
        } else if dir == -1.0 {
            new_mode = (s.mover_mode & 0xff00) | 0x10;
            *current -= clamped;
        }
    } else {
        new_mode = s.mover_mode & 0xff00;
        *current += clamped * dir;
    }
    if !s.mover71 {
        h.move_mode = new_mode;
    }
    if !s.immobile || goal_look.abs() <= LOOK_LIMIT {
        log.push(format!("heading:{}", current));
    }
    *looking_angle = goal_look;
    if s.immobile {
        log.push("post".into());
    }
    log.push("mover_reset".into());
}
