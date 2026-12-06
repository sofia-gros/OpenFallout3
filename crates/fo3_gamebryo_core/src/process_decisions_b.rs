// Group 9: sweep and follow bodies split from group 8 for the
// 400-line module limit.

use crate::process_model::{seam_call, vdispatch, Obj, Seam};

/// 0x0073ce10: radial sweep over a manager list (arena form).
/// Preamble: two dispatch queries on `a`, one manager call; then the list
/// walk: nodes whose item passes the byte-offset 0x100 query and the
/// active query get their time word (byte offset 0x20 of the object at
/// word 0x60) set to (now - 1.0_f32) and two manager seams. The list is
/// cleared twice and freed; the shared scratch list is cleared at the end.
pub fn radial_sweep(
    seam: Seam,
    obj: &mut Obj,
    arena: &crate::process_lists::Arena,
    list_head: i64,
    now: f32,
) {
    let saved_field = seam_call(seam, 0x0073ce10, obj, &[0]); // a->field 0x3c
    let r = vdispatch(seam, obj, 0x1f4, &[0]);
    let r2 = vdispatch(seam, obj, 0x1f4, &[r]);
    seam_call(seam, 0x0043c140, obj, &[saved_field, r2]);
    let mut cur = list_head;
    if cur > 0 {
        while cur > 0 {
            let item = arena.items.get(cur as usize).copied().unwrap_or(0);
            if item == 0 {
                break;
            }
            let mut reference = 0i64;
            if vdispatch(seam, obj, 0x100, &[item]) != 0 {
                reference = item;
            }
            cur = arena.nexts.get(cur as usize).copied().unwrap_or(0);
            if reference != 0 && seam_call(seam, 0x007650b0, obj, &[reference]) != 0 {
                seam_call(seam, 0x0073ce10, obj, &[reference, (now - 1.0_f32).to_bits() as i64]); // set time word
                let dest = seam_call(seam, 0x007650b0, obj, &[reference]);
                seam_call(seam, 0x0078bd00, obj, &[reference, dest]);
                seam_call(seam, 0x0078bce0, obj, &[reference, dest, 0, 0, 0]);
            }
        }
        seam_call(seam, 0x006c8220, obj, &[]);
        seam_call(seam, 0x006c8220, obj, &[]);
        seam_call(seam, 0x0086ba60, obj, &[list_head]);
    }
    seam_call(seam, 0x006c8220, obj, &[]);
}

/// 0x0073dd10: detection sweep. The near/far branch selects between the
/// direct seam and the manager seam with identical argument shapes; the
/// list walk then filters actors through the canon condition chain.
pub fn detection_sweep(
    seam: Seam,
    obj: &mut Obj,
    arena: &crate::process_lists::Arena,
    list_head: i64,
    subject_type_is_form: bool,
    near: bool,
    base_present: bool,
    base_gate: bool,
    request_flag: bool,
) {
    let mut base = 0i64;
    if subject_type_is_form {
        base = 1;
    }
    let _ = base;
    seam_call(seam, 0x0073dd10, obj, &[0]); // target IsActor query (result unused)
    if near {
        seam_call(seam, 0x004e48e0, obj, &[]);
    } else {
        seam_call(seam, 0x0043c140, obj, &[]);
    }
    let mut node = list_head;
    seam_call(seam, 0x006c8220, obj, &[]); // scratch list clear
    while node > 0 {
        let item = arena.items.get(node as usize).copied().unwrap_or(0);
        if item == 0 {
            break;
        }
        let mut actor = 0i64;
        if seam_call(seam, 0x0073dd10, obj, &[item, 1]) != 0 {
            actor = item;
        }
        node = arena.nexts.get(node as usize).copied().unwrap_or(0);
        if actor == 0 {
            continue;
        }
        let skip = seam_call(seam, 0x006f6ff0, obj, &[actor]) != 0
            || seam_call(seam, 0x0073dd10, obj, &[actor, 2]) == 9
            || seam_call(seam, 0x0073dd10, obj, &[actor, 3]) != 0;
        if skip {
            continue;
        }
        let is_v = vdispatch(seam, obj, 0x304, &[actor]) != 0;
        if is_v && request_flag {
            continue;
        }
        if is_v && base_present && !base_gate {
            continue;
        }
        if !is_v {
            seam_call(seam, 0x00710630, obj, &[actor, 0, 0, 0]);
        }
    }
    if list_head > 0 {
        seam_call(seam, 0x006c8220, obj, &[]);
        seam_call(seam, 0x0086ba60, obj, &[list_head]); // delete list
    }
}

/// 0x0072c020: follow/approach decision. All virtual queries are seams or
/// dispatches; the vector arithmetic (differences and squared lengths) is
/// reproduced exactly, including which comparisons use which squared value.
pub struct FollowInputs {
    pub ctx_present: bool,
    pub ctx_blocked: bool,
    pub owner_present: bool,
    pub owner_gate: bool,
    pub source_gate: bool,
    pub parent_present: bool,
    pub desired: [f32; 3],
    pub source_pos: [f32; 3],
    pub target_pos: [f32; 3],
    pub angle_diff_sq: f32,
    pub radius: f32,
    pub source_can_move: bool,
    pub source_alt: bool,
    pub dist_check: f32,
    pub target_disabled: bool,
    pub target_blocked: bool,
}

pub fn follow_decision(seam: Seam, obj: &mut Obj, input: &FollowInputs) {
    if !(input.ctx_present && !input.ctx_blocked) {
        return;
    }
    let proceed = (input.owner_present && input.owner_gate)
        || (input.source_gate && input.owner_present && (input.owner_gate || input.source_gate));
    if !proceed {
        return;
    }
    if !input.parent_present {
        return;
    }
    if input.target_blocked || input.target_disabled {
        vdispatch(seam, obj, 0x284, &[1]);
        if !input.source_can_move {
            vdispatch(seam, obj, 0x290, &[]);
        }
        return;
    }
    let ds = [
        input.desired[0] - input.source_pos[0],
        input.desired[1] - input.source_pos[1],
        input.desired[2] - input.source_pos[2],
    ];
    let dt = [
        input.desired[0] - input.target_pos[0],
        input.desired[1] - input.target_pos[1],
        input.desired[2] - input.target_pos[2],
    ];
    let sq = |v: [f32; 3]| v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    let pos_diff_sq = sq([
        input.target_pos[0] - input.source_pos[0],
        input.target_pos[1] - input.source_pos[1],
        input.target_pos[2] - input.source_pos[2],
    ]);
    let radius_sq = input.radius * input.radius;
    if input.source_can_move {
        let source_sq = sq(ds);
        if sq(dt) > source_sq || pos_diff_sq < radius_sq {
            vdispatch(seam, obj, 0x290, &[]);
            if input.dist_check > input.radius + seam_call(seam, 0x0072c020, obj, &[]) as f32 {
                vdispatch(seam, obj, 0x284, &[-1]);
            }
        }
    } else if !input.source_alt && input.angle_diff_sq > radius_sq {
        vdispatch(seam, obj, 0x348, &[(input.angle_diff_sq.sqrt()).to_bits() as i64, input.radius.to_bits() as i64]);
        seam_call(seam, 0x006f8ca0, obj, &[]);
        seam_call(seam, 0x006f8a70, obj, &[]);
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detection_empty_list() {
        let mut seam = |_: u32, _: &mut Obj, _: &[i64]| -> i64 { 0 };
        let mut obj = Obj::new(None);
        let arena = crate::process_lists::Arena::new(vec![0], vec![0]);
        detection_sweep(&mut seam, &mut obj, &arena, 0, false, true, false, false, false);
    }

    #[test]
    fn follow_early_return_without_ctx() {
        let calls = std::cell::RefCell::new(0);
        let mut seam = |_: u32, _: &mut Obj, _: &[i64]| -> i64 {
            *calls.borrow_mut() += 1;
            0
        };
        let mut obj = Obj::new(None);
        let input = FollowInputs {
            ctx_present: false, ctx_blocked: false, owner_present: true, owner_gate: true,
            source_gate: false, parent_present: true, desired: [0.0; 3], source_pos: [0.0; 3],
            target_pos: [0.0; 3], angle_diff_sq: 0.0, radius: 1.0, source_can_move: false,
            source_alt: false, dist_check: 0.0, target_disabled: false, target_blocked: false,
        };
        follow_decision(&mut seam, &mut obj, &input);
        assert_eq!(*calls.borrow(), 0);
    }
}
