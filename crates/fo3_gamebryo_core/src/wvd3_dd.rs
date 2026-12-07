// WV-D3 bundle B batch 14: six routines (0x0079a8e0, 0x0079aad0,
// 0x0079afe0, 0x0079bb00, 0x0079bbc0, 0x0079bce0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const CTL_CALL_J1: u32 = 0x007a_bac0;
pub const TARGET_CHECK_J: u32 = 0x0047_cb00;
pub const REF_CALL_J1: u32 = 0x004e_8650;
pub const REF_CALL_J2: u32 = 0x0071_3470;
pub const REF_CALL_J3: u32 = 0x0070_da60;
pub const THING_CALL: u32 = 0x0072_70f0;
pub const CTL_CALL_J2: u32 = 0x007b_1730;
pub const CTL_CALL_J3: u32 = 0x007a_c760;
pub const SIBLING_J1: u32 = 0x0079_8960;
pub const SIBLING_J2: u32 = 0x0079_9dd0;
pub const SIBLING_J3: u32 = 0x0079_96e0;
pub const SIBLING_J4: u32 = 0x0079_9810;
pub const BC_SCALE: u32 = 0x004e_6d80;
pub const BC_CALL_J1: u32 = 0x006f_6c90;
pub const BC_CALL_J2: u32 = 0x0076_50b0;
pub const MEMBER_CALL_J1: u32 = 0x007b_5ab0;
pub const SIBLING_J5: u32 = 0x0079_8470;
pub const SIBLING_J6: u32 = 0x0079_afe0;
pub const SUB_CALL_J1: u32 = 0x007a_2b80;
pub const SUB_CALL_J2: u32 = 0x007a_3d70;
pub const BC_CALL_J3: u32 = 0x0071_0630;
pub const SIBLING_J7: u32 = 0x0079_8770;
pub const FREE_CALL_J1: u32 = 0x0079_9e40;
pub const ROUND_CALL: u32 = 0x0040_1f30;
pub const DELETE_S3: u32 = 0xFFFF_01a4;
pub const GET_TYPE_S2: u32 = 0xFFFF_01b7;
pub const ON_REMOVE_S: u32 = 0xFFFF_01b8;
pub const DESTROY_S: u32 = 0xFFFF_01b9;
pub const ON_ADD_S: u32 = 0xFFFF_01ba;

/// 0x0079a8e0 - the owner update: when p2 is zero: the ctl
/// member's word at +0xbd0 decides b; the float at +0xfb8 takes
/// the premise default and the byte at +0xbe4 clears; the
/// reference's processor (premise id) runs its virtual at byte
/// offset 0x44c with !b; when b, the ctl float at +0xfd8 takes
/// the premise constant. When the reference's virtual at byte
/// offset 0x1d0 passes: the target comes from the ctl call
/// (0x007abac0); the current thing from the processor's virtual
/// at byte offset 0x148 (its actor word is a premise); with a
/// target different from the current actor: the value is the
/// reference call (0x004e8650 with the target) when the
/// target's check (0x0047cb00) passes, else 1, and the
/// reference runs 0x00713470 with (target, value, 0, 1, 0, 1);
/// without a target but with a current actor, the reference
/// runs 0x0070da60 with (actor, the thing's call 0x007270f0
/// with (0, 0, 0, 1)). Otherwise the processor runs its virtual
/// at byte offset 0x454 with (reference, !b). Then the ctl call
/// (0x007b1730 with (p1, p2)) runs. When p1 or p2 is zero: the
/// item (modelled state), when set, is released through the ctl
/// call (0x007ac760 with the ctl word at +0xdc) and deleted
/// (modelled seam), the siblings 0x00798960 and 0x00799dd0 run
/// on this, and the float at +0x148 takes the default.
#[allow(clippy::too_many_arguments)]
pub fn und_79a8e0(
    seam: Seam,
    this: &mut Obj,
    ctls: &mut [Obj],
    refs: &mut [Obj],
    procs: &mut [Obj],
    targets: &mut [Obj],
    things: &mut [Obj],
    heap: &mut Obj,
    item: &mut i64,
    ctl: i64,
    ref_id: i64,
    proc: i64,
    p1: i64,
    p2: i64,
    default_f: f32,
    const_f: f32,
) {
    if p2 == 0 {
        let b = ctls[(ctl - 1) as usize].word(0xbd0) != 0;
        this.set_f32(0xfb8, default_f);
        this.set_byte(0xbe4, 0);
        vdispatch(seam, &mut procs[(proc - 1) as usize], 0x44c, &[(!b) as i64]);
        if b {
            ctls[(ctl - 1) as usize].set_f32(0xfd8, const_f);
        }
        if vdispatch(seam, &mut refs[(ref_id - 1) as usize], 0x1d0, &[]) != 0 {
            let target = seam_call(seam, CTL_CALL_J1, &mut ctls[(ctl - 1) as usize], &[]);
            let t = vdispatch(seam, &mut procs[(proc - 1) as usize], 0x148, &[]);
            let cur = if t != 0 { things[(t - 1) as usize].word(0x00) as i64 } else { 0 };
            if target != 0 {
                if target != cur {
                    let v = if seam_call(seam, TARGET_CHECK_J, &mut targets[(target - 1) as usize], &[]) != 0 {
                        seam_call(seam, REF_CALL_J1, &mut refs[(ref_id - 1) as usize], &[target])
                    } else {
                        1
                    };
                    seam_call(seam, REF_CALL_J2, &mut refs[(ref_id - 1) as usize], &[target, v, 0, 1, 0, 1]);
                }
            } else if cur != 0 {
                let arg = seam_call(seam, THING_CALL, &mut things[(t - 1) as usize], &[0, 0, 0, 1]);
                seam_call(seam, REF_CALL_J3, &mut refs[(ref_id - 1) as usize], &[cur, arg]);
            }
        } else {
            vdispatch(seam, &mut procs[(proc - 1) as usize], 0x454, &[ref_id, (!b) as i64]);
        }
    }
    seam_call(seam, CTL_CALL_J2, &mut ctls[(ctl - 1) as usize], &[p1, p2]);
    if p1 == 0 || p2 == 0 {
        if *item != 0 {
            let arg = ctls[(ctl - 1) as usize].word(0xdc) as i64;
            seam_call(seam, CTL_CALL_J3, &mut ctls[(ctl - 1) as usize], &[arg]);
            seam_call(seam, DELETE_S3, heap, &[item_val(item)]);
            *item = 0;
        }
        seam_call(seam, SIBLING_J1, this, &[]);
        seam_call(seam, SIBLING_J2, this, &[]);
        this.set_f32(0x148, default_f);
    }
}

fn item_val(i: &i64) -> i64 {
    *i
}

/// 0x0079aad0 - fill the five amount pairs: the enabled flag
/// is the premise value (read through two members in the
/// original) being positive as a double. The word at +0x124
/// clears. For each of five indices: the point query (the
/// sibling 0x007996e0, modelled as a seam on the heap returning
/// whether it produced a point; the point's y values are a
/// premise array) gives an amount; when enabled and the amount
/// is positive, the float at +0xfc + 4*i becomes the bc
/// member's scale call (0x004e6d80) times the amount and the
/// +0x124 word is set to 1; otherwise it becomes 0. The float
/// five slots later takes the sibling range (0x00799810,
/// modelled seam returning the float bits). The byte at +0xf9
/// is set at the end.
pub fn und_79aad0(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    bcs: &mut [Obj],
    bc: i64,
    value: i64,
    point_ok: &[bool],
    point_ys: &[f32],
) {
    let enabled = (value as f64) > 0.0;
    this.set_word(0x124, 0);
    for i in 0..5i64 {
        let mut amount = 0.0f32;
        if seam_call(seam, SIBLING_J3, heap, &[bc, i + 0x5c]) != 0 && point_ok[i as usize] {
            amount = point_ys[i as usize];
        }
        let off = 0xfc + 4 * i as usize;
        if enabled && amount > 0.0 {
            let s = seam_call(seam, BC_SCALE, &mut bcs[(bc - 1) as usize], &[]);
            this.set_f32(off, f32::from_bits(s as u32) * amount);
            this.set_word(0x124, 1);
        } else {
            this.set_f32(off, 0.0);
        }
        let r = seam_call(seam, SIBLING_J4, heap, &[bc, i + 0x5c]);
        this.set_f32(off + 20, f32::from_bits(r as u32));
    }
    this.set_byte(0xf9, 1);
}

/// 0x0079afe0 - resolve the current object: the word at +0xf0
/// clears; the free call (0x00799e40 with 5) may yield a result
/// whose first word is the value; otherwise the value is the bc
/// member's call (0x006f6c90). The word at +0xf0 takes the
/// value; the member at +0x9c runs its call (0x007b5ab0); when
/// the bc member's call (0x007650b0) is zero, the sibling
/// 0x00798470 runs on this.
pub fn und_79afe0(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    bcs: &mut [Obj],
    members: &mut [Obj],
    results: &[Obj],
    bc: i64,
) {
    this.set_word(0xf0, 0);
    let r = seam_call(seam, FREE_CALL_J1, heap, &[5]);
    let val = if r != 0 {
        results[(r - 1) as usize].word(0x00) as i64
    } else {
        seam_call(seam, BC_CALL_J1, &mut bcs[(bc - 1) as usize], &[])
    };
    this.set_word(0xf0, val as u32);
    let m = this.word(0x9c) as i64;
    seam_call(seam, MEMBER_CALL_J1, &mut members[(m - 1) as usize], &[]);
    if seam_call(seam, BC_CALL_J2, &mut bcs[(bc - 1) as usize], &[]) == 0 {
        seam_call(seam, SIBLING_J5, this, &[]);
    }
}

/// 0x0079bb00 - set the actor: when the byte at +0xe4 is clear,
/// run the sibling 0x0079afe0 and set it. The sub member (word
/// at +0x80), when set, runs 0x007a2b80 with (the word at
/// +0xbc, the actor). Return when the actor equals the word at
/// +0xc0 or at +0xbc, or has no processor (word at +0x60).
/// When the sub's check (0x007a3d70 with the actor) passes,
/// return. When the bc actor's call (0x00710630 with (actor, 1,
/// out, 0)) fails, return. The dispatch value is the actor's
/// processor's virtual at byte offset 0x204 with (actor, the bc
/// word); run the sibling 0x00798770 with (actor, value, 0, 0,
/// 0) on this.
pub fn und_79bb00(
    seam: Seam,
    this: &mut Obj,
    subs: &mut [Obj],
    actors: &mut [Obj],
    procs: &mut [Obj],
    actor: i64,
) {
    if this.byte(0xe4) == 0 {
        seam_call(seam, SIBLING_J6, this, &[]);
        this.set_byte(0xe4, 1);
    }
    let sub = this.word(0x80) as i64;
    let bc = this.word(0xbc) as i64;
    if sub != 0 {
        seam_call(seam, SUB_CALL_J1, &mut subs[(sub - 1) as usize], &[bc, actor]);
    }
    if actor == this.word(0xc0) as i64 {
        return;
    }
    if actor == bc {
        return;
    }
    let proc = actors[(actor - 1) as usize].word(0x60) as i64;
    if proc == 0 {
        return;
    }
    if sub != 0 && seam_call(seam, SUB_CALL_J2, &mut subs[(sub - 1) as usize], &[actor]) != 0 {
        return;
    }
    if seam_call(seam, BC_CALL_J3, &mut actors[(bc - 1) as usize], &[actor, 1, 0, 0]) == 0 {
        return;
    }
    let v = vdispatch(seam, &mut procs[(proc - 1) as usize], 0x204, &[actor, bc]);
    seam_call(seam, SIBLING_J7, this, &[actor, v, 0, 0, 0]);
}

/// 0x0079bbc0 - replace an item by type: scan the items
/// (modelled vector): the first whose type (modelled seam)
/// equals the new item's type is removed (modelled remove and
/// destroy seams), erased fast (the vector removes it), and
/// the scan stops. The new item is appended and its add hook
/// (modelled seam with this object's id) runs.
pub fn und_79bbc0(
    seam: Seam,
    this: &mut Obj,
    items_pool: &mut [Obj],
    items: &mut Vec<i64>,
    item: i64,
    this_id: i64,
) {
    let new_ty = seam_call(seam, GET_TYPE_S2, &mut items_pool[(item - 1) as usize], &[]);
    let mut i = 0usize;
    while i < items.len() {
        let e = items[i];
        if seam_call(seam, GET_TYPE_S2, &mut items_pool[(e - 1) as usize], &[]) == new_ty {
            seam_call(seam, ON_REMOVE_S, &mut items_pool[(e - 1) as usize], &[]);
            seam_call(seam, DESTROY_S, &mut items_pool[(e - 1) as usize], &[1]);
            items.remove(i);
            break;
        }
        i += 1;
    }
    items.push(item);
    seam_call(seam, ON_ADD_S, &mut items_pool[(item - 1) as usize], &[this_id]);
    let _ = this;
}

/// 0x0079bce0 - segment step/count: the difference of the
/// segment ends (premise floats) has length len (computed for
/// real). When len <= 256: the step byte is floor(len * 0.125)
/// and the count byte is floor(len / step) - a zero step makes
/// the division infinite in the original; the Rust cast
/// saturates, which the verification phase should note.
/// Otherwise: q = len * 0.03125; the count is 0xff when q > 255
/// else the rounding call (0x00401f30 with q) cast to a byte;
/// the step is 0x20.
pub fn und_79bce0(seam: Seam, heap: &mut Obj, a: [f32; 3], b: [f32; 3], step: &mut u8, count: &mut u8) {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    let len = (dx * dx + dy * dy + dz * dz).sqrt();
    if len <= 256.0 {
        let n = (len * 0.125).floor();
        *step = n as u8;
        let k = (len / *step as f32).floor();
        *count = k as u8;
    } else {
        let q = len * 0.03125;
        if q > 255.0 {
            *count = 0xff;
        } else {
            let r = seam_call(seam, ROUND_CALL, heap, &[q.to_bits() as i64]);
            *count = r as u8;
        }
        *step = 0x20;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ce0_long() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut heap = Obj::new(None);
        let mut step = 0u8;
        let mut count = 0u8;
        und_79bce0(&mut seam, &mut heap, [300.0, 0.0, 0.0], [0.0, 0.0, 0.0], &mut step, &mut count);
        assert_eq!(step, 0x20);
    }
}
