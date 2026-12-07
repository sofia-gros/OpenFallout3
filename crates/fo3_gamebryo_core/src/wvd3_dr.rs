// WV-D3 bundle B batch 25: six routines (0x007a9280, 0x007a9a60,
// 0x007a9d10, 0x007a9d30, 0x007a9e50, 0x007abd10).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const ELEM_CHECK_U: u32 = 0x0079_e6f0;
pub const ELEM_CALL_U: u32 = 0x007a_3a90;
pub const HEAP_FREE8: u32 = 0x0086_ba60;
pub const REMOVE_CALL_U: u32 = 0x005b_3880;
pub const SELF_CALL_U1: u32 = 0x0055_3fe0;
pub const REL_CALL_U: u32 = 0x006b_d950;
pub const RES_CALL_U: u32 = 0x0079_84d0;
pub const SELF_CALL_U2: u32 = 0x007a_8c90;
pub const RESERVE_CALL: u32 = 0x007a_9480;
pub const HASH_CALL: u32 = 0x007a_9b80;
pub const PLACE_CALL: u32 = 0x007a_9740;
pub const CHECKER_PRED: u32 = 0x0079_95e0;

/// 0x007a9280 - the two-phase cleanup: phase one walks the
/// data array (premise; the count is a premise): an element
/// passing its check (0x0079e6f0) runs its call (0x007a3a90),
/// is freed (0x0086ba60) and is removed through this call
/// (0x005b3880 with (index, flag 0)). Afterwards, when the
/// unused word (premise) is zero: the self call (0x00553fe0)
/// and the relation member's call (0x006bd950; the member id
/// is a premise) run. Phase two, only when a1 is zero: for
/// each element, walk its inner array (its word at +0x1c leads
/// to a premise element pool; the count is its word at +0x20):
/// each inner object's process (virtual at byte offset 0x41c),
/// when present, runs its call (0x007984d0). Finally the self
/// call (0x007a8c90) runs.
#[allow(clippy::too_many_arguments)]
pub fn und_7a9280(
    seam: Seam,
    this: &mut Obj,
    heap: &mut Obj,
    elems: &mut [Obj],
    rels: &mut [Obj],
    inner_pools: &[Vec<i64>],
    results: &mut [Obj],
    data: &[i64],
    unused: i64,
    rel: i64,
    a1: i64,
) {
    for (i, &esi) in data.iter().enumerate() {
        if esi != 0
            && seam_call(seam, ELEM_CHECK_U, &mut elems[(esi - 1) as usize], &[]) != 0
        {
            seam_call(seam, ELEM_CALL_U, &mut elems[(esi - 1) as usize], &[]);
            seam_call(seam, HEAP_FREE8, heap, &[esi]);
            seam_call(seam, REMOVE_CALL_U, this, &[i as i64, 0]);
        }
    }
    if unused == 0 {
        seam_call(seam, SELF_CALL_U1, this, &[]);
        if rel != 0 {
            seam_call(seam, REL_CALL_U, &mut rels[(rel - 1) as usize], &[]);
        }
    }
    if a1 == 0 {
        for (ei, &e) in data.iter().enumerate() {
            if e != 0 {
                let n = elems[(e - 1) as usize].word(0x20) as usize;
                for k in 0..n {
                    let obj = inner_pools[ei][k];
                    if obj != 0 {
                        let res = vdispatch(seam, &mut elems[(obj - 1) as usize], 0x41c, &[]);
                        if res != 0 {
                            seam_call(seam, RES_CALL_U, &mut results[(res - 1) as usize], &[]);
                        }
                    }
                }
            }
        }
    }
    seam_call(seam, SELF_CALL_U2, this, &[]);
}

/// 0x007a9a60 - build the tree: the words are set (+0x08 = 0,
/// +0x0c = a2, +0x14 = a1, +0x10 = -1); the reserve call
/// (0x007a9480 with the source count) runs. The nodes (premise
/// pool; key +0x00, value +0x04, hash +0x08, parent +0x0c) are
/// filled in reverse source order: the item at count - i - 1
/// (premise arrays of key/value/extra) gives key and value;
/// the hash comes from the hashed object at count - i (the
/// source's index runs one past at the start, as written)
/// through its call (0x007a9b80); the parent clears; a non -1
/// extra updates the +0x10 word. The second pass links
/// parents: the item's parent reference hash (0x007a9b80 on the
/// premise parent object) is matched against the node hashes,
/// the first match becoming the parent. The third pass places
/// each node through the place call (0x007a9740 with (index,
/// key, value, arg)); a failure retries the same index, as
/// written (the original can spin there; the retry is kept).
/// Returns this (modelled void).
#[allow(clippy::too_many_arguments)]
pub fn und_7a9a60(
    seam: Seam,
    this: &mut Obj,
    nodes: &mut [Obj],
    hashed: &mut [Obj],
    parents: &mut [Obj],
    count: i64,
    src_count: i64,
    keys: &[i64],
    values: &[i64],
    extras: &[i64],
    hash_ids: &[i64],
    parent_ids: &[i64],
    a1: i64,
    a2: i64,
    arg: i64,
) {
    this.set_word(0x08, 0);
    this.set_word(0x0c, a2 as u32);
    this.set_word(0x14, a1 as u32);
    this.set_word(0x10, (-1i32) as u32);
    seam_call(seam, RESERVE_CALL, this, &[src_count]);
    for i in 0..count {
        let si = (count - i - 1) as usize;
        let hi = (count - i) as usize;
        nodes[i as usize].set_word(0x00, keys[si] as u32);
        nodes[i as usize].set_word(0x04, values[si] as u32);
        let h = hash_ids[hi];
        let hv = seam_call(seam, HASH_CALL, &mut hashed[(h - 1) as usize], &[]);
        nodes[i as usize].set_word(0x08, hv as u32);
        nodes[i as usize].set_word(0x0c, 0);
        let extra = extras[si];
        if extra != -1 {
            this.set_word(0x10, extra as u32);
        }
    }
    for i in 0..count {
        let si = (count - i - 1) as usize;
        let pref = parent_ids[si];
        let hash = if pref != 0 {
            seam_call(seam, HASH_CALL, &mut parents[(pref - 1) as usize], &[])
        } else {
            -1
        };
        for j in 0..count {
            if nodes[j as usize].word(0x08) as i64 == hash && hash != -1 {
                nodes[i as usize].set_word(0x0c, (j + 1) as u32);
                break;
            }
        }
    }
    let mut i = 0i64;
    while i < count {
        let k = nodes[i as usize].word(0x00) as i64;
        let v = nodes[i as usize].word(0x04) as i64;
        if seam_call(seam, PLACE_CALL, this, &[i, k, v, arg]) != 0 {
            i += 1;
        }
    }
}

/// 0x007a9d10 - set an indexed pair: the float array (premise
/// base offset on this) at a takes f; the word array (premise
/// base offset) at a takes b; the member object's first word
/// (premise id) takes a.
pub fn und_7a9d10(this: &mut Obj, members: &mut [Obj], p: i64, a: i64, b: i64, f: f32, fbase: usize, abase: usize) {
    this.set_f32(fbase + 4 * a as usize, f);
    this.set_word(abase + 4 * a as usize, b as u32);
    members[(p - 1) as usize].set_word(0x00, a as u32);
}

/// 0x007a9d30 - set an indexed value: the word array (premise
/// base offset on this) at a takes b; the member object's
/// first word (premise id) takes a.
pub fn und_7a9d30(this: &mut Obj, members: &mut [Obj], p: i64, a: i64, b: i64, abase: usize) {
    this.set_word(abase + 4 * a as usize, b as u32);
    members[(p - 1) as usize].set_word(0x00, a as u32);
}

/// 0x007a9e50 - free the 22 pairs: for each index, the first
/// array's pointer (premise array) is freed (0x0086ba60 -
/// called even when null, as written); the second array's
/// object, when set, takes the premise vtable id in its first
/// word and is freed.
pub fn und_7a9e50(seam: Seam, heap: &mut Obj, objs: &mut [Obj], a: &[i64], b: &[i64], table_id: i64) {
    for i in 0..22usize {
        seam_call(seam, HEAP_FREE8, heap, &[a[i]]);
        let s = b[i];
        if s != 0 {
            objs[(s - 1) as usize].set_word(0x00, table_id as u32);
            seam_call(seam, HEAP_FREE8, heap, &[s]);
        }
    }
}

/// 0x007abd10 - record an input: when the checker (premise id)
/// passes its predicate (0x007995e0) and the input's form type
/// (premise chain: the input's form word at a premise offset,
/// the form's type word at a premise offset) is 0x1c: the word
/// at +0xd4 takes the input's word at +0x0c, and the word at
/// +0xd8 takes the premise current-time float bits.
pub fn und_7abd10(
    seam: Seam,
    this: &mut Obj,
    checkers: &mut [Obj],
    inputs: &[Obj],
    forms: &[Obj],
    checker: i64,
    input: i64,
    form_off: usize,
    type_off: usize,
    now: f32,
) {
    if checker == 0 {
        return;
    }
    if seam_call(seam, CHECKER_PRED, &mut checkers[(checker - 1) as usize], &[]) == 0 {
        return;
    }
    let form = inputs[(input - 1) as usize].word(form_off) as i64;
    if form == 0 || forms[(form - 1) as usize].word(type_off) != 0x1c {
        return;
    }
    let v = inputs[(input - 1) as usize].word(0x0c);
    this.set_word(0xd4, v);
    this.set_f32(0xd8, now);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn d30_sets() {
        let mut this = Obj::new(None);
        let mut members = vec![Obj::new(None)];
        und_7a9d30(&mut this, &mut members, 1, 2, 7, 0x10);
        assert_eq!(this.word(0x18), 7);
        assert_eq!(members[0].word(0x00), 2);
    }
}
