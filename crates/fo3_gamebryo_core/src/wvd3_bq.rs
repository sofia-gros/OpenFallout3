// WV-D3 continuation: two routines (0x00722620, 0x0072ff10).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const PART_CALL: u32 = 0x0040_68c0;
pub const GET_CONTEXT2: u32 = 0x0047_e090;
pub const CTX_LOOKUP2: u32 = 0x0048_3eb0;
pub const REQ_OBJECT: u32 = 0xFFFF_0122;
pub const ENCH_ITEM: u32 = 0xFFFF_0123;
pub const HEAP_FREE7: u32 = 0x0086_ba60;
pub const FORM_LOOKUP2: u32 = 0x0050_8e40;
pub const TABLE_HEAD2: u32 = 0xFFFF_0124;
pub const GLOBAL_A: u32 = 0x0055_39b0;
pub const GLOBAL_B: u32 = 0x0055_39f0;
pub const GLOBAL_C: u32 = 0x0055_39d0;
pub const ACTOR_FLOAT: u32 = 0x006f_a060;

/// One chain scan of 0x00722620: for each node item, read its
/// part kind (the part sub-object at item +0x18, modelled on
/// the item; its kind virtual at byte offset 0x18); when the
/// kind is 1, 4 or 10, run the part call (0x004068c0 with 1).
fn scan_parts(seam: Seam, nodes: &[Obj], items: &mut [Obj], mut item_id: i64, mut next: i64) {
    loop {
        if item_id != 0 {
            let item = &mut items[(item_id - 1) as usize];
            let ty = vdispatch(seam, item, 0x18, &[]);
            if ty == 1 || ty == 4 || ty == 10 {
                seam_call(seam, PART_CALL, item, &[1]);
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

/// 0x00722620 - mark the enchantable parts: scan the first
/// chain, embedded in the holder (the owner's word at +0x1c;
/// premise object, its item/next words at +0x80/+0x84), as in
/// the helper. When the table head call (modelled seam) returns
/// a head, scan the second chain embedded in it at +0x30/+0x34.
/// Then get the context (0x0047e090) and for the five premise
/// keys look each request up (0x00483eb0 with (key, 0)): the
/// request's object (modelled seam) cast to enchantable
/// (premise success flag on the request object, word at +0x08)
/// gives an item (modelled seam); when an item exists, run its
/// part call with 1. The request is freed (0x0086ba60) whenever
/// it exists (the canon deletes it unconditionally; deleting
/// null is a no-op). Finally look form 0x13 up (0x00508e40):
/// when it is a spell (premise) and its part kind is 1, 4 or
/// 10, run the part call with 0.
#[allow(clippy::too_many_arguments)]
pub fn und_722620(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    holder: &Obj,
    head_obj: &Obj,
    nodes: &[Obj],
    items: &mut [Obj],
    requests: &mut [Obj],
    keys: [i64; 5],
    spell: Option<&mut Obj>,
) {
    scan_parts(
        seam,
        nodes,
        items,
        holder.word(0x80) as i64,
        holder.word(0x84) as i64,
    );
    let head = seam_call(seam, TABLE_HEAD2, this, &[1]);
    if head != 0 {
        scan_parts(
            seam,
            nodes,
            items,
            head_obj.word(0x30) as i64,
            head_obj.word(0x34) as i64,
        );
    }
    seam_call(seam, GET_CONTEXT2, this, &[]);
    for key in keys {
        let req = seam_call(seam, CTX_LOOKUP2, this, &[key, 0]);
        if req != 0 {
            let r = &mut requests[(req - 1) as usize];
            let object = seam_call(seam, REQ_OBJECT, r, &[]);
            let it = if object != 0 && r.word(0x08) != 0 {
                seam_call(seam, ENCH_ITEM, r, &[])
            } else {
                0
            };
            if it != 0 {
                seam_call(seam, PART_CALL, &mut items[(it - 1) as usize], &[1]);
            }
            seam_call(seam, HEAP_FREE7, heap, &[req]);
        }
    }
    let form = seam_call(seam, FORM_LOOKUP2, heap, &[0x13]);
    if form != 0 {
        if let Some(sp) = spell {
            let ty = vdispatch(seam, sp, 0x18, &[]);
            if ty == 1 || ty == 4 || ty == 10 {
                seam_call(seam, PART_CALL, sp, &[0]);
            }
        }
    }
}

/// 0x0072ff10 - evaluate a hit: set the global state
/// (0x005539b0 with the form; 0x005539f0 with true). The result
/// starts at 0: when a target exists, compute the difference
/// (the actor's values float at +0x08 - from its virtual at
/// byte offset 0x1f4 - plus its float call 0x006fa060, minus its
/// virtual at byte offset 0x37c); when the target's values
/// float exceeds the difference or the target's virtual at
/// byte offset 0x218 passes, the result is 1. Store the result
/// (0x005539d0). Run this virtual at byte offset 0x44 with
/// (actor, 0, 2, 1, 0, true). Reset the globals (0x005539b0
/// with 0; 0x005539f0 with false; 0x005539d0 with -1). Returns
/// the virtual's result. The actor and target ids are passed as
/// the premise ids 1 and 2 in the virtual's argument list.
pub fn und_72ff10(
    seam: Seam,
    this: &mut Obj,
    actor: &mut Obj,
    target: Option<&mut Obj>,
    values: &[Obj],
    form: i64,
) -> bool {
    seam_call(seam, GLOBAL_A, this, &[form]);
    seam_call(seam, GLOBAL_B, this, &[1]);
    let mut result = 0i64;
    if let Some(t) = target {
        let a_vals = vdispatch(seam, actor, 0x1f4, &[]);
        let a_base = if a_vals != 0 {
            values[(a_vals - 1) as usize].f32_at(0x08)
        } else {
            0.0
        };
        let a_extra = seam_call(seam, ACTOR_FLOAT, actor, &[]);
        let a_sub = vdispatch(seam, actor, 0x37c, &[]);
        let difference = a_base + f32::from_bits(a_extra as u32) - f32::from_bits(a_sub as u32);
        let t_vals = vdispatch(seam, t, 0x1f4, &[]);
        let t_base = if t_vals != 0 {
            values[(t_vals - 1) as usize].f32_at(0x08)
        } else {
            0.0
        };
        if t_base > difference || vdispatch(seam, t, 0x218, &[]) != 0 {
            result = 1;
        }
    }
    seam_call(seam, GLOBAL_C, this, &[result]);
    let done = vdispatch(seam, this, 0x44, &[1, 0, 2, 1, 0, 1]);
    seam_call(seam, GLOBAL_A, this, &[0]);
    seam_call(seam, GLOBAL_B, this, &[0]);
    seam_call(seam, GLOBAL_C, this, &[-1]);
    done != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ff10_no_target() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut actor = Obj::new(None);
        let values: Vec<Obj> = Vec::new();
        assert!(!und_72ff10(&mut seam, &mut this, &mut actor, None, &values, 0));
    }
}
