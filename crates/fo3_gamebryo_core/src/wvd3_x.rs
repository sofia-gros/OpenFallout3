// WV-D3 bundle A continued: stream append with growth
// (0x006d2eb0), a record decode (0x006d3000), and a link-chain
// erase with recount (0x006d59f0).

use crate::wvd_model::{seam_call, Obj, Seam};

/// Stream construct / bind / destruct.
pub const STREAM_CTOR: u32 = 0x006e_05d0;
pub const STREAM_BIND: u32 = 0x006e_0920;
pub const STREAM_DTOR: u32 = 0x006e_05f0;
/// Next stream value and the table allocate (named seams, no canon
/// address in the body).
pub const STREAM_NEXT: u32 = 0xFFFF_00d3;
pub const TABLE_ALLOC: u32 = 0xFFFF_00d4;
/// Owner array grow.
pub const ARRAY_GROW: u32 = 0x0079_9ae0;
/// Resolver lookup for the record decode.
pub const RESOLVE: u32 = 0x006c_dfb0;
/// Link erase, item teardown, heap free.
pub const LINK_ERASE: u32 = 0x0042_1610;
pub const ITEM_TEARDOWN: u32 = 0x006c_db80;
pub const HEAP_FREE: u32 = 0x0086_ba60;

/// 0x006d2eb0 - append `count` stream values to the owner's array:
/// construct the stream (0x006e05d0), bind it to the input
/// (0x006e0920); for each of the count premise values (each read via
/// the named next-value seam): when size equals capacity, grow -
/// capacity zero allocates 4 through the table (named seam) and
/// sets capacity 4, otherwise the next capacity is capacity + 1024
/// when capacity exceeds 1024 else capacity * 2, applied via
/// 0x00799ae0 with (next, size); then increment size and store the
/// value at data[size-1]. Destruct the stream (0x006e05f0).
/// The owner holds size at +0x08 and capacity at +0x0c; the data
/// array is the model vector.
pub fn und_6d2eb0(seam: Seam, owner: &mut Obj, stream: &mut Obj, data: &mut Vec<i64>, input_id: i64, count: i64) {
    seam_call(seam, STREAM_CTOR, stream, &[]);
    seam_call(seam, STREAM_BIND, stream, &[input_id]);
    for _ in 0..count {
        let value = seam_call(seam, STREAM_NEXT, stream, &[]);
        let size = owner.word(0x08);
        let capacity = owner.word(0x0c);
        if size == capacity {
            if capacity == 0 {
                seam_call(seam, TABLE_ALLOC, owner, &[4]);
                owner.set_word(0x0c, 4);
            } else {
                let next = if capacity > 1024 { capacity + 1024 } else { capacity * 2 };
                seam_call(seam, ARRAY_GROW, owner, &[next as i64, size as i64]);
                owner.set_word(0x0c, next);
            }
        }
        let size = owner.word(0x08);
        owner.set_word(0x08, size + 1);
        if data.len() <= size as usize {
            data.resize(size as usize + 1, 0);
        }
        data[size as usize] = value;
    }
    seam_call(seam, STREAM_DTOR, stream, &[]);
}

/// 0x006d3000 - decode a record into the owner: copy the record's
/// signed bytes at +0x02/+0x03 into the owner's words at +0x04/+0x08
/// and its value word (+0x04) into +0x0c, then resolve the record's
/// u16 id at +0x00 through the global resolver (0x006cdfb0) into the
/// owner's object word at +0x00.
pub fn und_6d3000(seam: Seam, owner: &mut Obj, record: &Obj, resolver: &mut Obj) {
    owner.set_word(0x04, record.byte(0x02) as i8 as u32);
    owner.set_word(0x08, record.byte(0x03) as i8 as u32);
    owner.set_word(0x0c, record.word(0x04));
    let id = record.u16_at(0x00) as i64;
    let obj = seam_call(seam, RESOLVE, resolver, &[id]);
    owner.set_word(0x00, obj as u32);
}

/// 0x006d59f0 - erase an item from the owner's link chain: when the
/// head link (word +0x00) exists, run the chain erase (0x00421610 on
/// the head link, with the item as in/out - the seam returns the
/// removed item id); when an item was removed, tear it down
/// (0x006cdb80) and free it (0x0086ba60). Then recount: walk the
/// links (value id at +0x00, next index+1 at +0x04), incrementing
/// the size word (+0x04) for each link with a value, and store the
/// size into the count word (+0x08).
pub fn und_6d59f0(seam: Seam, owner: &mut Obj, heap: &mut Obj, links: &mut [Obj], items: &mut [Obj], item_id: i64) {
    if owner.word(0x00) == 0 {
        return;
    }
    let head = owner.word(0x00) as usize;
    let removed = seam_call(seam, LINK_ERASE, &mut links[head - 1], &[item_id]);
    if removed != 0 {
        seam_call(seam, ITEM_TEARDOWN, &mut items[(removed - 1) as usize], &[]);
        seam_call(seam, HEAP_FREE, heap, &[removed]);
    }
    let mut idx = head as i64;
    while idx != 0 {
        let link = &links[(idx - 1) as usize];
        if link.word(0x00) != 0 {
            let s = owner.word(0x04);
            owner.set_word(0x04, s + 1);
        }
        idx = link.word(0x04) as i64;
    }
    let s = owner.word(0x04);
    owner.set_word(0x08, s);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 77 };
        let mut owner = Obj::new(None);
        let mut record = Obj::new(None);
        record.set_byte(0x02, 0xff);
        record.set_word(0x04, 5);
        let mut resolver = Obj::new(None);
        und_6d3000(&mut seam, &mut owner, &record, &mut resolver);
        assert_eq!(owner.word(0x00), 77);
        assert_eq!(owner.word(0x04), 0xffff_ffff);
    }
}
