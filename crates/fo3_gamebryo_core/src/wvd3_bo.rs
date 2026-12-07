// WV-D3 continuation: two routines (0x0072a130, 0x0078c4b0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const HIDE_OBJECT: u32 = 0x0057_0580;
pub const GET_ANIM: u32 = 0xFFFF_011e;
pub const GET_MANAGER: u32 = 0xFFFF_011f;
pub const GET_PALETTE: u32 = 0xFFFF_0120;
pub const FIND_OBJECT: u32 = 0xFFFF_0121;

/// 0x0072a130 - hide the missing body parts: when the actor
/// base is not a creature (premise cast result), return. Get
/// the animation data (modelled seam); without it, return. Get
/// its controller manager (modelled seam); without it, return.
/// Get the manager's object palette (modelled seam). For each
/// of the three parts (left arm, right arm, head) whose
/// "missing" flag (premise) is set: find the named object in
/// the palette (modelled seam with the premise name id) and
/// hide it (0x00570580).
pub fn und_72a130(
    seam: Seam,
    this: &mut Obj,
    palette: &mut Obj,
    creature_ok: bool,
    missing: [bool; 3],
    names: [i64; 3],
) {
    if !creature_ok {
        return;
    }
    let anim = seam_call(seam, GET_ANIM, this, &[]);
    if anim == 0 {
        return;
    }
    let manager = seam_call(seam, GET_MANAGER, this, &[]);
    if manager == 0 {
        return;
    }
    seam_call(seam, GET_PALETTE, palette, &[]);
    for i in 0..3 {
        if missing[i] {
            let object = seam_call(seam, FIND_OBJECT, palette, &[names[i]]);
            seam_call(seam, HIDE_OBJECT, palette, &[object]);
        }
    }
}

/// 0x0078c4b0 - for each object in the range (begin word at
/// +0x14, end word at +0x24) whose virtual at byte offset 0x100
/// passes and whose byte at +0xb4 is set: call its virtual at
/// byte offset 0x2f8 with 0.0.
pub fn und_78c4b0(seam: Seam, this: &Obj, objs: &mut [Obj], array: &[i64]) {
    let mut i = this.word(0x14) as i64;
    let end = this.word(0x24) as i64;
    while i < end {
        let o_id = array[i as usize];
        i += 1;
        if o_id == 0 {
            continue;
        }
        let o = &mut objs[(o_id - 1) as usize];
        if vdispatch(seam, o, 0x100, &[]) != 0 && o.byte(0xb4) != 0 {
            vdispatch(seam, o, 0x2f8, &[0]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn not_creature() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut palette = Obj::new(None);
        und_72a130(&mut seam, &mut this, &mut palette, false, [true; 3], [0; 3]);
    }
}
