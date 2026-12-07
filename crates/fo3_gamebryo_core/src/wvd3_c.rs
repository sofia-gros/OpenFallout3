// WV-D3 bundle A continued: linked-list and recursive rows in the
// 0x0047exxx-0x0047fxxx range.
//
// List model used by this module: a list is a `Vec<Obj>` of nodes;
// a node's item id is the word at +0x00 and the next pointer is the
// word at +0x04 holding the next node's index plus one (0 = end).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam, SEAM_CONSTRUCT};

pub const HEAP_ALLOC: u32 = 0x0086_b930;
pub const HEAP_FREE: u32 = 0x0086_ba60;
/// Link peek (returns the linked node id or 0).
pub const LINK_PEEK: u32 = 0x0040_ab00;
/// Link store.
pub const LINK_STORE: u32 = 0x0040_b0c0;
/// Data validity query on the alchemy form.
pub const DATA_QUERY: u32 = 0x0040_3450;
/// Get the container of a base form.
pub const GET_CONTAINER: u32 = 0x004e_66c0;
/// Container membership test.
pub const CONTAINER_HAS: u32 = 0x0045_28c0;
/// Item copy-from (0x0041b3c0).
pub const ITEM_COPY_FROM: u32 = 0x0041_b3c0;
/// Named seams for the two dynamic casts.
pub const SEAM_CAST_A: u32 = 0xFFFF_0030;
pub const SEAM_CAST_B: u32 = 0xFFFF_0031;
/// Form resolution free calls for 0x0047ffd0.
pub const RESOLVE_FORM: u32 = 0x00c0_050a;
pub const FORM_KEY: u32 = 0x0045_6720;
pub const FORM_LIST: u32 = 0x0045_66c0;
/// Item value query (returns float bits).
pub const ITEM_VALUE: u32 = 0x0040_ac20;
/// Item setters / clear.
pub const ITEM_SET_VALUE: u32 = 0x0040_b330;
pub const ITEM_ADJUST_VALUE: u32 = 0x0040_b160;
pub const ITEM_CLEAR: u32 = 0x0040_b900;
/// Owner queue lookup and queue remove.
pub const OWNER_QUEUE: u32 = 0x0047_e180;
pub const QUEUE_REMOVE: u32 = 0x0042_1610;
/// Node append (shared with the registry rows).
pub const NODE_APPEND: u32 = 0x0049_fac0;

/// 0x0047e090 - get or create the linked helper for an object: the
/// result starts null. When the object's virtual at byte offset 0xfc
/// returns false, or (short-circuit) its virtual at byte offset 0x100
/// returns true, peek the link (at object +0x04): when the peek
/// returns null, allocate and construct the helper with the object
/// (under a 0x36 memory-context scope, a premise) and store it into
/// the link. Return the result.
pub fn und_47e090(seam: Seam, obj: &mut Obj, helper: &mut Obj, obj_id: i64) -> i64 {
    let mut result = 0i64;
    let vfc = vdispatch(seam, obj, 0xfc, &[]);
    let enter = if vfc == 0 {
        true
    } else {
        vdispatch(seam, obj, 0x100, &[]) != 0
    };
    if enter {
        result = seam_call(seam, LINK_PEEK, obj, &[]);
        if result == 0 {
            result = seam_call(seam, HEAP_ALLOC, obj, &[0x10]);
            seam_call(seam, SEAM_CONSTRUCT, helper, &[obj_id]);
            seam_call(seam, LINK_STORE, obj, &[result]);
        }
    }
    result
}

/// 0x0047e570 - find a matching inventory entry. Owner layout:
/// entries list head id at +0x00, base form id at +0x04. Under a 0x36
/// memory-context scope (premise), first pass over the container's
/// node list (the container comes from the base form's get-container
/// call; a null base form means no container and the pass is empty):
/// a node with no next and no item ends the pass. Each node's entry
/// form is cast to A; when that fails it is cast to B (the cast result
/// `b` persists across both passes). When (b exists, its flags at
/// +0x08 have bit 1 set and its data query returns zero) or (a exists
/// and its flags have bit 1 set): search the owner's entries for an
/// entry whose form matches; when found, return it when its count
/// delta (entry +0x04) plus the container entry's count (at +0x00) is
/// non-zero; when not found, allocate and construct a new entry with
/// (form, 0) and return it. Second pass over the owner's entries with
/// the same end rule and the mirrored condition: when the form is not
/// in a fresh get-container result and the entry's count delta is
/// positive, return that entry. Otherwise return 0.
#[allow(clippy::too_many_arguments)]
pub fn und_47e570(
    seam: Seam,
    owner: &mut Obj,
    container: &mut Obj,
    container_nodes: &[Obj],
    entries: &[Obj],
    entry_blocks: &[Obj],
    forms: &mut [Obj],
    new_entry: &mut Obj,
) -> i64 {
    let mut b_id = 0i64;
    let base_form = owner.word(0x04) as i64;
    let has_container = if base_form != 0 {
        seam_call(seam, GET_CONTAINER, owner, &[base_form]) != 0
    } else {
        false
    };
    if has_container && !container_nodes.is_empty() {
        let mut idx = 0usize;
        loop {
            let node = &container_nodes[idx];
            let next = node.word(0x04);
            let item = node.word(0x00);
            if next == 0 && item == 0 {
                break;
            }
            let centry = &entry_blocks[(item - 1) as usize];
            let form_raw = centry.word(0x04) as i64;
            let (a_id, form_id) = cast_form(seam, forms, form_raw, &mut b_id);
            if qualifies(seam, forms, a_id, b_id) {
                // search owner's entries
                let mut found: Option<usize> = None;
                let mut eidx = 0usize;
                loop {
                    let en = &entries[eidx];
                    let eitem = en.word(0x00);
                    if eitem != 0 && entry_blocks[(eitem - 1) as usize].word(0x08) as i64 == form_id
                    {
                        found = Some(eidx);
                        break;
                    }
                    let enext = en.word(0x04);
                    if enext == 0 {
                        break;
                    }
                    eidx = (enext - 1) as usize;
                }
                if let Some(fi) = found {
                    let eitem = entries[fi].word(0x00);
                    let e = &entry_blocks[(eitem - 1) as usize];
                    let d = e.word(0x04) as i32;
                    let c = centry.word(0x00) as i32;
                    if c + d != 0 {
                        return eitem as i64;
                    }
                } else {
                    let id = seam_call(seam, HEAP_ALLOC, owner, &[0x0c]);
                    seam_call(seam, SEAM_CONSTRUCT, new_entry, &[form_id, 0]);
                    new_entry.set_word(0x08, form_id as u32);
                    return id;
                }
            }
            if next == 0 {
                break;
            }
            idx = (next - 1) as usize;
        }
    }
    // second pass
    let mut eidx = 0usize;
    loop {
        let en = &entries[eidx];
        let next = en.word(0x04);
        let item = en.word(0x00);
        if next == 0 && item == 0 {
            break;
        }
        let e = &entry_blocks[(item - 1) as usize];
        let form_raw = e.word(0x08) as i64;
        let (a_id, form_id) = cast_form(seam, forms, form_raw, &mut b_id);
        if qualifies_mirrored(seam, forms, a_id, b_id) {
            let c_id = if base_form != 0 {
                seam_call(seam, GET_CONTAINER, owner, &[base_form])
            } else {
                0
            };
            let has = if c_id != 0 {
                seam_call(seam, CONTAINER_HAS, container, &[form_id])
            } else {
                0
            };
            if has == 0 && (e.word(0x04) as i32) > 0 {
                return item as i64;
            }
        }
        if next == 0 {
            break;
        }
        eidx = (next - 1) as usize;
    }
    0
}

fn cast_form(seam: Seam, forms: &mut [Obj], form_raw: i64, b_id: &mut i64) -> (i64, i64) {
    let a_id = seam_call(seam, SEAM_CAST_A, &mut forms[(form_raw - 1) as usize], &[]);
    if a_id == 0 {
        *b_id = seam_call(seam, SEAM_CAST_B, &mut forms[(form_raw - 1) as usize], &[]);
        (0, *b_id)
    } else {
        (a_id, a_id)
    }
}

fn flags_of(forms: &[Obj], id: i64) -> u32 {
    forms[(id - 1) as usize].word(0x08)
}

fn qualifies(seam: Seam, forms: &mut [Obj], a_id: i64, b_id: i64) -> bool {
    if b_id != 0 && (flags_of(forms, b_id) & 2) != 0 {
        let q = seam_call(seam, DATA_QUERY, &mut forms[(b_id - 1) as usize], &[]);
        if q == 0 {
            return true;
        }
    }
    a_id != 0 && (flags_of(forms, a_id) & 2) != 0
}

fn qualifies_mirrored(seam: Seam, forms: &mut [Obj], a_id: i64, b_id: i64) -> bool {
    if a_id != 0 && (flags_of(forms, a_id) & 2) != 0 {
        return true;
    }
    if b_id != 0 && (flags_of(forms, b_id) & 2) != 0 {
        let q = seam_call(seam, DATA_QUERY, &mut forms[(b_id - 1) as usize], &[]);
        if q == 0 {
            return true;
        }
    }
    false
}

/// 0x0047fd60 - list copy construction: copy the word at +0x08 from
/// the source, allocate and construct the head node (item and next
/// zero) for this list, then for each source node with a non-null
/// item: allocate and construct a new item, copy the source item into
/// it (0x0041b3c0), find the tail of this list, and either store the
/// item into the tail (when its item slot is empty) or allocate a new
/// node holding the item at the tail. Finally copy the word at +0x04
/// from the source. Node/item ids are arena indices plus one in the
/// caller-supplied arenas.
pub fn und_47fd60(
    seam: Seam,
    this: &mut Obj,
    src: &Obj,
    nodes: &mut Vec<Obj>,
    items: &mut Vec<Obj>,
    src_nodes: &[Obj],
    src_items: &[Obj],
) {
    this.set_word(0x08, src.word(0x08));
    seam_call(seam, HEAP_ALLOC, this, &[8]);
    seam_call(seam, SEAM_CONSTRUCT, this, &[]);
    nodes.push(Obj::new(None));
    let head = (nodes.len()) as u32; // index + 1
    this.set_word(0x00, head);
    let mut src_idx = (src.word(0x00) - 1) as usize;
    loop {
        let sn = &src_nodes[src_idx];
        let sitem = sn.word(0x00);
        let snext = sn.word(0x04);
        if sitem == 0 {
            break;
        }
        seam_call(seam, HEAP_ALLOC, this, &[0x1c]);
        let mut new_item = Obj::new(None);
        seam_call(seam, SEAM_CONSTRUCT, &mut new_item, &[]);
        let src_item = &src_items[(sitem - 1) as usize];
        seam_call(seam, ITEM_COPY_FROM, &mut new_item, &[sitem as i64]);
        let _ = src_item;
        items.push(new_item);
        let new_item_id = items.len() as u32;
        // find tail
        let mut tail = (head - 1) as usize;
        while nodes[tail].word(0x04) != 0 {
            tail = (nodes[tail].word(0x04) - 1) as usize;
        }
        if nodes[tail].word(0x00) != 0 {
            seam_call(seam, HEAP_ALLOC, this, &[8]);
            let mut node = Obj::new(None);
            seam_call(seam, SEAM_CONSTRUCT, &mut node, &[]);
            node.set_word(0x00, new_item_id);
            nodes.push(node);
            let nid = nodes.len() as u32;
            nodes[tail].set_word(0x04, nid);
        } else {
            nodes[tail].set_word(0x00, new_item_id);
        }
        if snext == 0 {
            break;
        }
        src_idx = (snext - 1) as usize;
    }
    this.set_word(0x04, src.word(0x04));
}

/// 0x0047ffd0 - update one queued value. Resolve the form through
/// 0x00c0050a with (key word at this +0x08, 0, 0xF460FC, 0xF49F3C, 0),
/// the key through 0x00456720 and the result list through 0x004566c0.
/// The current result is: when the list exists, the head item's value
/// query when a head item exists and its value is not -1.0 (the query
/// runs twice in that case), otherwise the list's virtual at byte
/// offset 0x10 converted to float; when the list is null, -1.0. The
/// count is the result truncated to int. The owner's polygon (owner
/// +0x04), when present, is dispatched at byte offset 0x48 with 0x20.
/// When the form is null, stop. When value < key or count > key:
/// create-or-update path - with no list head, create an item, set its
/// value (0x0040b330), append it in a fresh node and store the node as
/// the head; otherwise walk the nodes: an empty item slot ends the
/// walk, a matching target item is adjusted (0x0040b160) and the call
/// ends; after the walk, create an item, adjust it and append it to
/// the head node. Otherwise (removal path): walk nodes while items
/// last; on the target item, clear it (0x0040b900); when the item's
/// word at +0x04 is non-zero, end; when the flag is false, end;
/// otherwise remove it through the owner's queue (0x0047e180 with
/// (key word, 1, 0), then 0x00421610 on the queue's list) and dispatch
/// the item at byte offset 0x00 with 1.
#[allow(clippy::too_many_arguments)]
pub fn und_47ffd0(
    seam: Seam,
    this: &mut Obj,
    owner: &mut Obj,
    poly: &mut Obj,
    nodes: &mut Vec<Obj>,
    items: &mut Vec<Obj>,
    list_obj: &mut Obj,
    queue_list: &mut Obj,
    value: f32,
    target_id: i64,
    flag: bool,
) {
    let key_word = this.word(0x08) as i64;
    let form = seam_call(
        seam,
        RESOLVE_FORM,
        this,
        &[key_word, 0, 0xF460FC, 0xF49F3C, 0],
    );
    let key = seam_call(seam, FORM_KEY, this, &[key_word]);
    let list = seam_call(seam, FORM_LIST, this, &[key_word]);
    let result: f32 = if list != 0 {
        let head_item = if this.word(0x00) != 0 {
            let head = &nodes[(this.word(0x00) - 1) as usize];
            head.word(0x00)
        } else {
            0
        };
        if head_item != 0 {
            let v1 = seam_call(seam, ITEM_VALUE, &mut items[(head_item - 1) as usize], &[]);
            let fv = f32::from_bits(v1 as u32);
            if fv != -1.0 {
                let v2 = seam_call(seam, ITEM_VALUE, &mut items[(head_item - 1) as usize], &[]);
                f32::from_bits(v2 as u32)
            } else {
                let raw = vdispatch(seam, list_obj, 0x10, &[]);
                (raw as u32) as f32
            }
        } else {
            let raw = vdispatch(seam, list_obj, 0x10, &[]);
            (raw as u32) as f32
        }
    } else {
        -1.0
    };
    let count = result as i64;
    if owner.word(0x04) != 0 {
        vdispatch(seam, poly, 0x48, &[0x20]);
    }
    if form == 0 {
        return;
    }
    if value < key as f32 || count > key {
        if this.word(0x00) == 0 {
            let item_id = create_item(seam, this, items);
            seam_call(seam, ITEM_SET_VALUE, &mut items[(item_id - 1) as usize], &[value.to_bits() as i64]);
            seam_call(seam, HEAP_ALLOC, this, &[8]);
            let mut node = Obj::new(None);
            seam_call(seam, SEAM_CONSTRUCT, &mut node, &[]);
            seam_call(seam, NODE_APPEND, &mut node, &[item_id as i64]);
            node.set_word(0x00, item_id);
            nodes.push(node);
            this.set_word(0x00, nodes.len() as u32);
        } else {
            let mut idx = (this.word(0x00) - 1) as usize;
            let mut fell_through = true;
            loop {
                let item = nodes[idx].word(0x00);
                if item == 0 {
                    fell_through = false;
                    break;
                }
                if item as i64 == target_id {
                    seam_call(
                        seam,
                        ITEM_ADJUST_VALUE,
                        &mut items[(item - 1) as usize],
                        &[value.to_bits() as i64],
                    );
                    return;
                }
                let next = nodes[idx].word(0x04);
                if next == 0 {
                    break;
                }
                idx = (next - 1) as usize;
            }
            let _ = fell_through;
            let item_id = create_item(seam, this, items);
            seam_call(
                seam,
                ITEM_ADJUST_VALUE,
                &mut items[(item_id - 1) as usize],
                &[value.to_bits() as i64],
            );
            let head = (this.word(0x00) - 1) as usize;
            seam_call(seam, NODE_APPEND, &mut nodes[head], &[item_id as i64]);
            // the append seam owns linking the new node; record the item
            // in a fresh node at the end of the arena for the model
            let mut node = Obj::new(None);
            node.set_word(0x00, item_id);
            nodes.push(node);
        }
    } else {
        let mut idx = match this.word(0x00) {
            0 => return,
            h => (h - 1) as usize,
        };
        loop {
            let item = nodes[idx].word(0x00);
            if item == 0 {
                break;
            }
            if item as i64 == target_id {
                seam_call(seam, ITEM_CLEAR, &mut items[(item - 1) as usize], &[]);
                if items[(item - 1) as usize].word(0x04) != 0 {
                    return;
                }
                if !flag {
                    return;
                }
                seam_call(seam, OWNER_QUEUE, owner, &[key_word, 1, 0]);
                seam_call(seam, QUEUE_REMOVE, queue_list, &[item as i64]);
                vdispatch(seam, &mut items[(item - 1) as usize], 0x00, &[1]);
                return;
            }
            let next = nodes[idx].word(0x04);
            if next == 0 {
                break;
            }
            idx = (next - 1) as usize;
        }
    }
}

fn create_item(seam: Seam, host: &mut Obj, items: &mut Vec<Obj>) -> u32 {
    seam_call(seam, HEAP_ALLOC, host, &[0x1c]);
    let mut item = Obj::new(None);
    seam_call(seam, SEAM_CONSTRUCT, &mut item, &[]);
    items.push(item);
    items.len() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e090_creates_when_vfc_false() {
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            if c == HEAP_ALLOC {
                0x99
            } else {
                0
            }
        };
        let mut obj = Obj::new(None);
        let mut helper = Obj::new(None);
        // no layout: vdispatch targets resolve to 0 and the seam returns 0,
        // so vfc reads as false and creation happens
        assert_eq!(und_47e090(&mut seam, &mut obj, &mut helper, 7), 0x99);
    }

    #[test]
    fn fd60_copies_items() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 1 };
        let mut this = Obj::new(None);
        let mut src = Obj::new(None);
        src.set_word(0x08, 0xAA);
        src.set_word(0x04, 0xBB);
        src.set_word(0x00, 1);
        let mut sn = Obj::new(None);
        sn.set_word(0x00, 1);
        let src_nodes = vec![sn];
        let src_items = vec![Obj::new(None)];
        let mut nodes: Vec<Obj> = Vec::new();
        let mut items: Vec<Obj> = Vec::new();
        und_47fd60(&mut seam, &mut this, &src, &mut nodes, &mut items, &src_nodes, &src_items);
        assert_eq!(this.word(0x08), 0xAA);
        assert_eq!(this.word(0x04), 0xBB);
        assert_eq!(items.len(), 1);
        assert_eq!(nodes[0].word(0x00), 1);
    }
}
