// WV-D3 continuation: two routines (0x00721ad0, 0x00780c20).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const MODE_CALL: u32 = 0x0064_de10;
pub const FLAG_CALL2: u32 = 0x006f_ef60;
pub const CAMERA_CALL: u32 = 0x0077_d670;
pub const GET_MODE: u32 = 0x006f_58b0;

/// 0x00721ad0 - forward a value to the inner avatar (word at
/// +0x60) through its virtual at byte offset 0x5a8, when it
/// exists.
pub fn und_721ad0(seam: Seam, this: &Obj, inners: &mut [Obj], value: f32) {
    let inner = this.word(0x60) as i64;
    if inner != 0 {
        vdispatch(seam, &mut inners[(inner - 1) as usize], 0x5a8, &[value.to_bits() as i64]);
    }
}

/// 0x00780c20 - apply a camera/mode flags byte: store the value
/// in the flags byte (+0x5dc); when it is not 0xff, mask it with
/// 0x7f. Bit 0 selects the mode call argument (0x0064de10 with
/// 12 when set, 1 when clear). Bit 3 runs the flag call
/// (0x006fef60 with false). Bit 4: clear the third-person byte
/// (+0x5aa); then, when the camera (word at +0x5f0) exists, call
/// it (0x0077d670 with false), otherwise zero the premise
/// global float. Bit 6: take the mode (0x006f58b0), clear its
/// 0x400 bit, and update the status object (word at +0x184)
/// through its virtual at byte offset 0x0c.
pub fn und_780c20(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    cameras: &mut [Obj],
    statuses: &mut [Obj],
    global_float: &mut f32,
    value: u8,
) {
    this.set_byte(0x5dc, value);
    let mut flags = value;
    if flags != 0xff {
        flags &= 0x7f;
        this.set_byte(0x5dc, flags);
    }
    if flags & 1 != 0 {
        seam_call(seam, MODE_CALL, heap, &[12]);
    } else {
        seam_call(seam, MODE_CALL, heap, &[1]);
    }
    if flags & 8 != 0 {
        seam_call(seam, FLAG_CALL2, heap, &[0]);
    }
    if flags & 16 != 0 {
        this.set_byte(0x5aa, 0);
        let camera = this.word(0x5f0) as i64;
        if camera != 0 {
            seam_call(seam, CAMERA_CALL, &mut cameras[(camera - 1) as usize], &[0]);
        } else {
            *global_float = 0.0;
        }
    }
    if flags & 64 != 0 {
        let mut mode = seam_call(seam, GET_MODE, heap, &[]) as u32;
        mode &= !0x400;
        let status = this.word(0x184) as i64;
        if status != 0 {
            vdispatch(seam, &mut statuses[(status - 1) as usize], 0x0c, &[mode as i64]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_mask() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut heap = Obj::new(None);
        let mut cameras: Vec<Obj> = Vec::new();
        let mut statuses: Vec<Obj> = Vec::new();
        let mut g = 1.0f32;
        und_780c20(&mut seam, &mut this, &mut heap, &mut cameras, &mut statuses, &mut g, 0x83);
        assert_eq!(this.byte(0x5dc), 0x03);
    }
}
