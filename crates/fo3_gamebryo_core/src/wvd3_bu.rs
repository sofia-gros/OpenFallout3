// WV-D3 continuation: one routine (0x00731eb0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const REQ_MODE: u32 = 0x005a_d6b0;
pub const REQ_FILTER: u32 = 0x005a_d6d0;
pub const REQ_COUNT: u32 = 0x004a_0890;
pub const ACT_PICK: u32 = 0x005a_8190;
pub const INV_COUNT: u32 = 0x007e_cc00;
pub const INV_REMOVE: u32 = 0x007e_cb00;
pub const TARGET_CHECK: u32 = 0x006f_8d70;
pub const CLOCK_NOW: u32 = 0x006e_2a90;

/// 0x00731eb0 - satisfy a target's request from the inventory:
/// the activity (virtual at byte offset 0x278) and its request
/// (word at +0x20) must exist. The mode (0x005ad6b0) gives
/// single (0 or 3) and filtered (1). The inventory (virtual at
/// byte offset 0x270) and the filter (0x005ad6d0) are taken.
/// The inventory's entry chain (first entry embedded at
/// +0x10/+0x14, then pool entries with form at +0x00 and next
/// index+1 at +0x04) is walked until an entry's form is the
/// player; found records whether one was reached. The
/// requested count is 1 when single, else the request's count
/// (0x004a0890). The missing count subtracts the inventory
/// count (0x007ecc00 with (target, filter)) when filtered. For
/// each missing item: select the activity's pick (0x005a8190
/// with (target, true)) through the select virtual (byte
/// offset 0x12c); when the selected form field (word at +0x40)
/// is empty, jump to the no-selection path. When the form is
/// usable (its virtual at byte offset 0x100): when it is not
/// the player, handle it (virtual at byte offset 0xc8 with
/// (target, activity, false)), re-take the inventory and remove
/// the form (0x007ecb00); when it is the player, decrement the
/// requested count and set found. Finish: when found, select
/// the player; when requested is still positive, subtract the
/// inventory count again. Then the position test: the position
/// float is at +0xf4 when the alternate-position virtual (byte
/// offset 0x208) passes, else at +0x14; when the absolute
/// difference to the clock (0x006e2a90) reaches the premise
/// threshold, or a form is selected and nothing is requested,
/// complete (virtual at byte offset 0x284 with (target, true)).
/// The no-selection path: when not single, it merges into the
/// finish path; otherwise, when found, select the player; when
/// the target check (0x006f8d70) fails, run the fallback
/// (virtual at byte offset 0x290 with the target); complete.
#[allow(clippy::too_many_arguments)]
pub fn und_731eb0(
    seam: Seam,
    this: &mut Obj,
    clock: &mut Obj,
    activities: &mut [Obj],
    requests: &mut [Obj],
    inventories: &mut [Obj],
    entries: &[Obj],
    forms: &mut [Obj],
    target: &mut Obj,
    target_id: i64,
    player_id: i64,
    threshold: f32,
) {
    let activity = vdispatch(seam, this, 0x278, &[]);
    if activity == 0 {
        return;
    }
    let request = activities[(activity - 1) as usize].word(0x20) as i64;
    if request == 0 {
        return;
    }
    let req = &mut requests[(request - 1) as usize];
    let mode = seam_call(seam, REQ_MODE, req, &[]);
    let single = mode == 0 || mode == 3;
    let filtered = mode == 1;
    let inventory = vdispatch(seam, this, 0x270, &[]);
    let filter = seam_call(seam, REQ_FILTER, req, &[]);
    // entry walk for the player form
    let mut found = false;
    if inventory != 0 {
        let inv = &inventories[(inventory - 1) as usize];
        let mut form = inv.word(0x10) as i64;
        let mut next = inv.word(0x14) as i64;
        loop {
            if form == player_id {
                found = true;
                break;
            }
            if next == 0 {
                break;
            }
            let e = &entries[(next - 1) as usize];
            form = e.word(0x00) as i64;
            next = e.word(0x04) as i64;
        }
    }
    let mut requested = if single {
        1
    } else {
        seam_call(seam, REQ_COUNT, req, &[])
    };
    let mut missing = requested;
    if filtered && inventory != 0 {
        missing -= seam_call(
            seam,
            INV_COUNT,
            &mut inventories[(inventory - 1) as usize],
            &[target_id, filter],
        );
    }
    let mut no_selection = false;
    let mut i = 0i64;
    while i < missing {
        i += 1;
        let pick = seam_call(
            seam,
            ACT_PICK,
            &mut activities[(activity - 1) as usize],
            &[target_id, 1],
        );
        vdispatch(seam, this, 0x12c, &[pick]);
        let selected = this.word(0x40) as i64;
        if selected == 0 {
            no_selection = true;
            break;
        }
        let form = &mut forms[(selected - 1) as usize];
        if vdispatch(seam, form, 0x100, &[]) != 0 {
            if selected != player_id {
                vdispatch(seam, this, 0xc8, &[target_id, activity, 0]);
                let inv2 = vdispatch(seam, this, 0x270, &[]);
                if inv2 != 0 {
                    seam_call(
                        seam,
                        INV_REMOVE,
                        &mut inventories[(inv2 - 1) as usize],
                        &[selected],
                    );
                }
            } else {
                requested -= 1;
                found = true;
            }
        }
    }
    if no_selection && single {
        if found {
            vdispatch(seam, this, 0x12c, &[player_id]);
        }
        if seam_call(seam, TARGET_CHECK, target, &[]) == 0 {
            vdispatch(seam, this, 0x290, &[target_id]);
        }
        vdispatch(seam, this, 0x284, &[target_id, 1]);
        return;
    }
    // finish path (also the merge target of no-selection when
    // not single)
    if found {
        vdispatch(seam, this, 0x12c, &[player_id]);
    }
    if requested > 0 && inventory != 0 {
        requested -= seam_call(
            seam,
            INV_COUNT,
            &mut inventories[(inventory - 1) as usize],
            &[target_id, filter],
        );
    }
    let position = if vdispatch(seam, this, 0x208, &[]) != 0 {
        this.f32_at(0xf4)
    } else {
        this.f32_at(0x14)
    };
    let now = seam_call(seam, CLOCK_NOW, clock, &[]);
    let difference = f32::from_bits(now as u32) - position;
    if difference.abs() >= threshold || (this.word(0x40) != 0 && requested <= 0) {
        vdispatch(seam, this, 0x284, &[target_id, 1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_activity() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut clock = Obj::new(None);
        let mut activities: Vec<Obj> = Vec::new();
        let mut requests: Vec<Obj> = Vec::new();
        let mut inventories: Vec<Obj> = Vec::new();
        let mut forms: Vec<Obj> = Vec::new();
        let mut target = Obj::new(None);
        und_731eb0(
            &mut seam,
            &mut this,
            &mut clock,
            &mut activities,
            &mut requests,
            &mut inventories,
            &[],
            &mut forms,
            &mut target,
            2,
            1,
            1.0,
        );
    }
}
