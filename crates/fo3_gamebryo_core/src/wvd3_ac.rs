// WV-D3 bundle A continued: the scale-apply routine (0x00722a10)
// and the stop-all-effects routine (0x007224c0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

/// Lookup result fetch.
pub const LOOKUP_RESULT: u32 = 0x0040_ddb0;
/// Changes manager, entry fetch, entry teardown, form fetch.
pub const CHANGES_OF: u32 = 0x0047_e090;
pub const ENTRY_OF: u32 = 0x0048_3eb0;
pub const ENTRY_TEARDOWN: u32 = 0x0047_fd30;
pub const FORM_BY_ID: u32 = 0x0050_8e40;
pub const HEAP_FREE: u32 = 0x0086_ba60;
/// Effect stop on a magic item.
pub const ITEM_STOP: u32 = 0x0040_6400;
/// Named seams: the item type, the second list owner, the
/// enchantment projection and the spell projection.
pub const ITEM_TYPE: u32 = 0xFFFF_00eb;
pub const LIST2_OF: u32 = 0xFFFF_00ea;
pub const ENCH_OF: u32 = 0xFFFF_00ec;
pub const SPELL_OF: u32 = 0xFFFF_00e9;

/// 0x00722a10 - compute and apply the owner's scale: when the two
/// global premises allow it (flag byte set and count at least 2),
/// fetch the lookup result (0x0040ddb0, called for the check and
/// again for the value); when present, call the owner's virtual at
/// byte offset 0x380 with (1, the result's float at +0x0c) and
/// return. Otherwise start scale = multiplier = 1.0; when the child
/// (owner word at +0x60) exists and its word at +0x28 is zero:
/// scale = the child's virtual at byte offset 0x5a4, multiplier =
/// the child's float at +0x3e4, and call the child's virtual at
/// byte offset 0x608. Multiply scale by multiplier; when the owner
/// is the player premise, also multiply by the premise global
/// float. Apply through the owner's virtual at byte offset 0x410.
#[allow(clippy::too_many_arguments)]
pub fn und_722a10(
    seam: Seam,
    owner: &mut Obj,
    lookup: &mut Obj,
    result: &Obj,
    childs: &mut [Obj],
    flag: bool,
    count: i64,
    is_player: bool,
    global_float: f32,
) {
    if flag && count >= 2 {
        let r = seam_call(seam, LOOKUP_RESULT, lookup, &[]);
        if r != 0 {
            let r2 = seam_call(seam, LOOKUP_RESULT, lookup, &[]);
            let value = result.f32_at(0x0c);
            let _ = r2;
            vdispatch(seam, owner, 0x380, &[1, value.to_bits() as i64]);
            return;
        }
    }
    let mut scale = 1.0f32;
    let mut multiplier = 1.0f32;
    let child_id = owner.word(0x60) as i64;
    if child_id != 0 {
        let child = &mut childs[(child_id - 1) as usize];
        if child.word(0x28) == 0 {
            scale = f32::from_bits(vdispatch(seam, child, 0x5a4, &[]) as u32);
            multiplier = child.f32_at(0x3e4);
            vdispatch(seam, child, 0x608, &[]);
        }
    }
    scale *= multiplier;
    if is_player {
        scale = global_float * scale;
    }
    vdispatch(seam, owner, 0x410, &[scale.to_bits() as i64]);
}

/// Stop one magic form's embedded item (at form +0x18): when its
/// type (named seam) is 1, 4 or 10, stop it (0x00406400 with 0).
fn stop_effect(seam: Seam, forms: &mut [Obj], form_id: i64) {
    let ty = seam_call(seam, ITEM_TYPE, &mut forms[(form_id - 1) as usize], &[0x18]);
    if ty == 1 || ty == 4 || ty == 10 {
        seam_call(seam, ITEM_STOP, &mut forms[(form_id - 1) as usize], &[0x18, 0]);
    }
}

/// Stop every item of a node chain (form id at +0x00, next
/// index+1 at +0x04).
fn stop_all(seam: Seam, nodes: &[Obj], forms: &mut [Obj], mut idx: i64) {
    while idx != 0 {
        let node = &nodes[(idx - 1) as usize];
        let form_id = node.word(0x00) as i64;
        if form_id != 0 {
            stop_effect(seam, forms, form_id);
        }
        idx = node.word(0x04) as i64;
    }
}

/// 0x007224c0 - stop all effects: stop the first list's items
/// (list_a), then - when the actor's second list owner (named
/// seam) exists - its items (list_b). Fetch the changes manager
/// (0x0047e090); for each of the five premise slot ids: fetch the
/// entry (0x00483eb0 with (slot, 0)); the entry's form (at +0x08)
/// may carry an enchantment (named seam); when it does, stop the
/// enchantment's embedded item directly (0x00406400 with 0 on the
/// item at +0x18); delete the entry when present (teardown
/// 0x0047fd30, then free 0x0086ba60). Finally fetch form 0x13
/// (0x00508e40); when it is a spell (named seam), stop its embedded
/// item through the type-checked path.
#[allow(clippy::too_many_arguments)]
pub fn und_7224c0(
    seam: Seam,
    actor: &mut Obj,
    heap: &mut Obj,
    changes: &mut Obj,
    list_a: &[Obj],
    list_b: &[Obj],
    forms: &mut [Obj],
    entries: &mut [Obj],
    slots: [i64; 5],
) {
    stop_all(seam, list_a, forms, if list_a.is_empty() { 0 } else { 1 });
    let list2 = seam_call(seam, LIST2_OF, actor, &[]);
    if list2 != 0 {
        stop_all(seam, list_b, forms, list2);
    }
    seam_call(seam, CHANGES_OF, actor, &[]);
    for slot in slots {
        let entry_id = seam_call(seam, ENTRY_OF, changes, &[slot, 0]);
        if entry_id != 0 {
            let form_id = entries[(entry_id - 1) as usize].word(0x08) as i64;
            if form_id != 0 {
                let ench = seam_call(seam, ENCH_OF, actor, &[form_id]);
                if ench != 0 {
                    seam_call(seam, ITEM_STOP, &mut forms[(ench - 1) as usize], &[0x18, 0]);
                }
            }
            seam_call(seam, ENTRY_TEARDOWN, &mut entries[(entry_id - 1) as usize], &[]);
            seam_call(seam, HEAP_FREE, heap, &[entry_id]);
        }
    }
    let form = seam_call(seam, FORM_BY_ID, actor, &[0x13]);
    if form != 0 {
        let spell = seam_call(seam, SPELL_OF, actor, &[form]);
        if spell != 0 {
            stop_effect(seam, forms, spell);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_default() {
        let mut seam = |_c: u32, _o: &mut Obj, a: &[i64]| -> i64 {
            if a.is_empty() { 0 } else { a[0] }
        };
        let mut owner = Obj::new(None);
        let mut lookup = Obj::new(None);
        let result = Obj::new(None);
        let mut childs: Vec<Obj> = Vec::new();
        und_722a10(&mut seam, &mut owner, &mut lookup, &result, &mut childs, false, 0, false, 1.0);
    }
}
