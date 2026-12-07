// WV-D3 continuation: two routines (0x007392e0, 0x0078bd90).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const ACTOR_STEP: u32 = 0x0072_2a10;
pub const FLAG_CALL: u32 = 0x004e_e000;
pub const ACTOR_VALUE: u32 = 0x0076_6d80;
pub const FADER_CALL: u32 = 0x0072_fd20;
pub const REF_DATA: u32 = 0x0076_4ea0;
pub const LOCK_ACQUIRE2: u32 = 0x0040_9a80;

/// 0x007392e0 - advance a fade/teleport state machine. The
/// state word is at +0x3dc, the timer float at +0x3e0 and the
/// flag word at +0x3e4. State 0: when the timer is at least
/// 1.0, return false; otherwise set it to 1.0, run the actor
/// call (0x00722a10) and return false. Otherwise the step is
/// the premise delta divided by the player divisor (for the
/// player) or the other divisor. State 1 or 3: the timer grows
/// by the step; above 1.0 it clamps to 1.0 and the state
/// clears. State 2: while the timer is positive it shrinks by
/// the step; below zero it clamps to 0 and the flag clears.
/// State 4: for the player - the timer becomes 1.0, the old
/// flag is taken and cleared, the flag call (0x004ee000 with
/// (actor, 0, 0, 1)) runs when there was one, the state clears
/// and the result is true. For others - the timer shrinks;
/// below zero it clamps, the old flag is taken and cleared and
/// called the same way; when the actor's value call
/// (0x00766d80) passes, the state clears and the result is
/// true; the fader call (0x0072fd20 with (actor, 1)) runs at
/// the end of this branch. State 6: the timer shrinks; below
/// zero it clamps and the actor's virtual at byte offset 0x7c
/// runs with 1. All other paths return false.
#[allow(clippy::too_many_arguments)]
pub fn und_7392e0(
    seam: Seam,
    this: &mut Obj,
    actor: &mut Obj,
    flags: &mut [Obj],
    actor_id: i64,
    is_player: bool,
    delta: f32,
    divisor_player: f32,
    divisor_other: f32,
) -> bool {
    let state = this.word(0x3dc) as i64;
    let mut timer = this.f32_at(0x3e0);
    if state == 0 {
        if timer >= 1.0 {
            return false;
        }
        this.set_f32(0x3e0, 1.0);
        seam_call(seam, ACTOR_STEP, actor, &[]);
        return false;
    }
    let step = if is_player {
        delta / divisor_player
    } else {
        delta / divisor_other
    };
    match state {
        1 | 3 => {
            timer += step;
            if timer > 1.0 {
                timer = 1.0;
                this.set_word(0x3dc, 0);
            }
            this.set_f32(0x3e0, timer);
        }
        2 => {
            if timer > 0.0 {
                timer -= step;
                if timer < 0.0 {
                    timer = 0.0;
                    this.set_word(0x3e4, 0);
                }
                this.set_f32(0x3e0, timer);
            }
        }
        4 => {
            if is_player {
                this.set_f32(0x3e0, 1.0);
                let old = this.word(0x3e4) as i64;
                this.set_word(0x3e4, 0);
                if old != 0 {
                    seam_call(seam, FLAG_CALL, &mut flags[(old - 1) as usize], &[actor_id, 0, 0, 1]);
                }
                this.set_word(0x3dc, 0);
                return true;
            }
            timer -= step;
            if timer < 0.0 {
                timer = 0.0;
                let old = this.word(0x3e4) as i64;
                this.set_word(0x3e4, 0);
                if old != 0 {
                    seam_call(seam, FLAG_CALL, &mut flags[(old - 1) as usize], &[actor_id, 0, 0, 1]);
                }
                if seam_call(seam, ACTOR_VALUE, actor, &[]) != 0 {
                    this.set_word(0x3dc, 0);
                    this.set_f32(0x3e0, timer);
                    return true;
                }
            }
            this.set_f32(0x3e0, timer);
            seam_call(seam, FADER_CALL, this, &[actor_id, 1]);
        }
        6 => {
            timer -= step;
            if timer < 0.0 {
                timer = 0.0;
                vdispatch(seam, actor, 0x7c, &[1]);
            }
            this.set_f32(0x3e0, timer);
        }
        _ => {}
    }
    false
}

/// 0x0078bd90 - insert a reference into the sorted list: a
/// null reference returns. Its data (0x00764ea0) must exist;
/// the key is the data's float at +0x48c. Under the lock
/// (acquire 0x00409a80 with 0; the lock block is a premise):
/// when the reference is already in the fifty slots (words at
/// +0x88), just release. Otherwise find the first slot whose
/// data exists and whose key float exceeds this key. When that
/// index is below 50 and below the premise global limit: shift
/// the slots from that index one up (the canon's memmove of
/// (49 - i) words), store the reference, and grow the count
/// word (+0x150) when it is below the limit and below 50.
/// Release the lock (decrement its depth word at +0x04; on
/// zero, clear its owner word).
pub fn und_78bd90(
    seam: Seam,
    this: &mut Obj,
    lock: &mut Obj,
    refs: &mut [Obj],
    datas: &[Obj],
    ref_id: i64,
    limit: i64,
) {
    if ref_id == 0 {
        return;
    }
    let data = seam_call(seam, REF_DATA, &mut refs[(ref_id - 1) as usize], &[]);
    if data == 0 {
        return;
    }
    let key = datas[(data - 1) as usize].f32_at(0x48c);
    seam_call(seam, LOCK_ACQUIRE2, lock, &[0]);
    let count = this.word(0x150) as i64;
    let mut present = false;
    let mut i = 0i64;
    while i < count {
        if this.word(0x88 + (i as usize) * 4) as i64 == ref_id {
            present = true;
            break;
        }
        i += 1;
    }
    if !present {
        let mut j = 0i64;
        while j < count {
            let r = this.word(0x88 + (j as usize) * 4) as i64;
            let d = if r != 0 {
                seam_call(seam, REF_DATA, &mut refs[(r - 1) as usize], &[])
            } else {
                0
            };
            if d != 0 && key < datas[(d - 1) as usize].f32_at(0x48c) {
                break;
            }
            j += 1;
        }
        if j < 50 && j < limit {
            let mut k = 49i64;
            while k > j {
                let v = this.word(0x88 + ((k - 1) as usize) * 4);
                this.set_word(0x88 + (k as usize) * 4, v);
                k -= 1;
            }
            this.set_word(0x88 + (j as usize) * 4, ref_id as u32);
            if count < limit && count < 50 {
                this.set_word(0x150, (count + 1) as u32);
            }
        }
    }
    let depth = lock.word(0x04).wrapping_sub(1);
    lock.set_word(0x04, depth);
    if depth == 0 {
        lock.set_word(0x00, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fader_state0() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        this.set_f32(0x3e0, 0.5);
        let mut actor = Obj::new(None);
        let mut flags: Vec<Obj> = Vec::new();
        assert!(!und_7392e0(&mut seam, &mut this, &mut actor, &mut flags, 1, false, 0.1, 1.0, 1.0));
        assert_eq!(this.f32_at(0x3e0), 1.0);
    }
}
