// WV-D3 bundle A continued: the spell-list rebuild/apply routine
// (0x00722110). The caster operations and the request-object
// projections are named seams.

use crate::wvd_model::{seam_call, Obj, Seam};

pub const HEAP_FREE: u32 = 0x0086_ba60;
/// Manager fetch and per-index request.
pub const MGR_OF: u32 = 0x0047_e090;
pub const MGR_REQUEST: u32 = 0x0048_3eb0;
/// Form fetch by id.
pub const FORM_BY_ID: u32 = 0x0050_8e40;
/// Target part check.
pub const TARGET_CHECK: u32 = 0x006b_6d00;
/// Caster operations (named seams).
pub const CAST_ON_CASTER: u32 = 0xFFFF_00e4;
pub const CAST_AT_TARGET: u32 = 0xFFFF_00e5;
pub const CAST_ITEM_ON_OBJECT: u32 = 0xFFFF_00e6;
/// Request projections (named seams): the request's object id, and
/// the enchantable item id for an object (0 = not enchantable).
pub const REQ_OBJECT: u32 = 0xFFFF_00e7;
pub const ENCH_ITEM: u32 = 0xFFFF_00e8;
/// The actor's second list head (named seam) and the spell
/// projection of a form (named seam, 0 = not a spell).
pub const SELF_GET: u32 = 0xFFFF_00e3;
pub const SPELL_OF: u32 = 0xFFFF_00e9;

/// Apply one node chain: for each node (item id at +0x00, next
/// index+1 at +0x04) with an item, cast it on the caster and at the
/// target, both with true.
fn apply_chain(seam: Seam, actor: &mut Obj, nodes: &[Obj], mut idx: i64) {
    while idx != 0 {
        let node = &nodes[(idx - 1) as usize];
        let item = node.word(0x00) as i64;
        if item != 0 {
            seam_call(seam, CAST_ON_CASTER, actor, &[item, 1]);
            seam_call(seam, CAST_AT_TARGET, actor, &[item, 1]);
        }
        idx = node.word(0x04) as i64;
    }
}

/// 0x00722110 - rebuild or apply the actor's spell list: when not
/// rebuilding, apply the first embedded node chain (modelled by
/// list_a), then - when the actor's second head (named seam) exists
/// - apply its chain (list_b). When rebuilding: fetch the manager
/// (0x0047e090); keep a 20-slot seen array of object ids, zeroed;
/// for i in 0..20: take the request (0x00483eb0 with (i, false));
/// its object (named seam) may be enchantable with an item (named
/// seam); when it has an item, scan seen[0..i] for the same object;
/// when not found, cast the item's part on the object (named seam;
/// the part id is the item's word at +0x18) with true and record
/// seen[i] = object; free the request (0x0086ba60) when present.
/// Finally fetch the form 0x13 (0x00508e40); when it is a spell
/// (named seam) and the target check (0x006b6d00 with the spell's
/// part word at +0x08, true) fails, cast it on the caster with true.
#[allow(clippy::too_many_arguments)]
pub fn und_722110(
    seam: Seam,
    actor: &mut Obj,
    heap: &mut Obj,
    mgr: &mut Obj,
    list_a: &[Obj],
    list_b: &[Obj],
    items: &[Obj],
    rebuild: bool,
) {
    if !rebuild {
        apply_chain(seam, actor, list_a, if list_a.is_empty() { 0 } else { 1 });
        let head_b = seam_call(seam, SELF_GET, actor, &[]);
        if head_b != 0 {
            apply_chain(seam, actor, list_b, head_b);
        }
    } else {
        seam_call(seam, MGR_OF, actor, &[]);
        let mut seen = [0i64; 20];
        for i in 0..20usize {
            let req = seam_call(seam, MGR_REQUEST, mgr, &[i as i64, 0]);
            let mut object = 0i64;
            let mut item = 0i64;
            if req != 0 {
                object = seam_call(seam, REQ_OBJECT, mgr, &[req]);
                if object != 0 {
                    item = seam_call(seam, ENCH_ITEM, mgr, &[object]);
                }
            }
            if item != 0 {
                let mut found = false;
                for j in 0..i {
                    if seen[j] != 0 && seen[j] == object {
                        found = true;
                        break;
                    }
                }
                if !found {
                    let part = items[(item - 1) as usize].word(0x18) as i64;
                    seam_call(seam, CAST_ITEM_ON_OBJECT, actor, &[part, object, 1]);
                    seen[i] = object;
                }
            }
            if req != 0 {
                seam_call(seam, HEAP_FREE, heap, &[req]);
            }
        }
    }
    let form = seam_call(seam, FORM_BY_ID, actor, &[0x13]);
    if form != 0 {
        let spell = seam_call(seam, SPELL_OF, actor, &[form]);
        if spell != 0 {
            let part = items[(spell - 1) as usize].word(0x08) as i64;
            if seam_call(seam, TARGET_CHECK, actor, &[part, 1]) == 0 {
                seam_call(seam, CAST_ON_CASTER, actor, &[spell, 1]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_chain_skips_empty() {
        let mut calls = 0;
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            calls += 1;
            0
        };
        let mut actor = Obj::new(None);
        let nodes = vec![Obj::new(None)];
        apply_chain(&mut seam, &mut actor, &nodes, 1);
        assert_eq!(calls, 0);
    }
}
