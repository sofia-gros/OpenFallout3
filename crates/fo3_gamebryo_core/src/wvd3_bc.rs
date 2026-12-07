// WV-D3 continuation: two routines (0x007900d0, 0x0078d790).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const ELEM_ACTOR: u32 = 0x0076_6020;
pub const ACTOR_TEST: u32 = 0x007e_a390;
pub const ACTOR_NOTIFY: u32 = 0x007e_ac90;
pub const LIST_APPEND: u32 = 0x0049_fac0;
pub const LIST_DESTROY: u32 = 0x006c_8220;
pub const HEAP_FREE4: u32 = 0x0086_ba60;
pub const NEW_LIST: u32 = 0xFFFF_0114;
pub const PLAYER_TEST: u32 = 0x0077_08e0;
pub const REF_CALL_A: u32 = 0x0070_4050;
pub const REF_CALL_B: u32 = 0x0070_a680;

/// 0x007900d0 - collect or notify the matching actors: walk
/// the premise array (count word at +0x30): for each element
/// whose slot virtual (byte offset 0x100) passes, get its actor
/// (0x00766020); when the actor exists and its word at +0x20 is
/// 0x15 and its test (0x007ea390 with the value) passes: create
/// the result list on first use (allocation seam); then either
/// notify the actor (0x007eac90 with (value, element)) when the
/// notify flag is set, or append the element to the result
/// (0x0049fac0). At the end: when notifying, destroy (0x006c8220)
/// and free (0x0086ba60) the result if it was created and return
/// zero; otherwise return the result id (zero when never
/// created).
pub fn und_7900d0(
    seam: Seam,
    this: &Obj,
    heap: &mut Obj,
    elems: &mut [Obj],
    array: &[i64],
    actors: &mut [Obj],
    result: &mut Obj,
    value: i64,
    notify: bool,
) -> i64 {
    let count = this.word(0x30) as i64;
    let mut created = false;
    let mut i = 0i64;
    while i < count {
        let e_id = array[i as usize];
        i += 1;
        if e_id == 0 {
            continue;
        }
        let e = &mut elems[(e_id - 1) as usize];
        if vdispatch(seam, e, 0x100, &[]) == 0 {
            continue;
        }
        let actor = seam_call(seam, ELEM_ACTOR, e, &[]);
        if actor == 0 {
            continue;
        }
        let a = &mut actors[(actor - 1) as usize];
        if a.word(0x20) != 0x15 {
            continue;
        }
        if seam_call(seam, ACTOR_TEST, a, &[value]) == 0 {
            continue;
        }
        if !created {
            seam_call(seam, NEW_LIST, heap, &[]);
            created = true;
        }
        if notify {
            seam_call(seam, ACTOR_NOTIFY, a, &[value, e_id]);
        } else {
            seam_call(seam, LIST_APPEND, result, &[e_id]);
        }
    }
    if notify {
        if created {
            seam_call(seam, LIST_DESTROY, result, &[]);
            seam_call(seam, HEAP_FREE4, heap, &[1]);
        }
        return 0;
    }
    if created {
        1
    } else {
        0
    }
}

/// 0x0078d790 - activate references: a null parameter returns.
/// For each reference in the premise array (count word at
/// +0x30): when it is a reference (virtual at byte offset
/// 0x110, reading the canon's hex-numbered slots), is not
/// disabled (virtual at byte offset 0x22c with 0) and the
/// player's test (0x007708e0 with (reference, 0)) passes: run
/// the two calls 0x00704050 (with 0) and 0x0070a680 (with
/// (parameter, 0, 0)).
pub fn und_78d790(
    seam: Seam,
    this: &Obj,
    refs: &mut [Obj],
    array: &[i64],
    player: &mut Obj,
    p: i64,
) {
    if p == 0 {
        return;
    }
    let count = this.word(0x30) as i64;
    let mut i = 0i64;
    while i < count {
        let r_id = array[i as usize];
        i += 1;
        if r_id == 0 {
            continue;
        }
        let r = &mut refs[(r_id - 1) as usize];
        if vdispatch(seam, r, 0x110, &[]) != 0
            && vdispatch(seam, r, 0x22c, &[0]) == 0
            && seam_call(seam, PLAYER_TEST, player, &[r_id, 0]) != 0
        {
            seam_call(seam, REF_CALL_A, r, &[0]);
            seam_call(seam, REF_CALL_B, r, &[p, 0, 0]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collect_empty() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let this = Obj::new(None);
        let mut heap = Obj::new(None);
        let mut elems: Vec<Obj> = Vec::new();
        let mut actors: Vec<Obj> = Vec::new();
        let mut result = Obj::new(None);
        let r = und_7900d0(&mut seam, &this, &mut heap, &mut elems, &[], &mut actors, &mut result, 5, false);
        assert_eq!(r, 0);
    }
}
