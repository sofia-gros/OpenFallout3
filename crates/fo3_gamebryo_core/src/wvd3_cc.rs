// WV-D3 continuation: two routines (0x00722cc0, 0x0078f310).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const EFFECT_CALL: u32 = 0x006a_2e00;
pub const ACTOR_GET: u32 = 0xFFFF_013a;
pub const FORM_IS_SET: u32 = 0xFFFF_0139;
pub const CONVERT_VALUE: u32 = 0x0045_5190;
pub const LIST_APPEND4: u32 = 0x0049_fac0;

/// 0x00722cc0 - detach this owner's summoned effects: without
/// the actor (word at +0x60) or its result (the actor get,
/// modelled seam - called twice, as written), return false.
/// Walk the result's list (its head through the virtual at
/// byte offset 0x08; nodes are a premise list with item at
/// +0x00 and next index at +0x04, 0 = end): stop at a node with
/// neither next nor item. For each effect whose data (word at
/// +0x0c) leads to a form (word at +0x14) that is set
/// (modelled seam): when the effect is a summon effect
/// (premise flag) whose owner word (+0x4c) is this owner, clear
/// the owner and run the effect call (0x006a2e00 with 1),
/// marking the change. Return whether anything changed. The
/// identity of this owner is the premise this_id.
pub fn und_722cc0(
    seam: Seam,
    this: &Obj,
    actors: &mut [Obj],
    results: &mut [Obj],
    nodes: &[Obj],
    effects: &mut [Obj],
    datas: &[Obj],
    forms: &mut [Obj],
    is_summon: &[bool],
    this_id: i64,
) -> bool {
    let mut changed = false;
    let actor = this.word(0x60) as i64;
    if actor == 0 {
        return false;
    }
    if seam_call(seam, ACTOR_GET, &mut actors[(actor - 1) as usize], &[]) == 0 {
        return false;
    }
    let result = seam_call(seam, ACTOR_GET, &mut actors[(actor - 1) as usize], &[]);
    let mut node = vdispatch(seam, &mut results[(result - 1) as usize], 0x08, &[]);
    while node != 0 {
        let n = &nodes[(node - 1) as usize];
        let item = n.word(0x00) as i64;
        let next = n.word(0x04) as i64;
        if next == 0 && item == 0 {
            break;
        }
        if item != 0 {
            let data = effects[(item - 1) as usize].word(0x0c) as i64;
            if data != 0 {
                let form = datas[(data - 1) as usize].word(0x14) as i64;
                if form != 0 && seam_call(seam, FORM_IS_SET, &mut forms[(form - 1) as usize], &[]) != 0 {
                    if is_summon[(item - 1) as usize]
                        && effects[(item - 1) as usize].word(0x4c) as i64 == this_id
                    {
                        effects[(item - 1) as usize].set_word(0x4c, 0);
                        seam_call(seam, EFFECT_CALL, &mut effects[(item - 1) as usize], &[1]);
                        changed = true;
                    }
                }
            }
        }
        node = next;
    }
    changed
}

/// 0x0078f310 - collect actors by form id: convert the value
/// (0x00455190). For each actor (count word at +0x30) of the
/// premise array whose virtual at byte offset 0x100 passes:
/// when it has a target (word at +0x60), run the target's
/// virtuals at byte offsets 0x47c (with the value) and - when
/// the conversion produced a value - 0x65c (with it). Take the
/// actor's form (virtual at byte offset 0x2c8, called twice as
/// written); when the form's word at +0x0c equals the value
/// and the actor is not the excluded one, append the actor to
/// the result list (0x0049fac0; the list object is a premise,
/// allocated on first use in the original). Return whether the
/// result list received anything (the list itself in the
/// original).
pub fn und_78f310(
    seam: Seam,
    this: &Obj,
    heap: &mut Obj,
    actors: &mut [Obj],
    array: &[i64],
    forms: &[Obj],
    result_list: &mut Obj,
    value: i64,
    excluded: i64,
) -> bool {
    let mut any = false;
    let converted = seam_call(seam, CONVERT_VALUE, heap, &[value]);
    let count = this.word(0x30) as i64;
    let mut index = 0i64;
    while index < count {
        let a_id = array[index as usize];
        index += 1;
        if a_id == 0 {
            continue;
        }
        if vdispatch(seam, &mut actors[(a_id - 1) as usize], 0x100, &[]) == 0 {
            continue;
        }
        let target = actors[(a_id - 1) as usize].word(0x60) as i64;
        if target != 0 {
            vdispatch(seam, &mut actors[(target - 1) as usize], 0x47c, &[value]);
            if converted != 0 {
                vdispatch(seam, &mut actors[(target - 1) as usize], 0x65c, &[converted]);
            }
        }
        let form = vdispatch(seam, &mut actors[(a_id - 1) as usize], 0x2c8, &[]);
        if form != 0 {
            let form = vdispatch(seam, &mut actors[(a_id - 1) as usize], 0x2c8, &[]);
            if forms[(form - 1) as usize].word(0x0c) as i64 == value && excluded != a_id {
                seam_call(seam, LIST_APPEND4, result_list, &[a_id]);
                any = true;
            }
        }
    }
    any
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cc0_no_actor() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let this = Obj::new(None);
        let mut actors: Vec<Obj> = Vec::new();
        let mut results: Vec<Obj> = Vec::new();
        let nodes: Vec<Obj> = Vec::new();
        let mut effects: Vec<Obj> = Vec::new();
        let datas: Vec<Obj> = Vec::new();
        let mut forms: Vec<Obj> = Vec::new();
        let r = und_722cc0(&mut seam, &this, &mut actors, &mut results, &nodes, &mut effects, &datas, &mut forms, &[], 1);
        assert!(!r);
    }
}
