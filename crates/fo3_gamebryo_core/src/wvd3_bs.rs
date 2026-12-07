// WV-D3 continuation: two routines (0x007300a0, 0x00734870).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const REL_CHECK_A: u32 = 0x0070_3950;
pub const REL_CHECK_B: u32 = 0x0070_3bf0;

/// 0x007300a0 - relation test by mode kind (the mode table
/// lookup is a premise kind): kind 0: the other actor equals
/// the actor's related word (+0x11c). Kind 1: that, or the
/// first check call (0x00703950 with the other) passes. Kind 2:
/// equality returns true at once; otherwise true when both
/// check calls (0x00703950, then 0x00703bf0) fail. Any other
/// kind: false.
pub fn und_7300a0(seam: Seam, actor: &mut Obj, other: i64, kind: i64) -> bool {
    let related = actor.word(0x11c) as i64;
    match kind {
        0 => other == related,
        1 => other == related || seam_call(seam, REL_CHECK_A, actor, &[other]) != 0,
        2 => {
            if other == related {
                return true;
            }
            seam_call(seam, REL_CHECK_A, actor, &[other]) == 0
                && seam_call(seam, REL_CHECK_B, actor, &[other]) == 0
        }
        _ => false,
    }
}

/// 0x00734870 - release the held object (word at +0x424): when
/// it exists, call its virtual at byte offset 0xa0; when it
/// still exists (the field is re-read, as written), decrement
/// its reference count word (+0x04) and clear the field.
pub fn und_734870(seam: Seam, this: &mut Obj, refs: &mut [Obj]) {
    let held = this.word(0x424) as i64;
    if held != 0 {
        vdispatch(seam, &mut refs[(held - 1) as usize], 0xa0, &[]);
        let held2 = this.word(0x424) as i64;
        if held2 != 0 {
            let r = &mut refs[(held2 - 1) as usize];
            let count = r.word(0x04).wrapping_sub(1);
            r.set_word(0x04, count);
            this.set_word(0x424, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind0() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut actor = Obj::new(None);
        actor.set_word(0x11c, 7);
        assert!(und_7300a0(&mut seam, &mut actor, 7, 0));
        assert!(!und_7300a0(&mut seam, &mut actor, 8, 0));
    }
}
