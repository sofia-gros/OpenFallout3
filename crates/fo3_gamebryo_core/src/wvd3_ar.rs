// WV-D3 bundle A continued: four routines (0x0072b0b0,
// 0x0072b160, 0x0078bf40, 0x0072f170). Stream read-backs come
// from the stream block's words starting at +0x00.

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

/// Record serialise helpers.
pub const STREAM_WRITE_INT: u32 = 0x006e_17e0;
pub const STREAM_WRITE: u32 = 0x006e_1830;
pub const SUB_SERIALISE: u32 = 0x007b_7650;
/// Record load helpers.
pub const STREAM_READ_PTR: u32 = 0x006e_06d0;
pub const STREAM_READ: u32 = 0x006e_0750;
pub const SUB_LOAD: u32 = 0x007b_76a0;
/// The stream version (named seam).
pub const STREAM_VERSION: u32 = 0xFFFF_00ff;
/// Lock acquire and the exchange (named seam).
pub const LOCK_ACQUIRE: u32 = 0x0040_9a80;
pub const LOCK_EXCHANGE: u32 = 0xFFFF_0100;
/// Location query helpers.
pub const SOURCE_POS: u32 = 0x005a_53d0;
pub const SOURCE_COUNT: u32 = 0x005a_5690;
pub const WORLD_CELL: u32 = 0x0043_eda0;
pub const ACTOR_ID: u32 = 0x004e_8880;
pub const QUERY_ASSIGN: u32 = 0x005f_c480;
pub const QUERY_RUN: u32 = 0x005f_6700;
pub const ACTOR_CURRENT: u32 = 0x0061_93c0;
pub const ACTOR_NAME: u32 = 0x004e_9a10;
pub const ACTOR_PLACE: u32 = 0x006f_8a70;
pub const LOG_CALL: u32 = 0x0061_95d0;
/// The query temp construction and the log format (named seams).
pub const QUERY_CTOR: u32 = 0xFFFF_0101;
pub const LOG_FORMAT: u32 = 0xFFFF_0102;

/// 0x0072b0b0 - serialise a record: write its word at +0x00 as an
/// int (0x006e17e0 with 0); write the byte at +0x04 (1 byte), the
/// word at +0x08 (4), the three words at +0x0c (12) - all through
/// 0x006e1830 with flag 0; serialise the sub-object at +0x18
/// (0x007b7650 with the stream); write the bytes at +0x1e, +0x1c,
/// +0x1d (1 each, in that order), the word at +0x20 (4), and the
/// byte at +0x1f (1).
pub fn und_72b0b0(seam: Seam, record: &Obj, stream: &mut Obj, subs: &mut [Obj], stream_id: i64) {
    let f00 = record.word(0x00) as i64;
    seam_call(seam, STREAM_WRITE_INT, stream, &[f00, 0]);
    for (off, size) in [(0x04i64, 1i64), (0x08, 4), (0x0c, 12)] {
        let v = if size == 1 { record.byte(off as usize) as i64 } else { record.word(off as usize) as i64 };
        seam_call(seam, STREAM_WRITE, stream, &[v, size, 0]);
    }
    let sub = record.word(0x18) as i64;
    if sub != 0 {
        seam_call(seam, SUB_SERIALISE, &mut subs[(sub - 1) as usize], &[stream_id]);
    }
    for off in [0x1eusize, 0x1c, 0x1d] {
        let v = record.byte(off) as i64;
        seam_call(seam, STREAM_WRITE, stream, &[v, 1, 0]);
    }
    let f20 = record.word(0x20) as i64;
    seam_call(seam, STREAM_WRITE, stream, &[f20, 4, 0]);
    let f1f = record.byte(0x1f) as i64;
    seam_call(seam, STREAM_WRITE, stream, &[f1f, 1, 0]);
}

/// 0x0072b160 - load a record: read the form id (0x006e06d0 into
/// the record's word at +0x24); read a signed byte into the type
/// word at +0x00; read 4 bytes into +0x08; read the point (12
/// bytes) into +0x04; load the sub-object at +0x10 (0x007b76a0);
/// read the bytes at +0x1e, +0x1c, +0x1d (1 each) and the word at
/// +0x20 (4); when the stream version (named seam) is at least 8,
/// read the byte at +0x1f. (The word at +0x08 aliases the point's
/// second float in this layout, as in the canon field naming.)
pub fn und_72b160(seam: Seam, record: &mut Obj, stream: &mut Obj, subs: &mut [Obj], stream_id: i64) {
    seam_call(seam, STREAM_READ_PTR, stream, &[]);
    let id = stream.word(0x00);
    record.set_word(0x24, id);
    seam_call(seam, STREAM_READ, stream, &[1]);
    let ty = stream.byte(0x00) as i8 as i64;
    record.set_word(0x00, ty as u32);
    seam_call(seam, STREAM_READ, stream, &[4]);
    let v = stream.word(0x00);
    record.set_word(0x08, v);
    seam_call(seam, STREAM_READ, stream, &[12]);
    for i in 0..3 {
        let w = stream.word(4 * i);
        record.set_word(0x04 + 4 * i, w);
    }
    let sub = record.word(0x10) as i64;
    if sub != 0 {
        seam_call(seam, SUB_LOAD, &mut subs[(sub - 1) as usize], &[stream_id]);
    }
    for off in [0x1eusize, 0x1c, 0x1d] {
        seam_call(seam, STREAM_READ, stream, &[1]);
        let b = stream.byte(0x00);
        record.set_byte(off, b);
    }
    seam_call(seam, STREAM_READ, stream, &[4]);
    let v = stream.word(0x00);
    record.set_word(0x20, v);
    if seam_call(seam, STREAM_VERSION, stream, &[]) >= 8 {
        seam_call(seam, STREAM_READ, stream, &[1]);
        let b = stream.byte(0x00);
        record.set_byte(0x1f, b);
    }
}

/// 0x0078bf40 - whether an actor is in the list: a null actor or
/// the player premise returns true at once. Acquire the lock
/// (0x00409a80 with 0; the lock block holds its owner word at
/// +0x00 and depth word at +0x04); clamp the limit to the count
/// word (modelled at list +0x00 in this draft, standing for the
/// count after the actor array); scan the first limit premise
/// actor ids for the actor; release the lock (depth decremented;
/// on zero the owner is exchanged to zero, named seam). Returns
/// whether it was found.
pub fn und_78bf40(seam: Seam, lock: &mut Obj, count: i64, actors: &[i64], actor_id: i64, limit: i64, player_id: i64) -> bool {
    if actor_id == 0 || actor_id == player_id {
        return true;
    }
    seam_call(seam, LOCK_ACQUIRE, lock, &[0]);
    let n = if limit >= count { count } else { limit };
    let mut found = false;
    for i in 0..n {
        if actors[i as usize] == actor_id {
            found = true;
            break;
        }
    }
    let depth = lock.word(0x04) as i64 - 1;
    lock.set_word(0x04, depth as u32);
    if depth == 0 {
        let prev = lock.word(0x00) as i64;
        seam_call(seam, LOCK_EXCHANGE, lock, &[0, prev]);
        lock.set_word(0x00, 0);
    }
    found
}

/// 0x0072f170 - place an actor from its source: without a cell
/// (actor word at +0x38), return false. The source comes from the
/// owner's table entry at byte offset 0x278; without one, return
/// false. When the source kind word (+0x18) is not 1, call the
/// owner's entry at byte offset 0x284 with (actor, -1). Get the
/// position (0x005a53d0 into the scratch vector). The cell is the
/// actor's, or - when null - the world's lookup (0x0043eda0 with
/// (x, y, the actor id (0x004e8880), 0)). Build the query:
/// construct the temp (named seam, from position and cell) and
/// assign it into the query's location (0x005fc480); the query
/// min word (modelled at +0xb0) takes the premise float; the
/// count is the source count (0x005a5690 with the actor); the
/// query max (at +0xb4) is the count as float; run the query
/// (0x005f6700 with the position). When the actor's table entry
/// at byte offset 0x214 is non-zero, call the owner's entry at
/// byte offset 0x2a8 with the actor. Re-read the actor's cell and
/// place it (0x006f8a70 with (position, cell, actor id, the
/// premise float, 0)). When the current actor (0x006193c0) is
/// this actor, format and emit the log line (named seam, then
/// 0x006195d0) with the actor's name (0x004e9a10) and the position
/// x/y. Always returns false.
#[allow(clippy::too_many_arguments)]
pub fn und_72f170(
    seam: Seam,
    owner: &mut Obj,
    scratch: &mut Obj,
    query: &mut Obj,
    actor: &mut Obj,
    sources: &mut [Obj],
    world: &mut Obj,
    actor_id: i64,
    floats: [f32; 2],
) -> bool {
    if actor.word(0x38) == 0 {
        return false;
    }
    let source_id = vdispatch(seam, owner, 0x278, &[]);
    if source_id == 0 {
        return false;
    }
    let source = &mut sources[(source_id - 1) as usize];
    if source.word(0x18) != 1 {
        vdispatch(seam, owner, 0x284, &[actor_id, -1]);
    }
    seam_call(seam, SOURCE_POS, source, &[actor_id]);
    let pos = [scratch.f32_at(0x00), scratch.f32_at(0x04), scratch.f32_at(0x08)];
    let mut cell = actor.word(0x38) as i64;
    if cell == 0 {
        let aid = seam_call(seam, ACTOR_ID, actor, &[]);
        cell = seam_call(
            seam,
            WORLD_CELL,
            world,
            &[pos[0].to_bits() as i64, pos[1].to_bits() as i64, aid, 0],
        );
    }
    seam_call(seam, QUERY_CTOR, query, &[pos[0].to_bits() as i64, pos[1].to_bits() as i64, pos[2].to_bits() as i64, cell]);
    seam_call(seam, QUERY_ASSIGN, query, &[0x10]);
    query.set_word(0xb0, floats[0].to_bits());
    let count = seam_call(seam, SOURCE_COUNT, source, &[actor_id]);
    query.set_word(0xb4, (count as f32).to_bits());
    seam_call(seam, QUERY_RUN, query, &[pos[0].to_bits() as i64]);
    if vdispatch(seam, actor, 0x214, &[]) != 0 {
        vdispatch(seam, owner, 0x2a8, &[actor_id]);
    }
    cell = actor.word(0x38) as i64;
    let aid = seam_call(seam, ACTOR_ID, actor, &[]);
    seam_call(
        seam,
        ACTOR_PLACE,
        actor,
        &[pos[0].to_bits() as i64, cell, aid, floats[1].to_bits() as i64, 0],
    );
    if seam_call(seam, ACTOR_CURRENT, owner, &[]) == actor_id {
        let name = seam_call(seam, ACTOR_NAME, actor, &[]);
        let text = seam_call(
            seam,
            LOG_FORMAT,
            owner,
            &[name, pos[0].to_bits() as i64, pos[1].to_bits() as i64],
        );
        seam_call(seam, LOG_CALL, owner, &[text]);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contains() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut lock = Obj::new(None);
        lock.set_word(0x04, 1);
        assert!(und_78bf40(&mut seam, &mut lock, 2, &[5, 6], 6, 2, 99));
        assert_eq!(lock.word(0x04), 0);
    }
}
