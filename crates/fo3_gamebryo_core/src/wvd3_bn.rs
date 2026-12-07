// WV-D3 continuation: two routines (0x0078e9b0, 0x0072fee0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const TARGET_CALL2: u32 = 0x0072_2a10;

/// 0x0078e9b0 - dispatch through a holder: the holder's array
/// (premise, at its +0x04) element at the second parameter is
/// taken and its virtual (index 212, byte offset 0x350) is
/// called and returned. The holder itself is the first
/// parameter (premise object).
pub fn und_78e9b0(seam: Seam, holder: &Obj, targets: &mut [Obj], array: &[i64], index: i64) -> i64 {
    let _ = holder;
    let t = array[index as usize];
    if t == 0 {
        return 0;
    }
    vdispatch(seam, &mut targets[(t - 1) as usize], 0x350, &[])
}

/// 0x0072fee0 - finish a state: when the state word (+0x3dc) is
/// 1 or 3: clear it, set the value float (+0x3e0) to 1.0, and
/// run the target's call (0x00722a10).
pub fn und_72fee0(seam: Seam, this: &mut Obj, target: &mut Obj) {
    let state = this.word(0x3dc);
    if state == 1 || state == 3 {
        this.set_word(0x3dc, 0);
        this.set_f32(0x3e0, 1.0);
        seam_call(seam, TARGET_CALL2, target, &[]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_finish() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        this.set_word(0x3dc, 3);
        let mut target = Obj::new(None);
        und_72fee0(&mut seam, &mut this, &mut target);
        assert_eq!(this.word(0x3dc), 0);
        assert_eq!(this.f32_at(0x3e0), 1.0);
    }
}
