//! Module m11: turn heading (007e1510), mover flags (007e25c0).
use super::Pt;

// ---- v007e1510: turn toward the target heading. When the turn gate seam
// fails: flags = other_flags & 0xff00 and the current heading returns.
// Both heading and diff pass the clamp seam (bound constant seam, pi).
// |diff| > 1 degree: step = turnSpeed * deg2rad * dt, scaled by the speed
// multiplier seam values (walk/run x flag variants); overshoot adopts the
// target (and clears the active byte + notify seam when timer <= 0);
// otherwise flags gain 0x20 (direction byte set, heading += step) or 0x10
// (heading -= step). Small diff adopts the target directly. Timer -= dt.
pub struct Q1510 {
    pub flags: u32, pub other_flags: u32, pub target: f32, pub timer: f32,
    pub active_byte: u8, pub dir_byte: bool,
}
pub struct Q1510In {
    pub heading: f32, pub can_turn: bool, pub running: bool, pub flag_f8: bool,
    pub turn_speed: f32, pub mult_walk_flag: f32, pub mult_walk: f32,
    pub mult_run_flag: f32, pub mult_run: f32, pub clamp_bound: f32,
}
pub fn v007e1510(st: &mut Q1510, input: &Q1510In, dt: f32,
                 clamp: &dyn Fn(f32, f32) -> f32, log: &mut Vec<&'static str>) -> f32 {
    let mut heading = input.heading;
    if !input.can_turn {
        st.flags = st.other_flags & 0xff00;
        return heading;
    }
    heading = clamp(heading, input.clamp_bound);
    let mut diff = st.target - heading;
    diff = clamp(diff, input.clamp_bound);
    let absdiff = diff.abs();
    if absdiff > 0.0174532924 {
        let mut step = (input.turn_speed as f64 * 0.01745329238474369 * dt as f64) as f32;
        if !input.running {
            step = (if input.flag_f8 { input.mult_walk_flag } else { input.mult_walk }) * step;
        } else {
            step = (if input.flag_f8 { input.mult_run_flag } else { input.mult_run }) * step;
        }
        if step > absdiff {
            heading = st.target;
            if st.timer <= 0.0 { st.active_byte = 0; log.push("notify"); }
        } else if st.dir_byte {
            st.flags = (st.other_flags & 0xff00) | 0x20;
            heading = step + heading;
        } else {
            st.flags = (st.other_flags & 0xff00) | 0x10;
            heading = heading - step;
        }
    } else {
        heading = st.target;
        if st.timer <= 0.0 { st.active_byte = 0; log.push("notify"); }
    }
    st.timer -= dt;
    heading
}

// ---- v007e25c0: mover flag update. Modes 5/3 clear flags60 and return
// true. The bE1 timer counts down; expiring sets f8c=1. Heading is derived
// from the position seam, the reference-object seam, or the process
// heading seam; the chosen angle (heading when the direction pitch is
// within 15 degrees of vertical and the special flag holds, else dir.z)
// is wrapped and differenced (wrap seams). When f8c > 0.25 and |angle| >
// 1 degree: degrees > 135 with the back-step seam -> flags 2; > 45 ->
// side-dependent 1 (with timer arm when the side seam blocks) or 4/8;
// else 1. Small angle -> movement flags & 0x3f. f8c <= 0.25 accumulates
// delta instead. State machine: 3->1 on a fresh 0x200 with flag change
// (f90 = speed seam * 0.5), 1 counts f90 down to state 2, 2 -> 3.
// flags60 = flags | moveFlags. Always returns true.
pub struct M25c0 {
    pub flags60: u32, pub timer_on: bool, pub f_b8: f32, pub f_8c: f32,
    pub state: i32, pub f_90: f32,
}
pub struct M25c0In {
    pub mode: i32, pub move_flags_raw: u32,
    pub special: bool, pub special_ok: bool, // b141, v21c()
    pub has_position: bool, pub flag_c0: bool, pub flag_c1: bool,
    pub has_ref: bool, pub heading_from_pos: f32, pub heading_from_ref: f32,
    pub process_heading: f32, pub dir: Pt, pub movement_flags: u32,
    pub back_ok: bool, pub side5_blocked: bool, pub side6_blocked: bool,
    pub speed_seam: f32,
}
pub fn v007e25c0(st: &mut M25c0, input: &M25c0In, delta: f32,
                 wrap: &dyn Fn(f32) -> f32, angle_diff: &dyn Fn(f32, f32) -> (f32, f32)) -> bool {
    if input.mode == 5 || input.mode == 3 {
        st.flags60 = 0;
        return true;
    }
    let saved_flags = st.flags60;
    if st.timer_on {
        let remaining = st.f_b8 - delta;
        st.f_b8 = remaining;
        if remaining < 0.0 { st.timer_on = false; st.f_8c = 1.0; }
    }
    let mut move_flags = input.move_flags_raw & 0xff00;
    let mut flags = st.flags60 & 0x3f;
    if input.special && input.special_ok {
        st.flags60 = move_flags | 1;
        return true;
    }
    if !st.timer_on && (input.has_position || input.flag_c0) {
        let heading = if input.has_position {
            input.heading_from_pos
        } else if !input.flag_c1 && input.has_ref {
            input.heading_from_ref
        } else {
            input.process_heading
        };
        let chosen = if input.special
            && (((input.dir.x as f64).abs() - 1.5707963267948966).abs() < 0.2617993950843811) {
            heading
        } else { input.dir.z };
        let wrapped = wrap(chosen);
        let (angle, one) = angle_diff(wrapped, heading);
        if st.f_8c > 0.25 {
            if angle.abs() > 0.017453292 {
                let degrees = (angle as f64 * 57.2957763671875) as f32;
                if degrees.abs() > 135.0 && input.back_ok
                    && (((input.dir.x as f64).abs() - 1.5707963267948966).abs() >= 0.2617993950843811 || !input.special) {
                    flags = 2;
                } else if degrees.abs() > 45.0 {
                    if one > 0.0 {
                        if input.special_ok && input.side5_blocked {
                            flags = 1; st.timer_on = true; st.f_b8 = 1.0;
                        } else { flags = 4; }
                    } else if input.special_ok && input.side6_blocked {
                        flags = 1; st.timer_on = true; st.f_b8 = 1.0;
                    } else { flags = 8; }
                } else { flags = 1; }
            } else { flags = input.movement_flags & 0x3f; }
        } else { st.f_8c += delta; }
    } else {
        flags = input.movement_flags & 0x3f;
    }
    match st.state {
        3 => {
            if (move_flags & 0x200) != 0
                && ((saved_flags & 0x200) == 0 || ((saved_flags & 0x30) != 0 && (flags & 0x30) == 0)) {
                st.state = 1;
                st.f_90 = input.speed_seam * 0.5;
                move_flags &= !0x200;
                move_flags |= 0x100;
                st.f_90 -= delta;
                if st.f_90 < 0.0 { st.state = 2; st.f_90 = 0.0; }
            }
        }
        1 => {
            move_flags &= !0x200;
            move_flags |= 0x100;
            st.f_90 -= delta;
            if st.f_90 < 0.0 { st.state = 2; st.f_90 = 0.0; }
        }
        2 => { st.state = 3; }
        _ => {}
    }
    st.flags60 = flags | move_flags;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn qin() -> Q1510In {
        Q1510In { heading: 0.0, can_turn: true, running: false, flag_f8: false,
                  turn_speed: 10.0, mult_walk_flag: 2.0, mult_walk: 3.0,
                  mult_run_flag: 4.0, mult_run: 5.0, clamp_bound: 3.14159274 }
    }
    #[test]
    fn t_e1510_small() {
        let mut st = Q1510 { flags: 0, other_flags: 0xff00, target: 0.01, timer: 1.0, active_byte: 1, dir_byte: false };
        let mut log = Vec::new();
        let h = v007e1510(&mut st, &qin(), 0.1, &|v, _| v, &mut log);
        assert_eq!(h, 0.01); // |diff| 0.01 <= 0.0174532924 -> adopt target
    }
    #[test]
    fn t_e1510_step() {
        // step = 10 * 0.01745329238474369 * 1.0 * mult_walk 3.0 = 0.5236
        // target 2.0: step < absdiff, dir_byte set -> flags|0x20, h = step
        let mut st = Q1510 { flags: 0, other_flags: 0xff00, target: 2.0, timer: 1.0, active_byte: 1, dir_byte: true };
        let mut log = Vec::new();
        let h = v007e1510(&mut st, &qin(), 1.0, &|v, _| v, &mut log);
        assert!((h - 0.5235988).abs() < 1e-5);
        assert_eq!(st.flags & 0x20, 0x20);
        // overshoot: dt large -> step > absdiff -> heading = target
        let mut st2 = Q1510 { flags: 0, other_flags: 0, target: 0.5, timer: 1.0, active_byte: 1, dir_byte: false };
        let h2 = v007e1510(&mut st2, &qin(), 10.0, &|v, _| v, &mut log);
        assert_eq!(h2, 0.5);
    }
    fn min() -> M25c0In {
        M25c0In { mode: 0, move_flags_raw: 0, special: false, special_ok: false,
                  has_position: false, flag_c0: false, flag_c1: false, has_ref: false,
                  heading_from_pos: 0.0, heading_from_ref: 0.0, process_heading: 0.0,
                  dir: Pt::default(), movement_flags: 0x3f, back_ok: false,
                  side5_blocked: false, side6_blocked: false, speed_seam: 2.0 }
    }
    #[test]
    fn t_e25c0_mode() {
        let mut st = M25c0 { flags60: 99, timer_on: false, f_b8: 0.0, f_8c: 0.0, state: 0, f_90: 0.0 };
        let mut inp = min(); inp.mode = 5;
        assert!(v007e25c0(&mut st, &inp, 0.1, &|v| v, &|a, _| (a, 1.0)));
        assert_eq!(st.flags60, 0);
    }
    #[test]
    fn t_e25c0_timer() {
        let mut st = M25c0 { flags60: 0, timer_on: true, f_b8: 0.5, f_8c: 0.0, state: 0, f_90: 0.0 };
        assert!(v007e25c0(&mut st, &min(), 1.0, &|v| v, &|a, _| (a, 1.0)));
        assert!(!st.timer_on);
        assert_eq!(st.f_8c, 1.0);
    }
}
