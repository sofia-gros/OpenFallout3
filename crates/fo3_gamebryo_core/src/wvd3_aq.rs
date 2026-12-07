// WV-D3 bundle A continued: four routines (0x0078d9c0,
// 0x0078c710, 0x0078d8c0, 0x0078d110).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

/// Stream write for the five-list serialise and the item call.
pub const STREAM_WRITE: u32 = 0x006d_b460;
pub const ITEM_SERIALISE: u32 = 0x007e_a020;
/// Actor update calls.
pub const PROC_CALL: u32 = 0x0074_5f90;
pub const ACTOR_SET_A: u32 = 0x007c_7600;
pub const ACTOR_SET_B: u32 = 0x007b_bb00;
/// Entry factory for the two-phase load.
pub const ENTRY_FACTORY: u32 = 0x00c0_050a;

/// 0x0078d9c0 - serialise the owner's five lists: write the
/// premise global word (0x006db460 with (value, 4)); for each of
/// the five lists in order: write a zero count (2 bytes), walk the
/// list (item id at +0x00, next index+1 at +0x04; the walk
/// continues while the node has a next or an item) calling each
/// item's serialise (0x007ea020) and counting it, then write the
/// final count back over the saved position (modelled as a second
/// 2-byte write of the count).
pub fn und_78d9c0(seam: Seam, stream: &mut Obj, lists: &[Obj], nodes: &[Obj], items: &mut [Obj], global_value: i64) {
    seam_call(seam, STREAM_WRITE, stream, &[global_value, 4]);
    for l in 0..5usize {
        seam_call(seam, STREAM_WRITE, stream, &[0, 2]);
        let mut count = 0i64;
        let mut idx = lists[l].word(0x00) as i64;
        while idx != 0 {
            let node = &nodes[(idx - 1) as usize];
            let item_id = node.word(0x00) as i64;
            let next = node.word(0x04) as i64;
            if next == 0 && item_id == 0 {
                break;
            }
            if item_id != 0 {
                seam_call(seam, ITEM_SERIALISE, &mut items[(item_id - 1) as usize], &[]);
                count += 1;
            }
            idx = next;
        }
        seam_call(seam, STREAM_WRITE, stream, &[count, 2]);
    }
}

/// 0x0078c710 - update a range of actors: for i from the premise
/// start[list] to end[list]: the actor is the premise array's id;
/// actors whose word at +0x08 has bit 21 are skipped. When the
/// actor's test (table entry at byte offset 0x100) passes: when
/// the list is non-zero, recompute time as (the premise tick word
/// as float) / 1000.0 minus the actor's proc float (proc at actor
/// +0x60, its float at +0x20); call the actor's table entry at
/// byte offset 0x348 with (time, arg); when the list is zero, run
/// the proc call (0x00745f90 with the actor). Else when the test
/// at byte offset 0x224 passes, set A (0x007c7600 with 0.0); else
/// when the test at byte offset 0x220 passes, set B (0x007bbb00
/// with 0.0). (For a null actor the canon's else-if chain
/// dereferences the null pointer - undefined behaviour in the
/// original, out of scope; the draft skips null actors.)
#[allow(clippy::too_many_arguments)]
pub fn und_78c710(
    seam: Seam,
    host: &mut Obj,
    actors: &mut [Obj],
    procs: &mut [Obj],
    array: &[i64],
    starts: &[i64],
    ends: &[i64],
    time: f32,
    arg: i64,
    list: i64,
    tick: i64,
) {
    let mut i = starts[list as usize];
    while i < ends[list as usize] {
        let actor_id = array[i as usize];
        i += 1;
        if actor_id == 0 {
            continue;
        }
        let actor = &mut actors[(actor_id - 1) as usize];
        if (actor.word(0x08) >> 21) & 1 != 0 {
            continue;
        }
        if vdispatch(seam, actor, 0x100, &[]) != 0 {
            let mut t = time;
            if list != 0 {
                let proc_id = actor.word(0x60) as i64;
                let base = procs[(proc_id - 1) as usize].f32_at(0x20);
                t = (tick as f32) / 1000.0 - base;
            }
            vdispatch(seam, actor, 0x348, &[t.to_bits() as i64, arg]);
            if list == 0 {
                let proc_id = actor.word(0x60) as i64;
                seam_call(seam, PROC_CALL, &mut procs[(proc_id - 1) as usize], &[actor_id]);
            }
        } else if vdispatch(seam, actor, 0x224, &[]) != 0 {
            seam_call(seam, ACTOR_SET_A, actor, &[0]);
        } else if vdispatch(seam, actor, 0x220, &[]) != 0 {
            seam_call(seam, ACTOR_SET_B, actor, &[0]);
        }
        let _ = host;
    }
}

/// 0x0078d8c0 - two-phase entry load: while i < count (premise
/// members): take items[i]; build the entry (0x00c0050a with (id,
/// 0, and the two premise table ids A)); when that fails, build
/// with table ids B; when an entry results, call its own factory
/// method (modelled as the same seam on the entry with (1));
/// advance i. Then while j < end: build each entry with table
/// ids B only, call it the same way when present, and advance j.
/// The members i/count/j/end and the items array are premises.
#[allow(clippy::too_many_arguments)]
pub fn und_78d8c0(
    seam: Seam,
    this: &mut Obj,
    entries: &mut [Obj],
    items: &[i64],
    tables_a: [i64; 2],
    tables_b: [i64; 2],
) {
    let mut i = this.word(0x00) as i64;
    let count = this.word(0x04) as i64;
    while i < count {
        let item_id = items[i as usize];
        let mut entry = seam_call(seam, ENTRY_FACTORY, this, &[item_id, 0, tables_a[0], tables_a[1], 0]);
        if entry == 0 {
            entry = seam_call(seam, ENTRY_FACTORY, this, &[item_id, 0, tables_b[0], tables_b[1], 0]);
        }
        if entry != 0 {
            seam_call(seam, ENTRY_FACTORY, &mut entries[(entry - 1) as usize], &[1]);
        }
        i += 1;
    }
    this.set_word(0x00, i as u32);
    let mut j = this.word(0x08) as i64;
    let end = this.word(0x0c) as i64;
    while j < end {
        let item_id = items[j as usize];
        let entry = seam_call(seam, ENTRY_FACTORY, this, &[item_id, 0, tables_b[0], tables_b[1], 0]);
        if entry != 0 {
            seam_call(seam, ENTRY_FACTORY, &mut entries[(entry - 1) as usize], &[1]);
        }
        j += 1;
    }
    this.set_word(0x08, j as u32);
}

/// 0x0078d110 - find a record by key in one of six lists (which at
/// most 5, else zero): walk the list (record id at +0x00, next
/// index+1 at +0x04) while nodes and records exist and no result
/// yet; a record whose key word (at +0x28) equals the key is the
/// result. Returns the record id or zero.
pub fn und_78d110(lists: &[Obj], nodes: &[Obj], records: &[Obj], which: i64, key: i64) -> i64 {
    if which > 5 {
        return 0;
    }
    let mut idx = lists[which as usize].word(0x00) as i64;
    let mut result = 0i64;
    while idx != 0 && result == 0 {
        let node = &nodes[(idx - 1) as usize];
        let record_id = node.word(0x00) as i64;
        if record_id == 0 {
            break;
        }
        idx = node.word(0x04) as i64;
        if records[(record_id - 1) as usize].word(0x28) as i64 == key {
            result = record_id;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_key() {
        let mut lists = vec![Obj::new(None)];
        lists[0].set_word(0x00, 1);
        let mut nodes = vec![Obj::new(None)];
        nodes[0].set_word(0x00, 1);
        let mut records = vec![Obj::new(None)];
        records[0].set_word(0x28, 7);
        assert_eq!(und_78d110(&lists, &nodes, &records, 0, 7), 1);
        assert_eq!(und_78d110(&lists, &nodes, &records, 6, 7), 0);
    }
}
