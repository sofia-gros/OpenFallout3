// Havok-side stream / byte-swap family (DX3, 6 rows).
//
// Canon trace: when the stream's byte-order state (word at +0x1e4) is
// not 1, the data block's words are byte-swapped before and/or after
// the base stream call, in the order the canon bodies write. Stream and
// data blocks are their own Obj blocks bound by the caller.

use crate::wvd_model::{seam_call, Obj, Seam, SEAM_UNRESOLVED};

fn swap_words(obj: &mut Obj, off: usize, count: usize) {
    for i in 0..count {
        let v = obj.word(off + i * 4);
        obj.set_word(off + i * 4, v.swap_bytes());
    }
}

/// 0x00946f30 - swap the ten data words at +0x10..+0x38 around the base
/// call 0x008fb9a0, each time only when the stream state is not 1 and
/// the data block (from the named GetData seam) exists.
pub fn stream_946f30(seam: Seam, obj: &mut Obj, stream: &Obj, stream_id: i64, data: &mut Obj) {
    if stream.word(0x1e4) != 1 {
        let data_id = seam_call(seam, SEAM_UNRESOLVED, obj, &[0]);
        if data_id != 0 {
            swap_words(data, 0x10, 10);
        }
    }
    seam_call(seam, 0x008f_b9a0, obj, &[stream_id]);
    if stream.word(0x1e4) != 1 {
        let data_id = seam_call(seam, SEAM_UNRESOLVED, obj, &[0]);
        if data_id != 0 {
            swap_words(data, 0x10, 10);
        }
    }
}

/// 0x00949020 - base call 0x008fc5d0; swap the two data vectors at
/// +0x20/+0x30 when the stream state byte is not 1; write the vectors
/// (0x10 bytes each) and the word at +0x44 (4 bytes) through the sized
/// write seam; swap again under the same condition.
pub fn stream_949020(seam: Seam, obj: &mut Obj, stream: &Obj, stream_id: i64, data: &mut Obj) {
    seam_call(seam, 0x008f_c5d0, obj, &[stream_id]);
    if stream.byte(0x1e4) != 1 {
        swap_words(data, 0x20, 4);
        swap_words(data, 0x30, 4);
    }
    for (off, bytes) in [(0x20i64, 0x10i64), (0x30, 0x10), (0x44, 4)] {
        seam_call(seam, SEAM_UNRESOLVED, obj, &[off, bytes]);
    }
    if stream.byte(0x1e4) != 1 {
        swap_words(data, 0x20, 4);
        swap_words(data, 0x30, 4);
    }
}

/// 0x0094ce00 - base call 0x008fc580; read the two data vectors at
/// +0x20/+0x30 through the stream read seam (each return value advances
/// the stream position, modelled by the caller-owned `stream_pos`);
/// when the loader's endian flag is not 1, swap both vectors.
pub fn stream_94ce00(
    seam: Seam,
    obj: &mut Obj,
    loader_id: i64,
    data: &mut Obj,
    stream_pos: &mut i64,
    same_endian: bool,
) {
    seam_call(seam, 0x008f_c580, obj, &[loader_id]);
    *stream_pos += seam_call(seam, SEAM_UNRESOLVED, obj, &[0x20, 0x10, 0, 0]);
    *stream_pos += seam_call(seam, SEAM_UNRESOLVED, obj, &[0x30, 0x10, 0, 0]);
    if !same_endian {
        swap_words(data, 0x20, 4);
        swap_words(data, 0x30, 4);
    }
}

/// 0x0094e940 - swap the twelve block words around the base call
/// 0x008f74e0, each time only when the stream state is not 1 and the
/// block (from the named GetBlock seam) exists.
pub fn stream_94e940(seam: Seam, obj: &mut Obj, stream: &Obj, stream_id: i64, block: &mut Obj) {
    if stream.word(0x1e4) != 1 {
        let block_id = seam_call(seam, SEAM_UNRESOLVED, obj, &[0]);
        if block_id != 0 {
            swap_words(block, 0x00, 12);
        }
    }
    seam_call(seam, 0x008f_74e0, obj, &[stream_id]);
    if stream.word(0x1e4) != 1 {
        let block_id = seam_call(seam, SEAM_UNRESOLVED, obj, &[0]);
        if block_id != 0 {
            swap_words(block, 0x00, 12);
        }
    }
}

/// 0x00952a10 - stream setup call 0x0082b620 on the stream, member call
/// 0x0090c4f0, then for an existing data block: endian conversion
/// 0x009793e0 (data array at +0x10) when the stream byte at +0x1e5 is
/// not 1, two sized loads through the sub-stream at stream +0x24c
/// (offsets +8 size 1, +0xc size 4), and the same conversion again.
pub fn stream_952a10(seam: Seam, obj: &mut Obj, stream: &mut Obj, stream_id: i64, data: &mut Obj) {
    seam_call(seam, 0x0082_b620, stream, &[]);
    seam_call(seam, 0x0090_c4f0, obj, &[stream_id]);
    let data_id = seam_call(seam, SEAM_UNRESOLVED, obj, &[0]);
    if data_id != 0 {
        if stream.byte(0x1e5) != 1 {
            let ctx = seam_call(seam, SEAM_UNRESOLVED, obj, &[1]);
            seam_call(seam, 0x0097_93e0, obj, &[data_id, ctx, data_id + 0x10]);
        }
        let sub = stream.word(0x24c) as i64;
        seam_call(seam, SEAM_UNRESOLVED, obj, &[sub, data_id + 8, 1]);
        seam_call(seam, SEAM_UNRESOLVED, obj, &[sub, data_id + 0xc, 4]);
        if stream.byte(0x1e5) != 1 {
            let ctx = seam_call(seam, SEAM_UNRESOLVED, obj, &[1]);
            seam_call(seam, 0x0097_93e0, obj, &[data_id, ctx, data_id + 0x10]);
        }
        let _ = data;
    }
}

/// 0x00947dd0 - base load (named seam), read the motor object from the
/// stream (0x0097a9e0), attach it to the data block at this +0x04 via
/// 0x009479e0, release the motor (named seam), then load the value at
/// data +0x20 and the flag byte at data +0x24 through the stream's
/// inner stream (caller premise `inner_stream`).
pub fn stream_947dd0(
    seam: Seam,
    obj: &mut Obj,
    data: &Obj,
    stream_id: i64,
    inner_stream: i64,
) {
    seam_call(seam, SEAM_UNRESOLVED, obj, &[stream_id]);
    let data_id = obj.word(0x04) as i64;
    let motor = seam_call(seam, 0x0097_a9e0, obj, &[stream_id]);
    seam_call(seam, 0x0094_79e0, obj, &[data_id, motor]);
    seam_call(seam, SEAM_UNRESOLVED, obj, &[motor]);
    let value = data.word(0x20) as i64;
    seam_call(seam, SEAM_UNRESOLVED, obj, &[inner_stream, value]);
    let flag = data.byte(0x24) as i64;
    seam_call(seam, SEAM_UNRESOLVED, obj, &[inner_stream, flag]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn swap_round_trip_restores_words() {
        let log = RefCell::new(Vec::new());
        let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 {
            log.borrow_mut().push((c, a.to_vec()));
            0x100
        };
        let mut this = Obj::new(None);
        let mut stream = Obj::new(None);
        let mut data = Obj::new(None);
        data.set_word(0x10, 0x0102_0304);
        stream_946f30(&mut seam, &mut this, &stream, 0x55, &mut data);
        assert_eq!(data.word(0x10), 0x0102_0304, "double swap restores");
        let callees: Vec<u32> = log.borrow().iter().map(|e| e.0).collect();
        assert_eq!(callees, vec![SEAM_UNRESOLVED, 0x008f_b9a0, SEAM_UNRESOLVED]);
    }

    #[test]
    fn no_swap_when_stream_state_is_one() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0x100 };
        let mut this = Obj::new(None);
        let mut stream = Obj::new(None);
        stream.set_word(0x1e4, 1);
        let mut data = Obj::new(None);
        data.set_word(0x10, 0x0102_0304);
        stream_946f30(&mut seam, &mut this, &stream, 0x55, &mut data);
        assert_eq!(data.word(0x10), 0x0102_0304);
    }
}
