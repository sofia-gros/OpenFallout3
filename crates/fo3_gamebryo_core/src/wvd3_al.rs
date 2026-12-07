// WV-D3 bundle A continued: five small routines (0x0072f0e0,
// 0x00729a50, 0x0072a2e0, 0x0073a770, 0x0078d700).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

/// The constructor's inner initialiser and the data free.
pub const INNER_INIT: u32 = 0x0072_a750;
pub const HEAP_FREE: u32 = 0x0086_ba60;
/// Player-loop calls.
pub const GLOBAL_CHECK: u32 = 0x0077_0860;
pub const GLOBAL_DIST: u32 = 0x004e_dbf0;
pub const PLAYER_MOVE: u32 = 0x0070_a680;

/// 0x0072f0e0 - the sibling act attempt: get the handle (virtual
/// at byte offset 0x278); without one, return false. Set the item
/// (virtual at byte offset 0x284); when the handle's act (virtual
/// at byte offset 0x13c with (item, 0, -1.0, 0)) returns true or
/// the item's type (virtual at byte offset 0x210) is 4, notify
/// (virtual at byte offset 0x118 with 1) and return false;
/// otherwise clear (virtual at byte offset 0x280 with 0) and
/// return true.
pub fn und_72f0e0(seam: Seam, this: &mut Obj, handles: &mut [Obj], item: &mut Obj, item_id: i64) -> bool {
    let h = vdispatch(seam, this, 0x278, &[]);
    if h == 0 {
        return false;
    }
    vdispatch(seam, this, 0x284, &[item_id]);
    let acted = vdispatch(seam, &mut handles[(h - 1) as usize], 0x13c, &[item_id, 0, (-1.0f32).to_bits() as i64, 0]);
    if acted != 0 || vdispatch(seam, item, 0x210, &[]) == 4 {
        vdispatch(seam, this, 0x118, &[1]);
        false
    } else {
        vdispatch(seam, this, 0x280, &[0]);
        true
    }
}

/// 0x00729a50 - construct: run the inner initialiser (0x0072a750).
pub fn und_729a50(seam: Seam, this: &mut Obj) {
    seam_call(seam, INNER_INIT, this, &[]);
}

/// 0x0072a2e0 - release the data word at +0x00: when present, free
/// it (0x0086ba60) and clear the word.
pub fn und_72a2e0(seam: Seam, this: &mut Obj, heap: &mut Obj) {
    let data = this.word(0x00) as i64;
    if data != 0 {
        seam_call(seam, HEAP_FREE, heap, &[data]);
        this.set_word(0x00, 0);
    }
}

/// 0x0073a770 - construct a box shape: the base chain installs the
/// premise table ids in order at word +0x00 (four installs: the
/// ref-object base leaves the first, then the shape, sphere-rep
/// and convex tables), clearing words +0x0c and +0x10 at the shape
/// step, and increments the four premise counters (globals words
/// at +0x00..+0x0c) once each in chain order; the box step installs
/// its own table id and increments the fourth counter. Then build
/// the scaled extents (each input float at +0x00/+0x04/+0x08 times
/// the premise scale double, as floats) and the info block
/// (flags word 0, radius = the premise global float, extents
/// copied) in the scratch, and dispatch set (virtual at byte
/// offset 0xac) with the info.
pub fn und_73a770(
    seam: Seam,
    this: &mut Obj,
    counters: &mut Obj,
    info: &mut Obj,
    input: [f32; 3],
    scale: f64,
    radius: f32,
    tables: [i64; 5],
) {
    this.set_word(0x00, tables[0] as u32);
    this.set_word(0x0c, 0);
    this.set_word(0x10, 0);
    for i in 0..4 {
        this.set_word(0x00, tables[i + 1] as u32);
        let c = counters.word(4 * i);
        counters.set_word(4 * i, c + 1);
    }
    let scaled = [
        (input[0] as f64 * scale) as f32,
        (input[1] as f64 * scale) as f32,
        (input[2] as f64 * scale) as f32,
    ];
    info.set_word(0x00, 0);
    info.set_word(0x04, radius.to_bits());
    for (i, v) in scaled.iter().enumerate() {
        info.set_word(0x10 + 4 * i, v.to_bits());
    }
    vdispatch(seam, this, 0xac, &[1]);
}

/// 0x0078d700 - sweep the owner's players (count word at +0x24,
/// ids in the premise array): for each player that exists, is
/// valid (its table entry at byte offset 0x100) and does not check
/// out (entry at byte offset 0x22c with 0), when the global check
/// (0x00770860) accepts it and the global distance (0x004edbf0
/// with (0, 0)) exceeds 350.0, move it (0x0070a680 with (global,
/// 0, 0) - the global is a premise object).
pub fn und_78d700(seam: Seam, owner: &Obj, players: &mut [Obj], global: &mut Obj, array: &[i64]) {
    let count = owner.word(0x24) as i64;
    for i in 0..count {
        let pid = array[i as usize];
        if pid == 0 {
            continue;
        }
        let p = &mut players[(pid - 1) as usize];
        if vdispatch(seam, p, 0x100, &[]) == 0 {
            continue;
        }
        if vdispatch(seam, p, 0x22c, &[0]) != 0 {
            continue;
        }
        if seam_call(seam, GLOBAL_CHECK, global, &[pid]) == 0 {
            continue;
        }
        let d = seam_call(seam, GLOBAL_DIST, global, &[pid, 0, 0]);
        if f32::from_bits(d as u32) > 350.0 {
            seam_call(seam, PLAYER_MOVE, p, &[1, 0, 0]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_data() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        this.set_word(0x00, 5);
        let mut heap = Obj::new(None);
        und_72a2e0(&mut seam, &mut this, &mut heap);
        assert_eq!(this.word(0x00), 0);
    }
}
