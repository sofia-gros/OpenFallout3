// Group J5: 0x007362e0 travel. Derivation: MAPPING.md 2.6.
// Tags: 30=ResetState 47=TravelReset 48=Package 49=Kind 50=Type 51=Valid
// 52=TravelFinish 53=ActorState 54=SetFlag 55=PackageTarget 56=Target
// 57=Override 58=Apply 59=ActorCell 60=TravelClear 61=CellInterior 62=PathQuery.

use crate::process_model::{seam_call, Obj, Seam};
use crate::process_named_seams::tagged;

pub struct TravelInputs {
    pub disabled: bool,
    pub distance_override: f32,
    pub has_item: bool,
    pub item_form: i64,
    pub has_ptarget: bool,
    pub ptarget_token: i64,
    pub ptarget_code: i64,     // target sub-code seam result
    pub self_target_token: i64,
    pub target_override_token: i64, // 0: none
    pub has_override_pos: bool,
    pub dest_token: i64,       // destination identity after resolution
    pub target_form: i64,
    pub special_form: i64,
    pub target_rot_z: f32,
    pub controller_ok: bool,
    pub initial_distance: f32,
    pub horiz_distance: f32,
    pub cell_token: i64,
    pub interior: bool,
    pub height_a: f32,         // first height seam result
    pub height_b: f32,         // second height seam result
    pub height_c: f32,         // third height seam result
    pub move_ok: bool,
    pub timer_from_seam: f32,
    pub message_self: bool,    // global current-actor seam equals actor
    pub has_furniture: bool,
    pub furniture_ok: bool,
}

pub struct TravelState {
    pub retry: f32,
    pub timer: f32,
    pub equipped: i64,
    pub has_furniture: bool,
}

/// 0x007362e0: travel (MAPPING 2.6).
pub fn travel(seam: Seam, obj: &mut Obj, actor: &mut Obj, package: &mut Obj, inp: &TravelInputs, st: &mut TravelState, frame_delta: f32) {
    if inp.disabled {
        tagged(seam, obj, 47, &[]);
        return;
    }
    let mut validate = true;
    let mut at_current = false;
    tagged(seam, obj, 48, &[]);
    let mut range: f32 = if inp.distance_override > 0.0 {
        inp.distance_override
    } else {
        seam_call(seam, 0x005a5690, package, &[]) as f32
    };
    let mut simple = true;
    if tagged(seam, package, 49, &[]) != 1 {
        simple = false;
        match tagged(seam, package, 50, &[]) {
            0 | 17 => {
                if tagged(seam, package, 51, &[0, (-1.0f32).to_bits() as i64, 0]) == 0 {
                    tagged(seam, obj, 47, &[]);
                    tagged(seam, obj, 52, &[-2]);
                    return;
                }
            }
            3 => {
                let item = seam_call(seam, 0x006f6460, actor, &[]);
                if tagged(seam, package, 51, &[0, (-1.0f32).to_bits() as i64, 0]) == 0 {
                    tagged(seam, obj, 47, &[]);
                    tagged(seam, obj, 52, &[-2]);
                    return;
                }
                let state = tagged(seam, actor, 53, &[]);
                if item != 0 && state == 4 {
                    st.equipped = inp.item_form;
                    tagged(seam, obj, 54, &[1]);
                    tagged(seam, obj, 52, &[-1]);
                    return;
                } else if item != 0 {
                    tagged(seam, obj, 52, &[-1]);
                    return;
                } else if state == 4 {
                    return;
                }
            }
            4 => {
                if tagged(seam, package, 51, &[0, (-1.0f32).to_bits() as i64, 0]) == 0 {
                    tagged(seam, obj, 47, &[]);
                    tagged(seam, obj, 52, &[-2]);
                    return;
                } else if tagged(seam, actor, 53, &[]) == 9 {
                    tagged(seam, obj, 52, &[-1]);
                    return;
                }
            }
            12 | 14 => {
                simple = true;
                validate = false;
            }
            _ => {}
        }
    }
    seam_call(seam, 0x005a53d0, package, &[inp.dest_token]);
    let mut target_token = inp.self_target_token;
    if inp.has_ptarget {
        target_token = seam_call(seam, 0x005acd80, package, &[]);
        if target_token == 0 && inp.ptarget_code == 1 {
            at_current = true;
        }
        if target_token == 0 {
            target_token = tagged(seam, obj, 56, &[]);
        }
    }
    if inp.target_override_token != 0 && tagged(seam, obj, 57, &[]) == 0 {
        target_token = inp.target_override_token;
    }
    let _ = target_token;
    if range < 60.0 && simple && !at_current && validate {
        if tagged(seam, package, 51, &[0, (-1.0f32).to_bits() as i64, 0]) == 0 {
            tagged(seam, obj, 52, &[-1]);
        } else if simple && target_token != 0 && inp.target_form == inp.special_form {
            seam_call(seam, 0x00703490, actor, &[inp.target_rot_z.to_bits() as i64, 0]);
        }
        return;
    }
    if !simple && validate {
        if st.retry <= 0.0 && seam_call(seam, 0x006f8d70, actor, &[]) != 0 {
            tagged(seam, obj, 47, &[]);
            tagged(seam, obj, 52, &[-1]);
            st.retry = 20.0;
            return;
        } else {
            st.retry -= frame_delta;
        }
    }
    if seam_call(seam, 0x006f8d70, actor, &[]) == 0 {
        tagged(seam, obj, 58, &[0x101, 1]);
        return;
    }
    if inp.controller_ok && matches!(tagged(seam, actor, 53, &[]), 4 | 0 | 9) {
        if range + 250.0 < inp.initial_distance && validate {
            tagged(seam, obj, 60, &[0]);
            return;
        }
        if inp.interior {
            if at_current {
                range = 800.0;
            }
            if inp.height_a <= 20.0 {
                let min = seam_call(seam, 0x0090d870, obj, &[32.0f32.to_bits() as i64, ((range as f64 * 0.75) as f32).to_bits() as i64]);
                tagged(seam, obj, 62, &[min, range.to_bits() as i64]);
                seam_call(seam, 0x005f6700, obj, &[]);
            }
        } else {
            let cell_arg = seam_call(seam, 0x004e8880, actor, &[]);
            let cell = seam_call(seam, 0x0043eda0, obj, &[cell_arg, 0]);
            if cell != 0 {
                let min = seam_call(seam, 0x0090d870, obj, &[32.0f32.to_bits() as i64, ((range as f64 * 0.75) as f32).to_bits() as i64]);
                tagged(seam, obj, 62, &[min, range.to_bits() as i64]);
                seam_call(seam, 0x005f6700, obj, &[]);
            }
        }
        if inp.height_a <= 5.0 {
            st.timer = 0.0;
        }
        if st.timer > 10.0 {
            st.timer -= frame_delta;
            return;
        }
        if !inp.interior {
            if inp.horiz_distance > range {
                let min = (range as f64 / 2.0) as f32;
                tagged(seam, obj, 62, &[min.to_bits() as i64, range.to_bits() as i64]);
                seam_call(seam, 0x005f6700, obj, &[]);
            }
            let state = tagged(seam, actor, 53, &[]);
            if state != 0 {
                if state == 4 || state == 9 {
                    tagged(seam, actor, 30, &[]);
                } else {
                    return;
                }
            }
            if !inp.move_ok {
                return;
            }
            let mv_arg = seam_call(seam, 0x004e8880, actor, &[]);
            seam_call(seam, 0x006f8a70, actor, &[inp.cell_token, mv_arg, 50.0f32.to_bits() as i64, 0]);
            if inp.height_c < 50.0 {
                st.timer = 0.0;
            } else {
                st.timer = inp.timer_from_seam;
            }
            if inp.message_self {
                seam_call(seam, 0x00c00b80, obj, &[]);
                seam_call(seam, 0x006195d0, obj, &[]);
            }
        } else {
            let state = tagged(seam, actor, 53, &[]);
            if state != 0 {
                if state == 4 || state == 9 {
                    tagged(seam, actor, 30, &[]);
                } else {
                    return;
                }
            }
            if !inp.move_ok {
                return;
            }
            let mv_arg = seam_call(seam, 0x004e8880, actor, &[]);
            seam_call(seam, 0x006f8a70, actor, &[inp.cell_token, mv_arg, 50.0f32.to_bits() as i64, 0]);
            if inp.height_c < 50.0 {
                st.timer = 0.0;
            } else {
                st.timer = inp.timer_from_seam;
            }
        }
    } else if seam_call(seam, 0x006f8d70, actor, &[]) == 0 {
        if inp.has_furniture && inp.furniture_ok {
            tagged(seam, obj, 47, &[]);
            st.timer = 0.0;
            st.has_furniture = false;
            seam_call(seam, 0x00756470, obj, &[]);
        } else {
            tagged(seam, obj, 58, &[0x101, 1]);
            let _delay: f32 = if !inp.has_furniture { 60.0 } else { 10.0 };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process_model::Obj;

    fn base() -> TravelInputs {
        TravelInputs { disabled: false, distance_override: 100.0, has_item: false, item_form: 0, has_ptarget: false, ptarget_token: 0, ptarget_code: 0, self_target_token: 0, target_override_token: 0, has_override_pos: false, dest_token: 0, target_form: 0, special_form: 1, target_rot_z: 0.0, controller_ok: false, initial_distance: 0.0, horiz_distance: 0.0, cell_token: 0, interior: false, height_a: 100.0, height_b: 0.0, height_c: 100.0, move_ok: true, timer_from_seam: 3.0, message_self: false, has_furniture: false, furniture_ok: false }
    }

    #[test]
    fn range60_boundary() {
        // range 59 < 60 with kind seam 1 (simple): early return path runs
        // the Valid tag when validate; range 60 does not take that branch.
        let mut logs: Vec<i64> = Vec::new();
        let mut o = Obj::new(None); let mut a = Obj::new(None); let mut p = Obj::new(None);
        let mut inp = base(); inp.distance_override = 59.0;
        let mut st = TravelState { retry: 0.0, timer: 0.0, equipped: 0, has_furniture: false };
        {
            let mut seam = |c: u32, _o: &mut Obj, args: &[i64]| -> i64 {
                if c == 0 { logs.push(args[0]); if args[0] == 49 { return 1; } if args[0] == 51 { return 1; } }
                1
            };
            travel(&mut seam, &mut o, &mut a, &mut p, &inp, &mut st, 0.5);
        }
        assert!(logs.contains(&51));
        logs.clear();
        inp.distance_override = 60.0;
        {
            let mut seam = |c: u32, _o: &mut Obj, args: &[i64]| -> i64 {
                if c == 0 { logs.push(args[0]); if args[0] == 49 { return 1; } if args[0] == 51 { return 1; } }
                1
            };
            travel(&mut seam, &mut o, &mut a, &mut p, &inp, &mut st, 0.5);
        }
        assert!(!logs.contains(&51));
    }

    #[test]
    fn timer10_boundary() {
        // timer == 10.0 is not > 10.0: no decrement-and-return; the seam
        // timer value is installed by the move block instead.
        let mut o = Obj::new(None); let mut a = Obj::new(None); let mut p = Obj::new(None);
        let mut inp = base();
        inp.controller_ok = true; inp.distance_override = 100.0;
        let mut st = TravelState { retry: 0.0, timer: 10.0, equipped: 0, has_furniture: false };
        {
            let mut seam = |c: u32, _o: &mut Obj, args: &[i64]| -> i64 {
                if c == 0 && args[0] == 49 { return 1; }
                if c == 0 && args[0] == 53 { return 0; }
                1
            };
            travel(&mut seam, &mut o, &mut a, &mut p, &inp, &mut st, 0.5);
        }
        assert_eq!(st.timer, 3.0); // timer_from_seam, height_c >= 50
        // timer 11 > 10: decrement and return
        let mut st = TravelState { retry: 0.0, timer: 11.0, equipped: 0, has_furniture: false };
        {
            let mut seam = |c: u32, _o: &mut Obj, args: &[i64]| -> i64 {
                if c == 0 && args[0] == 49 { return 1; }
                if c == 0 && args[0] == 53 { return 0; }
                1
            };
            travel(&mut seam, &mut o, &mut a, &mut p, &inp, &mut st, 0.5);
        }
        assert_eq!(st.timer, 10.5);
    }
}
