// WV-D3 continuation: one routine (0x00723100).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const CLOCK_NOW3: u32 = 0x0078_bd10;
pub const CLOCK_RATE: u32 = 0x006e_28a0;
pub const CTRL_TICK: u32 = 0x006a_d7e0;
pub const SECOND_TICK: u32 = 0x006b_8190;
pub const FLOAT_UPDATE: u32 = 0x006f_bf40;
pub const CACHED_UPDATE_A: u32 = 0x006f_bd90;
pub const CACHED_UPDATE_B: u32 = 0x006f_be50;
pub const ACTION_KIND: u32 = 0x0054_bef0;
pub const HELPER_UPDATE: u32 = 0x0072_2f90;
pub const UPDATE_ACTOR_S: u32 = 0xFFFF_0189;
pub const ACTION_OWNER_S: u32 = 0xFFFF_018c;
pub const WANTS_HELPER_S: u32 = 0xFFFF_018d;
pub const SKIP_UPDATES_S: u32 = 0xFFFF_018e;
pub const WANTS_FLOAT_S: u32 = 0xFFFF_018f;
pub const CACHED_FLAG_S: u32 = 0xFFFF_0190;
pub const FINISH_UPDATE_S: u32 = 0xFFFF_0191;

const KEEP_KINDS: [i64; 19] = [
    26, 29, 32, 35, 38, 41, 44, 47, 50, 53, 56, 59, 62, 65, 68, 71, 74, 77, 92,
];

/// 0x00723100 - the actor's per-frame update: when the blocked
/// bit (flags word at +0x08, bit 21) is set, return. (The
/// original wraps the body in an RAII scope guard with no
/// separately modelled effect.) The current time is the global
/// clock call (0x0078bd10). The delta: when forced, the premise
/// numerator divided by the rate call (0x006e28a0); otherwise
/// current minus the last time float (+0x108), with the wrap
/// fix - when current is below the last time or the last time
/// is negative, the last time becomes current and the delta 0,
/// except that a current time in (0, the premise bound) resets
/// the last time to 0 and the delta to current. The reference
/// (word at +0x60) updates the actor (modelled seam with (this,
/// delta)). When the controller (embedded at +0x80; its state
/// through the virtual at byte offset 0x34) has a state: take
/// the reference's action owner (modelled seam); when it has
/// one, its action's kind (0x0054bef0; the action word is at
/// +0x00) in the keep set above skips the clear; otherwise
/// clear the controller (virtual at byte offset 0x40 with 0).
/// When the reference wants a helper (modelled seam), run the
/// helper update (0x00722f90 on this). When the controller
/// state word (+0x84) is set, tick it (0x006ad7e0 with the
/// delta, on this). Tick the secondary (0x006b8190 with the
/// delta, on this). When updates are not skipped (modelled
/// seam with false): the float update (0x006fbf40 with the
/// delta) when wanted (modelled seam); the two cached updates
/// (0x006fbd90 / 0x006fbe50 with the delta) when the reference
/// has cached flags 29 / 30 (modelled seam); and the finish
/// update (modelled seam with the delta). Store the current
/// time as the last time.
pub fn und_723100(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    references: &mut [Obj],
    actions: &mut [Obj],
    force: bool,
    numerator: f64,
    wrap_bound: f32,
    this_id: i64,
) {
    if (this.word(0x08) >> 21) & 1 != 0 {
        return;
    }
    let current = f32::from_bits(seam_call(seam, CLOCK_NOW3, heap, &[]) as u32);
    let last = this.f32_at(0x108);
    let delta;
    if force {
        let rate = seam_call(seam, CLOCK_RATE, heap, &[]);
        delta = (numerator / rate as f64) as f32;
    } else {
        let mut d = current - last;
        if current < last || last < 0.0 {
            this.set_f32(0x108, current);
            d = 0.0;
            if current > 0.0 && current < wrap_bound {
                this.set_f32(0x108, 0.0);
                d = current;
            }
        }
        delta = d;
    }
    let reference = this.word(0x60) as i64;
    if reference != 0 {
        seam_call(seam, UPDATE_ACTOR_S, &mut references[(reference - 1) as usize], &[this_id, delta.to_bits() as i64]);
    }
    if vdispatch(seam, this, 0x34, &[]) != 0 {
        let mut keep = false;
        if reference != 0 {
            let owner = seam_call(seam, ACTION_OWNER_S, &mut references[(reference - 1) as usize], &[]);
            if owner != 0 {
                let action = actions[(owner - 1) as usize].word(0x00) as i64;
                if action != 0 {
                    let kind = seam_call(seam, ACTION_KIND, &mut actions[(action - 1) as usize], &[]);
                    if KEEP_KINDS.contains(&kind) {
                        keep = true;
                    }
                }
            }
        }
        if !keep {
            vdispatch(seam, this, 0x40, &[0]);
        }
    }
    if reference != 0 && seam_call(seam, WANTS_HELPER_S, &mut references[(reference - 1) as usize], &[]) != 0 {
        seam_call(seam, HELPER_UPDATE, this, &[]);
    }
    if this.word(0x84) != 0 {
        seam_call(seam, CTRL_TICK, this, &[delta.to_bits() as i64]);
    }
    seam_call(seam, SECOND_TICK, this, &[delta.to_bits() as i64]);
    if seam_call(seam, SKIP_UPDATES_S, this, &[0]) == 0 {
        if seam_call(seam, WANTS_FLOAT_S, this, &[]) != 0 {
            seam_call(seam, FLOAT_UPDATE, this, &[delta.to_bits() as i64]);
        }
        if reference != 0 && seam_call(seam, CACHED_FLAG_S, &mut references[(reference - 1) as usize], &[29]) != 0 {
            seam_call(seam, CACHED_UPDATE_A, this, &[delta.to_bits() as i64]);
        }
        if reference != 0 && seam_call(seam, CACHED_FLAG_S, &mut references[(reference - 1) as usize], &[30]) != 0 {
            seam_call(seam, CACHED_UPDATE_B, this, &[delta.to_bits() as i64]);
        }
        seam_call(seam, FINISH_UPDATE_S, this, &[delta.to_bits() as i64]);
    }
    this.set_f32(0x108, current);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocked_early() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        this.set_word(0x08, 1 << 21);
        let mut heap = Obj::new(None);
        let mut references: Vec<Obj> = Vec::new();
        let mut actions: Vec<Obj> = Vec::new();
        und_723100(&mut seam, &mut this, &mut heap, &mut references, &mut actions, false, 0.0, 1.0, 1);
    }
}
