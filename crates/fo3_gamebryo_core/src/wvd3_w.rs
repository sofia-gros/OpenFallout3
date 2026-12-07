// WV-D3 bundle A continued: save/load serialisation helpers
// (0x006d13c0, 0x006d1a30, 0x006d1b80, 0x006d1e80).

use crate::wvd_model::{seam_call, Obj, Seam};

/// Engine write-bytes / write-int, stream position and patch calls.
pub const ENG_WRITE: u32 = 0x006e_1830;
pub const ENG_WRITE_INT: u32 = 0x006e_17e0;
pub const STATE_A_ID: u32 = 0x00b3_5640;
pub const STATE_B_ID: u32 = 0x004e_8880;
pub const SERIALISE_TAIL: u32 = 0x0065_7ca0;
pub const STREAM_POS: u32 = 0x006e_16c0;
pub const STREAM_PATCH: u32 = 0x006e_16e0;
/// Base destructor chain and the field release.
pub const BASE_DTOR: u32 = 0x006b_d950;
pub const FIELD_RELEASE: u32 = 0x0089_e890;
/// Globals load: bucket array allocation, map insert/remove,
/// buffer reads, form lookup, manager add.
pub const BUCKET_ALLOC: u32 = 0x0089_e810;
pub const MAP_PUT: u32 = 0x0049_3c20;
pub const MAP_REMOVE: u32 = 0x0089_9cf0;
pub const BUF_COUNT: u32 = 0x006e_08a0;
pub const BUF_READ_ID: u32 = 0x006e_0670;
pub const BUF_READ: u32 = 0x006e_0750;
pub const FORM_LOOKUP: u32 = 0x0045_5190;
pub const MGR_ADD: u32 = 0x006c_c4e0;

/// 0x006d13c0 - serialise three global states into the engine, in
/// order: the globals value word (at +0x194) written as 4 bytes
/// (0x006e1830); the state-A id (0x00b35640) written as an int
/// (0x006e17e0); the state-A pair words (at +0x24/+0x28) each
/// written as 4 bytes; the state-B id (0x004e8880), replaced by the
/// state-B fallback word (at +0x3c) when zero, written as an int;
/// the state-B vector (three words at +0x2c) written as 12 bytes;
/// finally the tail serialiser (0x00657ca0) on the engine.
pub fn und_6d13c0(seam: Seam, engine: &mut Obj, globals: &Obj, state_a: &mut Obj, state_b: &mut Obj) {
    let value = globals.word(0x194) as i64;
    seam_call(seam, ENG_WRITE, engine, &[value, 4, 0]);
    let a = seam_call(seam, STATE_A_ID, state_a, &[]);
    seam_call(seam, ENG_WRITE_INT, engine, &[a, 0]);
    let p0 = state_a.word(0x24) as i64;
    seam_call(seam, ENG_WRITE, engine, &[p0, 4, 0]);
    let p1 = state_a.word(0x28) as i64;
    seam_call(seam, ENG_WRITE, engine, &[p1, 4, 0]);
    let mut result = seam_call(seam, STATE_B_ID, state_b, &[]);
    if result == 0 {
        result = state_b.word(0x3c) as i64;
    }
    seam_call(seam, ENG_WRITE_INT, engine, &[result, 0]);
    let (x, y, z) = (
        state_b.word(0x2c) as i64,
        state_b.word(0x30) as i64,
        state_b.word(0x34) as i64,
    );
    seam_call(seam, ENG_WRITE, engine, &[x, y, z, 12, 0]);
    seam_call(seam, SERIALISE_TAIL, engine, &[]);
}

/// 0x006d1a30 - write the root's node chain to the stream: take the
/// stream position (0x006e16c0); walk the nodes from the embedded
/// head (nodes[0]; item id at +0x00, next index+1 at +0x04); for
/// each node whose item exists and whose item flags word (+0x08)
/// lacks bit 6, write the item (0x006e17e0 with 0), then its float
/// value at +0x24 as 4 bytes (0x006e1830), and count it. Finally
/// patch the count back at the saved position (0x006e16e0).
pub fn und_6d1a30(seam: Seam, stream: &mut Obj, nodes: &[Obj], items: &[Obj]) {
    let mut count: i64 = 0;
    let position = seam_call(seam, STREAM_POS, stream, &[]);
    let mut idx = if nodes.is_empty() { 0 } else { 1 };
    while idx != 0 {
        let node = &nodes[(idx - 1) as usize];
        let item_id = node.word(0x00) as i64;
        let next = node.word(0x04) as i64;
        if item_id != 0 {
            let item = &items[(item_id - 1) as usize];
            if (item.word(0x08) >> 6) & 1 == 0 {
                seam_call(seam, ENG_WRITE_INT, stream, &[item_id, 0]);
                let v = item.word(0x24) as i64;
                seam_call(seam, ENG_WRITE, stream, &[v, 4, 0]);
                count += 1;
            }
        }
        idx = next;
    }
    seam_call(seam, STREAM_PATCH, stream, &[count, position]);
}

/// 0x006d1b80 - teardown: install the premise final vtable id into
/// word +0x00, run the base teardown (0x006bd950), then release the
/// field word at +0x08 (0x0089e890).
pub fn und_6d1b80(seam: Seam, obj: &mut Obj, final_vtable: i64) {
    obj.set_word(0x00, final_vtable as u32);
    seam_call(seam, BASE_DTOR, obj, &[]);
    let field = obj.word(0x08) as i64;
    seam_call(seam, FIELD_RELEASE, obj, &[field]);
}

/// 0x006d1e80 - load globals from the buffer: build a local hash
/// map (37 buckets, array via 0x0089e810) and insert every non-null
/// item of the handler's globals list (embedded head at the premise
/// list; item id at +0x00, next index+1 at +0x04) with value true
/// (0x00493c20). Read the count (0x006e08a0); for each entry: read
/// the form id (0x006e0670), look the form up (0x00455190; the
/// lookup result models the dynamic cast, 0 = not a global), read a
/// float (0x006e0750 into the buffer scratch word +0x00); when a
/// global was found, set its value word (modelled at +0x24) unless
/// its flags word (+0x08) has bit 6, and remove it from the map
/// (0x00899cf0). Finally iterate the remaining map entries in
/// insertion order (the model order for the bucket walk) and add
/// each whose flags lack bit 6 to the manager (0x006cc4e0 with 0).
/// The manager id is a premise (the save game's word at +0x20).
#[allow(clippy::too_many_arguments)]
pub fn und_6d1e80(
    seam: Seam,
    buffer: &mut Obj,
    map: &mut Obj,
    nodes: &[Obj],
    globals: &mut [Obj],
    mgr: &mut Obj,
) {
    seam_call(seam, BUCKET_ALLOC, map, &[37 * 4]);
    let mut keys: Vec<i64> = Vec::new();
    let mut idx = if nodes.is_empty() { 0 } else { 1 };
    while idx != 0 {
        let node = &nodes[(idx - 1) as usize];
        let item_id = node.word(0x00) as i64;
        let next = node.word(0x04) as i64;
        if item_id != 0 {
            seam_call(seam, MAP_PUT, map, &[item_id, 1]);
            keys.push(item_id);
        }
        idx = next;
    }
    let count = seam_call(seam, BUF_COUNT, buffer, &[]);
    for _ in 0..count {
        let form_id = seam_call(seam, BUF_READ_ID, buffer, &[]);
        let g = seam_call(seam, FORM_LOOKUP, buffer, &[form_id]);
        seam_call(seam, BUF_READ, buffer, &[4]);
        let value = buffer.word(0x00);
        if g != 0 {
            let global = &mut globals[(g - 1) as usize];
            if (global.word(0x08) >> 6) & 1 == 0 {
                global.set_word(0x24, value);
            }
            seam_call(seam, MAP_REMOVE, map, &[g]);
            keys.retain(|k| *k != g);
        }
    }
    for k in keys {
        let global = &globals[(k - 1) as usize];
        if (global.word(0x08) >> 6) & 1 == 0 {
            seam_call(seam, MGR_ADD, mgr, &[k, 0]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn teardown_order() {
        let mut calls: Vec<u32> = Vec::new();
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            calls.push(c);
            0
        };
        let mut obj = Obj::new(None);
        und_6d1b80(&mut seam, &mut obj, 9);
        assert_eq!(calls, vec![BASE_DTOR, FIELD_RELEASE]);
        assert_eq!(obj.word(0x00), 9);
    }
}
