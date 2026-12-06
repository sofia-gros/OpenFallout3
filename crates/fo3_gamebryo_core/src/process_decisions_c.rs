// Group H2: decision bodies 0x007304f0, 0x00731cd0, 0x00730a80, 0x00731250.
// Derivations: MAPPING.md sections 2.3, 2.4, 2.7, 2.8.

use crate::process_model::{seam_call, vdispatch, Obj, Seam};

/// 0x007304f0: forward (a, b, c) first; then, when bit 0 of the table
/// entry's shifted flags word is clear, ensure the sub-object at 0x418
/// exists and initialise it with b.
/// `entry_flags_shifted` is the caller-read value (entry word at 0x44 >> 8).
pub fn ensure_subobject(seam: Seam, obj: &mut Obj, sub: &mut Obj, a: i64, b: i64, c: i64, entry_flags_shifted: i64) {
    seam_call(seam, 0x00749e60, obj, &[a, b, c]);
    if (entry_flags_shifted & 1) == 0 {
        if obj.word(0x418) == 0 {
            let token = seam_call(seam, 0x00723fa0, obj, &[]);
            obj.set_word(0x418, token as u32);
        }
        seam_call(seam, 0x00723fc0, sub, &[b]);
    }
}

/// Inputs for 0x00731cd0 whose values are global reads in the canon body.
pub struct IdleInputs {
    pub subject_is_player: bool,
    pub global_state: i64, // compared against 4
    pub relation_exists: bool,
    pub target_token: i64, // token written to the pending field when a target is set
}

/// 0x00731cd0: idle-target selection predicate chain (MAPPING 2.3).
/// Seam contract: the repeated manager call 0x00766020 first returns a
/// presence token, then (when present) the manager flags word.
/// Data-object predicates are issued on `subject` with their canon
/// addresses; the seam owner routes them to the data object.
pub fn select_idle_target(
    seam: Seam,
    subject: &mut Obj,
    mut target: Option<&mut Obj>,
    mode: i64,
    action: bool,
    required: bool,
    relation: bool,
    inputs: &IdleInputs,
) -> bool {
    let data = vdispatch(seam, subject, 0x1e4, &[]);
    let pred = vdispatch(seam, subject, 0x100, &[]);
    if pred == 0 || data == 0 {
        return false;
    }
    if inputs.subject_is_player && inputs.global_state == 4 {
        return false;
    }
    let state = vdispatch(seam, subject, 0x214, &[]);
    if state != 0 && state != 4 && state != 9 {
        return false;
    }
    let mut has_target = target.is_some();
    if subject.word(0xfc) == 5 && !has_target {
        return false;
    }
    if vdispatch(seam, subject, 0x234, &[]) != 0 || vdispatch(seam, subject, 0x230, &[]) != 0 {
        return false;
    }
    let mgr = seam_call(seam, 0x00766020, subject, &[]);
    if mgr != 0 {
        let flags = seam_call(seam, 0x00766020, subject, &[]);
        if (flags & 1) != 0 {
            return false;
        }
    }
    if seam_call(seam, 0x0045e180, subject, &[]) == 0 && !has_target && !inputs.subject_is_player && !required {
        return false;
    }
    if relation && has_target {
        if inputs.relation_exists {
            let ok = seam_call(seam, 0x005ae140, target.as_deref_mut().unwrap(), &[1]);
            if ok == 0 {
                has_target = false;
            }
        }
    }
    if has_target {
        let ok = seam_call(seam, 0x00701f00, subject, &[inputs.target_token]);
        if ok == 0 {
            has_target = false;
        }
    }
    if !has_target && seam_call(seam, 0x0045e240, subject, &[]) == 0 {
        if seam_call(seam, 0x006f7370, subject, &[]) == -1 || mode == 2 {
            let got = seam_call(seam, 0x00553d70, subject, &[]);
            if got != 0 {
                has_target = true;
            }
        }
    }
    if !has_target || seam_call(seam, 0x0045e1c0, subject, &[inputs.target_token]) != 0 {
        return false;
    }
    subject.set_word(0x348, inputs.target_token as u32);
    subject.set_word(0x420, mode as u32);
    vdispatch(seam, subject, 0x588, &[0]);
    if inputs.subject_is_player {
        if action {
            vdispatch(seam, subject, 0x700, &[inputs.target_token]);
        }
        subject.set_word(0x348, 0);
    } else {
        vdispatch(seam, subject, 0x60c, &[0x10]);
    }
    true
}

/// Inputs for 0x00730a80 whose values are global reads in the canon body.
pub struct PairInputs {
    pub player_blocked: bool, // player predicate call or player byte at 0x628
    pub trace_flag: bool,     // global byte compared in the last block
    pub global_float: f32,    // global float the distance is measured from
    pub limit_float: f32,     // global float limit for the distance
    pub p1_token: i64,
    pub p2_token: i64,
    pub player_token: i64,
    /// Float at byte offset 0x18 of the object returned by the 0x4fc
    /// dispatch (that object is not an Obj parameter of this draft).
    pub result_f18: f32,
}

/// 0x00730a80: pair-interaction predicate (MAPPING 2.4). `p1_is_p2` and
/// `p2_is_player` are identity comparisons supplied by the caller.
pub fn pair_predicate(
    seam: Seam,
    obj: &mut Obj,
    p1: &mut Obj,
    p2: &mut Obj,
    p1_is_p2: bool,
    p2_is_player: bool,
    inputs: &PairInputs,
) -> bool {
    if inputs.player_blocked {
        return false;
    }
    if vdispatch(seam, obj, 0x278, &[]) == 0 {
        return false;
    }
    if seam_call(seam, 0x006faf20, p1, &[]) == 0 || p1.word(0x19c) == 9 {
        return false;
    }
    if obj.f32_at(0x2a0) > 0.0
        || seam_call(seam, 0x006f73e0, p1, &[1]) != 0
        || p1_is_p2
        || p2_is_player
        || seam_call(seam, 0x006faf20, p2, &[]) == 0
        || vdispatch(seam, p2, 0x1d0, &[]) == 0
        || seam_call(seam, 0x006fc850, p2, &[inputs.p1_token]) == 0
    {
        return false;
    }
    seam_call(seam, 0x006f5580, p1, &[]);
    seam_call(seam, 0x006f5580, p2, &[]);
    let process_token = p2.word(0x60);
    if process_token == 0 {
        return false;
    }
    if vdispatch(seam, p2, 0x1f4, &[inputs.p2_token, inputs.p1_token]) == 0 {
        return false;
    }
    if inputs.trace_flag {
        let r = vdispatch(seam, obj, 0x4fc, &[inputs.p2_token, 0]);
        if r == 0 {
            return false;
        }
        let dist = inputs.global_float - inputs.result_f18;
        if !(dist < inputs.limit_float) {
            return false;
        }
    }
    true
}

/// 0x00731250: hub/target application (MAPPING 2.7).
/// Apply is the virtual at byte offset 0x44, Last at byte offset 0x294.
pub fn apply_to_target(seam: Seam, obj: &mut Obj, mut hub: Option<&mut Obj>, target: Option<&mut Obj>, hub_token: i64) {
    if let Some(t) = target {
        let sink = t.word(0x50);
        if sink != 0 {
            if let Some(h) = hub.as_deref_mut() {
                let lk = seam_call(seam, 0x0040ad00, h, &[0, 1]);
                seam_call(seam, 0x00518c40, t, &[hub_token, lk]);
            }
        }
        if t.word(0x4c) != 0 {
            let item = t.word(0x4c) as i64;
            vdispatch(seam, obj, 0x44, &[hub_token, item, 2, 1, 0, 1]);
            vdispatch(seam, obj, 0x580, &[1]);
        } else {
            obj.set_word(0x110, 1);
            if let Some(h) = hub.as_deref_mut() {
                let inner = vdispatch(seam, h, 0x1e4, &[]);
                if inner != 0 && seam_call(seam, 0x0045e180, h, &[]) == 0 {
                    vdispatch(seam, obj, 0x44, &[hub_token, 0, 2, 0, 1, 1]);
                }
            }
        }
        if t.word(0x54) != 0 {
            let item = t.word(0x54) as i64;
            vdispatch(seam, obj, 0x294, &[hub_token, item, 0, 0, 1, 1]);
        }
    }
    if let Some(h) = hub {
        seam_call(seam, 0x006f5b30, h, &[]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process_vtable_layout as layout;
    use std::cell::RefCell;

    #[test]
    fn subobject_flags_bit() {
        // (flags>>8)&1: values 0,2 -> create; 1,3 -> skip (MAPPING 2.8)
        for (v, expect_calls) in [(0i64, 2usize), (1, 0), (2, 2), (3, 0)] {
            let calls = RefCell::new(0usize);
            let mut seam = |_: u32, _: &mut Obj, _: &[i64]| -> i64 {
                *calls.borrow_mut() += 1;
                5
            };
            let mut obj = Obj::new(None);
            let mut sub = Obj::new(None);
            ensure_subobject(&mut seam, &mut obj, &mut sub, 0, 7, 0, v);
            assert_eq!(*calls.borrow(), 1 + expect_calls, "v={v}");
        }
    }

    fn idle_run(state: i64, mode: i64) -> bool {
        let hp = &layout::HIGH_PROCESS;
        let mut subject = Obj::new(Some(hp));
        let mut target = Obj::new(None);
        let mut seam = |callee: u32, _: &mut Obj, _: &[i64]| -> i64 {
            match callee {
                c if c == hp.slots[0x1e4 / 4] as u32 => 1, // data present
                c if c == hp.slots[0x100 / 4] as u32 => 1, // pred true
                c if c == hp.slots[0x214 / 4] as u32 => state,
                0x00766020 => 0,
                0x00701f00 => 1,
                0x0045e180 => 1,
                0x0045e240 => 1,
                0x0045e1c0 => 0,
                _ => 0,
            }
        };
        let inputs = IdleInputs { subject_is_player: false, global_state: 0, relation_exists: false, target_token: 9 };
        select_idle_target(&mut seam, &mut subject, Some(&mut target), mode, false, false, false, &inputs)
    }

    #[test]
    fn idle_state_gate() {
        // state 0/4/9 pass, 1/5 rejected (MAPPING 2.3)
        assert!(idle_run(0, 0));
        assert!(idle_run(4, 0));
        assert!(idle_run(9, 0));
        assert!(!idle_run(1, 0));
        assert!(!idle_run(5, 0));
    }

    #[test]
    fn pair_dist_equal_is_rejected() {
        // dist == limit -> !(dist < limit) -> false (MAPPING 2.4)
        let hp = &layout::HIGH_PROCESS;
        let mut obj = Obj::new(Some(hp));
        let mut p1 = Obj::new(None);
        let mut p2 = Obj::new(Some(hp));
        p2.set_word(0x60, 77);
        let mut seam = |callee: u32, _: &mut Obj, _: &[i64]| -> i64 {
            match callee {
                c if c == hp.slots[0x278 / 4] as u32 => 1,
                c if c == hp.slots[0x1d0 / 4] as u32 => 1,
                c if c == hp.slots[0x1f4 / 4] as u32 => 1,
                c if c == hp.slots[0x4fc / 4] as u32 => 55,
                0x006faf20 => 1,
                0x006fc850 => 1,
                _ => 0,
            }
        };
        let inputs = PairInputs {
            player_blocked: false, trace_flag: true,
            global_float: 10.0, limit_float: 4.0,
            p1_token: 1, p2_token: 2, player_token: 3, result_f18: 6.0,
        };
        // dist = 10 - 6 = 4 == limit -> rejected
        assert!(!pair_predicate(&mut seam, &mut obj, &mut p1, &mut p2, false, false, &inputs));
        let inputs2 = PairInputs { result_f18: 6.5, ..inputs };
        // dist = 3.5 < 4 -> accepted
        assert!(pair_predicate(&mut seam, &mut obj, &mut p1, &mut p2, false, false, &inputs2));
    }

    #[test]
    fn hub_branches() {
        // word(4c) present -> Apply(0x44) + slot 0x580; absent -> word(110)=1 path
        let hp = &layout::HIGH_PROCESS;
        let seen = RefCell::new(Vec::new());
        let mut obj = Obj::new(Some(hp));
        let mut hub = Obj::new(Some(hp));
        let mut target = Obj::new(None);
        target.set_word(0x4c, 123);
        {
            let mut seam = |callee: u32, _: &mut Obj, args: &[i64]| -> i64 {
                seen.borrow_mut().push((callee, args.to_vec()));
                0
            };
            apply_to_target(&mut seam, &mut obj, Some(&mut hub), Some(&mut target), 8);
        }
        let v = seen.borrow();
        assert!(v.iter().any(|(c, a)| *c == hp.slots[0x44 / 4] as u32 && a[2] == 2 && a[3] == 1));
        assert!(v.iter().any(|(c, _)| *c == hp.slots[0x580 / 4] as u32));
        assert!(v.iter().any(|(c, _)| *c == 0x006f5b30));
    }
}
