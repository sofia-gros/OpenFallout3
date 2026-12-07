// WV-D3 continuation: two reset routines (0x00729a70,
// 0x00728d10). The table fields receive the addresses of the
// canon's global tables; those addresses are constants of the
// trace and are stored as word values. The shared global float
// is a premise.

use crate::wvd_model::{seam_call, Obj, Seam};

pub const BASE_RESET: u32 = 0x0070_c750;

/// 0x00729a70 - reset the object to its first table set: run
/// the base reset (0x0070c750 with true). Store the global float
/// in the value field (float at +0x1a4). Point the table fields
/// at the first set: +0x00 <- 0xe14a7c, +0x18 <- 0xe14a70,
/// +0x80 <- 0xe14a1c, +0x8c <- 0xe149e8, +0x9c <- 0xe149b8,
/// +0xa0 <- 0xe14974. The type byte (+0x04) becomes 0x3c and
/// the active byte (+0x1a0) clears. (The canon returns this.)
pub fn und_729a70(seam: Seam, this: &mut Obj, global_float: f32) {
    seam_call(seam, BASE_RESET, this, &[1]);
    this.set_f32(0x1a4, global_float);
    this.set_word(0x00, 0x00e1_4a7c);
    this.set_word(0x18, 0x00e1_4a70);
    this.set_word(0x80, 0x00e1_4a1c);
    this.set_word(0x8c, 0x00e1_49e8);
    this.set_word(0x9c, 0x00e1_49b8);
    this.set_word(0xa0, 0x00e1_4974);
    this.set_byte(0x04, 0x3c);
    this.set_byte(0x1a0, 0);
}

/// 0x00728d10 - reset the object to its second table set: run
/// the base reset (0x0070c750 with the argument). The scale
/// float (+0x144) and the other-scale float (+0x14c) take the
/// global float; the state word (+0x140), the two flag bytes
/// (+0x148, +0x149), the active byte (+0x128) and the words at
/// +0x12c, +0x130, +0x134 and the byte at +0x138 all clear.
/// Point the table fields at the second set: +0x00 <- 0xe1447c,
/// +0x18 <- 0xe14470, +0x80 <- 0xe1441c, +0x8c <- 0xe143e8,
/// +0x9c <- 0xe143b8, +0xa0 <- 0xe14374. The type byte (+0x04)
/// becomes 0x3b. (The canon returns this.)
pub fn und_728d10(seam: Seam, this: &mut Obj, arg: i64, global_float: f32) {
    seam_call(seam, BASE_RESET, this, &[arg]);
    this.set_f32(0x144, global_float);
    this.set_word(0x140, 0);
    this.set_f32(0x14c, global_float);
    this.set_byte(0x149, 0);
    this.set_byte(0x148, 0);
    this.set_byte(0x128, 0);
    this.set_word(0x12c, 0);
    this.set_word(0x130, 0);
    this.set_word(0x134, 0);
    this.set_byte(0x138, 0);
    this.set_word(0x00, 0x00e1_447c);
    this.set_word(0x18, 0x00e1_4470);
    this.set_word(0x80, 0x00e1_441c);
    this.set_word(0x8c, 0x00e1_43e8);
    this.set_word(0x9c, 0x00e1_43b8);
    this.set_word(0xa0, 0x00e1_4374);
    this.set_byte(0x04, 0x3b);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_a70() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut o = Obj::new(None);
        und_729a70(&mut seam, &mut o, 1.5);
        assert_eq!(o.byte(0x04), 0x3c);
        assert_eq!(o.word(0x00), 0x00e1_4a7c);
        assert_eq!(o.f32_at(0x1a4), 1.5);
    }
}
