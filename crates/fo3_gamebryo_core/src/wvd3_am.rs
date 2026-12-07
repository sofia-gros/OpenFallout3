// WV-D3 bundle A continued: five small routines (0x0078bac0,
// 0x0078d970, 0x0072a3d0, 0x0078d1a0, 0x0078d150).

use crate::wvd_model::{seam_call, Obj, Seam};

/// Pool reserve.
pub const POOL_RESERVE: u32 = 0xFFFF_00fb;
/// Item size for the list sum.
pub const ITEM_SIZE: u32 = 0x007e_9f80;
/// Context note, stat level, sub assign, tail call.
pub const CONTEXT_NOTE: u32 = 0x00bc_ff30;
pub const STAT_LEVEL: u32 = 0x006f_4cd0;
pub const SUB_ASSIGN: u32 = 0x0044_f850;
pub const TAIL_CALL: u32 = 0x0061_a080;
/// Item check for the kind search.
pub const ITEM_CHECK: u32 = 0x007e_9f20;

/// 0x0078bac0 - grow the pool by n: reserve (old + n) through the
/// named seam; then for i from old to the (possibly grown) count:
/// when i reaches the count, set the count to (i + 1) as u16;
/// otherwise, when the item at i exists, decrement the free count
/// (u16); clear the item at i. The pool model holds the count at
/// word +0x00 and the free count as u16 at +0x04; `old` and the
/// item slots are premises (the items are the caller's id array).
pub fn und_78bac0(seam: Seam, pool: &mut Obj, items: &mut [i64], old: i64, n: i64) {
    seam_call(seam, POOL_RESERVE, pool, &[old + n]);
    // the canon loop re-reads count each iteration and contains a
    // branch for i reaching count that cannot trigger while the
    // body runs (count never shrinks inside); the effective trace
    // is the one below
    let count = pool.word(0x00) as i64;
    let mut i = old;
    while i < count {
        if items[i as usize] != 0 {
            let f = pool.u16_at(0x04);
            pool.set_u16(0x04, f.wrapping_sub(1));
        }
        items[i as usize] = 0;
        i += 1;
    }
}

/// 0x0078d970 - sum the sizes of five node lists (heads at owner
/// +0x44 + 4*i as list indices into the node model): the size
/// starts at the premise initial value; for each list: size += 2,
/// then walk its nodes (item id at +0x00, next index+1 at +0x04;
/// the walk continues while the node has a next or an item) adding
/// each item's size (0x007e9f80). Returns the size as u16.
pub fn und_78d970(seam: Seam, owner: &Obj, nodes: &[Obj], items: &mut [Obj], initial: i64) -> u16 {
    let mut size = initial;
    for i in 0..5usize {
        size += 2;
        let mut idx = owner.word(0x44 + 4 * i) as i64;
        while idx != 0 {
            let node = &nodes[(idx - 1) as usize];
            let item_id = node.word(0x00) as i64;
            let next = node.word(0x04) as i64;
            if next == 0 && item_id == 0 {
                break;
            }
            if item_id != 0 {
                size += seam_call(seam, ITEM_SIZE, &mut items[(item_id - 1) as usize], &[]);
            }
            idx = next;
        }
    }
    size as u16
}

/// 0x0072a3d0 - when the flag byte (the flag block's byte at
/// +0x00) is non-zero: post the context note (0x00bcff30 with
/// (0xe03788, 0x121)); take the player's target (player word at
/// +0x1c); assign into its sub-object at +0x30 (0x0044f850) the
/// player's level (0x006f4cd0) plus one, as u16; run the tail call
/// (0x0061a080).
pub fn und_72a3d0(seam: Seam, this: &Obj, flag: &Obj, context: &mut Obj, player: &mut Obj, targets: &mut [Obj]) {
    if flag.byte(0x00) == 0 {
        return;
    }
    let _ = this;
    seam_call(seam, CONTEXT_NOTE, context, &[0x00e0_3788, 0x121]);
    let target_id = player.word(0x1c) as i64;
    let level = seam_call(seam, STAT_LEVEL, player, &[]);
    seam_call(seam, SUB_ASSIGN, &mut targets[(target_id - 1) as usize], &[0x30, (level + 1) as u16 as i64]);
    seam_call(seam, TAIL_CALL, context, &[]);
}

/// 0x0078d1a0 - search one of the owner's six lists by kind: for
/// kinds 0..=5, walk the list (heads are the premise list array;
/// item id at +0x00, next index+1 at +0x04): stop at a null item;
/// an item matches when its kind word (+0x04) equals the kind, its
/// context word (+0x08) equals the given context, its object word
/// (+0x0c... recorded here at +0x08/+0x0c as in the canon field
/// order: kind at +0x04, object at +0x08, context at +0x0c) equals
/// the given object or the object is zero, the index is -1 or
/// equals the item's index word (+0x28), and there is no check or
/// the item check (0x007e9f20 with the check) passes. Returns
/// whether a match was found; other kinds return false.
#[allow(clippy::too_many_arguments)]
pub fn und_78d1a0(
    seam: Seam,
    lists: &[Obj],
    nodes: &[Obj],
    items: &mut [Obj],
    object: i64,
    context: i64,
    check: i64,
    kind: i64,
    index: i64,
) -> bool {
    if !(0..=5).contains(&kind) {
        return false;
    }
    let mut idx = lists[kind as usize].word(0x00) as i64;
    while idx != 0 {
        let node = &nodes[(idx - 1) as usize];
        let item_id = node.word(0x00) as i64;
        if item_id == 0 {
            break;
        }
        idx = node.word(0x04) as i64;
        let item = &mut items[(item_id - 1) as usize];
        if item.word(0x04) as i64 == kind
            && item.word(0x0c) as i64 == context
            && (item.word(0x08) as i64 == object || object == 0)
            && (index == -1 || index == item.word(0x28) as i64)
            && (check == 0 || seam_call(seam, ITEM_CHECK, item, &[check]) != 0)
        {
            return true;
        }
    }
    false
}

/// 0x0078d150 - find an item in list k (k at most 5, else zero):
/// walk the list; stop at a null item or once a match is found;
/// an item matches when its word at +0x0c equals a and its word
/// at +0x08 equals b. Returns the item id or zero.
pub fn und_78d150(lists: &[Obj], nodes: &[Obj], items: &[Obj], a: i64, b: i64, k: i64) -> i64 {
    if k > 5 {
        return 0;
    }
    let mut idx = lists[k as usize].word(0x00) as i64;
    let mut found = 0i64;
    while idx != 0 {
        let node = &nodes[(idx - 1) as usize];
        let item_id = node.word(0x00) as i64;
        if item_id == 0 || found != 0 {
            break;
        }
        idx = node.word(0x04) as i64;
        let item = &items[(item_id - 1) as usize];
        if item.word(0x0c) as i64 == a && item.word(0x08) as i64 == b {
            found = item_id;
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_item() {
        let mut lists = vec![Obj::new(None)];
        lists[0].set_word(0x00, 1);
        let mut nodes = vec![Obj::new(None)];
        nodes[0].set_word(0x00, 1);
        let mut items = vec![Obj::new(None)];
        items[0].set_word(0x08, 7);
        items[0].set_word(0x0c, 9);
        assert_eq!(und_78d150(&lists, &nodes, &items, 9, 7, 0), 1);
    }
}
