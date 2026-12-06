// Group 7: list-walking and large decision bodies.
// Linked lists are modelled as an arena: node id 0 is null; for node n,
// items[n] is the item id (0 = empty) and nexts[n] is the next node id.

use crate::process_model::{seam_call, vdispatch, Obj, Seam};

pub struct Arena {
    pub items: Vec<i64>,
    pub nexts: Vec<i64>,
}

impl Arena {
    pub fn new(items: Vec<i64>, nexts: Vec<i64>) -> Self {
        Arena { items, nexts }
    }
    fn item(&self, node: i64) -> i64 {
        if node <= 0 {
            0
        } else {
            self.items.get(node as usize).copied().unwrap_or(0)
        }
    }
    fn next(&self, node: i64) -> i64 {
        if node <= 0 {
            0
        } else {
            self.nexts.get(node as usize).copied().unwrap_or(0)
        }
    }
}

/// 0x0073bf50: drain the owner's list (head supplied as the first node id).
/// While the node has a next or an item: free the item when present
/// (heap seam), then pull the next entry through the list seam — modelled
/// by advancing to the next node after recording the seam call.
pub fn drain_list(seam: Seam, obj: &mut Obj, arena: &Arena, head: i64) {
    let mut node = head;
    while node > 0 && (arena.next(node) != 0 || arena.item(node) != 0) {
        let item = arena.item(node);
        if item != 0 {
            seam_call(seam, 0x0086ba60, obj, &[item]);
        }
        seam_call(seam, 0x00421610, obj, &[item]);
        node = arena.next(node);
    }
}

/// 0x0073f310: copy the source list (head word at byte offset 0x258).
/// A new list is allocated through the seam; each source entry with an item
/// is duplicated (creation seam + whole-entry copy seam) and added at the
/// head of the new list, in source order. Returns the new list id.
pub fn copy_list(seam: Seam, obj: &mut Obj, arena: &Arena) -> i64 {
    let mut source = obj.word(0x258) as i64;
    let list = seam_call(seam, 0x0073f310, obj, &[]);
    while source > 0 && arena.item(source) != 0 {
        let item = arena.item(source);
        source = arena.next(source);
        let copy = seam_call(seam, 0x0073f310, obj, &[item, 1]); // create
        seam_call(seam, 0x0073f310, obj, &[copy, item, 2]); // copy entry
        seam_call(seam, 0x0073f310, obj, &[list, copy, 3]); // add head
    }
    list
}

/// 0x0073f7f0: remove every entry whose item key equals `key`.
/// Head selection by mode: 0 or 3 -> head at 0x254; 1 -> head at 0x258;
/// any other mode selects nothing. Mode 3 first checks the 0x254 list and,
/// when it is exhausted without a live item, restarts on the 0x258 list
/// (the `again` pass). Removal either pulls the next entry into the current
/// node (list seam on the predecessor) or unlinks the next node; the item
/// itself is deleted through the heap seam in both cases.
/// The arena is mutated to reflect unlinking.
pub fn remove_by_key(seam: Seam, obj: &mut Obj, arena: &mut Arena, key: i64, mode: i64) {
    let mut again = false;
    let mut node: i64 = 0;
    let head_a = obj.word(0x254) as i64;
    let head_b = obj.word(0x258) as i64;
    if mode == 0 || mode == 3 {
        node = head_a;
    } else if mode == 1 {
        node = head_b;
    }
    if mode == 3 {
        if node > 0 && arena.item(node) != 0 {
            again = true;
        } else {
            node = head_b;
        }
    }
    let mut prev: i64 = 0;
    while node > 0 && arena.item(node) != 0 {
        let item = arena.item(node);
        // item key query through the seam
        let item_key = seam_call(seam, 0x0073f7f0, obj, &[item]);
        if item_key == key {
            if prev > 0 {
                seam_call(seam, 0x00421610, obj, &[item]);
                node = arena.next(prev);
            } else {
                let next = arena.next(node);
                if next > 0 {
                    let next_item = arena.item(next);
                    let next_next = arena.next(next);
                    arena.items[node as usize] = next_item;
                    arena.nexts[node as usize] = next_next;
                    seam_call(seam, 0x0086ba60, obj, &[next]); // delete next node
                } else {
                    arena.items[node as usize] = 0;
                }
            }
            seam_call(seam, 0x0086ba60, obj, &[item]); // delete item
        } else {
            prev = node;
            node = arena.next(node);
        }
        if (node <= 0 || arena.item(node) == 0) && again {
            node = head_b;
            prev = 0;
            again = false;
        }
    }
}

/// 0x0073c230: filter the pending list. Settings flags (bits 8, 10, 9 of
/// the settings word, or all false when there are no settings) are read
/// once; each record is tested by the decide seam: kept records are
/// add-ref'd (0x004e6a90 with 1) and appended (modelled by the seam),
/// rejected records are freed. The walk follows next pointers captured
/// per node. Afterwards the two flush seams run and the list is cleared.
pub fn filter_pending(
    seam: Seam,
    obj: &mut Obj,
    arena: &Arena,
    head: i64,
    settings: Option<u32>,
) {
    let (bit8, bit10, bit9) = match settings {
        Some(f) => ((f >> 8) & 1 != 0, (f >> 10) & 1 != 0, (f >> 9) & 1 != 0),
        None => (false, false, false),
    };
    let mut node = head;
    while node > 0 {
        let record = arena.item(node);
        if record == 0 {
            break;
        }
        let keep = seam_call(seam, 0x0073c230, obj, &[record, bit8 as i64, bit10 as i64, bit9 as i64]);
        if keep != 0 {
            seam_call(seam, 0x004e6a90, obj, &[record, 1]);
            seam_call(seam, 0x0073c230, obj, &[record, -1]); // append marker
        } else {
            seam_call(seam, 0x0086ba60, obj, &[record]);
        }
        node = arena.next(node);
    }
    seam_call(seam, 0x007585c0, obj, &[]);
    seam_call(seam, 0x00758630, obj, &[]);
    seam_call(seam, 0x006c8220, obj, &[]);
}

/// 0x0073f410: create an item. Allocation seam returns the item id; the
/// item object receives, in canon order: flag byte at 0x1f = false when
/// a5 == 0 (list choice: a5 == 0 -> list at 0x260, else list at 0x264,
/// both through the add seam), word at 4 = a2, word at 0 = actor id,
/// byte at 0x1e = a3, word at 8 = a4, byte at 0x1c = a6, byte at 0x1d = a7;
/// when a4 > 0 the position (3 words at 0x0c) is copied from the actor's
/// position seam result and the time word at 0x18 takes the global time
/// seam bits. The position/time are supplied by the caller.
pub fn create_item(
    seam: Seam,
    manager: &mut Obj,
    item: &mut Obj,
    actor_id: i64,
    a2: i64,
    a3: bool,
    a4: i64,
    a5: i64,
    a6: bool,
    a7: bool,
    actor_pos: [f32; 3],
    time_bits: u32,
) -> i64 {
    let id = seam_call(seam, 0x0073f410, manager, &[]);
    if a5 == 0 {
        item.set_byte(0x1f, 0);
        seam_call(seam, 0x0049fac0, manager, &[0x260, id]);
    } else {
        seam_call(seam, 0x0049fac0, manager, &[0x264, id]);
    }
    item.set_word(0x04, a2 as u32);
    item.set_word(0x00, actor_id as u32);
    item.set_byte(0x1e, a3 as u8);
    item.set_word(0x08, a4 as u32);
    item.set_byte(0x1c, a6 as u8);
    item.set_byte(0x1d, a7 as u8);
    if a4 > 0 {
        for i in 0..3 {
            item.set_f32(0x0c + i * 4, actor_pos[i]);
        }
        item.set_word(0x18, time_bits);
    }
    id
}

/// 0x00737320: timed gate. `fresh` starts as the node-query seam result;
/// when fresh, the wraparound-aware difference between now and the stored
/// time word at 0x20 decides: diff = (now < cur) ? cur + wrap - now :
/// now - cur; fresh = diff < interval * scale (globals via parameters).
/// Then the partner-object branch (self byte offset 0x1b4 query) may emit
/// its seam, and when not fresh the four reset seams run in order.
pub fn timed_gate(
    seam: Seam,
    obj: &mut Obj,
    param: &mut Obj,
    node_fresh: bool,
    now: f32,
    wrap: f32,
    interval: f32,
    scale: f32,
    partner_kind: i64,
) {
    let mut fresh = node_fresh;
    if fresh {
        let cur = obj.f32_at(0x20);
        let diff = if now < cur { cur + wrap - now } else { now - cur };
        fresh = diff < interval * scale;
    }
    let partner = vdispatch(seam, obj, 0x1b4, &[]);
    if partner != 0 {
        let kind = seam_call(seam, 0x0054bef0, param, &[]);
        if kind == 0xa5 {
            seam_call(seam, 0x00462020, param, &[partner_kind]);
        }
    }
    if !fresh {
        seam_call(seam, 0x00716d90, param, &[]);
        vdispatch(seam, param, 0x1c0, &[]);
        vdispatch(seam, param, 0x0d4, &[1]);
        seam_call(seam, 0x00411950, param, &[]);
    }
}

/// 0x00730c30: paired-actor predicate. All sub-object queries are seams;
/// the trace order and the final return (the byte-offset 0x280 dispatch
/// result on `a`) follow the canon body. The float field at byte offset
/// 0x2c0 of `a` is assigned from the two global seam values before the
/// final dispatch.
pub fn paired_actor_predicate(
    seam: Seam,
    a: &mut Obj,
    b: Option<&mut Obj>,
    category: i64,
    flag4_clear: bool,
    holder_kind: i64,
    holder_target_present: bool,
) -> bool {
    let b = match b {
        Some(b) => b,
        None => return false,
    };
    if vdispatch(seam, b, 0x100, &[]) == 0 {
        return false;
    }
    if vdispatch(seam, a, 0x1f0, &[]) == 0 {
        return false;
    }
    let record_present = seam_call(seam, 0x00766020, b, &[]) != 0;
    let flag = record_present && category == 0x25 && flag4_clear;
    let mut entry = seam_call(seam, 0x00730c30, a, &[0]); // activity location query
    let holder = seam_call(seam, 0x00730c30, a, &[1]); // holder query
    if holder != 0 {
        if vdispatch(seam, a, 0x08, &[]) == 0xc && holder_target_present {
            entry = seam_call(seam, 0x005acd90, a, &[holder_target_present as i64]);
        }
        let _ = holder_kind;
    }
    let g1 = seam_call(seam, 0x005829d0, a, &[0]) as u32;
    a.set_word(0x2c0, g1);
    vdispatch(seam, a, 0x1ec, &[]);
    let partner = seam_call(seam, 0x00730c30, b, &[2]);
    if partner != 0 {
        vdispatch(seam, b, 0x1ec, &[]);
    }
    vdispatch(seam, a, 0x280, &[entry, entry, 1, 0, 0, 0, 1, flag as i64]) != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remove_by_key_modes() {
        // mode 2 selects nothing
        let mut seam = |_: u32, _: &mut Obj, _: &[i64]| -> i64 { 0 };
        let mut obj = Obj::new(None);
        obj.set_word(0x254, 1);
        let mut arena = Arena::new(vec![0, 10, 20], vec![0, 2, 0]);
        remove_by_key(&mut seam, &mut obj, &mut arena, 99, 2);
        assert_eq!(arena.items[1], 10);
    }

    #[test]
    fn remove_head_match_unlinks() {
        let mut seam = |addr: u32, _: &mut Obj, args: &[i64]| -> i64 {
            if addr == 0x0073f7f0 {
                args[0]
            } else {
                0
            }
        };
        let mut obj = Obj::new(None);
        obj.set_word(0x254, 1);
        let mut arena = Arena::new(vec![0, 10, 20], vec![0, 2, 0]);
        remove_by_key(&mut seam, &mut obj, &mut arena, 10, 0);
        // head node pulled the next entry through
        assert_eq!(arena.items[1], 20);
        assert_eq!(arena.nexts[1], 0);
    }

    #[test]
    fn timed_gate_diff_equal_is_not_fresh() {
        let calls = std::cell::RefCell::new(0);
        let mut seam = |addr: u32, _: &mut Obj, _: &[i64]| -> i64 {
            if addr == 0x00716d90 {
                *calls.borrow_mut() += 1;
            }
            0
        };
        let mut obj = Obj::new(None);
        obj.set_f32(0x20, 10.0);
        let mut param = Obj::new(None);
        // diff = 5.0, limit = 5.0 * 1.0 -> not fresh -> reset seams run
        timed_gate(&mut seam, &mut obj, &mut param, true, 15.0, 100.0, 5.0, 1.0, 0);
        assert_eq!(*calls.borrow(), 1);
    }

    #[test]
    fn create_item_fields() {
        let mut seam = |addr: u32, _: &mut Obj, _: &[i64]| -> i64 {
            if addr == 0x0073f410 {
                42
            } else {
                0
            }
        };
        let mut mgr = Obj::new(None);
        let mut item = Obj::new(None);
        let id = create_item(&mut seam, &mut mgr, &mut item, 7, 8, true, 3, 0, false, true, [1.0, 2.0, 3.0], 0x11223344);
        assert_eq!(id, 42);
        assert_eq!(item.word(0), 7);
        assert_eq!(item.word(4), 8);
        assert_eq!(item.word(8), 3);
        assert_eq!(item.byte(0x1e), 1);
        assert_eq!(item.byte(0x1d), 1);
        assert_eq!(item.word(0x18), 0x11223344);
        assert_eq!(item.f32_at(0x0c), 1.0);
    }

    #[test]
    fn drain_stops_at_empty() {
        let mut seam = |_: u32, _: &mut Obj, _: &[i64]| -> i64 { 0 };
        let mut obj = Obj::new(None);
        let arena = Arena::new(vec![0, 0], vec![0, 0]);
        drain_list(&mut seam, &mut obj, &arena, 1);
    }
}
