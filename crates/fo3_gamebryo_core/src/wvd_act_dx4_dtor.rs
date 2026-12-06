// Action family, destructor/refresh part (DX4). See
// act_dx4.rs for the family note and MAPPING.md.

use crate::wvd_model::{seam_call, Obj, Seam};

pub use crate::wvd_act_dx4::HEAP_FREE;

/// 0x00799ab0 - scalar deleting destructor: write the class vtable
/// premise value 0xe19ff8 at +0x00, run the sub-object destructor
/// 0x0086caa0 (sub-object at +0x04, modelled on this block), and when
/// flag bit 0 is set free this through the heap free entry. Returns
/// this.
pub fn act_799ab0(seam: Seam, obj: &mut Obj, this_id: i64, flag: i64) -> i64 {
    obj.set_word(0x00, 0x00e1_9ff8);
    seam_call(seam, 0x0086_caa0, obj, &[]);
    if flag & 1 != 0 {
        seam_call(seam, HEAP_FREE, obj, &[this_id]);
    }
    this_id
}

/// 0x0079c480 - scalar deleting destructor shape without the vtable
/// write: run the base destructor call 0x0079c260, free this through
/// the heap free entry when flag bit 0 is set. Returns this.
pub fn act_79c480(seam: Seam, obj: &mut Obj, this_id: i64, flags: i64) -> i64 {
    seam_call(seam, 0x0079_c260, obj, &[]);
    if flags & 1 != 0 {
        seam_call(seam, HEAP_FREE, obj, &[this_id]);
    }
    this_id
}

/// 0x0079af30 - refresh the two cached values: run the base load
/// 0x0078c030 with the value; clear the cache word at +0xf0, then set
/// it from the lookup 0x00799e40 with key 5 (result block premise:
/// its value word at +0x10) or, when the lookup fails, from the
/// fallback call 0x006f6c90 on the sub-object at +0xbc; replace the
/// second cache word at +0xf4 through 0x006f74c0 on the same
/// sub-object, and when the old value existed and changed, set the
/// flag byte at sub +0x6f (sub-object at +0x9c) to 1 and the float at
/// +0xb8 to -1.0; finally run 0x00798470 and 0x0079aad0.
pub fn act_79af30(
    seam: Seam,
    obj: &mut Obj,
    sub_bc: &mut Obj,
    sub_9c: &mut Obj,
    result: &Obj,
    value: i64,
) {
    seam_call(seam, 0x0078_c030, obj, &[value]);
    obj.set_word(0xf0, 0);
    let r = seam_call(seam, 0x0079_9e40, obj, &[5]);
    if r != 0 {
        obj.set_word(0xf0, result.word(0x10));
    } else {
        let v = seam_call(seam, 0x006f_6c90, sub_bc, &[]);
        obj.set_word(0xf0, v as u32);
    }
    let old = obj.word(0xf4);
    let new_value = seam_call(seam, 0x006f_74c0, sub_bc, &[]);
    obj.set_word(0xf4, new_value as u32);
    if old != 0 && old != new_value as u32 {
        sub_9c.set_byte(0x6f, 1);
        obj.set_f32(0xb8, -1.0);
    }
    seam_call(seam, 0x0079_8470, obj, &[]);
    seam_call(seam, 0x0079_aad0, obj, &[]);
}

/// 0x0079d0b0 - condition list test against context flags: walk the
/// chain embedded at this +0x00 (caller binds it in list order; item
/// at node +0x00, a null item ends the walk); for each item (type at
/// +0x00, value at +0x04): type 0x15 fails when the context flag word
/// (flags premise block, indexed by value) is set, type 0x16 fails
/// when it is clear, and any other type defers to the context test
/// 0x007bb0b0 (type, value). Returns whether every item passed.
pub fn act_79d0b0(
    seam: Seam,
    obj: &mut Obj,
    ctx: &mut Obj,
    flags: &Obj,
    nodes: &[Obj],
    items: &[Obj],
) -> bool {
    let _ = obj;
    for (node, item) in nodes.iter().zip(items.iter()) {
        if node.word(0x00) == 0 {
            break;
        }
        let ty = item.word(0x00) as i64;
        let value = item.word(0x04) as i32 as i64;
        if ty == 0x15 {
            if flags.word((value as usize) * 4) != 0 {
                return false;
            }
        } else if ty == 0x16 {
            if flags.word((value as usize) * 4) == 0 {
                return false;
            }
        } else if seam_call(seam, 0x007b_b0b0, ctx, &[ty, value]) == 0 {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn deleting_destructor_frees_only_on_flag() {
        let log = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            log.borrow_mut().push(c);
            0
        };
        let mut o = Obj::new(None);
        assert_eq!(act_799ab0(&mut seam, &mut o, 0x1234, 0), 0x1234);
        assert_eq!(o.word(0x00), 0x00e1_9ff8);
        assert_eq!(log.borrow().len(), 1);
        act_799ab0(&mut seam, &mut o, 0x1234, 1);
        assert_eq!(log.borrow().len(), 3);
        assert_eq!(log.borrow()[2], HEAP_FREE);
    }

    #[test]
}