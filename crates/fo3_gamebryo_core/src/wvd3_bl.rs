// WV-D3 continuation: two routines (0x007213f0, 0x007214b0).
// The caster member's virtual calls are modelled on this
// object (the member sits inside the actor).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const CASTER_MODE: u32 = 0x006a_ff40;
pub const PLAYER_APPLY: u32 = 0x0077_7d40;
pub const APPLY_ALCHEMY: u32 = 0x0072_13f0;
pub const APPLY_OBJECT: u32 = 0x0072_12f0;

/// 0x007213f0 - apply a magic item through the caster: a null
/// item returns false. When this actor is not the player
/// (premise) or the force flag is set: set the caster's active
/// item (virtual at byte offset 0x40 with the item), run the
/// caster mode call (0x006aff40 with 0), and - for a non-player
/// only - equip the item (virtual at byte offset 0x17c with
/// (item, count, true, false, false, false, false, false, true,
/// false)). Otherwise (the player, unforced): ask the player
/// (0x00777d40 with the item); when it answers true, equip the
/// same way. Returns the result (true in the first branch).
pub fn und_7213f0(
    seam: Seam,
    this: &mut Obj,
    player: &mut Obj,
    item: i64,
    count: i64,
    force: bool,
    is_player: bool,
) -> bool {
    if item == 0 {
        return false;
    }
    let mut result = true;
    if !is_player || force {
        vdispatch(seam, this, 0x40, &[item]);
        seam_call(seam, CASTER_MODE, this, &[0]);
        if !is_player {
            vdispatch(
                seam,
                this,
                0x17c,
                &[item, count, 1, 0, 0, 0, 0, 0, 1, 0],
            );
        }
    } else {
        result = seam_call(seam, PLAYER_APPLY, player, &[item]) != 0;
        if result {
            vdispatch(
                seam,
                this,
                0x17c,
                &[item, count, 1, 0, 0, 0, 0, 0, 1, 0],
            );
        }
    }
    result
}

/// 0x007214b0 - consume or remove a magic item: read the item's
/// type (its virtual at byte offset 0x18). Only types 7 and 8
/// proceed. When applying: type 7 goes to the alchemy apply
/// (0x007213f0 with (item, 0, 1)); type 8 to the object apply
/// (0x007212f0 with (item, 0, 1)). When not applying: set the
/// caster's current spell state (virtual at byte offset 0x40
/// with the item), run the caster mode call (0x006aff40 with
/// 0), and remove the item (virtual at byte offset 0x17c with
/// (item, 0, 1, 0, 0, 0, 0, 0, 1, 0)). The bound-object cast is
/// the identity in this model.
pub fn und_7214b0(seam: Seam, this: &mut Obj, items: &mut [Obj], item: i64, apply: bool) {
    if item == 0 {
        return;
    }
    let it = &mut items[(item - 1) as usize];
    let ty = vdispatch(seam, it, 0x18, &[]);
    if ty != 7 && ty != 8 {
        return;
    }
    if apply {
        if ty == 7 {
            seam_call(seam, APPLY_ALCHEMY, this, &[item, 0, 1]);
        } else {
            seam_call(seam, APPLY_OBJECT, this, &[item, 0, 1]);
        }
    } else {
        vdispatch(seam, this, 0x40, &[item]);
        seam_call(seam, CASTER_MODE, this, &[0]);
        vdispatch(seam, this, 0x17c, &[item, 0, 1, 0, 0, 0, 0, 0, 1, 0]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn null_item() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut player = Obj::new(None);
        assert!(!und_7213f0(&mut seam, &mut this, &mut player, 0, 1, false, false));
    }
}
