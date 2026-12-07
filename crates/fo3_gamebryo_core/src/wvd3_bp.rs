// WV-D3 continuation: two routines (0x0078d660, 0x00780df0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const GET_GROUP: u32 = 0x0040_dd80;
pub const ACTOR_INFO: u32 = 0x0076_6020;
pub const LIST_REMOVE3: u32 = 0x0042_1610;

/// 0x0078d660 - for each reference (count word at +0x24) of the
/// premise array whose virtual at byte offset 0x100 passes:
/// call its processor's virtual (the processor is the
/// reference's word at +0x60) at byte offset 0x2c0 with
/// (argument, 3).
pub fn und_78d660(seam: Seam, this: &Obj, refs: &mut [Obj], array: &[i64], procs: &mut [Obj], a: i64) {
    let count = this.word(0x24) as i64;
    let mut i = 0i64;
    while i < count {
        let r_id = array[i as usize];
        i += 1;
        if r_id == 0 {
            continue;
        }
        let r = &mut refs[(r_id - 1) as usize];
        if vdispatch(seam, r, 0x100, &[]) != 0 {
            let proc = r.word(0x60) as i64;
            if proc != 0 {
                vdispatch(seam, &mut procs[(proc - 1) as usize], 0x2c0, &[a, 3]);
            }
        }
    }
}

/// 0x00780df0 - count the qualifying actors in the player's
/// group: the group comes from the player's member call
/// (0x0040dd80, the member at +0x40 modelled on the player).
/// Walk its list (head word at +0x0c; nodes: data at +0x00,
/// next index+1 at +0x04) while nodes have data: an actor
/// qualifies when its word at +0x60 is set, its info call
/// (0x00766020, called twice as written) returns an info whose
/// kind byte (+0x20) is 1, and its owner virtual (byte offset
/// 0x2c8) returns the player. Qualifying: advance and count up.
/// Otherwise: remove the actor from the list (0x00421610 on the
/// head node), restart from the head, and reset the count to
/// zero. Returns the final count. The removal mutates the real
/// list; in this model it is a seam, so the restart reads the
/// head word again from the group block (a premise copy is
/// kept in the group object).
pub fn und_780df0(
    seam: Seam,
    player: &mut Obj,
    group: &mut Obj,
    nodes: &[Obj],
    actors: &mut [Obj],
    infos: &[Obj],
    player_id: i64,
) -> i64 {
    let g = seam_call(seam, GET_GROUP, player, &[]);
    if g == 0 {
        return 0;
    }
    let mut count = 0i64;
    let mut idx = group.word(0x0c) as i64;
    while idx != 0 {
        let node = &nodes[(idx - 1) as usize];
        let actor_id = node.word(0x00) as i64;
        if actor_id == 0 {
            break;
        }
        let actor = &mut actors[(actor_id - 1) as usize];
        let mut qualifies = false;
        if actor.word(0x60) != 0 {
            let info = seam_call(seam, ACTOR_INFO, actor, &[]);
            if info != 0 {
                let info2 = seam_call(seam, ACTOR_INFO, actor, &[]);
                if infos[(info2 - 1) as usize].byte(0x20) == 1
                    && vdispatch(seam, actor, 0x2c8, &[]) == player_id
                {
                    qualifies = true;
                }
            }
        }
        if qualifies {
            idx = node.word(0x04) as i64;
            count += 1;
        } else {
            let head = group.word(0x0c) as i64;
            if head != 0 {
                let mut head_obj = nodes[(head - 1) as usize].clone();
                seam_call(seam, LIST_REMOVE3, &mut head_obj, &[actor_id]);
            }
            idx = group.word(0x0c) as i64;
            count = 0;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_group() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut player = Obj::new(None);
        let mut group = Obj::new(None);
        let mut actors: Vec<Obj> = Vec::new();
        let infos: Vec<Obj> = Vec::new();
        let r = und_780df0(&mut seam, &mut player, &mut group, &[], &mut actors, &infos, 1);
        assert_eq!(r, 0);
    }
}
