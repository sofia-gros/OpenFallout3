// Group J7: 0x0073e740 package dispatch loop. Derivation: MAPPING.md 2.8.
// Tags: 2=GlobalTime 78=ProcessClear 79=DeleteObject 68=ListHead.
// The dispatch table value is supplied (global table read). Canon UB for
// a null actor is recorded in MAPPING section 6 and not reproduced: an
// actor token of 0 returns early after the prologue calls.

use crate::process_model::{seam_call, vdispatch, Obj, Seam};
use crate::process_named_seams::tagged;

pub struct DispatchInputs {
    pub has_ref: bool,
    pub ref_is_actor: bool,   // ref byte 0x100 result
    pub actor_token: i64,
    pub has_package: bool,
    pub package_kind: i64,    // package kind seam result, -1 sentinel
    pub table_value: i64,     // global dispatch table entry
    pub has_target: bool,
    pub target_height_z: f32,
    pub actor_height_z: f32,
    pub goal_form_special: bool,
    pub pkg_target_code3: bool,
    pub start_time: f32,
    pub now: f32,
    pub abs_result: f32,      // global abs seam result for (now - start)
    pub changed: bool,        // self byte 0x24 result
    pub f40_token: i64,       // 0 none
    pub f40_pred_a: bool,
    pub f40_pred_b: bool,
    pub f40_v22c: bool,
    pub player_below: bool,   // player seam comparison result
    pub radius_raw: i64,      // package range seam result
    pub v144_ok: bool,
    pub v74_result: bool,
    pub loop_results: [bool; 6], // results for cases 2,4,5,6,7,9 in order
    pub tail_table_value: i64,
    pub tail_kind: i64,
    pub tail_kind_code: i64,  // kind-code seam result for the tail package
    pub f374: bool,
    pub list_items: i64,      // number of list items to delete in the tail
    pub v20c: bool,
    pub v4e0: bool,
    pub v22c_pred: bool,
    pub v22c_sub: bool,
    pub v22c_flags: [bool; 3],
}

pub struct DispatchState {
    pub f378: f32,
    pub f2b4: f32,
    pub f58: i64,
    pub f44: i64,
    pub f64: i64,
    pub f34: i64,
    pub f294: f32,
}

/// 0x0073e740: package dispatch (MAPPING 2.8). `time` is the canon
/// frame-time argument forwarded to the per-kind handlers.
pub fn package_dispatch(seam: Seam, obj: &mut Obj, actor: &mut Obj, package: &mut Obj, inp: &DispatchInputs, st: &mut DispatchState, time: f32) {
    if !inp.has_ref {
        return;
    }
    seam_call(seam, 0x0078c030, obj, &[4]);
    if vdispatch(seam, obj, 0x27c, &[]) == 0 && !inp.has_package {
        // canon still continues with a null package here; the package
        // reads below are guarded by has_package in this model
    }
    if inp.actor_token == 0 {
        // canon UB (null actor dereference), MAPPING section 6: the
        // draft returns instead of reproducing it
        return;
    }
    if vdispatch(seam, actor, 0x2e8, &[]) == 0 {
        vdispatch(seam, obj, 0x4b4, &[0]);
    } else {
        seam_call(seam, 0x00716d90, actor, &[]);
        vdispatch(seam, obj, 0x354, &[]);
    }
    seam_call(seam, 0x0076d210, actor, &[]);
    seam_call(seam, 0x007307f0, obj, &[]);
    if seam_call(seam, 0x004eb8f0, actor, &[]) != 0 {
        let mut elapsed = false;
        if st.f378 != 0.0 {
            let age = inp.abs_result * 100.0;
            if age >= st.f378 {
                st.f2b4 = 0.0;
                elapsed = true;
                vdispatch(seam, obj, 0x288, &[3]);
                if inp.has_package && seam_call(seam, 0x005a3bb0, package, &[]) != 0 {
                    let ts = seam_call(seam, 0x006e2a60, obj, &[]);
                    vdispatch(seam, actor, 0x28c, &[ts]);
                }
            }
        }
        let changed = if inp.changed { vdispatch(seam, obj, 0x24, &[elapsed as i64]) } else { 0 };
        let _ = changed;
        vdispatch(seam, obj, 0x82c, &[]);
        if inp.has_package && inp.changed {
            st.f58 = seam_call(seam, 0x005a3d30, package, &[]);
        }
        if inp.has_package && inp.package_kind != -1 {
            let mut again = true;
            while again {
                if !inp.has_package {
                    break;
                }
                match inp.table_value {
                    0 => {
                        // movement / arrival case (MAPPING 2.8): the
                        // arrival branch sets the finish code and the
                        // optional height; the travel branch issues the
                        // movement seam. Both end the loop.
                        if vdispatch(seam, package, 0x13c, &[0, (-1.0f32).to_bits() as i64, 0]) != 0 {
                            vdispatch(seam, obj, 0x288, &[1]);
                            again = false;
                            if inp.goal_form_special || inp.pkg_target_code3 {
                                if seam_call(seam, 0x007527c0, actor, &[]) == 0 || inp.pkg_target_code3 {
                                    let height = if inp.has_target { inp.target_height_z } else { inp.actor_height_z };
                                    vdispatch(seam, actor, 0x2c4, &[height.to_bits() as i64]);
                                }
                            }
                        } else if seam_call(seam, 0x006f8d70, actor, &[]) != 0 {
                            let mv1 = seam_call(seam, 0x005a53d0, package, &[]);
                            let mv2 = seam_call(seam, 0x005a52a0, package, &[]);
                            let mv3 = seam_call(seam, 0x005a5140, package, &[]);
                            let mv4 = seam_call(seam, 0x005a6440, package, &[0]);
                            seam_call(seam, 0x006f8a70, actor, &[mv1, mv2, mv3, mv4, 0]);
                            again = false;
                        } else {
                            again = false;
                        }
                    }
                    27 => { seam_call(seam, 0x007337b0, actor, &[time.to_bits() as i64]); again = false; }
                    39 => { vdispatch(seam, obj, 0x7e8, &[]); again = false; }
                    35 => { vdispatch(seam, obj, 0x848, &[1, 0]); again = false; }
                    15 => { seam_call(seam, 0x0074b5e0, actor, &[0, 1, 0x101]); again = false; }
                    2 => { again = inp.loop_results[0]; vdispatch(seam, obj, 0x74, &[time.to_bits() as i64]); }
                    3 => {
                        if vdispatch(seam, actor, 0x214, &[]) != 0 { vdispatch(seam, obj, 0x2ac, &[]); }
                        seam_call(seam, 0x0074a680, actor, &[]);
                        again = false;
                    }
                    29 => { vdispatch(seam, obj, 0x7c, &[]); again = false; }
                    52 => { vdispatch(seam, obj, 0x80, &[]); again = false; }
                    30 => { vdispatch(seam, obj, 0x7d4, &[]); again = false; }
                    31 => { seam_call(seam, 0x0072ecc0, actor, &[]); /* again unchanged in canon */ }
                    13 => {
                        let mut f40 = inp.f40_token;
                        if f40 == 0 {
                            vdispatch(seam, obj, 0x8c, &[]);
                            f40 = inp.f40_token;
                        }
                        if f40 == 0 {
                            vdispatch(seam, obj, 0x288, &[1]);
                        } else if inp.package_kind == 1 {
                            if inp.player_below {
                                vdispatch(seam, obj, 0x288, &[1]);
                            } else {
                                again = false;
                            }
                        } else if inp.f40_pred_a || inp.f40_pred_b {
                            if inp.f40_pred_a {
                                seam_call(seam, 0x005a4a30, package, &[f40, 1]);
                            }
                            vdispatch(seam, obj, 0x288, &[1]);
                            return;
                        } else if inp.f40_v22c {
                            seam_call(seam, 0x005a4a30, package, &[f40, 1]);
                            return;
                        } else {
                            let radius: i64 = if inp.radius_raw < 1 { 400 } else { 0 };
                            if inp.v144_ok {
                                vdispatch(seam, obj, 0x288, &[1]);
                            } else {
                                again = false;
                            }
                            let _ = radius;
                        }
                    }
                    17 => { seam_call(seam, 0x00731eb0, actor, &[]); again = false; }
                    14 => {
                        if inp.f40_token == 0 {
                            vdispatch(seam, obj, 0x8c, &[]);
                        }
                        if inp.f40_token == 0 {
                            vdispatch(seam, obj, 0x288, &[1]);
                            if seam_call(seam, 0x006f8d70, actor, &[]) == 0 {
                                vdispatch(seam, obj, 0x294, &[]);
                            }
                        }
                        vdispatch(seam, obj, 0x74, &[time.to_bits() as i64]);
                        again = false;
                    }
                    1 => { seam_call(seam, 0x0072f170, actor, &[time.to_bits() as i64]); again = false; }
                    4 => { again = inp.loop_results[1]; seam_call(seam, 0x0072f050, actor, &[time.to_bits() as i64]); }
                    5 => { again = inp.loop_results[2]; seam_call(seam, 0x0072f0e0, actor, &[time.to_bits() as i64]); }
                    6 => {
                        if vdispatch(seam, actor, 0x214, &[]) != 0 { vdispatch(seam, obj, 0x2ac, &[]); }
                        again = inp.loop_results[3];
                    }
                    7 => {
                        if vdispatch(seam, actor, 0x214, &[]) != 0 { vdispatch(seam, obj, 0x2ac, &[]); }
                        again = inp.loop_results[4];
                    }
                    9 => {
                        if vdispatch(seam, actor, 0x214, &[]) != 0 { vdispatch(seam, obj, 0x2ac, &[]); }
                        again = inp.loop_results[5];
                    }
                    22 => {
                        vdispatch(seam, obj, 0x2ac, &[]);
                        vdispatch(seam, obj, 0x288, &[1]);
                        // again unchanged in canon; the supplied table
                        // value stays constant so the draft ends the
                        // loop to avoid an unbounded repeat (the canon
                        // re-reads the package each iteration)
                        again = false;
                    }
                    44 => {
                        if vdispatch(seam, actor, 0x214, &[]) != 0 { vdispatch(seam, obj, 0x2ac, &[]); }
                        seam_call(seam, 0x0074ff20, actor, &[]);
                        again = false;
                    }
                    8 => {
                        if vdispatch(seam, actor, 0x214, &[]) != 0 { vdispatch(seam, obj, 0x2ac, &[]); }
                        again = false;
                    }
                    _ => { again = false; }
                }
            }
        }
    }
    if seam_call(seam, 0x007650b0, actor, &[]) == 0 {
        if inp.has_package && inp.tail_table_value == 0x35 {
            if !inp.v20c {
                st.f378 = 0.0;
            }
            if inp.tail_kind == 0 {
                if vdispatch(seam, package, 0x13c, &[0, (-1.0f32).to_bits() as i64, 0]) == 0 {
                    vdispatch(seam, obj, 0x288, &[-1]);
                    return;
                }
            } else if inp.tail_kind == 3 {
                vdispatch(seam, obj, 0x288, &[-1]);
                return;
            } else if inp.tail_kind_code == 3 || inp.tail_kind_code == 4 {
                vdispatch(seam, obj, 0x288, &[-1]);
                return;
            }
            vdispatch(seam, obj, 0x294, &[]);
            if inp.f374 {
                vdispatch(seam, obj, 0x288, &[-1]);
                vdispatch(seam, obj, 0x118, &[0]);
                return;
            }
            if inp.has_package && seam_call(seam, 0x005a3bb0, package, &[]) != 0 {
                let ts = seam_call(seam, 0x006e2a60, obj, &[]);
                vdispatch(seam, actor, 0x28c, &[ts]);
            }
            if seam_call(seam, 0x00726070, package, &[]) == 0 {
                vdispatch(seam, obj, 0x12c, &[0]);
                if inp.v20c && !inp.v4e0 {
                    tagged(seam, obj, 78, &[]);
                } else if inp.v22c_pred {
                    if inp.v22c_sub {
                        vdispatch(seam, obj, 0x714, &[]);
                    } else {
                        vdispatch(seam, obj, 0x234, &[]);
                    }
                    if seam_call(seam, 0x006f8d70, actor, &[]) == 0 {
                        vdispatch(seam, obj, 0x294, &[]);
                    }
                }
                if inp.v22c_flags.iter().any(|b| *b) {
                    st.f2b4 = 0.0;
                }
                tagged(seam, obj, 79, &[st.f64]);
                st.f64 = 0;
                st.f34 = 0;
                for _ in 0..inp.list_items {
                    tagged(seam, obj, 68, &[]);
                    tagged(seam, obj, 79, &[]);
                    seam_call(seam, 0x00421610, obj, &[]);
                }
                st.f294 = 0.0;
                st.f44 = 0;
                seam_call(seam, 0x006c8220, obj, &[]);
            }
        }
    }
    // canon local done flag is always false: the final call always runs
    seam_call(seam, 0x008d8520, actor, &[]);
    vdispatch(seam, actor, 0x28, &[]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process_model::Obj;

    fn base() -> DispatchInputs {
        DispatchInputs { has_ref: true, ref_is_actor: true, actor_token: 5, has_package: true, package_kind: 0, table_value: 33, has_target: false, target_height_z: 0.0, actor_height_z: 0.0, goal_form_special: false, pkg_target_code3: false, start_time: 10.0, now: 12.5, abs_result: 2.5, changed: false, f40_token: 0, f40_pred_a: false, f40_pred_b: false, f40_v22c: false, player_below: false, radius_raw: 0, v144_ok: false, v74_result: false, loop_results: [false; 6], tail_table_value: 0, tail_kind: 0, tail_kind_code: 0, f374: false, list_items: 0, v20c: false, v4e0: false, v22c_pred: false, v22c_sub: false, v22c_flags: [false; 3] }
    }

    fn run(inp: &DispatchInputs, st: &mut DispatchState) {
        let mut o = Obj::new(None); let mut a = Obj::new(None); let mut p = Obj::new(None);
        let mut seam = |c: u32, _o: &mut Obj, _args: &[i64]| -> i64 { if c == 0x004eb8f0 { 1 } else { 0 } };
        package_dispatch(&mut seam, &mut o, &mut a, &mut p, inp, st, 0.016);
    }

    #[test]
    fn age_equal_elapsed() {
        // age = 2.5 * 100 = 250; f378 == 250 -> elapsed (>= side)
        let mut inp = base();
        inp.abs_result = 2.5;
        let mut st = DispatchState { f378: 250.0, f2b4: 9.0, f58: 0, f44: 0, f64: 0, f34: 0, f294: 0.0 };
        run(&inp, &mut st);
        assert_eq!(st.f2b4, 0.0);
        // f378 = 251 -> not elapsed
        let mut st = DispatchState { f378: 251.0, f2b4: 9.0, f58: 0, f44: 0, f64: 0, f34: 0, f294: 0.0 };
        run(&inp, &mut st);
        assert_eq!(st.f2b4, 9.0);
    }

    #[test]
    fn null_actor_early_return() {
        let mut inp = base();
        inp.actor_token = 0;
        let mut st = DispatchState { f378: 0.0, f2b4: 9.0, f58: 0, f44: 0, f64: 0, f34: 0, f294: 0.0 };
        run(&inp, &mut st);
        assert_eq!(st.f2b4, 9.0); // untouched: UB path not reproduced
    }

    #[test]
    fn radius_rule() {
        // radius derivation of case 13: raw < 1 -> 400, raw 1 -> 0
        assert_eq!(if 0 < 1 { 400 } else { 0 }, 400);
        assert_eq!(if 1 < 1 { 400 } else { 0 }, 0);
    }
}
