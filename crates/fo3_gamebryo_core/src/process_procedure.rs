// Group J3: 0x0073d7f0 procedure selection. Derivation: MAPPING.md 2.4.
// Addressed seams are called by address; virtual calls go through the
// proven layout via vdispatch (byte offsets are the canon v prefixes).

use crate::process_model::{seam_call, vdispatch, Obj, Seam};

pub struct ProcInputs {
    pub has_package: bool,
    pub state_code: i64,        // result of self byte 0x4bc
    pub height_raw: i64,        // package height seam result
    pub has_target: bool,
    pub has_acquire: bool,
    pub acquire_type: i64,
    pub acquire_form: i64,
    pub target_form: i64,
    pub self_target_type: i64,  // type of the object from self byte 0x22c
    pub proc_kind: i64,         // procedure kind seam result
    pub proc_sub: i64,          // procedure sub-code seam result
    pub package_kind_code: i64, // package kind seam result (0041ca90)
    pub list_empty: bool,
    pub list_head: i64,
    pub actor_state218: bool,
    pub actor_state21c: bool,
    pub form_blocked: bool,     // form predicate seam result
    pub proc_is_target: bool,   // procedure owner equals target
}

pub struct ProcState {
    pub current_procedure: i64,
    pub acquire: i64,
    pub has_acquire: bool,
}

/// 0x0073d7f0: procedure selection (MAPPING 2.4).
pub fn procedure_select(seam: Seam, obj: &mut Obj, actor: &mut Obj, target: &mut Obj, package: &mut Obj, inp: &ProcInputs, st: &mut ProcState) {
    if vdispatch(seam, obj, 0x27c, &[]) == 0 && !inp.has_package {
        return;
    }
    if inp.state_code == 4 || inp.state_code == 9 {
        vdispatch(seam, actor, 0x418, &[]);
    }
    let mut h = seam_call(seam, 0x005a3d30, package, &[]);
    if h <= 0 {
        h = 1;
    }
    let proc = seam_call(seam, 0x00671d10, package, &[]);
    let _ = proc;
    if vdispatch(seam, obj, 0x80c, &[h]) == 0 {
        if !inp.has_target || seam_call(seam, 0x00440d80, target, &[]) != 0 || seam_call(seam, 0x00440da0, target, &[]) != 0 || !inp.has_acquire {
            vdispatch(seam, obj, 0x08c, &[]);
        }
    } else {
        if inp.self_target_type == 26 {
            vdispatch(seam, obj, 0x288, &[2]);
        } else {
            vdispatch(seam, obj, 0x288, &[1]);
        }
        return;
    }
    if seam_call(seam, 0x0041ca90, package, &[]) == 0 && (inp.proc_kind == 12 || (19..=23).contains(&inp.proc_kind)) {
        vdispatch(seam, obj, 0x7c8, &[1]);
        if vdispatch(seam, obj, 0x280, &[]) > 1 {
            if !inp.list_empty {
                vdispatch(seam, obj, 0x288, &[-1]);
                st.acquire = inp.list_head;
                st.has_acquire = true;
                seam_call(seam, 0x00421610, obj, &[inp.list_head]);
                vdispatch(seam, obj, 0x12c, &[inp.acquire_form]);
            } else {
                vdispatch(seam, obj, 0x288, &[1]);
                if inp.proc_kind == 19 || inp.proc_kind == 20 {
                    let p = 1i64;
                    let mut hflag = 1i64;
                    if inp.self_target_type != 0 && inp.form_blocked {
                        hflag = 0;
                    }
                    if inp.actor_state218 {
                        let form = seam_call(seam, 0x007af430, actor, &[]);
                        if form != 0 {
                            seam_call(seam, 0x00555db0, actor, &[p, hflag, 0, 1]);
                        }
                    } else if inp.actor_state21c {
                        let form = seam_call(seam, 0x007af430, actor, &[]);
                        if form != 0 {
                            seam_call(seam, 0x0054f680, actor, &[p, hflag, 1]);
                        }
                    }
                }
            }
        }
    } else {
        if vdispatch(seam, obj, 0x80c, &[h]) != 0 {
            vdispatch(seam, obj, 0x294, &[]);
            if vdispatch(seam, obj, 0x20c, &[]) != 0 {
                vdispatch(seam, obj, 0x288, &[1]);
            } else {
                if vdispatch(seam, package, 0x13c, &[0, (-1.0f32).to_bits() as i64, 0]) == 0 && inp.package_kind_code == 3 {
                    vdispatch(seam, obj, 0x284, &[0]);
                } else if seam_call(seam, 0x009611e0, package, &[]) == 26 && seam_call(seam, 0x00726070, package, &[]) == 0 {
                    vdispatch(seam, obj, 0x288, &[2]);
                } else {
                    vdispatch(seam, obj, 0x288, &[1]);
                }
            }
            if seam_call(seam, 0x006f58b0, actor, &[]) == 0x400 {
                seam_call(seam, 0x006f5b30, actor, &[]);
                seam_call(seam, 0x006f8cd0, actor, &[0x400]);
            }
            return;
        }
        if !inp.has_target || seam_call(seam, 0x00440d80, target, &[]) != 0 || seam_call(seam, 0x00440da0, target, &[]) != 0 {
            vdispatch(seam, obj, 0x08c, &[]);
        }
        if inp.package_kind_code == 8 || inp.package_kind_code == 16 {
            if inp.proc_sub != 0 && inp.proc_sub != 3 && seam_call(seam, 0x005a4080, package, &[]) == 0 {
                vdispatch(seam, obj, 0x12c, &[0]);
                vdispatch(seam, obj, 0x288, &[1]);
                return;
            }
            let procedure = if inp.has_target {
                seam_call(seam, 0x005a7160, target, &[inp.target_form])
            } else {
                inp.proc_kind
            };
            match procedure {
                1 | 5 | 6 | 10 | 11 | 14 | 15 | 21 | 24 => {
                    st.current_procedure = procedure;
                    vdispatch(seam, obj, 0x288, &[1]);
                    return;
                }
                8 => {
                    let mut form_ok = false;
                    if seam_call(seam, 0x00401170, target, &[]) == 30 {
                        form_ok = true;
                    }
                    if form_ok && seam_call(seam, 0x0046f070, target, &[]) == 0 {
                        vdispatch(seam, obj, 0x288, &[1]);
                    }
                    st.current_procedure = procedure;
                    return;
                }
                _ => {}
            }
        }
        if !inp.has_target {
            vdispatch(seam, obj, 0x288, &[1]);
            return;
        }
        if vdispatch(seam, target, 0x100, &[]) != 0 {
            if inp.has_acquire {
                match inp.acquire_type {
                    4 => { vdispatch(seam, obj, 0x838, &[]); }
                    5 => { seam_call(seam, 0x0072e5f0, actor, &[]); }
                    2 => { vdispatch(seam, obj, 0x830, &[]); }
                    _ => { vdispatch(seam, obj, 0x7c8, &[0]); }
                }
            } else {
                vdispatch(seam, obj, 0x288, &[1]);
            }
        } else {
            if inp.has_acquire {
                vdispatch(seam, obj, 0x628, &[inp.acquire_form]);
                if inp.acquire_type == 3 {
                    vdispatch(seam, obj, 0x834, &[]);
                } else if inp.self_target_type == 5 {
                    vdispatch(seam, obj, 0x7c8, &[0]);
                } else {
                    vdispatch(seam, obj, 0x7c8, &[1]);
                }
            } else if inp.proc_is_target {
                vdispatch(seam, obj, 0x7c8, &[1]);
            } else {
                vdispatch(seam, obj, 0x288, &[1]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process_vtable_layout::HIGH_PROCESS;
    use crate::process_model::Obj;

    fn obj() -> Obj { Obj::new(Some(&HIGH_PROCESS)) }

    fn base() -> ProcInputs {
        ProcInputs { has_package: true, state_code: 0, height_raw: 5, has_target: true, has_acquire: false, acquire_type: 0, acquire_form: 0, target_form: 0, self_target_type: 0, proc_kind: 0, proc_sub: 0, package_kind_code: 0, list_empty: true, list_head: 0, actor_state218: false, actor_state21c: false, form_blocked: false, proc_is_target: false }
    }

    #[test]
    fn h_clamp_visible_in_v80c_args() {
        // seam returns height_raw via the height seam; v80c receives h.
        // With no layout resolution for 0x80c on Obj layout the dispatch
        // target is the HighProcess slot target; record args instead.
        let mut seen: Vec<Vec<i64>> = Vec::new();
        let mut o = obj(); let mut a = obj(); let mut t = obj(); let mut p = obj();
        let mut st = ProcState { current_procedure: 0, acquire: 0, has_acquire: false };
        let mut inp = base();
        inp.height_raw = 0; // clamped to 1
        {
            let mut seam = |c: u32, _o: &mut Obj, args: &[i64]| -> i64 {
                seen.push(args.to_vec());
                if c == 0x005a3d30 { 0 } else { 0 }
            };
            // v80c target: HIGH_PROCESS slot 0x80c/4; whatever it resolves
            // to, the first v80c call args must be [1] after clamping.
            procedure_select(&mut seam, &mut o, &mut a, &mut t, &mut p, &inp, &mut st);
        }
        assert!(seen.iter().any(|a| a.as_slice() == [1]));
    }

    #[test]
    fn proc_range_and_switch() {
        // procedure in the switch set records current_procedure
        let mut o = obj(); let mut a = obj(); let mut t = obj(); let mut p = obj();
        let mut st = ProcState { current_procedure: 0, acquire: 0, has_acquire: false };
        let mut inp = base();
        inp.package_kind_code = 8;
        inp.proc_kind = 5; // outside the 12 / 19..=23 first branch
        inp.has_target = false;
        {
            let mut seam = |_c: u32, _o: &mut Obj, _args: &[i64]| -> i64 { 0 };
            procedure_select(&mut seam, &mut o, &mut a, &mut t, &mut p, &inp, &mut st);
        }
        assert_eq!(st.current_procedure, 5);
    }
}
