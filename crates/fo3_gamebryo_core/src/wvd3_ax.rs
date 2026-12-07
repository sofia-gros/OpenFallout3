// WV-D3 continuation: two routines (0x0078cf20, 0x0078c6d0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const TIME_F: u32 = 0x006e_2a90;
pub const TIME_A: u32 = 0x006e_2a10;
pub const TIME_B: u32 = 0x006e_2a40;
pub const TIME_C: u32 = 0x006e_2a60;
pub const ACTOR_PREP: u32 = 0x0051_66a0;
pub const ACTOR_ON: u32 = 0x006f_c9a0;
pub const ACTOR_OFF: u32 = 0x006f_d990;
pub const SUB_CALL: u32 = 0x0078_ba80;
pub const ELEM_SINK: u32 = 0x0072_fee0;

/// 0x0078cf20 - refresh the time globals and process actors:
/// read the four time values (0x006e2a90, 0x006e2a10,
/// 0x006e2a40, 0x006e2a60) into the output block's first four
/// words. For each actor in the range (first word at +0x20, end
/// word at +0x30) of the premise array whose check virtual
/// (byte offset 0x100) passes: prepare it (0x005166a0 with the
/// actor and its +0x40 field marker). When its flags word
/// (+0x08) bit 5 is clear and its word at +0x1c is set: count
/// its sub-object's entries (the sub-object at +0x9c, count
/// virtual at byte offset 0x08 with argument 16) - above zero
/// runs the on call (0x006fc9a0 with 0) and skips the rest; at
/// or below zero runs the off call (0x006fd990 with 2). The
/// count is queried again for the second test, as written. When
/// the actor's word at +0x60 is set, the owner's sub-object call
/// (0x0078ba80 with (actor, 3)) runs.
pub fn und_78cf20(
    seam: Seam,
    this: &mut Obj,
    time_src: &mut Obj,
    outs: &mut Obj,
    actors: &mut [Obj],
    array: &[i64],
) {
    for (i, call) in [TIME_F, TIME_A, TIME_B, TIME_C].iter().enumerate() {
        let v = seam_call(seam, *call, time_src, &[]);
        outs.set_word(i * 4, v as u32);
    }
    let mut i = this.word(0x20) as i64;
    let end = this.word(0x30) as i64;
    while i < end {
        let a_id = array[i as usize];
        i += 1;
        if a_id == 0 {
            continue;
        }
        let a = &mut actors[(a_id - 1) as usize];
        if vdispatch(seam, a, 0x100, &[]) == 0 {
            continue;
        }
        seam_call(seam, ACTOR_PREP, a, &[a_id, 0x40]);
        let bit5 = (a.word(0x08) >> 5) & 1 == 0;
        let has1c = a.word(0x1c) != 0;
        if bit5 && has1c {
            // sub-object at +0x9c: modelled on the actor itself,
            // its count virtual at byte offset 0x08.
            if vdispatch(seam, a, 0x08, &[16]) > 0 {
                seam_call(seam, ACTOR_ON, a, &[0]);
                continue;
            }
        }
        if bit5 && has1c && vdispatch(seam, a, 0x08, &[16]) <= 0 {
            seam_call(seam, ACTOR_OFF, a, &[2]);
        }
        if a.word(0x60) != 0 {
            seam_call(seam, SUB_CALL, this, &[a_id, 3]);
        }
    }
}

/// 0x0078c6d0 - for each element (count word at +0x24) of the
/// premise array: when its slot virtual (byte offset 0x100)
/// passes, run its sink call (0x0072fee0 with the element) on
/// the sink object (the element's word at +0x60, premise pool).
pub fn und_78c6d0(seam: Seam, this: &Obj, elems: &mut [Obj], array: &[i64], sinks: &mut [Obj]) {
    let count = this.word(0x24) as i64;
    let mut i = 0i64;
    while i < count {
        let p_id = array[i as usize];
        i += 1;
        if p_id == 0 {
            continue;
        }
        let p = &mut elems[(p_id - 1) as usize];
        if vdispatch(seam, p, 0x100, &[]) != 0 {
            let sink = p.word(0x60) as i64;
            if sink != 0 {
                seam_call(seam, ELEM_SINK, &mut sinks[(sink - 1) as usize], &[p_id]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_elems() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let this = Obj::new(None);
        let mut elems: Vec<Obj> = Vec::new();
        let mut sinks: Vec<Obj> = Vec::new();
        und_78c6d0(&mut seam, &this, &mut elems, &[], &mut sinks);
    }
}
