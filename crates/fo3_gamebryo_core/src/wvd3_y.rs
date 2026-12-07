// WV-D3 bundle A continued: a colour pack (0x006d6d10), small hash
// insert (0x006dab20), hash lookup (0x006daba0), and a map remove
// (0x006dade0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

/// Colour table lookup.
pub const COLOR_LOOKUP: u32 = 0x006c_df40;
/// Small-hash table callbacks (named seams, no canon address in
/// the body).
pub const TABLE_HASH: u32 = 0xFFFF_00d5;
pub const TABLE_EQUAL: u32 = 0xFFFF_00d6;
pub const TABLE_ALLOC_NODE: u32 = 0xFFFF_00d7;
pub const TABLE_INIT: u32 = 0xFFFF_00d8;
/// Map find / remove and the heap free.
pub const MAP_FIND: u32 = 0x00be_a7b0;
pub const MAP_REMOVE_KEY: u32 = 0x0089_9cf0;
pub const HEAP_FREE: u32 = 0x0086_ba60;

/// 0x006d6d10 - pack a colour into three bytes: look the input up
/// in the manager's table (manager word +0x08 is the table;
/// 0x006cdf40) giving value; when value's top byte is all ones, set
/// bit 0x800000; store byte +0x00 = (value >> 16) as u8, byte +0x01
/// = (value >> 8) as u8, byte +0x02 = value as u8. (The full trace
/// including the lookup is recorded in the audit review for this
/// address; the staging body elides the local definitions.)
pub fn und_6d6d10(seam: Seam, packed: &mut Obj, table: &mut Obj, input: i64) {
    let mut value = seam_call(seam, COLOR_LOOKUP, table, &[input]) as u32;
    if value & 0xff00_0000 == 0xff00_0000 {
        value |= 0x0080_0000;
    }
    packed.set_byte(0x00, (value >> 16) as u8);
    packed.set_byte(0x01, (value >> 8) as u8);
    packed.set_byte(0x02, value as u8);
}

/// 0x006dab20 - insert or update in the small hash table: hash the
/// key through the table (named seam); walk that bucket's chain
/// (nodes hold next at +0x00, key byte at +0x04, value at +0x08);
/// on an equal key (named seam) set the node value and return.
/// Otherwise allocate a node (named seam), initialise it (named
/// seam), prepend it to the bucket and increment the owner's count
/// word at +0x0c. Bucket heads are the model array's word +0x00.
pub fn und_6dab20(seam: Seam, owner: &mut Obj, buckets: &mut [Obj], nodes: &mut [Obj], key: i64, value: i64) {
    let bucket = seam_call(seam, TABLE_HASH, owner, &[key]);
    let mut idx = buckets[bucket as usize].word(0x00) as i64;
    while idx != 0 {
        let node = &nodes[(idx - 1) as usize];
        let nk = node.byte(0x04) as i64;
        if seam_call(seam, TABLE_EQUAL, owner, &[key, nk]) != 0 {
            nodes[(idx - 1) as usize].set_word(0x08, value as u32);
            return;
        }
        idx = node.word(0x00) as i64;
    }
    let added = seam_call(seam, TABLE_ALLOC_NODE, owner, &[]);
    seam_call(seam, TABLE_INIT, owner, &[added, key, value]);
    let node = &mut nodes[(added - 1) as usize];
    node.set_byte(0x04, key as u8);
    node.set_word(0x08, value as u32);
    node.set_word(0x00, buckets[bucket as usize].word(0x00));
    buckets[bucket as usize].set_word(0x00, added as u32);
    let c = owner.word(0x0c);
    owner.set_word(0x0c, c + 1);
}

/// 0x006daba0 - hash lookup: the bucket index is the map's virtual
/// at byte offset 0x04 called with the key byte; walk the bucket
/// chain (nodes array word +0x08 on the map is the bucket-head
/// table in this model: buckets[b] word +0x00 is the head; nodes
/// hold next at +0x00, key byte at +0x04, value at +0x08); equality
/// is the virtual at byte offset 0x08. On a match return
/// (true, value), else (false, 0).
pub fn und_6daba0(seam: Seam, map: &mut Obj, buckets: &[Obj], nodes: &[Obj], key: i64) -> (bool, i64) {
    let bucket = vdispatch(seam, map, 0x04, &[key]);
    let mut idx = buckets[bucket as usize].word(0x00) as i64;
    while idx != 0 {
        let node = &nodes[(idx - 1) as usize];
        let nk = node.byte(0x04) as i64;
        if vdispatch(seam, map, 0x08, &[key, nk]) != 0 {
            return (true, node.word(0x08) as i64);
        }
        idx = node.word(0x00) as i64;
    }
    (false, 0)
}

/// 0x006dade0 - remove a map entry: find the entry by key
/// (0x00bea7b0; the seam returns the entry id, 0 = absent). When
/// found: when its value word (+0x04) is zero or force is set,
/// remove the key (0x00899cf0), free the payload when present
/// (0x0086ba60) and free the entry; return true either way. When
/// absent, return false.
pub fn und_6dade0(seam: Seam, map: &mut Obj, heap: &mut Obj, entries: &mut [Obj], key: i64, force: bool) -> bool {
    let found = seam_call(seam, MAP_FIND, map, &[key]);
    if found == 0 {
        return false;
    }
    let entry = &entries[(found - 1) as usize];
    let payload = entry.word(0x04) as i64;
    if payload == 0 || force {
        seam_call(seam, MAP_REMOVE_KEY, map, &[key]);
        if payload != 0 {
            seam_call(seam, HEAP_FREE, heap, &[payload]);
        }
        seam_call(seam, HEAP_FREE, heap, &[found]);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0xff12_3456 };
        let mut packed = Obj::new(None);
        let mut table = Obj::new(None);
        und_6d6d10(&mut seam, &mut packed, &mut table, 0);
        assert_eq!(packed.byte(0x00), 0x92);
        assert_eq!(packed.byte(0x01), 0x34);
        assert_eq!(packed.byte(0x02), 0x56);
    }
}
