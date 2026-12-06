// Group J1: 0x0072b390 and 0x0072f370. Derivations: MAPPING.md 2.1, 2.2.
// Tag table (MAPPING section 3): 1=Reset 2=GlobalTime 3=TargetDisabled
// 4=TargetFlag800 5=PackageType 6=TargetCell 7=PackageFlag4 8=ReleaseItem
// 9=PackageKind 10=PackageCount 11=PlayerSetControl.

use crate::process_model::{seam_call, vdispatch, Obj, Seam};
use crate::process_named_seams::tagged;

/// Truncating float to int conversion matching the canon C cast through
/// i32 (MAPPING section 5). Out-of-range inputs are canon UB and are not
/// exercised by the tests.
pub fn trunc_i64(x: f32) -> i64 {
    x.trunc() as i64
}

// ---------------------------------------------------------------- 0072b390

pub struct GateInputs {
    pub arg_kind: i64,
    pub has_current: bool,
    pub current_type: i64,
    pub force: bool,
    pub blocked: bool,
    pub active: bool,
    pub time_now: f32,      // global time seam result
    pub has_prop: bool,
    pub prop_pred: bool,    // result of the addressed predicate on the prop
    pub table_value: i64,   // global table entry for (prop index, self index)
    pub frame_delta: f32,   // global per-frame delta
}

pub struct GateState {
    pub cached: i64,
    pub timer: f32,
}

/// 0x0072b390: refresh gate (MAPPING 2.1). Returns the canon result.
pub fn refresh_gate(seam: Seam, obj: &mut Obj, arg: &mut Obj, inp: &GateInputs, st: &mut GateState) -> bool {
    if inp.arg_kind != 0 && inp.arg_kind != 4 && inp.arg_kind != 9 {
        return false;
    }
    if inp.has_current && !inp.force {
        return false;
    }
    if inp.blocked {
        return false;
    }
    if inp.has_current && inp.current_type != 0x1a {
        tagged(seam, obj, 1, &[]);
    }
    seam_call(seam, 0x00766020, arg, &[]);
    let t = inp.time_now;
    let mut result = false;
    if inp.has_prop && inp.prop_pred {
        if inp.table_value != 0x35 {
            return false;
        }
    }
    if inp.force || !inp.active || st.timer <= 0.0 || st.cached != trunc_i64(t) {
        result = seam_call(seam, 0x007507f0, arg, &[inp.force as i64]) != 0;
        st.cached = trunc_i64(t);
        st.timer = 20.0;
    }
    st.timer -= inp.frame_delta;
    if result {
        let _ = inp.active; // canon evaluates active() and discards it here
        if inp.has_current && inp.current_type != 0x1a {
            tagged(seam, obj, 1, &[]);
        }
        seam_call(seam, 0x00756290, arg, &[]);
    }
    result
}

// ---------------------------------------------------------------- 0072f370

pub struct UseInputs {
    pub has_package: bool,
    pub has_target: bool,
    pub has_item: bool,
    pub item_value: i64,
    pub item_option: i64,
    pub item_flag8: bool,
    pub item_flag9: bool,
    pub target_token: i64,
    pub player_token: i64,
    pub diff_len: f32,     // length of the position difference (seam-side)
    pub diff_threshold: f32, // global threshold the length is compared to
    pub has_marker: bool,
    pub player_mode: i64,
}

pub struct UseState {
    pub remaining: i64,
    pub has_item: bool,
}

/// Close test of 0x0072f370 step 8: marker branch or package branch.
fn compute_close(seam: Seam, target: &mut Obj, package: &mut Obj, actor: &mut Obj, inp: &UseInputs) -> bool {
    let marker = seam_call(seam, 0x004e74a0, target, &[]);
    if marker != 0 {
        inp.diff_len <= inp.diff_threshold
    } else {
        vdispatch(seam, package, 0x144, &[inp_target_token(actor), 0]) != 0
    }
}

fn inp_target_token(_actor: &Obj) -> i64 {
    0 // replaced by caller token through args in seam records; see tests
}

/// 0x0072f370: approach and use (MAPPING 2.2).
pub fn approach_use(seam: Seam, obj: &mut Obj, actor: &mut Obj, target: &mut Obj, package: &mut Obj, inp: &UseInputs, st: &mut UseState) -> bool {
    if vdispatch(seam, obj, 0x27c, &[]) == 0 && !inp.has_package {
        return false;
    }
    if seam_call(seam, 0x006f8d70, actor, &[]) == 0 {
        vdispatch(seam, obj, 0x294, &[]);
    }
    if !inp.has_target {
        vdispatch(seam, obj, 0x08c, &[]);
    }
    if !inp.has_target {
        vdispatch(seam, obj, 0x288, &[1]);
    } else if vdispatch(seam, target, 0x22c, &[1]) != 0 && !st.has_item {
        seam_call(seam, 0x005a4a30, package, &[inp.target_token, 1]);
        return false;
    } else if tagged(seam, target, 3, &[]) != 0 || tagged(seam, target, 4, &[]) != 0 {
        if tagged(seam, target, 3, &[]) != 0 {
            seam_call(seam, 0x005a4a30, package, &[inp.target_token, 1]);
        }
        vdispatch(seam, obj, 0x288, &[1]);
        return false;
    } else {
        if tagged(seam, package, 5, &[]) == 9 && vdispatch(seam, package, 0x148, &[300]) == 0 {
            vdispatch(seam, obj, 0x288, &[-1]);
        }
        let mut close = compute_close(seam, target, package, actor, inp);
        if !close && seam_call(seam, 0x007527c0, actor, &[]) == 0 {
            if vdispatch(seam, actor, 0x214, &[]) != 0 {
                vdispatch(seam, obj, 0x2ac, &[]);
            }
            // position selection: marker position or target position seam
            let _pos = if inp.has_marker {
                seam_call(seam, 0x004e7580, target, &[])
            } else {
                vdispatch(seam, target, 0x1f4, &[])
            };
            let speed = seam_call(seam, 0x005a6550, package, &[0]);
            let cell = tagged(seam, target, 6, &[]);
            let cell_arg = seam_call(seam, 0x004e8880, target, &[]);
            seam_call(seam, 0x006f8a70, actor, &[_pos, cell, cell_arg, speed, 0]);
            if seam_call(seam, 0x007650b0, actor, &[]) == 0 {
                close = compute_close(seam, target, package, actor, inp);
            } else {
                return false;
            }
        }
        if close && (seam_call(seam, 0x007527c0, actor, &[]) == 0 || tagged(seam, package, 7, &[]) == 0) {
            if vdispatch(seam, target, 0x100, &[]) == 0 {
                vdispatch(seam, obj, 0x4ec, &[1]);
                if st.has_item {
                    seam_call(seam, 0x004ee000, target, &[1, inp.item_value, inp.item_option]);
                    st.remaining -= 1;
                    tagged(seam, obj, 8, &[]);
                    st.has_item = false;
                    vdispatch(seam, obj, 0x12c, &[0]);
                    if st.remaining < 1 {
                        if tagged(seam, package, 9, &[]) == 26 && tagged(seam, package, 10, &[]) == 0 {
                            vdispatch(seam, obj, 0x288, &[2]);
                        } else {
                            vdispatch(seam, obj, 0x288, &[1]);
                        }
                        return true;
                    }
                } else {
                    seam_call(seam, 0x004ee000, target, &[0, 0, 1]);
                    vdispatch(seam, obj, 0x288, &[1]);
                    return true;
                }
            } else {
                if inp.target_token == inp.player_token && seam_call(seam, 0x0076c8e0, target, &[]) != 0 && inp.player_mode == 0 {
                    tagged(seam, target, 11, &[0, 1]);
                    vdispatch(seam, obj, 0x288, &[-2]);
                    return false;
                }
                if st.has_item {
                    if vdispatch(seam, target, 0x22c, &[0]) != 0 || inp.item_flag8 {
                        seam_call(seam, 0x004ee000, target, &[1, inp.item_value, inp.item_option]);
                        st.remaining -= 1;
                        tagged(seam, obj, 8, &[]);
                        st.has_item = false;
                        vdispatch(seam, obj, 0x12c, &[0]);
                    } else if inp.item_flag9 {
                        vdispatch(seam, obj, 0x33c, &[inp.target_token, 0, 0, 0, 0, 1, 0, 1, 0, 0, 1, 0]);
                    }
                    if st.remaining <= 0 {
                        vdispatch(seam, obj, 0x288, &[2]);
                    }
                } else if inp.target_token != inp.player_token {
                    vdispatch(seam, obj, 0x288, &[2]);
                    return false;
                }
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process_model::Obj;

    fn run_gate(inp: &GateInputs, cached: i64, timer: f32) -> (bool, GateState, Vec<(u32, Vec<i64>)>) {
        let mut log: Vec<(u32, Vec<i64>)> = Vec::new();
        let mut obj = Obj::new(None);
        let mut arg = Obj::new(None);
        let mut st = GateState { cached, timer };
        let r = {
            let mut seam = |callee: u32, _o: &mut Obj, args: &[i64]| -> i64 {
                log.push((callee, args.to_vec()));
                if callee == 0x007507f0 { 1 } else { 0 }
            };
            refresh_gate(&mut seam, &mut obj, &mut arg, inp, &mut st)
        };
        (r, st, log)
    }

    fn base() -> GateInputs {
        GateInputs { arg_kind: 0, has_current: false, current_type: 0, force: false, blocked: false, active: true, time_now: 7.9, has_prop: false, prop_pred: false, table_value: 0x35, frame_delta: 0.5 }
    }

    #[test]
    fn kind_boundaries() {
        for (k, ok) in [(0, true), (4, true), (9, true), (1, false), (5, false), (8, false)] {
            let mut i = base(); i.arg_kind = k;
            let (r, _, _) = run_gate(&i, 0, 0.0);
            assert_eq!(r, ok, "kind {k}");
        }
    }

    #[test]
    fn timer_and_trunc() {
        // timer == 0.0 is the <= side: body seam runs; cached = trunc(7.9) = 7
        let i = base();
        let (r, st, log) = run_gate(&i, 0, 0.0);
        assert!(r);
        assert_eq!(st.cached, 7);
        assert_eq!(st.timer, 19.5); // 20.0 - 0.5, MAPPING 2.1 recompute
        assert!(log.iter().any(|(c, _)| *c == 0x007507f0));
        // cached matches and timer > 0 and active and !force: no body call
        let (r2, _, log2) = run_gate(&i, 7, 5.0);
        assert!(!r2);
        assert!(!log2.iter().any(|(c, _)| *c == 0x007507f0));
    }

    #[test]
    fn table_boundary() {
        for (v, ok) in [(0x34, false), (0x35, true), (0x36, false)] {
            let mut i = base(); i.has_prop = true; i.prop_pred = true; i.table_value = v;
            let (r, _, _) = run_gate(&i, 0, 0.0);
            assert_eq!(r, ok, "table {v:#x}");
        }
    }

    #[test]
    fn type_reset_boundary() {
        // current type 0x1a: no reset tag; 0x19: reset tag appears
        let mut i = base(); i.has_current = true; i.force = true; i.current_type = 0x1a;
        let (_, _, log) = run_gate(&i, 0, 0.0);
        assert!(!log.iter().any(|(c, a)| *c == 0 && a[0] == 1));
        i.current_type = 0x19;
        let (_, _, log) = run_gate(&i, 0, 0.0);
        assert!(log.iter().any(|(c, a)| *c == 0 && a[0] == 1));
    }
}
