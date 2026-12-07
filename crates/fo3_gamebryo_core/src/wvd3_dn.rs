// WV-D3 bundle B batch 23 (part 1): five routines (0x007a4aa0,
// 0x007a65f0, 0x007a6db0, 0x007a7320, 0x007a73a0). The large
// 0x007a3f10 lives in wvd3_do.rs.

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const PROC_CHECK_R: u32 = 0x0079_92d0;
pub const REF_POS_CALL: u32 = 0x006f_8b80;
pub const OUT_INDEX: u32 = 0x007a_1650;
pub const HEAP_ALLOC_R: u32 = 0x0086_b930;
pub const ITEM_CALL_R: u32 = 0x0079_f010;
pub const MAP_CALL_R: u32 = 0x0043_8af0;
pub const HASH_INDEX_S: u32 = 0xFFFF_01ca;
pub const CLEAR_ARRAY_S: u32 = 0xFFFF_01cb;
pub const DEC_S: u32 = 0xFFFF_01cc;
pub const DELETE_THIS_S: u32 = 0xFFFF_01cd;
pub const DELETE_S5: u32 = 0xFFFF_01a4;

/// 0x007a4aa0 - collect positions: with at most one slot
/// (premise count), false. For each slot reference (premise
/// pool) different from the skip: its process (virtual at byte
/// offset 0x41c) exists and passes its check (0x007992d0), and
/// its position call (0x006f8b80) succeeds (the position
/// triple is a premise per reference): the triple is stored
/// into the output at its append index (0x007a1650 on the
/// output object - modelled by pushing onto the modelled
/// vector after the seam call) and found is set. Return found.
pub fn und_7a4aa0(
    seam: Seam,
    out_obj: &mut Obj,
    refs: &mut [Obj],
    procs: &mut [Obj],
    slots: &[i64],
    skip: i64,
    pos_of: &[[f32; 3]],
    out: &mut Vec<[f32; 3]>,
) -> bool {
    if slots.len() <= 1 {
        return false;
    }
    let mut found = false;
    for &r in slots {
        if r != skip && r != 0 {
            let p = vdispatch(seam, &mut refs[(r - 1) as usize], 0x41c, &[]);
            if p != 0 && seam_call(seam, PROC_CHECK_R, &mut procs[(p - 1) as usize], &[]) != 0 {
                if seam_call(seam, REF_POS_CALL, &mut refs[(r - 1) as usize], &[]) != 0 {
                    seam_call(seam, OUT_INDEX, out_obj, &[]);
                    out.push(pos_of[(r - 1) as usize]);
                    found = true;
                }
            }
        }
    }
    found
}

/// 0x007a65f0 - the small factory: types 0, 2, 3, 1 allocate 8
/// bytes (0x0086b930 with 8); a successful allocation takes the
/// type as its index word (+0x04) and the premise vtable id
/// for the type (premise array in type order) as its vtable
/// word (+0x00), and is returned. Other types return 0.
pub fn und_7a65f0(seam: Seam, heap: &mut Obj, objs: &mut [Obj], ty: i64, tables: &[i64; 4]) -> i64 {
    let slot = match ty {
        0 => 0usize,
        2 => 1,
        3 => 2,
        1 => 3,
        _ => return 0,
    };
    let o = seam_call(seam, HEAP_ALLOC_R, heap, &[8]);
    if o != 0 {
        objs[(o - 1) as usize].set_word(0x04, ty as u32);
        objs[(o - 1) as usize].set_word(0x00, tables[slot] as u32);
        return o;
    }
    0
}

/// 0x007a6db0 - track the value range: for each owner entry
/// (premise pool; its object word at a premise offset): the
/// object's target (its virtual at byte offset 0x41c), when
/// present, yields a value (premise chain: the word at +0x9c,
/// then the word at +0x64); the minimum state takes it when
/// smaller, and the maximum state also takes it when smaller -
/// both comparisons use <, as written.
pub fn und_7a6db0(
    seam: Seam,
    entries: &[Obj],
    objs: &mut [Obj],
    targets: &mut [Obj],
    stats: &[Obj],
    min_value: &mut i64,
    max_value: &mut i64,
    obj_off: usize,
) {
    for e in entries {
        let o = e.word(obj_off) as i64;
        if o == 0 {
            continue;
        }
        let t = vdispatch(seam, &mut objs[(o - 1) as usize], 0x41c, &[]);
        if t != 0 {
            let st = targets[(t - 1) as usize].word(0x9c) as i64;
            if st == 0 {
                continue;
            }
            let value = stats[(st - 1) as usize].word(0x64) as i64;
            if value < *min_value {
                *min_value = value;
            }
            if value < *max_value {
                *max_value = value;
            }
        }
    }
}

/// 0x007a7320 - advance a map cursor: the outputs take the
/// current entry's key word (+0x00) and value (two words at
/// +0x04). When it has a next (word at +0x0c), the cursor
/// (modelled state) becomes it. Otherwise the hash index of
/// the key (modelled seam on this) is computed and the buckets
/// (premise array) are scanned from the next index for the
/// first non-empty bucket, which becomes the cursor; when none
/// exists, the cursor clears.
pub fn und_7a7320(
    seam: Seam,
    this: &mut Obj,
    entries: &[Obj],
    buckets: &[i64],
    cursor: &mut i64,
    key_out: &mut i64,
    value_out: &mut u64,
) {
    let item = *cursor;
    let e = &entries[(item - 1) as usize];
    *key_out = e.word(0x00) as i64;
    *value_out = (e.word(0x04) as u64) | ((e.word(0x08) as u64) << 32);
    let next = e.word(0x0c) as i64;
    if next != 0 {
        *cursor = next;
        return;
    }
    let mut index = seam_call(seam, HASH_INDEX_S, this, &[e.word(0x00) as i64]);
    index += 1;
    while (index as usize) < buckets.len() {
        let b = buckets[index as usize];
        if b != 0 {
            *cursor = b;
            return;
        }
        index += 1;
    }
    *cursor = 0;
}

/// 0x007a73a0 - tear the owner down: for each item (premise
/// array): a set item runs its call (0x0079f010) when the flag
/// is set, and is deleted (modelled seam). The array is
/// cleared (modelled seam on this). The three member objects
/// (premise ids) are deleted. The map member (premise id) runs
/// its call (0x00438af0) and is deleted. The node member
/// (premise id), when set: its parent (its word at +0x18),
/// when set, runs its virtual at byte offset 0xe8 with the
/// node; the node's refcount decrement (modelled seam)
/// reaching zero deletes it (modelled seam), and the member
/// word (premise offset on this) is zeroed.
#[allow(clippy::too_many_arguments)]
pub fn und_7a73a0(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    items_pool: &mut [Obj],
    maps: &mut [Obj],
    nodes: &mut [Obj],
    items: &[i64],
    flag: bool,
    members: [i64; 3],
    map: i64,
    node: i64,
    node_off: usize,
) {
    for &item in items {
        if item != 0 {
            if flag {
                seam_call(seam, ITEM_CALL_R, &mut items_pool[(item - 1) as usize], &[]);
            }
            seam_call(seam, DELETE_S5, heap, &[item]);
        }
    }
    seam_call(seam, CLEAR_ARRAY_S, this, &[]);
    for m in members {
        if m != 0 {
            seam_call(seam, DELETE_S5, heap, &[m]);
        }
    }
    if map != 0 {
        seam_call(seam, MAP_CALL_R, &mut maps[(map - 1) as usize], &[]);
        seam_call(seam, DELETE_S5, heap, &[map]);
    }
    if node != 0 {
        let parent = nodes[(node - 1) as usize].word(0x18) as i64;
        if parent != 0 {
            vdispatch(seam, &mut nodes[(parent - 1) as usize], 0xe8, &[node]);
        }
        if seam_call(seam, DEC_S, heap, &[node]) == 0 {
            seam_call(seam, DELETE_THIS_S, &mut nodes[(node - 1) as usize], &[]);
        }
        this.set_word(node_off, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a65f0_bad_type() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 3 };
        let mut heap = Obj::new(None);
        assert_eq!(und_7a65f0(&mut seam, &mut heap, &mut [], 7, &[0; 4]), 0);
    }
}
