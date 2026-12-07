// WV-D3 continuation: two routines (0x0072b980, 0x0072a620).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const ACTOR_PROBE: u32 = 0x0071_0630;
pub const ACTOR_FLAG_OFF: u32 = 0x0070_4050;
pub const SOURCE_INNER: u32 = 0x004d_aae0;
pub const MAKE_OBJECT: u32 = 0x0056_3cf0;
pub const ITEM_CALL2: u32 = 0x007f_3270;
pub const GET_ITEM_S: u32 = 0xFFFF_0167;
pub const FIND_TARGET_S: u32 = 0xFFFF_0168;
pub const IS_READY_S: u32 = 0xFFFF_0169;
pub const CAN_USE_S: u32 = 0xFFFF_016a;
pub const EQUIP_S: u32 = 0xFFFF_0163;
pub const FINISH_S: u32 = 0xFFFF_0164;
pub const PROCESS_EQUIP_S: u32 = 0xFFFF_0165;
pub const ADD_POINTS: u32 = 0x0064_8830;
pub const PLAYER_COUNT: u32 = 0x006f_4cd0;
pub const STATUS_SET: u32 = 0x0072_a480;
pub const ACTOR_CHECK4: u32 = 0xFFFF_016b;

/// 0x0072b980 - use or recharge the held item: take the item
/// (modelled seam). When there is no target (word at +0x40),
/// find one (modelled seam with the actor). The ready target is
/// the target when it exists and is ready (modelled seam). When
/// the item exists and its type byte (+0x20) is 0x17: without a
/// ready target, return; when it cannot be used (modelled
/// seam), finish with 1 (modelled seam) and return; the nested
/// type 0x22/0x23 probe block is unreachable as written (the
/// type is 0x17) and is kept literally; when the charge float
/// (+0x80) is positive, return. Otherwise: store the player's
/// source (word at +0x3c) inner call (0x004daae0) into the
/// premise context slot, make an object (0x00563cf0 with (2,
/// 0x14)), clear the slot, and return without one. Equip
/// (modelled seam with (actor, object, 0, 0, 0, 0)), add the
/// premise charge amount to the item's charge, call the item
/// (0x007f3270 with true) and finish with -1. In the other
/// branch (including a missing item, whose type read is
/// undefined in the original and treated as not-0x22 here):
/// without a ready target, return; make the object (0x00563cf0
/// with (2, 9) for type 0x22, else (2, 0xc)), equip it through
/// the actor's process (modelled seam with (ready, object, 0,
/// 0, 1, 0)) and finish with 1.
#[allow(clippy::too_many_arguments)]
pub fn und_72b980(
    seam: Seam,
    this: &mut Obj,
    actor: &mut Obj,
    player: &Obj,
    sources: &mut [Obj],
    items: &mut [Obj],
    targets: &mut [Obj],
    process: &mut Obj,
    heap: &mut Obj,
    ctx_slot: &mut i64,
    actor_id: i64,
    charge_add: f32,
) {
    let item = seam_call(seam, GET_ITEM_S, this, &[]);
    if this.word(0x40) == 0 {
        seam_call(seam, FIND_TARGET_S, this, &[actor_id]);
    }
    let target = this.word(0x40) as i64;
    let mut ready = 0i64;
    if target != 0 && seam_call(seam, IS_READY_S, &mut targets[(target - 1) as usize], &[]) != 0 {
        ready = target;
    }
    let itype = if item != 0 { items[(item - 1) as usize].byte(0x20) } else { 0 };
    if item != 0 && itype == 0x17 {
        if ready == 0 {
            return;
        }
        if seam_call(seam, CAN_USE_S, &mut targets[(ready - 1) as usize], &[]) == 0 {
            seam_call(seam, FINISH_S, this, &[actor_id, 1]);
            return;
        }
        if itype == 0x22 || itype == 0x23 {
            let mut out = 0i64;
            if seam_call(seam, ACTOR_PROBE, actor, &[ready, 0, 0, 0]) != 0 {
                out = 1;
                let _ = out;
                seam_call(seam, ACTOR_FLAG_OFF, actor, &[0]);
                vdispatch(seam, actor, 0x418, &[ready, 0, 0, 0, 0, 0, 1, 0]);
                return;
            }
        }
        if items[(item - 1) as usize].f32_at(0x80) > 0.0 {
            return;
        }
        let source = player.word(0x3c) as i64;
        *ctx_slot = seam_call(seam, SOURCE_INNER, &mut sources[(source - 1) as usize], &[]);
        let obj = seam_call(seam, MAKE_OBJECT, heap, &[2, 0x14]);
        *ctx_slot = 0;
        if obj == 0 {
            return;
        }
        seam_call(seam, EQUIP_S, this, &[actor_id, obj, 0, 0, 0, 0]);
        let charge = items[(item - 1) as usize].f32_at(0x80) + charge_add;
        items[(item - 1) as usize].set_f32(0x80, charge);
        seam_call(seam, ITEM_CALL2, &mut items[(item - 1) as usize], &[1]);
        seam_call(seam, FINISH_S, this, &[actor_id, -1]);
    } else {
        if ready == 0 {
            return;
        }
        let obj = if itype == 0x22 {
            seam_call(seam, MAKE_OBJECT, heap, &[2, 9])
        } else {
            seam_call(seam, MAKE_OBJECT, heap, &[2, 0xc])
        };
        seam_call(seam, PROCESS_EQUIP_S, process, &[ready, obj, 0, 0, 1, 0]);
        seam_call(seam, FINISH_S, this, &[actor_id, 1]);
    }
}

/// 0x0072a620 - award progress points: without an owner or
/// when the actor's check (modelled seam) fails, return. When
/// the player's progress status (premise object) is blocked
/// (byte at +0x08), the code is not 24, or the amount is not
/// positive, return. Convert the amount to an integer; when
/// positive, add the points (0x00648830). Take the player's
/// count (0x006f4cd0); when it is below the premise threshold,
/// set the status (0x0072a480 with the count - called again, as
/// written - plus 1).
pub fn und_72a620(
    seam: Seam,
    actor: &mut Obj,
    player: &mut Obj,
    status: &mut Obj,
    heap: &mut Obj,
    owner_present: bool,
    code: i64,
    amount: f32,
    threshold: i64,
) {
    if !owner_present {
        return;
    }
    if seam_call(seam, ACTOR_CHECK4, actor, &[]) == 0 {
        return;
    }
    if status.byte(0x08) != 0 || code != 24 || !(amount > 0.0) {
        return;
    }
    let n = amount as i64;
    if n > 0 {
        seam_call(seam, ADD_POINTS, heap, &[n]);
    }
    let count = seam_call(seam, PLAYER_COUNT, player, &[]);
    if count < threshold {
        let again = seam_call(seam, PLAYER_COUNT, player, &[]);
        seam_call(seam, STATUS_SET, status, &[again + 1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a620_no_owner() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut actor = Obj::new(None);
        let mut player = Obj::new(None);
        let mut status = Obj::new(None);
        let mut heap = Obj::new(None);
        und_72a620(&mut seam, &mut actor, &mut player, &mut status, &mut heap, false, 24, 3.0, 10);
    }
}
