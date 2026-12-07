// WV-D3 bundle B batch 3: six routines (0x00791830, 0x00791880,
// 0x00791920, 0x00792670, 0x007926e0, 0x007927d0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};
use crate::wvd3_cq::list_remove;

pub const ITEM_CALL_C1: u32 = 0x007e_ab40;
pub const OWNER_CALL_C1: u32 = 0x0078_ec00;
pub const ITEM_DTOR3: u32 = 0x007e_acc0;
pub const HEAP_FREE3: u32 = 0x0086_ba60;
pub const WORLD_CHECK: u32 = 0x0043_3170;
pub const WORLD_CALL: u32 = 0x0043_3ea0;
pub const LOADER_CHECK: u32 = 0x0042_98f0;
pub const CELL_CALL: u32 = 0x004e_52d0;
pub const OWNER_CALL_C2: u32 = 0x0079_0720;
pub const NODE_CALL_C1: u32 = 0x007c_6dd0;
pub const ENTRY_CALL: u32 = 0x007c_6960;
pub const ITEM_TICK: u32 = 0x007c_7060;
pub const SET_REMOVE_S: u32 = 0xFFFF_0193;
pub const LIST_INSERT_S: u32 = 0xFFFF_0194;
pub const ENTRY_CTOR_S: u32 = 0xFFFF_0195;

/// 0x00791830 - broadcast a value to every item in the five
/// lists (head words at +0x44): each list is walked fully
/// (nodes without items are still traversed); every item is
/// called (0x007eab40 with the value). Finally the owner call
/// (0x0078ec00) runs.
pub fn und_791830(
    seam: Seam,
    this: &Obj,
    nodes: &[Obj],
    items: &mut [Obj],
    value: i64,
) {
    for li in 0..5usize {
        let mut node = this.word(0x44 + 4 * li) as i64;
        while node != 0 {
            let item = nodes[(node - 1) as usize].word(0x00) as i64;
            if item != 0 {
                seam_call(seam, ITEM_CALL_C1, &mut items[(item - 1) as usize], &[value]);
            }
            node = nodes[(node - 1) as usize].word(0x04) as i64;
        }
    }
    seam_call(seam, OWNER_CALL_C1, &mut { this.clone() }, &[]);
}

/// 0x00791880 - clear the owner: zero the floats at +0x154 and
/// +0x158 and the word at +0x1035c. For each of the five lists
/// (head words at +0x44): while the list head holds an item,
/// destroy it (0x007eacc0) and free it (0x0086ba60), then pop
/// the head (the head node takes the next node's contents, or
/// clears its item when there is no next); free the list node
/// itself (modelled with the free seam) and zero the slot.
pub fn und_791880(seam: Seam, this: &mut Obj, heap: &mut Obj, nodes: &mut [Obj], items: &mut [Obj]) {
    this.set_f32(0x158, 0.0);
    this.set_f32(0x154, 0.0);
    this.set_word(0x1035c, 0);
    for li in 0..5usize {
        let list = this.word(0x44 + 4 * li) as i64;
        if list != 0 {
            loop {
                let item = nodes[(list - 1) as usize].word(0x00) as i64;
                if item == 0 {
                    break;
                }
                seam_call(seam, ITEM_DTOR3, &mut items[(item - 1) as usize], &[]);
                seam_call(seam, HEAP_FREE3, heap, &[item]);
                let next = nodes[(list - 1) as usize].word(0x04) as i64;
                if next != 0 {
                    let n = nodes[(next - 1) as usize].clone();
                    nodes[(list - 1) as usize].set_word(0x00, n.word(0x00));
                    nodes[(list - 1) as usize].set_word(0x04, n.word(0x04));
                } else {
                    nodes[(list - 1) as usize].set_word(0x00, 0);
                }
            }
            seam_call(seam, HEAP_FREE3, heap, &[list]);
        }
        this.set_word(0x44 + 4 * li, 0);
    }
}

/// 0x00791920 - reconcile the reference array (premise array;
/// count word at +0x30): when the premise global byte is set,
/// return. For each reference: when its virtual at byte offset
/// 0x100 passes - when it has a 3D (virtual at byte offset
/// 0x1d0) and (it has no cell (word at +0x3c) or the world
/// check (0x00433170 with (cell, 0)) fails), reset it (virtual
/// at byte offset 0x1cc with (0, 0)); otherwise, when it has no
/// 3D, the loader check (0x004298f0 with the reference) fails,
/// neither flag bit (the flags word at +0x08: bit 11, then bit
/// 5) is set, and it has a cell with the world check passing
/// for mode 1: attach it (0x004e52d0 with (reference, 0)) and
/// restart the scan from index 0 (the loop increment then
/// moves to 1, as written). Finally run the world call
/// (0x00433ea0) and the owner call (0x00790720).
pub fn und_791920(
    seam: Seam,
    this: &mut Obj,
    world: &mut Obj,
    loader: &mut Obj,
    refs: &mut [Obj],
    cells: &mut [Obj],
    array: &[i64],
    global_set: bool,
) {
    if global_set {
        return;
    }
    let count = this.word(0x30) as i64;
    let mut i = 0i64;
    while i < count {
        let r = array[i as usize];
        i += 1;
        if r == 0 {
            continue;
        }
        if vdispatch(seam, &mut refs[(r - 1) as usize], 0x100, &[]) == 0 {
            continue;
        }
        let cell = refs[(r - 1) as usize].word(0x3c) as i64;
        if vdispatch(seam, &mut refs[(r - 1) as usize], 0x1d0, &[]) != 0 {
            if cell == 0 || seam_call(seam, WORLD_CHECK, world, &[cell, 0]) == 0 {
                vdispatch(seam, &mut refs[(r - 1) as usize], 0x1cc, &[0, 0]);
            }
        } else {
            let flags = refs[(r - 1) as usize].word(0x08);
            if seam_call(seam, LOADER_CHECK, loader, &[r]) == 0
                && (flags >> 11) & 1 == 0
                && (flags >> 5) & 1 == 0
                && cell != 0
                && seam_call(seam, WORLD_CHECK, world, &[cell, 1]) != 0
            {
                seam_call(seam, CELL_CALL, &mut cells[(cell - 1) as usize], &[r, 0]);
                i = 1; // the canon sets i = 0 and the loop increments
                if count == 0 {
                    break;
                }
            }
        }
    }
    seam_call(seam, WORLD_CALL, world, &[]);
    seam_call(seam, OWNER_CALL_C2, this, &[]);
}

/// 0x00792670 - remove set entries by node id: the set (at
/// +0x68) holds an inline first key (word at +0x68) and a chain
/// of entries (key at +0x00, next index at +0x04). When both
/// are empty, return. The walk treats the inline slot as the
/// first entry: read its key; for later entries advance before
/// processing (removal frees the entry); when the key is
/// non-zero and the node's word at +0x1c equals the id, remove
/// the key (modelled seam on this), call the node (0x007c6dd0)
/// and free it (0x0086ba60); when the first entry does not
/// match, advance past it and clear the first flag.
pub fn und_792670(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    entries: &mut [Obj],
    nodes: &mut [Obj],
    id: i64,
) {
    if this.word(0x68) == 0 && this.word(0x6c) == 0 {
        return;
    }
    // e: Some(0) = the inline slot, Some(n) = entries[n],
    // None = past the end.
    let mut e: Option<i64> = Some(0);
    let mut first = true;
    while let Some(cur) = e {
        let (item, next_raw) = if cur == 0 {
            (this.word(0x68) as i64, this.word(0x6c) as i64)
        } else {
            (
                entries[(cur - 1) as usize].word(0x00) as i64,
                entries[(cur - 1) as usize].word(0x04) as i64,
            )
        };
        let next = if next_raw == 0 { None } else { Some(next_raw) };
        if !first {
            e = next;
        }
        if item != 0 && nodes[(item - 1) as usize].word(0x1c) as i64 == id {
            seam_call(seam, SET_REMOVE_S, this, &[item]);
            seam_call(seam, NODE_CALL_C1, &mut nodes[(item - 1) as usize], &[]);
            seam_call(seam, HEAP_FREE3, heap, &[item]);
        } else if first {
            e = next;
            first = false;
        }
    }
}

/// 0x007926e0 - find or create an entry for an actor/form
/// pair in the embedded list (head node at +0x68; node data
/// word at +0x00): without a form or an actor, return. Walk
/// the nodes (stopping at a node with neither next nor data)
/// until a match: an entry whose key word (+0x14) equals the
/// actor's key word (+0x1c), whose detail word (+0x18) equals
/// the actor's detail word (+0xf0) and whose form word (+0x1c)
/// is the form. When none is found, create one (premise fresh
/// entry; the constructor is a modelled seam with (actor,
/// form)) and insert it (modelled seam with (entry, form)).
/// Call the found entry (0x007c6960).
pub fn und_7926e0(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    nodes: &[Obj],
    entries: &mut [Obj],
    actors: &[Obj],
    actor: i64,
    form: i64,
    fresh_entry: i64,
    head: i64,
) {
    if form == 0 || actor == 0 {
        return;
    }
    let mut found = 0i64;
    let mut node = head;
    while node != 0 {
        let next = nodes[(node - 1) as usize].word(0x04) as i64;
        let data = nodes[(node - 1) as usize].word(0x00) as i64;
        if next == 0 && data == 0 {
            break;
        }
        if data != 0 {
            let key = entries[(data - 1) as usize].word(0x14) as i64;
            if key == actors[(actor - 1) as usize].word(0x1c) as i64 {
                let detail = entries[(data - 1) as usize].word(0x18) as i64;
                if detail == actors[(actor - 1) as usize].word(0xf0) as i64
                    && entries[(data - 1) as usize].word(0x1c) as i64 == form
                {
                    found = data;
                }
            }
        }
        node = next;
        if found != 0 {
            break;
        }
    }
    if found == 0 {
        seam_call(seam, ENTRY_CTOR_S, &mut entries[(fresh_entry - 1) as usize], &[actor, form]);
        found = fresh_entry;
        seam_call(seam, LIST_INSERT_S, this, &[found, form]);
    }
    if found != 0 {
        seam_call(seam, ENTRY_CALL, &mut entries[(found - 1) as usize], &[]);
    }
    let _ = heap;
}

/// 0x007927d0 - tick the embedded list (head node at +0x68):
/// when empty, return. Walk with the first-entry pattern (the
/// head node is processed before advancing; later nodes are
/// advanced before processing because removal frees them):
/// an item's removal starts as whether it exists; for an
/// existing item, removal is its flag byte (+0x00) being clear;
/// tick it (0x007c7060 with (time, its value word at +0x1c));
/// when removing, remove it from the head (the shared remove)
/// and free it (0x0086ba60). When the first item is not
/// removed, advance past the head and clear the first flag.
pub fn und_7927d0(
    seam: Seam,
    this: &Obj,
    heap: &mut Obj,
    nodes: &mut [Obj],
    items: &mut [Obj],
    head: i64,
    time: f32,
) {
    let h = &nodes[(head - 1) as usize];
    if h.word(0x04) == 0 && h.word(0x00) == 0 {
        return;
    }
    let _ = this;
    // node: Some(id) or None past the end; the head node is
    // processed before advancing, later nodes after.
    let mut node: Option<i64> = Some(head);
    let mut first = true;
    while let Some(cur) = node {
        let item = nodes[(cur - 1) as usize].word(0x00) as i64;
        let next_raw = nodes[(cur - 1) as usize].word(0x04) as i64;
        let next = if next_raw == 0 { None } else { Some(next_raw) };
        if !first {
            node = next;
        }
        let mut removed = item != 0;
        if item != 0 {
            removed = items[(item - 1) as usize].byte(0x00) == 0;
            let value = items[(item - 1) as usize].word(0x1c) as i64;
            seam_call(seam, ITEM_TICK, &mut items[(item - 1) as usize], &[time.to_bits() as i64, value]);
            if removed {
                list_remove(nodes, head, item);
                seam_call(seam, HEAP_FREE3, heap, &[item]);
            }
        }
        if !removed && first {
            node = next;
            first = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_empty() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut heap = Obj::new(None);
        let mut entries: Vec<Obj> = Vec::new();
        let mut nodes: Vec<Obj> = Vec::new();
        und_792670(&mut seam, &mut this, &mut heap, &mut entries, &mut nodes, 1);
    }
}
