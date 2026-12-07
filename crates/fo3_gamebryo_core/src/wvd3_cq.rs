// WV-D3 bundle B batch 1: six routines (0x00790530, 0x007905a0,
// 0x00791090, 0x007910f0, 0x00791180, 0x00791270).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const HEAP_ALLOC: u32 = 0x0086_b930;
pub const HEAP_FREE: u32 = 0x0086_ba60;
pub const LIST_CONTAINS: u32 = 0x0054_4690;
pub const LIST_ADD: u32 = 0x0049_fac0;
pub const ITEM_CHECK: u32 = 0x007e_9e80;
pub const ITEM_CALL_B1: u32 = 0x007e_aaf0;
pub const ITEM_DTOR: u32 = 0x007e_acc0;

/// Remove the first node holding `item` from the list headed at
/// `head` (nodes: item +0x00, next index +0x04, 0 = end): the
/// head match moves the next node's contents into the head; a
/// later match unlinks. This is the shared list-remove trace.
pub fn list_remove(nodes: &mut [Obj], head: i64, item: i64) {
    if head == 0 {
        return;
    }
    let h = &nodes[(head - 1) as usize];
    if h.word(0x00) as i64 == item {
        let next = h.word(0x04) as i64;
        if next != 0 {
            let n = nodes[(next - 1) as usize].clone();
            nodes[(head - 1) as usize].set_word(0x00, n.word(0x00));
            nodes[(head - 1) as usize].set_word(0x04, n.word(0x04));
        } else {
            nodes[(head - 1) as usize].set_word(0x00, 0);
        }
        return;
    }
    let mut prev = head;
    let mut node = nodes[(prev - 1) as usize].word(0x04) as i64;
    while node != 0 {
        if nodes[(node - 1) as usize].word(0x00) as i64 == item {
            let next = nodes[(node - 1) as usize].word(0x04) as i64;
            nodes[(prev - 1) as usize].set_word(0x04, next as u32);
            return;
        }
        prev = node;
        node = nodes[(node - 1) as usize].word(0x04) as i64;
    }
}

/// 0x00790530 - register an item in one of five small lists
/// (head words at +0x44 + 4 * index): without an item, or with
/// its index word (+0x04) outside [0, 5), return. Take the list
/// at the index, creating an empty one from the heap
/// (0x0086b930 with 8) when absent; when the list does not hold
/// the item (0x00544690), add it (0x0049fac0); store the list
/// back. (The canon passes an uninitialised slot to the
/// contains/add pair; the header note for the row fixes the
/// reading as the item itself.)
pub fn und_790530(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    nodes: &mut [Obj],
    items: &[Obj],
    item: i64,
    fresh_node: i64,
) {
    if item == 0 {
        return;
    }
    let index = items[(item - 1) as usize].word(0x04) as i32;
    if index <= -1 || index >= 5 {
        return;
    }
    let slot = 0x44 + 4 * index as usize;
    let mut list = this.word(slot) as i64;
    if list == 0 {
        let created = seam_call(seam, HEAP_ALLOC, heap, &[8]);
        if created != 0 {
            nodes[(fresh_node - 1) as usize].set_word(0x00, 0);
            nodes[(fresh_node - 1) as usize].set_word(0x04, 0);
            list = fresh_node;
            let _ = created;
        } else {
            list = 0;
        }
    }
    if list != 0 {
        if seam_call(seam, LIST_CONTAINS, &mut nodes[(list - 1) as usize], &[item]) == 0 {
            // list add: empty head takes the item, else a fresh
            // node takes the old item (premise node supplied by
            // the caller through the add seam's convention)
            seam_call(seam, LIST_ADD, &mut nodes[(list - 1) as usize], &[item]);
        }
    }
    this.set_word(slot, list as u32);
}

/// 0x007905a0 - sweep the five lists (head words at +0x44):
/// for each, walk its nodes (stopping at a node without an
/// item): when the item's check (0x007e9e80) passes, call it
/// (0x007eaaf0), remove it from the head (the shared remove),
/// destroy it (0x007eacc0) and free it (0x0086ba60), and
/// restart from the head; otherwise advance. After all lists,
/// the float at +0x10358 becomes (float)((double)(the int at
/// +0x10354) + the premise double).
pub fn und_7905a0(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    nodes: &mut [Obj],
    items: &mut [Obj],
    increment: f64,
) {
    for li in 0..5usize {
        let head = this.word(0x44 + 4 * li) as i64;
        if head == 0 {
            continue;
        }
        let mut node = head;
        while node != 0 {
            let item = nodes[(node - 1) as usize].word(0x00) as i64;
            if item == 0 {
                break;
            }
            if seam_call(seam, ITEM_CHECK, &mut items[(item - 1) as usize], &[]) != 0 {
                seam_call(seam, ITEM_CALL_B1, &mut items[(item - 1) as usize], &[]);
                list_remove(nodes, head, item);
                seam_call(seam, ITEM_DTOR, &mut items[(item - 1) as usize], &[]);
                seam_call(seam, HEAP_FREE, heap, &[item]);
                node = head;
            } else {
                node = nodes[(node - 1) as usize].word(0x04) as i64;
            }
        }
    }
    let base = this.word(0x10354) as i32;
    let value = (base as f64 + increment) as f32;
    this.set_f32(0x10358, value);
}

/// 0x00791090 - mark matching objects in the embedded list
/// (head node at +0x60; the walk starts at the head node
/// itself): when the list is empty (head has neither next nor
/// item), return. For each node, when its object exists, is of
/// the premise kind, and its words at +0x1c and +0x30 equal the
/// arguments, set its byte at +0x24.
pub fn und_791090(
    this: &Obj,
    nodes: &[Obj],
    objects: &mut [Obj],
    is_kind: &[bool],
    head: i64,
    a: i64,
    b: i64,
) {
    let h = &nodes[(head - 1) as usize];
    if h.word(0x04) == 0 && h.word(0x00) == 0 {
        return;
    }
    let _ = this;
    let mut node = head;
    while node != 0 {
        let o = nodes[(node - 1) as usize].word(0x00) as i64;
        if o != 0
            && is_kind[(o - 1) as usize]
            && objects[(o - 1) as usize].word(0x1c) as i64 == a
            && objects[(o - 1) as usize].word(0x30) as i64 == b
        {
            objects[(o - 1) as usize].set_byte(0x24, 1);
        }
        node = nodes[(node - 1) as usize].word(0x04) as i64;
    }
}

/// 0x007910f0 - enable matching entries in the embedded list
/// (head node at +0x60): when not empty, for each node whose
/// item exists, is of the premise kind, has its word at +0x1c
/// equal to the id and its text word (+0x2c) equal to the
/// premise text id, set its enabled byte at +0x24.
pub fn und_7910f0(
    nodes: &[Obj],
    items: &mut [Obj],
    is_kind: &[bool],
    head: i64,
    id: i64,
    text: i64,
) {
    let h = &nodes[(head - 1) as usize];
    if h.word(0x04) == 0 && h.word(0x00) == 0 {
        return;
    }
    let mut node = head;
    while node != 0 {
        let p = nodes[(node - 1) as usize].word(0x00) as i64;
        if p != 0
            && is_kind[(p - 1) as usize]
            && items[(p - 1) as usize].word(0x1c) as i64 == id
            && items[(p - 1) as usize].word(0x2c) as i64 == text
        {
            items[(p - 1) as usize].set_byte(0x24, 1);
        }
        node = nodes[(node - 1) as usize].word(0x04) as i64;
    }
}

/// 0x00791180 - tag matching items in the embedded list (head
/// node at +0x58): when the head has a next or an item, walk
/// the nodes; for each item, walk its tag chain (the first tag
/// is a premise getter result; tags link through the word at
/// +0x04): when a tag is the premise tag id, set the item's
/// word at +0x28 to 1 and stop the tag walk.
pub fn und_791180(
    nodes: &[Obj],
    items: &mut [Obj],
    tags: &[Obj],
    first_tag: &[i64],
    head: i64,
    tag_id: i64,
) {
    let h = &nodes[(head - 1) as usize];
    if h.word(0x04) == 0 && h.word(0x00) == 0 {
        return;
    }
    let mut node = head;
    while node != 0 {
        let item = nodes[(node - 1) as usize].word(0x00) as i64;
        if item != 0 {
            let mut tag = first_tag[(item - 1) as usize];
            while tag != 0 {
                if tag == tag_id {
                    items[(item - 1) as usize].set_word(0x28, 1);
                    break;
                }
                tag = tags[(tag - 1) as usize].word(0x04) as i64;
            }
        }
        node = nodes[(node - 1) as usize].word(0x04) as i64;
    }
}

/// 0x00791270 - find an item by key and id in the embedded list
/// (head node at +0x60): when not empty, walk the nodes; for
/// each item of the premise kind whose key word (+0x1c) matches,
/// whose active byte (+0x28) is set and whose done byte (+0x24)
/// is clear: when its id word (+0x30) matches and no result was
/// taken yet, take it as the result; otherwise mark it done.
pub fn und_791270(
    nodes: &[Obj],
    items: &mut [Obj],
    is_kind: &[bool],
    head: i64,
    key: i64,
    id: i64,
) -> i64 {
    let mut result = 0i64;
    let h = &nodes[(head - 1) as usize];
    if h.word(0x04) == 0 && h.word(0x00) == 0 {
        return 0;
    }
    let mut node = head;
    while node != 0 {
        let it = nodes[(node - 1) as usize].word(0x00) as i64;
        if it != 0
            && is_kind[(it - 1) as usize]
            && items[(it - 1) as usize].word(0x1c) as i64 == key
            && items[(it - 1) as usize].byte(0x28) != 0
            && items[(it - 1) as usize].byte(0x24) == 0
        {
            if items[(it - 1) as usize].word(0x30) as i64 == id && result == 0 {
                result = it;
            } else {
                items[(it - 1) as usize].set_byte(0x24, 1);
            }
        }
        node = nodes[(node - 1) as usize].word(0x04) as i64;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_lists() {
        let nodes: Vec<Obj> = vec![Obj::new(None)];
        let mut objects: Vec<Obj> = Vec::new();
        und_791090(&Obj::new(None), &nodes, &mut objects, &[], 1, 0, 0);
        let mut items: Vec<Obj> = Vec::new();
        assert_eq!(und_791270(&nodes, &mut items, &[], 1, 0, 0), 0);
    }
}
