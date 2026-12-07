// WV-D3 continuation (bundle A remainder): five routines
// (0x00782b00, 0x0078c0f0, 0x0078d560, 0x0078d080, 0x0078da50).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

/// Cell move helpers.
pub const FLUSH_CALL: u32 = 0x004c_1be0;
pub const CELL_AT: u32 = 0x0050_1d20;
pub const CELL_LOAD: u32 = 0x0050_3ea0;
pub const CELL_HANDLER: u32 = 0x0043_c3c0;
pub const RECEIVER_PREP: u32 = 0x0077_4e90;
pub const PLAYER_MOVE: u32 = 0x0078_20f0;
/// Actor list processing.
pub const ACTOR_STEP: u32 = 0x007b_fe30;
/// Target search helpers.
pub const TARGET_TEST: u32 = 0x004f_3990;
pub const POS_TEST: u32 = 0x0045_0be0;
/// Five-list serialise.
pub const STREAM_WRITE: u32 = 0x006e_1830;
pub const STREAM_POS: u32 = 0x006e_16c0;
pub const STREAM_PATCH: u32 = 0x006e_16e0;
pub const ENTRY_SERIALISE: u32 = 0x007e_a260;

/// 0x00782b00 - move the receiver to a position in a world: a
/// null world returns. When the flush global exists, flush it
/// (0x004c1be0). The cell coordinates are the position's x/y bit
/// patterns (as signed ints) shifted right by 12. Look the cell
/// up (0x00501d20 with (x, y)); prepare the receiver (0x00774e90
/// with (cell, world)); when there is no cell, load it
/// (0x00503ea0), and failing that ask the handler (0x0043c3c0
/// with (0, x, y, world)). When a cell exists, move the player
/// (0x007820f0 with (position, rotation, cell, flag)). The world
/// and globals are premise objects; vectors are passed as their
/// three float-bit words.
#[allow(clippy::too_many_arguments)]
pub fn und_782b00(
    seam: Seam,
    receiver: &mut Obj,
    world: Option<&mut Obj>,
    flush: Option<&mut Obj>,
    handler: &mut Obj,
    player: &mut Obj,
    position: [f32; 3],
    rotation: [f32; 3],
    world_id: i64,
    flag: bool,
) {
    let world = match world {
        Some(w) => w,
        None => return,
    };
    if let Some(f) = flush {
        seam_call(seam, FLUSH_CALL, f, &[]);
    }
    let x = (position[0].to_bits() as i32 >> 12) as i64;
    let y = (position[1].to_bits() as i32 >> 12) as i64;
    let mut cell = seam_call(seam, CELL_AT, world, &[x, y]);
    seam_call(seam, RECEIVER_PREP, receiver, &[cell, world_id]);
    if cell == 0 {
        cell = seam_call(seam, CELL_LOAD, world, &[x, y]);
        if cell == 0 {
            cell = seam_call(seam, CELL_HANDLER, handler, &[0, x, y, world_id]);
        }
    }
    if cell != 0 {
        let args: Vec<i64> = position
            .iter()
            .chain(rotation.iter())
            .map(|v| v.to_bits() as i64)
            .chain([cell, flag as i64])
            .collect();
        seam_call(seam, PLAYER_MOVE, player, &args);
    }
}

/// 0x0078c0f0 - process a range of actors: for i from the list's
/// start word (+0x14) to its end word (+0x24), take the premise
/// array's actor; when its flags word (+0x08) has none of bits
/// 21, 5 and 11: when its virtual at byte offset 0x224 is true,
/// call the virtual at byte offset 0x314; else when the virtual
/// at byte offset 0x220 is true, run the step call (0x007bfe30).
pub fn und_78c0f0(seam: Seam, list: &Obj, actors: &mut [Obj], array: &[i64]) {
    let start = list.word(0x14) as i64;
    let end = list.word(0x24) as i64;
    let mut i = start;
    while i < end {
        let actor_id = array[i as usize];
        i += 1;
        if actor_id == 0 {
            continue;
        }
        let actor = &mut actors[(actor_id - 1) as usize];
        let f = actor.word(0x08);
        if (f >> 21) & 1 == 0 && (f >> 5) & 1 == 0 && (f >> 11) & 1 == 0 {
            if vdispatch(seam, actor, 0x224, &[]) != 0 {
                vdispatch(seam, actor, 0x314, &[]);
            } else if vdispatch(seam, actor, 0x220, &[]) != 0 {
                seam_call(seam, ACTOR_STEP, actor, &[]);
            }
        }
    }
}

/// 0x0078d560 - find a reference matching the target: for each of
/// the owner's entries (data array premise, count word at +0x24)
/// until one is found: the candidate is the entry when its valid
/// virtual (byte offset 0x100) passes. As written in the canon,
/// the iterator's node starts null, so only the head candidate of
/// each entry is checked: when the target test (0x004f3990 with
/// (candidate, 1)) passes and the position test (0x00450be0 with
/// the target's word at +0x1c, on the candidate's position block
/// at its word +0x1c plus 0x90 - modelled by the candidate id and
/// the offset) passes, the candidate is the result. Returns the
/// found id or zero.
pub fn und_78d560(seam: Seam, owner: &Obj, refs: &mut [Obj], target: &mut Obj, array: &[i64]) -> i64 {
    let count = owner.word(0x24) as i64;
    let mut found = 0i64;
    let mut i = 0i64;
    while found == 0 && i < count {
        let first = array[i as usize];
        i += 1;
        if first == 0 {
            continue;
        }
        let cur = &mut refs[(first - 1) as usize];
        if vdispatch(seam, cur, 0x100, &[]) == 0 {
            continue;
        }
        if seam_call(seam, TARGET_TEST, target, &[first, 1]) != 0 {
            let o = target.word(0x1c) as i64;
            if seam_call(seam, POS_TEST, cur, &[0x1c + 0x90, o]) != 0 {
                found = first;
            }
        }
    }
    found
}

/// One list scan of 0x0078d080: walk the nodes (item id at +0x00,
/// next index+1 at +0x04; stop at a trailing empty node); for
/// each node whose item is not b, walk that item's sub-list
/// (head at item +0x38) looking for a.
fn scan_list(nodes: &[Obj], objs: &[Obj], mut idx: i64, a: i64, b: i64) -> bool {
    let mut found = false;
    while idx != 0 {
        let node = &nodes[(idx - 1) as usize];
        let item_id = node.word(0x00) as i64;
        let next = node.word(0x04) as i64;
        if next == 0 && item_id == 0 {
            break;
        }
        if found {
            break;
        }
        if item_id != 0 && item_id != b {
            let mut q = objs[(item_id - 1) as usize].word(0x38) as i64;
            while q != 0 {
                let qn = &nodes[(q - 1) as usize];
                if qn.word(0x00) as i64 == a {
                    found = true;
                    break;
                }
                q = qn.word(0x04) as i64;
            }
        }
        idx = next;
    }
    found
}

/// 0x0078d080 - whether a is linked from any item other than b:
/// scan the first list (head word at +0x50) as in the helper;
/// when found, return true. Otherwise scan the second list (head
/// word at +0x54) the same way into a separate flag - which, as
/// written in the canon, is not returned: the function returns
/// the first list's result.
pub fn und_78d080(this: &Obj, nodes: &[Obj], objs: &[Obj], a: i64, b: i64) -> bool {
    let found = scan_list(nodes, objs, this.word(0x50) as i64, a, b);
    if found {
        return true;
    }
    let _other = scan_list(nodes, objs, this.word(0x54) as i64, a, b);
    found
}

/// 0x0078da50 - serialise the owner: write the words at +0x154
/// and +0x158 (4 bytes each, 0x006e1830), then the two far words
/// (premise values, standing for the fields beyond this model's
/// block size, 4 bytes each). For each of the five lists (heads
/// are the premise list array): take the writer position
/// (0x006e16c0); walk the nodes (item id at +0x00, next index+1
/// at +0x04), serialising each item (0x007ea260 with the writer)
/// and counting it; patch the count back (0x006e16e0 with
/// (count, start)).
pub fn und_78da50(
    seam: Seam,
    owner: &Obj,
    writer: &mut Obj,
    lists: &[Obj],
    nodes: &[Obj],
    entries: &mut [Obj],
    far_values: [i64; 2],
    writer_id: i64,
) {
    for off in [0x154usize, 0x158] {
        let v = owner.word(off) as i64;
        seam_call(seam, STREAM_WRITE, writer, &[v, 4, 0]);
    }
    for v in far_values {
        seam_call(seam, STREAM_WRITE, writer, &[v, 4, 0]);
    }
    for l in 0..5usize {
        let start = seam_call(seam, STREAM_POS, writer, &[]);
        let mut count = 0i64;
        let mut idx = lists[l].word(0x00) as i64;
        while idx != 0 {
            let node = &nodes[(idx - 1) as usize];
            let item_id = node.word(0x00) as i64;
            if item_id != 0 {
                seam_call(seam, ENTRY_SERIALISE, &mut entries[(item_id - 1) as usize], &[writer_id]);
                count += 1;
            }
            idx = node.word(0x04) as i64;
        }
        seam_call(seam, STREAM_PATCH, writer, &[count, start]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linked() {
        let mut this = Obj::new(None);
        this.set_word(0x50, 1);
        let mut nodes = vec![Obj::new(None), Obj::new(None)];
        nodes[0].set_word(0x00, 2);
        nodes[1].set_word(0x00, 1);
        let mut objs = vec![Obj::new(None), Obj::new(None)];
        objs[1].set_word(0x38, 2);
        assert!(und_78d080(&this, &nodes, &objs, 1, 3));
    }
}
