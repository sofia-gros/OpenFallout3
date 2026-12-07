// WV-D3 bundle B batch 33: six routines (0x00847f00,
// 0x008496f0, 0x0084a510, 0x00941e10, 0x00943ae0, 0x009445b0).

use crate::wvd_model::{seam_call, Obj, Seam};

pub const BASE_CALL10: u32 = 0x00a5_c200;
pub const SETUP_CALL10: u32 = 0x00a5_f7b0;
pub const POOL_CALL10: u32 = 0x008f_6d30;
pub const NODE_CALL10: u32 = 0x009a_8fd0;
pub const ENTRY_CALL10: u32 = 0x0099_85d0;
pub const INIT_BASE_S: u32 = 0xFFFF_01f3;
pub const GLOBAL_SET_S: u32 = 0xFFFF_01f4;
pub const LOOKUP_S10: u32 = 0xFFFF_01ee;
pub const BUILD_S10: u32 = 0xFFFF_01ef;
pub const INSERT_S10: u32 = 0xFFFF_01f0;
pub const GROW_S10: u32 = 0xFFFF_01f1;
pub const RELEASE_S10: u32 = 0xFFFF_01f2;
pub const OPT_INIT_S: u32 = 0xFFFF_01f5;

/// 0x00847f00 - the directional-light constructor (the row's
/// canon body in the GameBryo block): the base callee
/// (modelled seam) runs; the float at +0xf0 takes 0, the
/// vtable word takes the premise table id, the float at +0xf4
/// takes 1.0, the byte at +0x9d takes 2 and the float at +0xf8
/// takes 0.
pub fn und_847f00(seam: Seam, this: &mut Obj, table_id: i64) {
    seam_call(seam, INIT_BASE_S, this, &[]);
    this.set_f32(0xf0, 0.0);
    this.set_word(0x00, table_id as u32);
    this.set_f32(0xf4, 1.0);
    this.set_byte(0x9d, 2);
    this.set_f32(0xf8, 0.0);
}

/// 0x008496f0 - the constructor (the row's canon body in the
/// GameBryo block): the word at +0x00 takes the premise table
/// id and the premise global takes this (modelled seam with
/// the this marker 1).
pub fn und_8496f0(seam: Seam, this: &mut Obj, heap: &mut Obj, table_id: i64) {
    this.set_word(0x00, table_id as u32);
    seam_call(seam, GLOBAL_SET_S, heap, &[1]);
}

/// 0x0084a510 - the constructor (the row's canon body in the
/// GameBryo block): the base callee (0x00a5c200 on this)
/// runs; the vtable word takes the first premise table id;
/// the words at +0x18, +0x1c and +0x20 take 6, 3 and 2; the
/// word at +0x24 takes 0; the setup callee (0x00a5f7b0 on
/// this) runs; the vtable word takes the second premise
/// table id; the word at +0x30 takes 0.
pub fn und_84a510(seam: Seam, this: &mut Obj, table_a: i64, table_b: i64) {
    seam_call(seam, BASE_CALL10, this, &[]);
    this.set_word(0x00, table_a as u32);
    this.set_word(0x18, 6);
    this.set_word(0x1c, 3);
    this.set_word(0x20, 2);
    this.set_word(0x24, 0);
    seam_call(seam, SETUP_CALL10, this, &[]);
    this.set_word(0x00, table_b as u32);
    this.set_word(0x30, 0);
}

/// 0x00941e10 - build the output index array: the option
/// block initializes (modelled seam). The temporary array
/// (modelled as a vector; its capacity starts flagged, a
/// premise) collects the values of the node chain (premise
/// values in walk order, zeros skipped - the add call is
/// folded into the push). For each item (premise keys): the
/// lookup (modelled seam with the key) - on a miss the result
/// is the premise nodes result; on a hit the build (modelled
/// seam with the item index) result is inserted (modelled
/// seam with (the key, the result)). A nonzero result appends
/// the item index to the output (modelled state: a vector and
/// a capacity; the grow seam runs with 4 when the size reaches
/// the masked capacity). When the temporary is releasable
/// (premise), the release seam runs. Returns nothing (the
/// source returns this).
pub fn und_941e10(
    seam: Seam,
    heap: &mut Obj,
    node_values: &[i64],
    item_keys: &[i64],
    lookup_ok: &[bool],
    lookup_result: i64,
    build_results: &[i64],
    output: &mut Vec<i64>,
    output_capacity: &mut i64,
    tmp_releasable: bool,
) {
    seam_call(seam, OPT_INIT_S, heap, &[]);
    let mut tmp: Vec<i64> = Vec::new();
    for &v in node_values {
        if v != 0 {
            tmp.push(v);
        }
    }
    for (i, &key) in item_keys.iter().enumerate() {
        let result = if seam_call(seam, LOOKUP_S10, heap, &[key]) == 0 && !lookup_ok[i] {
            lookup_result
        } else {
            let r = seam_call(seam, BUILD_S10, heap, &[i as i64]);
            let _ = &tmp;
            seam_call(seam, INSERT_S10, heap, &[key, r]);
            build_results[i]
        };
        if result != 0 {
            if output.len() as i64 == (*output_capacity & 0x3fff_ffff) {
                seam_call(seam, GROW_S10, heap, &[4]);
                *output_capacity += 4;
            }
            output.push(i as i64);
        }
    }
    if tmp_releasable {
        seam_call(seam, RELEASE_S10, heap, &[tmp.len() as i64]);
    }
}

/// 0x00943ae0 - the constructor: the word at +0x00 takes the
/// premise function id; the word at +0x06 takes 1. The pool
/// (premise object, from the thread-local slot) allocates a
/// node (0x008f6d30 with (0x1c, 0x1a), a seam result); the
/// node's word at +0x00 takes 0x1c; this word at +0x08 takes
/// the node's call result (0x009a8fd0 with (a, b, c)).
pub fn und_943ae0(
    seam: Seam,
    this: &mut Obj,
    pools: &mut [Obj],
    nodes: &mut [Obj],
    pool: i64,
    fn_id: i64,
    a: i64,
    b: i64,
    c: i64,
) {
    this.set_word(0x00, fn_id as u32);
    this.set_word(0x06, 1);
    let node = seam_call(seam, POOL_CALL10, &mut pools[(pool - 1) as usize], &[0x1c, 0x1a]);
    nodes[(node - 1) as usize].set_word(0x00, 0x1c);
    let r = seam_call(seam, NODE_CALL10, &mut nodes[(node - 1) as usize], &[a, b, c]);
    this.set_word(0x08, r as u32);
}

/// 0x009445b0 - run the entry call over the owner's entries
/// (premise data ids in order): the call (0x009985d0 with
/// (the data, the context)) runs for each.
pub fn und_9445b0(seam: Seam, heap: &mut Obj, entries: &[i64], context: i64) {
    for &data in entries {
        seam_call(seam, ENTRY_CALL10, heap, &[data, context]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a510_sets() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        und_84a510(&mut seam, &mut this, 10, 20);
        assert_eq!(this.word(0x00), 20);
        assert_eq!(this.word(0x18), 6);
    }
}
