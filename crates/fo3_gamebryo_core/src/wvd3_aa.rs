// WV-D3 bundle A continued: the consume/remove-object routine
// (0x007212f0). Table function pointers are named seams.

use crate::wvd_model::{seam_call, Obj, Seam};

/// Blocked message, script-event pair, cast check.
pub const BLOCKED_MSG: u32 = 0x0061_b850;
pub const SCRIPT_EVENT: u32 = 0x0051_8df0;
pub const MANAGER_CHECK: u32 = 0x0082_57f0;
pub const CAST_CHECK: u32 = 0x0077_7d40;
pub const CASTER_FINISH: u32 = 0x006a_ff40;
/// Object/owner/caster table entries (named seams).
pub const TABLE_BLOCKED: u32 = 0xFFFF_00df;
pub const TABLE_EFFECT: u32 = 0xFFFF_00e0;
pub const CASTER_APPLY: u32 = 0xFFFF_00e1;
pub const TABLE_REMOVE: u32 = 0xFFFF_00e2;

/// 0x007212f0 - consume/remove an object from the owner: a null
/// object returns. When the object's table blocked entry (named
/// seam) is true: when the owner is the player premise, emit the
/// blocked message (0x0061b850 with the premise string ids and
/// float bits); return either way. When the manager check
/// (0x008257f0) fails, fire the two script events (0x00518df0 with
/// (owner, count, 2) and (object, owner word at +0x40, 2)). The
/// effect pointer is the object's effect-data word at +0x30 when
/// its table effect entry (named seam) is true, else zero. When the
/// owner is the player and not special: the cast check
/// (0x00777d40 with the effect) failing returns; otherwise apply
/// the caster (embedded at owner +0x80; named seam with the effect),
/// finish the cast (0x006aff40 with 0), and when the owner is the
/// player return. Finally remove through the owner's table (named
/// seam) with (object, count, 1, 0, 0, 0, 0, 0, 1, 0).
#[allow(clippy::too_many_arguments)]
pub fn und_7212f0(
    seam: Seam,
    owner: &mut Obj,
    object: &mut Obj,
    manager: &mut Obj,
    object_id: i64,
    count: i64,
    special: bool,
    is_player: bool,
    msg_args: [i64; 5],
) {
    if object_id == 0 {
        return;
    }
    if seam_call(seam, TABLE_BLOCKED, object, &[]) != 0 {
        if is_player {
            seam_call(seam, BLOCKED_MSG, owner, &msg_args);
        }
        return;
    }
    if seam_call(seam, MANAGER_CHECK, manager, &[]) == 0 {
        seam_call(seam, SCRIPT_EVENT, owner, &[count, 2]);
        let arg = owner.word(0x40) as i64;
        seam_call(seam, SCRIPT_EVENT, object, &[arg, 2]);
    }
    let mut effect = 0i64;
    if seam_call(seam, TABLE_EFFECT, object, &[]) != 0 {
        effect = object.word(0x30) as i64;
    }
    if is_player && !special {
        if seam_call(seam, CAST_CHECK, owner, &[effect]) == 0 {
            return;
        }
    } else {
        seam_call(seam, CASTER_APPLY, owner, &[effect]);
        seam_call(seam, CASTER_FINISH, owner, &[0]);
        if is_player {
            return;
        }
    }
    seam_call(
        seam,
        TABLE_REMOVE,
        owner,
        &[object_id, count, 1, 0, 0, 0, 0, 0, 1, 0],
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn null_object() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let (mut o, mut ob, mut m) = (Obj::new(None), Obj::new(None), Obj::new(None));
        und_7212f0(&mut seam, &mut o, &mut ob, &mut m, 0, 0, false, false, [0; 5]);
    }
}
