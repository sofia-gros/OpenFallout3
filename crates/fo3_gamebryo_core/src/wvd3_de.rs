// WV-D3 bundle B batch 15: six routines (0x0079c170, 0x0079c1e0,
// 0x0079c310, 0x0079c360, 0x0079c3f0, 0x0079c520).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const SAVE_CALL: u32 = 0x006e_1830;
pub const LOAD_CALL: u32 = 0x006e_0750;
pub const SUB_CHECK_K: u32 = 0x007a_3d70;
pub const MOVE_CALL: u32 = 0x005b_b270;
pub const FIND_CALL: u32 = 0x00be_a7b0;
pub const ITEM_CHECK_K: u32 = 0x0079_c310;
pub const TARGET_CALL_K: u32 = 0x0079_bf10;
pub const READY_CALL: u32 = 0x0072_4400;
pub const MGR_CALL_K: u32 = 0x006f_23b0;
pub const GUARD_ON_S: u32 = 0xFFFF_01bb;
pub const GUARD_OFF_S: u32 = 0xFFFF_01bc;
pub const RELEASE_S: u32 = 0xFFFF_01bd;

/// 0x0079c170 - save the six flag bytes: for each of the six
/// bytes starting at the premise base offset, the buffer runs
/// its save call (0x006e1830 with (offset, 1, 0), folded onto
/// the buffer object with the byte offset as an argument).
pub fn und_79c170(seam: Seam, buffer: &mut Obj, base: i64) {
    for k in 0..6i64 {
        seam_call(seam, SAVE_CALL, buffer, &[base + k, 1, 0]);
    }
}

/// 0x0079c1e0 - load the six record bytes: for each of the six
/// bytes starting at the premise base offset, the buffer runs
/// its load call (0x006e0750 with (offset, 1), folded onto the
/// buffer object).
pub fn und_79c1e0(seam: Seam, buffer: &mut Obj, base: i64) {
    for k in 0..6i64 {
        seam_call(seam, LOAD_CALL, buffer, &[base + k, 1]);
    }
}

/// 0x0079c310 - the uniqueness check: with a target, scan the
/// entries (premise array; an entry's object word at +0x00 and
/// its bc word at a premise offset): an entry holding the
/// target fails; the target's sub member (its word at +0x80)
/// passing its check (0x007a3d70 with the bc) fails. Otherwise
/// true.
pub fn und_79c310(
    seam: Seam,
    entries: &[Obj],
    objs: &[Obj],
    subs: &mut [Obj],
    a: i64,
    bc_off: usize,
) -> bool {
    if a != 0 {
        let sub = objs[(a - 1) as usize].word(0x80) as i64;
        for e in entries {
            let o = e.word(0x00) as i64;
            if o == a {
                return false;
            }
            if o != 0 {
                let bc = objs[(o - 1) as usize].word(bc_off) as i64;
                if sub != 0 && seam_call(seam, SUB_CHECK_K, &mut subs[(sub - 1) as usize], &[bc]) != 0 {
                    return false;
                }
            }
        }
    }
    true
}

/// 0x0079c360 - remove a key from the table (entries are a
/// modelled vector of keys; the count is its length): without
/// entries, return 0. Find the key; missing returns 0. Found
/// with a single entry returns 1 (the count is NOT decremented,
/// as written). Otherwise: the mask ((2 << (bits - 1)) - 1) <<
/// shift (premise config) is cleared from the flags word
/// (premise offset); the move count size - i - 1 is clamped to
/// at most 1... as written, move is set to 1 whenever it is at
/// least 1; the move call (0x005bb270 with (i, size - move,
/// move)) runs (modelled by copying that entry into slot i);
/// the last entry is dropped; return 0.
pub fn und_79c360(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    entries: &mut Vec<i64>,
    key: i64,
    bits: i64,
    shift: i64,
    flags_off: usize,
) -> i64 {
    let size = entries.len() as i64;
    if size > 0 {
        let mut found: Option<usize> = None;
        for (i, &k) in entries.iter().enumerate() {
            if k == key {
                found = Some(i);
                break;
            }
        }
        let i = match found {
            None => return 0,
            Some(i) => i,
        };
        if size == 1 {
            return size;
        }
        let mask = ((2i64 << (bits - 1)) - 1) << shift;
        let flags = this.word(flags_off);
        this.set_word(flags_off, flags & !(mask as u32));
        let mut mv = size - i as i64 - 1;
        if mv >= 1 {
            mv = 1;
        }
        seam_call(seam, MOVE_CALL, heap, &[i as i64, size - mv, mv]);
        if mv >= 1 {
            entries[i] = entries[(size - mv) as usize];
        }
        entries.pop();
    }
    0
}

/// 0x0079c3f0 - guarded dispatch: take the guard (modelled
/// seams around the body); find the item (0x00bea7b0 with the
/// key; the item id is a premise); when found and the item's
/// check (0x0079c310 with b) fails, the result is false;
/// otherwise the result is the target's call (0x0079bf10 with
/// (a, b, weight, item, c, d)).
pub fn und_79c3f0(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    items: &mut [Obj],
    targets: &mut [Obj],
    key: i64,
    a: i64,
    b: i64,
    weight: f32,
    target: i64,
    c: i64,
    d: i64,
    item: i64,
) -> bool {
    seam_call(seam, GUARD_ON_S, this, &[]);
    let found = seam_call(seam, FIND_CALL, heap, &[key, item]) != 0;
    let result = if found && seam_call(seam, ITEM_CHECK_K, &mut items[(item - 1) as usize], &[b]) == 0 {
        false
    } else {
        seam_call(seam, TARGET_CALL_K, &mut targets[(target - 1) as usize], &[a, b, weight.to_bits() as i64, item, c, d]) != 0
    };
    seam_call(seam, GUARD_OFF_S, this, &[]);
    result
}

/// 0x0079c520 - destroy the holder: when the reservation (word
/// at +0x18) exists and has an actor (premise word offset):
/// when the ready call (0x00724400) fails, the actor releases
/// the reservation (modelled seam with the reservation);
/// otherwise the manager (premise object) runs its call
/// (0x006f23b0 with the reservation).
pub fn und_79c520(
    seam: Seam,
    this: &Obj,
    heap: &mut Obj,
    reservations: &[Obj],
    actors: &mut [Obj],
    mgr: &mut Obj,
    actor_off: usize,
) {
    let r = this.word(0x18) as i64;
    if r != 0 {
        let actor = reservations[(r - 1) as usize].word(actor_off) as i64;
        if actor != 0 {
            if seam_call(seam, READY_CALL, heap, &[]) == 0 {
                seam_call(seam, RELEASE_S, &mut actors[(actor - 1) as usize], &[r]);
            } else {
                seam_call(seam, MGR_CALL_K, mgr, &[r]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c360_single() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut heap = Obj::new(None);
        let mut entries = vec![42i64];
        assert_eq!(und_79c360(&mut seam, &mut this, &mut heap, &mut entries, 42, 3, 4, 0x10), 1);
        assert_eq!(entries.len(), 1);
    }
}
