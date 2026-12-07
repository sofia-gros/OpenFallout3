// WV-D3 bundle A continued: a three-check predicate (0x006ce520),
// hash-map insert-or-update (0x006ce780), hash-map lookup
// (0x006ce810), and an event forward (0x006cee60).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam, SEAM_CONSTRUCT};

pub const HEAP_ALLOC: u32 = 0x0086_b930;
/// Key-pair equality and entry initialisation (named seams, no
/// canon address in the body).
pub const KEY_EQUAL: u32 = 0xFFFF_00d1;
pub const ENTRY_INIT: u32 = 0xFFFF_00d2;
/// Map insert used by the event handler.
pub const MAP_INSERT_EVENT: u32 = 0x0088_0f70;

/// 0x006ce520 - when the premise flag byte's bit 0 is set, return
/// false. Otherwise call the three boolean virtuals at byte offsets
/// 0xf0, 0x224 and 0x324 in order: a false from the first or second
/// returns true at once; a false from the third returns false; all
/// true returns true.
pub fn und_6ce520(seam: Seam, obj: &mut Obj, flag: i64) -> bool {
    if flag & 1 != 0 {
        return false;
    }
    if vdispatch(seam, obj, 0xf0, &[]) == 0 {
        return true;
    }
    if vdispatch(seam, obj, 0x224, &[]) == 0 {
        return true;
    }
    if vdispatch(seam, obj, 0x324, &[]) == 0 {
        return false;
    }
    true
}

/// 0x006ce780 - insert or update in one hash bucket: walk the
/// bucket chain (entry ids at the map's word +0x00 for the premise
/// bucket; entries hold next at +0x00, key words at +0x08/+0x0c and
/// value at +0x10), incrementing the map's scan counter at +0x08 per
/// entry visited; when the key pair compares equal (named seam), set
/// the entry value and return. Otherwise allocate and construct a
/// new entry, initialise it with the key pair and value (named
/// seam), prepend it to the bucket and increment the count at
/// +0x04. `pool` supplies fresh entry blocks in order.
pub fn und_6ce780(
    seam: Seam,
    map: &mut Obj,
    entries: &mut [Obj],
    pool: &mut [Obj],
    key: [i64; 2],
    value: i64,
) {
    let mut idx = map.word(0x00) as i64;
    while idx != 0 {
        let n = map.word(0x08);
        map.set_word(0x08, n + 1);
        let entry = &entries[(idx - 1) as usize];
        let ek = [entry.word(0x08) as i64, entry.word(0x0c) as i64];
        if seam_call(seam, KEY_EQUAL, &mut entries[(idx - 1) as usize], &[key[0], key[1], ek[0], ek[1]]) != 0 {
            entries[(idx - 1) as usize].set_word(0x10, value as u32);
            return;
        }
        idx = entries[(idx - 1) as usize].word(0x00) as i64;
    }
    let fresh = pool.iter().position(|e| e.word(0x00) == 0 && e.word(0x10) == 0).map(|p| p + 1).unwrap_or(0);
    let _ = seam_call(seam, HEAP_ALLOC, map, &[0x14]);
    let entry = &mut pool[(fresh - 1) as usize];
    seam_call(seam, SEAM_CONSTRUCT, entry, &[]);
    seam_call(seam, ENTRY_INIT, entry, &[key[0], key[1], value]);
    entry.set_word(0x08, key[0] as u32);
    entry.set_word(0x0c, key[1] as u32);
    entry.set_word(0x10, value as u32);
    entry.set_word(0x00, map.word(0x00));
    map.set_word(0x00, fresh as u32);
    let c = map.word(0x04);
    map.set_word(0x04, c + 1);
}

/// 0x006ce810 - look a 64-bit key up in one hash bucket chain
/// (items hold next at +0x00, key words at +0x04/+0x08, value at
/// +0x0c): on the first item whose key words equal the given pair,
/// return (true, its value); otherwise (false, 0).
pub fn und_6ce810(items: &[Obj], head: i64, key: [i64; 2]) -> (bool, i64) {
    let mut idx = head;
    while idx != 0 {
        let item = &items[(idx - 1) as usize];
        if item.word(0x04) as i64 == key[0] && item.word(0x08) as i64 == key[1] {
            return (true, item.word(0x0c) as i64);
        }
        idx = item.word(0x00) as i64;
    }
    (false, 0)
}

/// 0x006cee60 - when the event's actor value object (embedded at
/// actor +0x100) returns a float above zero from its virtual at
/// byte offset 0x0c called with 0x10, insert the event into the
/// handler's map (0x00880f70) under the event's word at +0x0c.
/// The actor id is the event's word at +0x1c.
pub fn und_6cee60(seam: Seam, handler: &mut Obj, event: &Obj, actors: &mut [Obj]) {
    let actor_id = event.word(0x1c) as i64;
    if actor_id == 0 {
        return;
    }
    let actor = &mut actors[(actor_id - 1) as usize];
    let v = vdispatch(seam, actor, 0x0c, &[0x10]);
    if f32::from_bits(v as u32) > 0.0 {
        let key = event.word(0x0c) as i64;
        seam_call(seam, MAP_INSERT_EVENT, handler, &[key, actor_id]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pred() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 1 };
        let mut obj = Obj::new(None);
        assert!(und_6ce520(&mut seam, &mut obj, 0));
        assert!(!und_6ce520(&mut seam, &mut obj, 1));
    }

    #[test]
    fn lookup() {
        let mut items = vec![Obj::new(None)];
        items[0].set_word(0x04, 5);
        items[0].set_word(0x08, 6);
        items[0].set_word(0x0c, 42);
        assert_eq!(und_6ce810(&items, 1, [5, 6]), (true, 42));
        assert_eq!(und_6ce810(&items, 1, [5, 7]), (false, 0));
    }
}
