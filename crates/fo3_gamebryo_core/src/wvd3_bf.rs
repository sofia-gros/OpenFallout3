// WV-D3 continuation: two routines (0x00722340, 0x0078ec00).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const PROVIDER_CALL: u32 = 0x006b_76e0;
pub const PROVIDER_CALL_B: u32 = 0x006b_71f0;
pub const GET_CONTEXT: u32 = 0x0047_e090;
pub const CTX_LOOKUP: u32 = 0x0048_3eb0;
pub const WRAPPER_DONE: u32 = 0x0047_fd30;
pub const HEAP_FREE5: u32 = 0x0086_ba60;
pub const FORM_LOOKUP: u32 = 0x0050_8e40;
pub const TABLE_HEAD: u32 = 0xFFFF_0116;
pub const LIST_CLEAR: u32 = 0x006c_8220;
pub const LIST_APPEND2: u32 = 0x0049_fac0;

/// One chain scan of 0x00722340: nodes hold an item id at +0x00
/// and the next index+1 at +0x04; for each item: read its
/// sub-object's type (the sub-object at item +0x18, modelled on
/// the item; its virtual at byte offset 0x18). When the type is
/// 1, 4 or 10: when the flags check applies and the item's flags
/// word (+0x40) has bit 2 set, skip; otherwise run the provider
/// call (0x006b76e0 with (item, 0, 0)) on this.
fn scan_chain(
    seam: Seam,
    this: &mut Obj,
    nodes: &[Obj],
    items: &mut [Obj],
    mut item_id: i64,
    mut next: i64,
    check_flags: bool,
) {
    loop {
        if item_id != 0 {
            let item = &mut items[(item_id - 1) as usize];
            let ty = vdispatch(seam, item, 0x18, &[]);
            if ty == 1 || ty == 4 || ty == 10 {
                if !(check_flags && item.word(0x40) & 4 != 0) {
                    seam_call(seam, PROVIDER_CALL, this, &[item_id, 0, 0]);
                }
            }
        }
        if next == 0 {
            break;
        }
        let n = &nodes[(next - 1) as usize];
        item_id = n.word(0x00) as i64;
        next = n.word(0x04) as i64;
    }
}

/// 0x00722340 - gather the enchantable objects: scan the first
/// chain, which starts embedded in the holder object (premise:
/// its item/next words at +0x80/+0x84), skipping flagged items
/// as in the helper. When the table head call (modelled seam)
/// returns a head, scan the second chain, embedded in the head
/// at +0x30/+0x34, without the flags check. Then get the
/// context (0x0047e090) and, for the five premise keys, look
/// each wrapper up (0x00483eb0 with (key, 0)): when a wrapper
/// exists, when its object (word at +0x00) is enchantable
/// (premise word at +0x08) and its field byte (+0x04) is set,
/// run the provider's second call (0x006b71f0 with (object,
/// 0)); finish the wrapper (0x0047fd30) and free it
/// (0x0086ba60). Finally look form 19 up (0x00508e40): when it
/// is a spell (premise flag) and its sub-object's type is 1, 4
/// or 10, run the provider call on it.
#[allow(clippy::too_many_arguments)]
pub fn und_722340(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    holder: &Obj,
    head_obj: &Obj,
    nodes: &[Obj],
    items: &mut [Obj],
    wrappers: &mut [Obj],
    keys: [i64; 5],
    spell: Option<&mut Obj>,
) {
    scan_chain(
        seam,
        this,
        nodes,
        items,
        holder.word(0x80) as i64,
        holder.word(0x84) as i64,
        true,
    );
    let head = seam_call(seam, TABLE_HEAD, this, &[1]);
    if head != 0 {
        scan_chain(
            seam,
            this,
            nodes,
            items,
            head_obj.word(0x30) as i64,
            head_obj.word(0x34) as i64,
            false,
        );
    }
    let ctx = seam_call(seam, GET_CONTEXT, this, &[]);
    let _ = ctx;
    for key in keys {
        let w = seam_call(seam, CTX_LOOKUP, this, &[key, 0]);
        if w != 0 {
            let wrapper = &mut wrappers[(w - 1) as usize];
            let obj = wrapper.word(0x00) as i64;
            if wrapper.word(0x08) != 0 && wrapper.byte(0x04) != 0 {
                seam_call(seam, PROVIDER_CALL_B, this, &[obj, 0]);
            }
            seam_call(seam, WRAPPER_DONE, wrapper, &[]);
            seam_call(seam, HEAP_FREE5, heap, &[w]);
        }
    }
    let form = seam_call(seam, FORM_LOOKUP, heap, &[19]);
    if form != 0 {
        if let Some(sp) = spell {
            let ty = vdispatch(seam, sp, 0x18, &[]);
            if ty == 1 || ty == 4 || ty == 10 {
                seam_call(seam, PROVIDER_CALL, this, &[form, 0, 0]);
            }
        }
    }
}

/// 0x0078ec00 - rebuild the special-actor list: clear the list
/// (0x006c8220 on this, whose list member is modelled on this).
/// For each actor in the global range (premise begin/end over
/// the premise array): when its special virtual (index 71, byte
/// offset 0x11c) passes and its check virtual (index 139, byte
/// offset 0x22c, with 0) fails, append it to the list
/// (0x0049fac0 with the actor).
pub fn und_78ec00(
    seam: Seam,
    this: &mut Obj,
    actors: &mut [Obj],
    array: &[i64],
    begin: i64,
    end: i64,
) {
    seam_call(seam, LIST_CLEAR, this, &[]);
    let mut i = begin;
    while i < end {
        let a_id = array[i as usize];
        i += 1;
        if a_id == 0 {
            continue;
        }
        let a = &mut actors[(a_id - 1) as usize];
        if vdispatch(seam, a, 0x11c, &[]) != 0 && vdispatch(seam, a, 0x22c, &[0]) == 0 {
            seam_call(seam, LIST_APPEND2, this, &[a_id]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ec00_empty() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut actors: Vec<Obj> = Vec::new();
        und_78ec00(&mut seam, &mut this, &mut actors, &[], 0, 0);
    }
}
