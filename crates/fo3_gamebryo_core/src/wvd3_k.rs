// WV-D3 bundle A continued: recursive detach, pair-list process and
// the two queue rows (0x00570xxx-0x00571xxx).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam, SEAM_CONSTRUCT};

pub const HEAP_ALLOC: u32 = 0x0086_b930;
pub const HEAP_FREE: u32 = 0x0086_ba60;
/// Resolve an object by id.
pub const RESOLVE_OBJECT: u32 = 0x0045_5190;
/// Position-based test call.
pub const POSITION_TEST: u32 = 0x0051_8df0;
/// Actor attach / update calls.
pub const ACTOR_ATTACH: u32 = 0x004e_8130;
pub const ACTOR_UPDATE: u32 = 0x004e_6c50;
/// Named seam: node allocation through a list's allocator.
pub const SEAM_ALLOC_NODE: u32 = 0xFFFF_0070;

/// Shared add-tail for the two queue rows: allocate a node through
/// the list allocator seam, store the pair id, link after the tail.
/// List fields (relative to the queue block): head +0x10, tail +0x14,
/// count +0x18. Node fields: next +0x00, previous +0x04, data +0x08.
fn add_tail(seam: Seam, queue: &mut Obj, nodes: &mut Vec<Obj>, pair_id: i64) {
    let node_id = seam_call(seam, SEAM_ALLOC_NODE, queue, &[]);
    let mut node = Obj::new(None);
    seam_call(seam, SEAM_CONSTRUCT, &mut node, &[]);
    node.set_word(0x08, pair_id as u32);
    node.set_word(0x00, 0);
    let tail = queue.word(0x14);
    node.set_word(0x04, tail);
    nodes.push(node);
    let nid = nodes.len() as u32;
    if tail != 0 {
        nodes[(tail - 1) as usize].set_word(0x00, nid);
    } else {
        queue.set_word(0x10, nid);
    }
    let c = queue.word(0x18) + 1;
    queue.set_word(0x18, c);
    queue.set_word(0x14, nid);
}

/// 0x00570580 - recursive detach: with a null object, return. When
/// the smart pointer at +0x1c is set, assign it null: the old target's
/// count (at target +0x04) decrements and its delete slot (byte
/// offset 0x04) dispatches at zero. The canon then re-reads the
/// pointer - now null - so the detach branch is dead and never runs
/// (recorded as-is). When the object is a node (virtual at byte
/// offset 0x00 returns a node index plus one), recurse into each
/// child (count unsigned short at node +0x26; child ids are words of
/// the child block).
pub fn und_570580(
    seam: Seam,
    arena: &mut [Obj],
    nodes: &mut [Obj],
    child_blocks: &mut [Obj],
    target: &mut Obj,
    index: usize,
) {
    if arena[index].word(0x1c) != 0 {
        let refs = (target.word(0x04) as i32).wrapping_sub(1);
        target.set_word(0x04, refs as u32);
        if refs == 0 {
            vdispatch(seam, target, 0x04, &[]);
        }
        arena[index].set_word(0x1c, 0);
        // re-read gives null: the detach call is unreachable
    }
    let node_id = {
        let obj = &mut arena[index];
        vdispatch(seam, obj, 0x00, &[])
    };
    if node_id != 0 {
        let ni = (node_id - 1) as usize;
        let count = nodes[ni].u16_at(0x26) as usize;
        let block_id = nodes[ni].word(0x20) as usize;
        for i in 0..count {
            let child = child_blocks[block_id - 1].word(i * 4) as usize;
            if child != 0 {
                und_570580(seam, arena, nodes, child_blocks, target, child - 1);
            }
        }
    }
}

/// 0x00570c30 - process a pair list against an actor: with a zero
/// count (at list +0x04), return. Copy the pair ids (pairs in the
/// data block: id at +i*8, count at +i*8+4) into a fresh id array
/// (allocated through the heap), then for each id: resolve the object
/// (0x00455190); when it exists and its virtual at byte offset 0xf0
/// returns true, run the position test (0x00518df0 with the actor's
/// position marker actor +0x40 and flag 0x40000000), the actor attach
/// (0x004e8130 with the object) and the actor update (0x004e6c50).
/// Free the id array at the end.
pub fn und_570c30(
    seam: Seam,
    list: &mut Obj,
    data: &Obj,
    ids: &mut Obj,
    actor: &mut Obj,
    objects: &mut [Obj],
) {
    let count = list.word(0x04) as usize;
    if count == 0 {
        return;
    }
    seam_call(seam, HEAP_ALLOC, list, &[count as i64 * 4]);
    for i in 0..count {
        ids.set_word(i * 4, data.word(i * 8));
    }
    for j in 0..count {
        let id = ids.word(j * 4) as i64;
        let obj_id = seam_call(seam, RESOLVE_OBJECT, list, &[id]);
        if obj_id != 0 {
            let ok = vdispatch(seam, &mut objects[(obj_id - 1) as usize], 0xf0, &[]);
            if ok != 0 {
                seam_call(seam, POSITION_TEST, actor, &[obj_id, 0x40, 0x4000_0000]);
                seam_call(seam, ACTOR_ATTACH, actor, &[obj_id]);
                seam_call(seam, ACTOR_UPDATE, actor, &[]);
            }
        }
    }
    seam_call(seam, HEAP_FREE, list, &[]);
}

/// 0x00571150 - queue insert-or-mark: the object's id is at +0x0c.
/// Scan the items (block words: id at +i*8, flag byte at +i*8+4):
/// on a match, when the flag is clear set it and return true, else
/// return false. When full (count at queue +0x04 equals capacity at
/// +0x08), grow: allocate a block of twice the capacity, copy the
/// items, free the old block, and switch the active block (queue word
/// +0x00 holds the active block id, 1 or 2 in this model). Append the
/// new item with flag true, increment the count, allocate an 8-byte
/// pair with count 1 (at +0x04) and id (at +0x00), add it to the
/// queue's list tail and return false.
#[allow(clippy::too_many_arguments)]
pub fn und_571150(
    seam: Seam,
    queue: &mut Obj,
    items_a: &mut Obj,
    items_b: &mut Obj,
    nodes: &mut Vec<Obj>,
    pair: &mut Obj,
    object: &Obj,
) -> bool {
    let id = object.word(0x0c);
    let count = queue.word(0x04) as usize;
    let active = queue.word(0x00);
    {
        let items = if active == 2 { &mut *items_b } else { &mut *items_a };
        for i in 0..count {
            if items.word(i * 8) == id {
                if items.byte(i * 8 + 4) == 0 {
                    items.set_byte(i * 8 + 4, 1);
                    return true;
                }
                return false;
            }
        }
    }
    let capacity = queue.word(0x08) as usize;
    if count == capacity {
        let size = capacity * 2;
        seam_call(seam, HEAP_ALLOC, queue, &[size as i64 * 8]);
        for i in 0..capacity {
            let (v, f) = if active == 2 {
                (items_b.word(i * 8), items_b.byte(i * 8 + 4))
            } else {
                (items_a.word(i * 8), items_a.byte(i * 8 + 4))
            };
            if active == 2 {
                items_a.set_word(i * 8, v);
                items_a.set_byte(i * 8 + 4, f);
            } else {
                items_b.set_word(i * 8, v);
                items_b.set_byte(i * 8 + 4, f);
            }
        }
        seam_call(seam, HEAP_FREE, queue, &[]);
        queue.set_word(0x00, if active == 2 { 1 } else { 2 });
        queue.set_word(0x08, size as u32);
    }
    let items = if queue.word(0x00) == 2 {
        &mut *items_b
    } else {
        &mut *items_a
    };
    items.set_word(count * 8, id);
    items.set_byte(count * 8 + 4, 1);
    queue.set_word(0x04, (count + 1) as u32);
    let pair_id = seam_call(seam, HEAP_ALLOC, queue, &[8]);
    pair.set_word(0x04, 1);
    pair.set_word(0x00, id);
    add_tail(seam, queue, nodes, pair_id);
    false
}

/// 0x00571270 - queue sweep: walk the items with an index that only
/// advances on seen entries: when the item at the index is not seen
/// (byte at +i*8+4), allocate and construct a pair with count 2 (at
/// +0x04) and the item's id, add it to the pending list tail, shift
/// the remaining items down by one and decrement the count (the index
/// stays); otherwise clear the item's seen byte and advance. The
/// queue layout matches 0x00571150 with the pending list in place of
/// the list.
pub fn und_571270(seam: Seam, queue: &mut Obj, items: &mut Obj, nodes: &mut Vec<Obj>, pair: &mut Obj) {
    let mut count = queue.word(0x04) as usize;
    let mut i = 0usize;
    while i < count {
        if items.byte(i * 8 + 4) == 0 {
            let id = items.word(i * 8);
            let pair_id = seam_call(seam, HEAP_ALLOC, queue, &[8]);
            seam_call(seam, SEAM_CONSTRUCT, pair, &[]);
            pair.set_word(0x04, 2);
            pair.set_word(0x00, id);
            add_tail(seam, queue, nodes, pair_id);
            for j in i..count - 1 {
                let (v, f) = (items.word((j + 1) * 8), items.byte((j + 1) * 8 + 4));
                items.set_word(j * 8, v);
                items.set_byte(j * 8 + 4, f);
            }
            count -= 1;
            queue.set_word(0x04, count as u32);
        } else {
            items.set_byte(i * 8 + 4, 0);
            i += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_mark_and_insert() {
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            if c == HEAP_ALLOC {
                0x50
            } else if c == SEAM_ALLOC_NODE {
                1
            } else {
                0
            }
        };
        let mut queue = Obj::new(None);
        queue.set_word(0x00, 1);
        queue.set_word(0x08, 4);
        let (mut a, mut b) = (Obj::new(None), Obj::new(None));
        let mut nodes: Vec<Obj> = Vec::new();
        let mut pair = Obj::new(None);
        let mut object = Obj::new(None);
        object.set_word(0x0c, 42);
        assert!(!und_571150(&mut seam, &mut queue, &mut a, &mut b, &mut nodes, &mut pair, &object));
        assert_eq!(queue.word(0x04), 1);
        assert_eq!(a.word(0x00), 42);
        // second call: already flagged -> false, no growth
        assert!(!und_571150(&mut seam, &mut queue, &mut a, &mut b, &mut nodes, &mut pair, &object));
        assert_eq!(queue.word(0x04), 1);
    }

    #[test]
    fn sweep_moves_unseen() {
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            if c == SEAM_ALLOC_NODE {
                1
            } else {
                0
            }
        };
        let mut queue = Obj::new(None);
        queue.set_word(0x04, 2);
        let mut items = Obj::new(None);
        items.set_word(0x00, 10);
        items.set_byte(0x04, 1); // seen
        items.set_word(0x08, 20);
        items.set_byte(0x0c, 0); // unseen
        let mut nodes: Vec<Obj> = Vec::new();
        let mut pair = Obj::new(None);
        und_571270(&mut seam, &mut queue, &mut items, &mut nodes, &mut pair);
        assert_eq!(queue.word(0x04), 1);
        assert_eq!(items.word(0x00), 10);
        assert_eq!(items.byte(0x04), 0);
        assert_eq!(pair.word(0x00), 20);
        assert_eq!(pair.word(0x04), 2);
    }
}
