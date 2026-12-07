// WV-D3 bundle B batch 31: six routines (0x007bc5b0,
// 0x007bc9b0, 0x007bcb00, 0x007bd130, 0x007bd1e0, 0x007bd5f0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const PARENT_CALL7: u32 = 0x004e_df90;
pub const READY_CALL7: u32 = 0x0072_4400;
pub const QUEUE_CALL7: u32 = 0x006f_2710;
pub const SIBLING_CALL7: u32 = 0x007b_bc50;
pub const LOOKUP_CALL7: u32 = 0x0076_6c00;
pub const LIST_ADD7: u32 = 0x0049_fac0;
pub const HEAP_ALLOC7: u32 = 0x0086_b930;
pub const CHECK_CALL7: u32 = 0x004e_8d80;
pub const CLEAN_CALL7: u32 = 0x004e_f150;
pub const GLOBAL_CALL7: u32 = 0x0042_4eb0;
pub const CELL_CALL7: u32 = 0x0041_0f00;
pub const REMOVE_CALL7: u32 = 0x008d_7720;
pub const RELEASE_CALL7: u32 = 0x00ae_5ed0;
pub const FLUSH_CALL7: u32 = 0x0076_65f0;
pub const DETACH_CALL7: u32 = 0x005a_22f0;
pub const LIST_REMOVE7: u32 = 0x0049_6910;
pub const WATER_CALL7: u32 = 0x004d_5110;
pub const WATER_REMOVE7: u32 = 0x00ab_47e0;
pub const CVR_S: u32 = 0xFFFF_01e8;
pub const DELETE_S: u32 = 0xFFFF_01e9;

/// 0x007bc5b0 - the creation factory (a free function):
/// without a base, returns 0. The reference is replaced by
/// its linked reference (premise word offset) when its
/// virtual at byte offset 0x224 passes. The created object is
/// a premise fresh id (0 when allocation fails): with a
/// source (premise word offset on it): the wrapper is a
/// premise fresh id when the source's virtual at 0x100
/// passes, else the source's virtual at 0x168 result; the
/// created takes it through its virtual at 0x164. Its parent
/// word takes the parent; with a parent whose check
/// (0x004edf90) passes, the parent's virtual at 0x48 runs
/// with 4. When the ready call (0x00724400) fails, the
/// created runs its virtual at 0x304; else the premise global
/// queues it (0x006f2710). Returns the created id.
#[allow(clippy::too_many_arguments)]
pub fn und_7bc5b0(
    seam: Seam,
    heap: &mut Obj,
    refs: &mut [Obj],
    parents: &mut [Obj],
    global: &mut Obj,
    base: i64,
    ref_id: i64,
    parent: i64,
    arg: i64,
    created_new: i64,
    wrapper_new: i64,
    linked_off: usize,
    source_off: usize,
    parent_off: usize,
) -> i64 {
    if base == 0 {
        return 0;
    }
    let mut p_ref = ref_id;
    if ref_id != 0 && vdispatch(seam, &mut refs[(ref_id - 1) as usize], 0x224, &[]) != 0 {
        p_ref = refs[(ref_id - 1) as usize].word(linked_off) as i64;
    }
    let created = created_new;
    if created != 0 {
        let source = refs[(created - 1) as usize].word(source_off) as i64;
        if source != 0 {
            let wrapper = if vdispatch(seam, &mut refs[(source - 1) as usize], 0x100, &[]) != 0 {
                wrapper_new
            } else {
                vdispatch(seam, &mut refs[(source - 1) as usize], 0x168, &[])
            };
            vdispatch(seam, &mut refs[(created - 1) as usize], 0x164, &[wrapper]);
        }
        refs[(created - 1) as usize].set_word(parent_off, parent as u32);
        if parent != 0 && seam_call(seam, PARENT_CALL7, &mut parents[(parent - 1) as usize], &[]) != 0
        {
            vdispatch(seam, &mut parents[(parent - 1) as usize], 0x48, &[4]);
        }
        if seam_call(seam, READY_CALL7, heap, &[]) == 0 {
            vdispatch(seam, &mut refs[(created - 1) as usize], 0x304, &[]);
        } else {
            seam_call(seam, QUEUE_CALL7, global, &[created]);
        }
    }
    created
}

/// 0x007bc9b0 - refresh the two references: the sibling
/// (0x007bbc50 on this) runs. The owner's links (premise word
/// offsets +0x84 and +0x94 on the owner): for each present
/// node, the lookup (0x00766c00 with (the node's word at
/// +0x0c, 0, 0x40000182, 1)) result triple (premise per link:
/// id, flag, value) is copied into this reference fields at
/// +0xa4 and +0xb0 (three words each).
pub fn und_7bc9b0(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    owners: &[Obj],
    nodes: &[Obj],
    owner: i64,
    res_a: [i64; 3],
    res_b: [i64; 3],
) {
    seam_call(seam, SIBLING_CALL7, this, &[]);
    let first = owners[(owner - 1) as usize].word(0x84) as i64;
    if first != 0 {
        let id = nodes[(first - 1) as usize].word(0x0c) as i64;
        seam_call(seam, LOOKUP_CALL7, heap, &[id, 0, 0x4000_0182, 1]);
        for i in 0..3 {
            this.set_word(0xa4 + 4 * i, res_a[i] as u32);
        }
    }
    let second = owners[(owner - 1) as usize].word(0x94) as i64;
    if second != 0 {
        let id = nodes[(second - 1) as usize].word(0x0c) as i64;
        seam_call(seam, LOOKUP_CALL7, heap, &[id, 0, 0x4000_0182, 1]);
        for i in 0..3 {
            this.set_word(0xb0 + 4 * i, res_b[i] as u32);
        }
    }
}

/// 0x007bcb00 - find a value by key in the embedded list (the
/// shared list model: nodes with the item id at +0x00 and the
/// next index at +0x04; the head is a premise index): the
/// walk stops at the end or at a tail node with no item; a
/// node whose item's key word (premise offset) equals the key
/// yields the item id (the value address in the source), else
/// 0.
pub fn und_7bcb00(nodes: &[Obj], items: &[Obj], head: usize, key: i64, key_off: usize) -> i64 {
    let mut result = 0i64;
    let mut node = head;
    while result == 0 {
        if node == 0 {
            break;
        }
        let next = nodes[node - 1].word(0x04) as usize;
        let item = nodes[node - 1].word(0x00) as i64;
        if next == 0 && item == 0 {
            break;
        }
        if item != 0 && items[(item - 1) as usize].word(key_off) as i64 == key {
            result = item;
        }
        node = next;
    }
    result
}

/// 0x007bd130 - find or create an entry: the entries are a
/// premise pool (value word, first byte, second byte at
/// premise offsets). A found entry gains the first byte when
/// given and its own is clear, likewise the second, and is
/// returned. Otherwise a premise fresh entry takes the value,
/// the converted first byte (modelled seam) and the second
/// byte, is added to this list (0x0049fac0 folded with the
/// entry id) and returned.
#[allow(clippy::too_many_arguments)]
pub fn und_7bd130(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    entries: &mut [Obj],
    wanted: i64,
    first: i64,
    second: i64,
    fresh: i64,
    value_off: usize,
    first_off: usize,
    second_off: usize,
) -> i64 {
    for i in 0..entries.len() {
        if entries[i].word(value_off) as i64 == wanted {
            if first != 0 && entries[i].byte(first_off) == 0 {
                entries[i].set_byte(first_off, first as u8);
            }
            if second != 0 && entries[i].byte(second_off) == 0 {
                entries[i].set_byte(second_off, second as u8);
            }
            return (i + 1) as i64;
        }
    }
    let cv = seam_call(seam, CVR_S, heap, &[first]);
    entries[(fresh - 1) as usize].set_word(value_off, wanted as u32);
    entries[(fresh - 1) as usize].set_byte(first_off, cv as u8);
    entries[(fresh - 1) as usize].set_byte(second_off, second as u8);
    seam_call(seam, LIST_ADD7, this, &[fresh]);
    fresh
}

/// 0x007bd1e0 - insert into the tree slots: the slots are a
/// premise chain (each slot: the node id at +0x00, the next
/// index at +0x04; the head is a premise index); the nodes
/// are a premise pool (key word and value float at premise
/// offsets). The walk: stop at a slot with neither next nor
/// node, or when the best node's key already equals the key;
/// each visited node increments the count and replaces the
/// best when there is none, when its value is below the
/// best's, or when its key equals the key (a null node -
/// which the source would dereference, undefined behaviour -
/// is skipped for the best update). With a best and a count
/// of at least 2, the best takes the key and value. Otherwise
/// a node is allocated (0x0086b930 with 8; the fresh id is a
/// premise), takes the key and value, and is added to the
/// tree slot list (0x0049fac0 folded onto the tree with the
/// node id).
#[allow(clippy::too_many_arguments)]
pub fn und_7bd1e0(
    seam: Seam,
    tree: &mut Obj,
    heap: &mut Obj,
    slots: &[Obj],
    nodes: &mut [Obj],
    head: usize,
    key: i64,
    value: f32,
    fresh: i64,
    key_off: usize,
    value_off: usize,
) {
    let mut count = 0i64;
    let mut best = 0i64;
    let mut slot = head;
    while slot != 0 {
        let next = slots[slot - 1].word(0x04) as usize;
        let node = slots[slot - 1].word(0x00) as i64;
        if (next == 0 && node == 0)
            || (best != 0 && nodes[(best - 1) as usize].word(key_off) as i64 == key)
        {
            break;
        }
        count += 1;
        slot = next;
        if node != 0
            && (best == 0
                || nodes[(best - 1) as usize].f32_at(value_off)
                    > nodes[(node - 1) as usize].f32_at(value_off)
                || nodes[(best - 1) as usize].word(key_off) as i64 == key)
        {
            best = node;
        }
    }
    if best != 0 && count >= 2 {
        nodes[(best - 1) as usize].set_word(key_off, key as u32);
        nodes[(best - 1) as usize].set_f32(value_off, value);
        return;
    }
    seam_call(seam, HEAP_ALLOC7, heap, &[8]);
    nodes[(fresh - 1) as usize].set_word(key_off, key as u32);
    nodes[(fresh - 1) as usize].set_f32(value_off, value);
    seam_call(seam, LIST_ADD7, tree, &[fresh]);
}

/// Premises for the destructor 0x007bd5f0.
pub struct CtxD5f0 {
    pub node3d: i64,
    pub cell: i64,
    pub global_obj: i64,
    pub global_list: bool,
    pub global_flag: bool,
    pub cell_global: bool,
    pub list_nodes: Vec<(i64, bool)>,
}

/// 0x007bd5f0 - the destructor: when the 3D node exists, its
/// virtual at byte offset 0x0c passes and the check
/// (0x004e8d80 with it) passes, the cleanup (0x004ef150 with
/// the global object's (0x00424eb0) virtual at 0x0c result)
/// runs. The parent cell (premise): when it exists and (its
/// word at +0x24 bit 0 routes to its member call (0x00410f00
/// folded at +0x28), else the premise global) is truthy: the
/// cell is re-read; with bit 0 the member call runs again;
/// the remove call (0x008d7720 with (the global object, 1,
/// 0)) runs. The word at +0xbc: the premise global manager
/// releases it (0x00ae5ed0) and it clears. The word at +0x98
/// runs its virtual at 0xa0 when set, and clears regardless.
/// The list at +0x9c drains (the shared list model): each
/// item is deleted (modelled seam) and the next node spliced
/// in and deleted in turn. When the premise global flag is
/// clear, the flush (0x007665f0 with 0) runs. The sibling
/// (0x007bbc50 on this) runs. The pointer at +0xc8 runs its
/// detach (0x005a22f0) and clears. The word at +0xd4 is
/// deleted (modelled seam). With the premise global list: its
/// nodes (premise (element, done) pairs) are scanned - the
/// scan stops at a done node (the premise search-done
/// predicate); the node whose element is this is remembered;
/// the list removes it (0x00496910 on the premise list object
/// with the position). Finally, with a parent cell, its water
/// (0x004d5110): when present, it removes the 3D node
/// (0x00ab47e0).
pub fn und_7bd5f0(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    objs: &mut [Obj],
    nodes: &mut [Obj],
    head: usize,
    ctx: &CtxD5f0,
) {
    if ctx.node3d != 0 {
        let sub = vdispatch(seam, &mut objs[(ctx.node3d - 1) as usize], 0x0c, &[]);
        if sub != 0 && seam_call(seam, CHECK_CALL7, heap, &[sub]) != 0 {
            let g = seam_call(seam, GLOBAL_CALL7, heap, &[]);
            let gv = vdispatch(seam, &mut objs[(g - 1) as usize], 0x0c, &[]);
            seam_call(seam, CLEAN_CALL7, heap, &[gv]);
        }
    }
    if ctx.cell != 0 {
        let cell = &objs[(ctx.cell - 1) as usize];
        let cond = if cell.word(0x24) & 1 != 0 {
            seam_call(seam, CELL_CALL7, &mut objs[(ctx.cell - 1) as usize], &[0x28]) != 0
        } else {
            ctx.cell_global
        };
        if cond {
            if objs[(ctx.cell - 1) as usize].word(0x24) & 1 != 0 {
                seam_call(seam, CELL_CALL7, &mut objs[(ctx.cell - 1) as usize], &[0x28]);
            }
            let g = seam_call(seam, GLOBAL_CALL7, heap, &[]);
            seam_call(seam, REMOVE_CALL7, heap, &[g, 1, 0]);
        }
    }
    let bc = this.word(0xbc) as i64;
    if bc != 0 {
        seam_call(seam, RELEASE_CALL7, &mut objs[(ctx.global_obj - 1) as usize], &[bc]);
        this.set_word(0xbc, 0);
    }
    let p98 = this.word(0x98) as i64;
    if p98 != 0 {
        vdispatch(seam, &mut objs[(p98 - 1) as usize], 0xa0, &[]);
    }
    this.set_word(0x98, 0);
    let mut idx = head;
    while idx != 0 && (nodes[idx - 1].word(0x04) != 0 || nodes[idx - 1].word(0x00) != 0) {
        let item = nodes[idx - 1].word(0x00) as i64;
        seam_call(seam, DELETE_S, heap, &[item]);
        let next = nodes[idx - 1].word(0x04) as usize;
        if next != 0 {
            let n_item = nodes[next - 1].word(0x00);
            let n_next = nodes[next - 1].word(0x04);
            nodes[idx - 1].set_word(0x00, n_item);
            nodes[idx - 1].set_word(0x04, n_next);
            nodes[next - 1].set_word(0x04, 0);
            seam_call(seam, DELETE_S, heap, &[next as i64]);
        } else {
            nodes[idx - 1].set_word(0x00, 0);
        }
    }
    if !ctx.global_flag {
        seam_call(seam, FLUSH_CALL7, heap, &[0]);
    }
    seam_call(seam, SIBLING_CALL7, this, &[]);
    let c8 = this.word(0xc8) as i64;
    if c8 != 0 {
        seam_call(seam, DETACH_CALL7, &mut objs[(c8 - 1) as usize], &[]);
        this.set_word(0xc8, 0);
    }
    let d4 = this.word(0xd4) as i64;
    if d4 != 0 {
        seam_call(seam, DELETE_S, heap, &[d4]);
    }
    if ctx.global_list {
        let mut pos = 0i64;
        for (element, done) in &ctx.list_nodes {
            if *done {
                break;
            }
            if *element == 1 {
                pos = *element;
            }
        }
        seam_call(seam, LIST_REMOVE7, heap, &[pos]);
    }
    if ctx.cell != 0 {
        let water = seam_call(seam, WATER_CALL7, &mut objs[(ctx.cell - 1) as usize], &[]);
        if water != 0 {
            seam_call(seam, WATER_REMOVE7, &mut objs[(water - 1) as usize], &[ctx.node3d]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cb00_empty() {
        assert_eq!(und_7bcb00(&[], &[], 0, 5, 0x00), 0);
    }
}
