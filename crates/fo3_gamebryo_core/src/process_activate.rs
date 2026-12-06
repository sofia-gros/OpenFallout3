// Group K4: 0x0072c520. Derivations: MAPPING.md 2.4.
// Tags: none beyond addressed seams and virtual dispatches in this group.

use crate::process_model::{seam_call, vdispatch, Obj, Seam};

pub struct ActivateInputs {
    pub has_reference: bool,
    pub reference_deleted: bool,
    pub reference_disabled: bool,
    pub has_request: bool,
    pub request_form: i64,
    pub request_multiplier: i32,
    pub count_base: i32, // result of the global count seam for the form
    pub request_object_is_actor_form: bool, // request object v100
    pub object_base_form: i64,
    pub object_form_type: i64, // -1 when the object has no base form
    pub owner_from_extra: bool,
    pub has_marker: bool,      // reference marker accessor present
    pub delta_len: f32,
    pub delta_limit: f32,
    pub control_close: bool,   // control v144(actor, 0)
    pub stopped: bool,         // global stopped predicate on the actor
    pub actor_moving: bool,    // actor 0x006f8d70
    pub actor_anim_state: bool, // actor v214
    pub move_succeeds: bool,   // actor 0x006f8a70 result
}

pub struct ActivateState {
    pub has_request: bool,
    pub count: i64,
}

/// 0x0072c520: activate the stored reference (MAPPING 2.4).
pub fn activate_reference(seam: Seam, obj: &mut Obj, actor: &mut Obj, reference: &mut Obj, inp: &ActivateInputs, st: &mut ActivateState) {
    let _control = vdispatch(seam, obj, 0x278, &[]);
    if !inp.has_reference {
        vdispatch(seam, obj, 0x8c, &[]);
    }
    if !inp.has_reference || inp.reference_deleted || inp.reference_disabled {
        vdispatch(seam, obj, 0x284, &[1]);
        return;
    }
    if inp.has_request {
        // i32 multiplication in canon (MAPPING section 5)
        st.count = (inp.count_base * inp.request_multiplier) as i64;
        seam_call(seam, 0x0045bd90, obj, &[inp.request_form]);
        if !inp.has_reference && inp.request_form == inp.object_base_form {
            // Unreachable in canon (the reference check above returns first);
            // kept exactly as written there and recorded in MAPPING 2.4.
            vdispatch(seam, obj, 0x12c, &[]);
            return;
        }
        let allowed = if inp.has_marker {
            inp.delta_len <= inp.delta_limit
        } else {
            vdispatch(seam, obj, 0x144, &[0]) != 0 && inp.control_close
        };
        if allowed || inp.stopped {
            if !inp.actor_moving {
                vdispatch(seam, obj, 0x290, &[]);
            }
            if inp.stopped && !allowed {
                vdispatch(seam, obj, 0x12c, &[0]);
            } else {
                let mut object_present = false;
                if !inp.request_object_is_actor_form {
                    if inp.object_form_type == 0x2a {
                        seam_call(seam, 0x0078cd10, obj, &[0]);
                        object_present = true;
                    }
                    seam_call(seam, 0x0040ff30, obj, &[inp.owner_from_extra as i64]);
                    seam_call(seam, 0x00518df0, obj, &[0x4000]);
                    seam_call(seam, 0x004ee000, reference, &[0, inp.request_form, 1]);
                    object_present = true;
                } else {
                    object_present = true;
                    seam_call(seam, 0x00518df0, reference, &[0x4000]);
                    vdispatch(seam, reference, 0x17c, &[inp.request_form, 0, 1, 0, 0, 0, 0, 0, 1, 0]);
                }
                if object_present {
                    seam_call(seam, 0x006f6540, actor, &[st.count]);
                }
            }
            seam_call(seam, 0x0086ba60, obj, &[]);
            st.has_request = false;
        } else {
            if inp.actor_anim_state {
                vdispatch(seam, actor, 0x40c, &[]);
                return;
            }
            if inp.actor_moving {
                let ok = seam_call(seam, 0x006f8a70, actor, &[0]);
                if ok == 0 && !inp.move_succeeds {
                    return;
                }
            }
            if !inp.actor_moving {
                vdispatch(seam, obj, 0x34c, &[0x101, 1]);
            }
        }
    } else if !inp.actor_moving {
        vdispatch(seam, obj, 0x34c, &[0x101, 1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process_vtable_layout::HIGH_PROCESS;
    use std::cell::RefCell;

    fn base() -> (ActivateInputs, ActivateState) {
        (ActivateInputs {
            has_reference: true, reference_deleted: false, reference_disabled: false,
            has_request: true, request_form: 7, request_multiplier: 4, count_base: 3,
            request_object_is_actor_form: false, object_base_form: 0,
            object_form_type: -1, owner_from_extra: true, has_marker: true,
            delta_len: 50.0, delta_limit: 50.0, control_close: false,
            stopped: false, actor_moving: true, actor_anim_state: false,
            move_succeeds: true,
        }, ActivateState { has_request: true, count: 0 })
    }

    fn run(inp: &ActivateInputs, st: &mut ActivateState) -> Vec<(u32, Vec<i64>)> {
        let log = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 { log.borrow_mut().push((c, a.to_vec())); 1 };
        let mut obj = Obj::new(Some(&HIGH_PROCESS));
        let mut actor = Obj::new(Some(&HIGH_PROCESS));
        let mut reference = Obj::new(Some(&HIGH_PROCESS));
        activate_reference(&mut seam, &mut obj, &mut actor, &mut reference, inp, st);
        log.into_inner()
    }

    #[test]
    fn count_is_i32_product() {
        let (inp, mut st) = base();
        run(&inp, &mut st);
        assert_eq!(st.count, 12);
    }

    #[test]
    fn delta_equal_is_allowed() {
        let (inp, mut st) = base();
        let log = run(&inp, &mut st);
        // allowed branch reaches the apply seam with the count
        assert!(log.iter().any(|(c, a)| *c == 0x006f6540 && a[0] == 12));
        assert!(!st.has_request);
    }

    #[test]
    fn delta_over_is_not_allowed() {
        let (mut inp, mut st) = base();
        inp.delta_len = 51.0;
        let log = run(&inp, &mut st);
        assert!(!log.iter().any(|(c, _)| *c == 0x006f6540));
        assert!(st.has_request);
    }

    #[test]
    fn missing_reference_finishes() {
        let (mut inp, mut st) = base();
        inp.has_reference = false;
        let log = run(&inp, &mut st);
        // v284 dispatch: HIGH_PROCESS slot target for byte offset 0x284
        assert!(log.iter().any(|(_, a)| a.first() == Some(&1)));
    }

    #[test]
    fn type_2a_resolves_object() {
        let (mut inp, mut st) = base();
        inp.object_form_type = 0x2a;
        let log = run(&inp, &mut st);
        assert!(log.iter().any(|(c, _)| *c == 0x0078cd10));
        inp.object_form_type = 0x29;
        let log2 = run(&inp, &mut st);
        assert!(!log2.iter().any(|(c, _)| *c == 0x0078cd10));
    }
}
