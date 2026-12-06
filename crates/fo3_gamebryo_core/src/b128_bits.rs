// Bit-mask neighbour rows and the key->flags map rows. The ring size and
// neighbour count are unidentified globals, passed in as seam values;
// the wrap calculation itself is a seam function.

use std::collections::HashMap;

// Row 007b89d0: flags |= 1 << index; for i in 1..=count { flags |= 1 << wrap(index,-i); flags |= 1 << wrap(index,+i) } return flags
pub fn mask_with_neighbors(
    mut flags: i32,
    index: i8,
    neighbour_count: i32,
    wrap: impl Fn(i8, i32) -> i8,
) -> i32 {
    flags |= 1 << index;
    let mut i = 1;
    while i <= neighbour_count {
        let r2 = wrap(index, -i);
        flags |= 1 << r2;
        let r1 = wrap(index, i);
        flags |= 1 << r1;
        i += 1;
    }
    flags
}

// Row 007b8880: if (mask & (1 << bit)) return 1; for i in 1..=count
// { if (mask & (1 << wrap(bit,-i))) return 1; if (mask & (1 << wrap(bit,+i))) return 1 } return 0
pub fn mask_blocked(
    mask: u32,
    bit: i8,
    neighbour_count: i32,
    wrap: impl Fn(i8, i32) -> i8,
) -> i8 {
    if mask & (1u32 << bit) != 0 {
        return 1;
    }
    let mut i = 1;
    while i <= neighbour_count {
        let r0 = wrap(bit, -i);
        if mask & (1u32 << r0) != 0 {
            return 1;
        }
        let r1 = wrap(bit, i);
        if mask & (1u32 << r1) != 0 {
            return 1;
        }
        i += 1;
    }
    0
}

// Row 007b8900: half = ring / 2; for i in 0..half { a = wrap_index(dir + i);
// if (!blocked(a)) return a; b = wrap_index(dir - i); if (!blocked(b)) return b } return -1
// (blocked is the mask_blocked row above applied by the caller seam)
pub fn first_free_direction(dir: i8, ring: i32, blocked: impl Fn(i8) -> bool) -> i8 {
    let half = ring / 2;
    let mut i = 0;
    while i < half {
        let mut a = dir + i as i8;
        if a < 0 {
            a += ring as i8;
        }
        if a >= ring as i8 {
            a -= ring as i8;
        }
        if !blocked(a) {
            return a;
        }
        let mut b = dir - i as i8;
        if b < 0 {
            b += ring as i8;
        }
        if b >= ring as i8 {
            b -= ring as i8;
        }
        if !blocked(b) {
            return b;
        }
        i += 1;
    }
    -1
}

#[derive(Default)]
pub struct FlagMap {
    entries: HashMap<i32, u64>,
}

impl FlagMap {
    pub fn get(&self, key: i32) -> Option<u64> {
        self.entries.get(&key).copied()
    }
    fn store(&mut self, key: i32, flags: u64) {
        self.entries.insert(key, flags);
    }
}

// Row 007a7680: flags = 0; if (!map.get(key, &flags)) flags = 0;
// mask = 1 << *bit; if (!(flags & mask)) { flags |= mask; map.set(key, flags) }
pub fn set_flag(map: &mut FlagMap, key: i32, bit: i32) {
    let mut flags: u64 = 0;
    if let Some(found) = map.get(key) {
        flags = found;
    } else {
        flags = 0;
    }
    let mask: u64 = 1 << bit;
    if flags & mask == 0 {
        flags |= mask;
        map.store(key, flags);
    }
}

// Row 007a76f0: flags = 0; if (map.get(key, &flags)) { mask = 1 << *bit;
// if (flags & mask) { flags &= ~mask; map.set(key, flags) } }
pub fn clear_flag(map: &mut FlagMap, key: i32, bit: i32) {
    let mut flags: u64 = 0;
    if let Some(found) = map.get(key) {
        flags = found;
        let mask: u64 = 1 << bit;
        if flags & mask != 0 {
            flags &= !mask;
            map.store(key, flags);
        }
    }
}

// Row 007a8360: Value v; if (!map.get(key, &v)) map.set(key, 0)
pub fn ensure_zero_entry(map: &mut FlagMap, key: i32) {
    let mut value: u64 = 0;
    match map.get(key) {
        Some(found) => value = found,
        None => map.store(key, value),
    }
    let _ = value;
}
