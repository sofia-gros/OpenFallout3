//! Sixth batch: geometry signs, guarded globals, filter update,
//! settings strings, balance check, and range parsing.

// 00c4dcf0: point side: the cross term decides — negative is 1,
// positive is -1, zero is 0.
pub fn get_point_side(x1: f32, y1: f32, x2: f32, y2: f32, x3: f32, y3: f32) -> i32 {
    let r = (x1 - x2) * (y3 - y1) - (y1 - y2) * (x3 - x1);
    if r < 0.0 {
        1
    } else if r > 0.0 {
        -1
    } else {
        0
    }
}

// 00c4ed70: guard claim: an already-set global returns false;
// otherwise it sets and the member slot runs with 2.
pub fn claim_global_guard(global_flag: &mut u8, notify: &mut dyn FnMut(i32)) -> bool {
    if *global_flag != 0 {
        return false;
    }
    *global_flag = 1;
    notify(2);
    true
}

// 00c47980: init from argument: with an argument, the frustum
// seam runs on its two sub-areas and the vector at 0x8c copies;
// the five scalar fields zero in order either way.
pub struct FrustumInit {
    pub at_24: i32,
    pub at_28: i32,
    pub at_00: i32,
    pub at_2c: i32,
    pub at_a0: i32,
    pub at_94: [f32; 3],
}

pub fn init_from_arg(
    state: &mut FrustumInit,
    arg: Option<(usize, usize, [f32; 3])>,
    set_from_frustum: &mut dyn FnMut(usize, usize),
) {
    if let Some((area_dc, area_68, vec)) = arg {
        set_from_frustum(area_dc, area_68);
        state.at_94 = vec;
    }
    state.at_24 = 0;
    state.at_28 = 0;
    state.at_00 = 0;
    state.at_2c = 0;
    state.at_a0 = 0;
}

// 00c5fe30: create morph data: create, copy into it with the
// argument, return it.
pub fn create_morph_data(
    arg: i32,
    create: &mut dyn FnMut() -> usize,
    copy: &mut dyn FnMut(usize, i32),
) -> usize {
    let object = create();
    copy(object, arg);
    object
}

// 00c4a4e0: filtered buffer update: with a buffer, a matching
// filter value resizes it in place; a different one allocates the
// replacement, converts the old contents, frees the old, and
// installs the new. Without a buffer, allocate and record the
// filter value (the argument a, as written).
pub struct FilterBuffer {
    pub buffer: Option<usize>,
    pub filter: u32,
}

pub fn update_filtered_buffer(
    state: &mut FilterBuffer,
    a: u32,
    b: u32,
    resize: &mut dyn FnMut(usize, u32) -> usize,
    alloc: &mut dyn FnMut(u32) -> usize,
    convert: &mut dyn FnMut(usize, usize, u32),
    free: &mut dyn FnMut(usize),
) {
    match state.buffer {
        Some(buffer) => {
            if b == state.filter {
                state.buffer = Some(resize(buffer, a));
            } else {
                let new_buffer = alloc(a);
                convert(new_buffer, buffer, b);
                free(buffer);
                state.buffer = Some(new_buffer);
            }
        }
        None => {
            state.buffer = Some(alloc(a));
            state.filter = a;
        }
    }
}

// 00c4b500: recursive flag marking: bits 2 and 4 set, bit 0x10
// clears; then the node's mapped node is fetched and each of its
// children is processed recursively.
pub struct FlagTree {
    pub flags: Vec<u32>,
    pub children: Vec<Vec<usize>>,
    pub mapped: Vec<Option<usize>>,
}

pub fn mark_flags_recursive(tree: &mut FlagTree, node: usize) {
    tree.flags[node] |= 2;
    tree.flags[node] |= 4;
    tree.flags[node] &= !0x10;
    if let Some(g) = tree.mapped[node] {
        let children = tree.children[g].clone();
        for child in children {
            mark_flags_recursive(tree, child);
        }
    }
}

// 00c43d00: INI settings strings: intern the section name and add
// it; collect the count; intern the total message and add it;
// return the count.
pub fn add_ini_settings_strings(
    arr: usize,
    intern: &mut dyn FnMut(&str) -> u32,
    add: &mut dyn FnMut(usize, u32),
    collect: &mut dyn FnMut(usize) -> u32,
    intern_total: &mut dyn FnMut(&str, u32) -> u32,
) -> u32 {
    let key = intern("INISettings");
    add(arr, key);
    let count = collect(arr);
    let msg = intern_total("Total INISettings", count);
    add(arr, msg);
    count
}

// 00c4b470: hierarchical lookup: missing owner or value returns
// 0; the found node's slot-35 result wins when non-zero; the
// fallback slot-39 runs only when requested.
pub fn hierarchical_lookup(
    owner: Option<usize>,
    has_value: bool,
    global_token: usize,
    find: &mut dyn FnMut(usize, usize) -> Option<usize>,
    field_78: &mut dyn FnMut(usize) -> usize,
    slot35: &mut dyn FnMut(usize) -> i32,
    slot39: &mut dyn FnMut(usize) -> i32,
    fallback: u8,
) -> i32 {
    let owner = match owner {
        Some(o) if has_value => o,
        _ => return 0,
    };
    if let Some(node) = find(owner, global_token) {
        let obj = field_78(node);
        let r = slot35(obj);
        if r != 0 {
            return r;
        }
    }
    if fallback != 0 {
        return slot39(owner);
    }
    0
}

// 00c55cd0: debug box: the bounds are the centre lowered and
// raised by the size on y; the draw seam receives the size four
// times and the colour twice.
pub fn draw_debug_box(
    center: [f32; 3],
    size: f32,
    color: u32,
    draw: &mut dyn FnMut([f32; 3], [f32; 3], f32, f32, f32, f32, u32, u32),
) {
    let mut min = center;
    min[1] -= size;
    let mut max = center;
    max[1] += size;
    draw(min, max, size, size, size, size, color, color);
}

// 00c5f080: save link array: base save; the count writes as a
// uint; each item's link id saves in order.
pub fn save_link_array(
    stream: usize,
    items: &[usize],
    base_save: &mut dyn FnMut(usize),
    save_uint: &mut dyn FnMut(usize, u32),
    save_link: &mut dyn FnMut(usize, usize),
) {
    base_save(stream);
    save_uint(stream, items.len() as u32);
    for &item in items {
        save_link(stream, item);
    }
}

// 00c4cdc0: conditional reverse: when the measure reaches the
// threshold, the child reverses; the tail seam always runs.
pub fn conditional_reverse(
    threshold: f64,
    measure: &mut dyn FnMut() -> f64,
    reverse: &mut dyn FnMut(),
    tail: &mut dyn FnMut(),
) {
    if measure() >= threshold {
        reverse();
    }
    tail();
}

// 00c4a5a0: capacity initialisation: pointers and counts zero;
// the capacity is at least b; storage allocates when positive;
// the count takes b when positive (the placement loop over the
// storage has no observable effect).
pub struct CapacityState {
    pub storage: Option<usize>,
    pub count: u32,
    pub capacity: u32,
}

pub fn init_capacity(
    state: &mut CapacityState,
    mut capacity: u32,
    b: u32,
    alloc: &mut dyn FnMut(u32) -> usize,
) {
    state.storage = None;
    state.count = 0;
    state.capacity = 0;
    if b > capacity {
        capacity = b;
    }
    if capacity > 0 {
        state.storage = Some(alloc(capacity));
        state.capacity = capacity;
    }
    if b > 0 {
        state.count = b;
    }
}

// line506: structured copy: scalar and block fields copy in
// order; the first array resizes and copies per-field (a, b, c);
// the second resizes and copies whole records.
#[derive(Clone)]
pub struct CopyRecord {
    pub a: i32,
    pub b: i32,
    pub c: i32,
}

pub struct CopySource {
    pub at_28: i32,
    pub at_24: i32,
    pub at_2c: i32,
    pub vec_94: [f32; 3],
    pub rec_30: [i32; 4],
    pub byte_00: u8,
    pub arr14: Vec<CopyRecord>,
    pub arr04: Vec<[i32; 16]>,
}

pub struct CopyDest {
    pub at_28: i32,
    pub at_24: i32,
    pub at_2c: i32,
    pub vec_94: [f32; 3],
    pub rec_30: [i32; 4],
    pub byte_00: u8,
    pub arr14: Vec<CopyRecord>,
    pub arr04: Vec<[i32; 16]>,
}

pub fn copy_to(src: &CopySource, dst: &mut CopyDest) {
    dst.at_28 = src.at_28;
    dst.at_24 = src.at_24;
    dst.at_2c = src.at_2c;
    dst.vec_94 = src.vec_94;
    dst.rec_30 = src.rec_30;
    dst.byte_00 = src.byte_00;
    dst.arr14 = vec![
        CopyRecord { a: 0, b: 0, c: 0 };
        src.arr14.len()
    ];
    for i in 0..src.arr14.len() {
        dst.arr14[i].a = src.arr14[i].a;
        dst.arr14[i].b = src.arr14[i].b;
        dst.arr14[i].c = src.arr14[i].c;
    }
    dst.arr04 = vec![[0; 16]; src.arr04.len()];
    for j in 0..src.arr04.len() {
        dst.arr04[j] = src.arr04[j];
    }
}

// 00c49f10: balance validation: types 4/5 increment, 6
// decrements, 7/8 skip the next entry; a negative balance breaks,
// and a non-zero final balance breaks.
pub fn validate_balance(types: &[i32], debug_break: &mut dyn FnMut()) {
    let mut balance = 0i32;
    let mut index = 0usize;
    while index < types.len() {
        let t = types[index];
        if t == 4 || t == 5 {
            balance += 1;
        } else if t == 6 {
            balance -= 1;
        } else if t == 7 || t == 8 {
            index += 1;
        }
        if balance < 0 {
            debug_break();
        }
        index += 1;
    }
    if balance != 0 {
        debug_break();
    }
}

// 00c45670: numeric range parse: the trailing run of digits and
// dashes is isolated; a dash splits min/max (either side may be
// empty: min defaults 0, max 0xff); without a dash both take the
// single value; the results clamp into (min, max) byte order.
pub fn parse_numeric_range(name: &str, min_out: &mut u8, max_out: &mut u8, parse_int: &mut dyn FnMut(&str) -> i32) {
    let bytes = name.as_bytes();
    let len = bytes.len();
    let mut i = 1usize;
    while i <= len {
        let c = bytes[len - i];
        if c.is_ascii_digit() || c == b'-' {
            i += 1;
        } else {
            break;
        }
    }
    let suffix = &name[len + 1 - i..];
    let mut min_val = 0i32;
    let mut max_val = 0xffi32;
    if let Some(dash) = suffix.find('-') {
        if dash != 0 {
            min_val = parse_int(&suffix[..dash]);
        }
        let rest = &suffix[dash + 1..];
        if !rest.is_empty() {
            max_val = parse_int(rest);
        }
    } else if !suffix.is_empty() {
        min_val = parse_int(suffix);
        max_val = min_val;
    }
    *min_out = (if min_val < max_val { min_val } else { max_val }) as u8;
    *max_out = (if min_val > max_val { min_val } else { max_val }) as u8;
}

// 00c452f0: serialise three bytes in order ae, af, ad after the
// base stream seam.
pub fn serialise_three_bytes(
    stream: usize,
    byte_ae: u8,
    byte_af: u8,
    byte_ad: u8,
    base: &mut dyn FnMut(usize),
    write_byte: &mut dyn FnMut(usize, u8),
) {
    base(stream);
    write_byte(stream, byte_ae);
    write_byte(stream, byte_af);
    write_byte(stream, byte_ad);
}

// 00c550f0: W5 settings strings: base seam; intern the global
// string and add; each sub-collector's result adds in order.
pub fn add_w5_strings(
    arr: usize,
    global_str: usize,
    token_a: usize,
    token_b: usize,
    base: &mut dyn FnMut(usize),
    intern: &mut dyn FnMut(usize) -> u32,
    add: &mut dyn FnMut(usize, u32),
    sub_collect: &mut dyn FnMut(usize) -> u32,
) {
    base(arr);
    let p = intern(global_str);
    add(arr, p);
    let r1 = sub_collect(token_a);
    add(arr, r1);
    let r2 = sub_collect(token_b);
    add(arr, r2);
}

// 00c4a6e0: process plane entries: a zero mask returns true. Each
// set bit classifies its entry: code 2 stops (return false), code
// 1 clears the bit. All six done returns true.
pub fn process_entries(mask: &mut u32, classify: &mut dyn FnMut(i32) -> i32) -> bool {
    if *mask == 0 {
        return true;
    }
    let mut i = 0;
    while i < 6 {
        if (*mask & (1u32 << i)) != 0 {
            let code = classify(i);
            if code == 2 {
                break;
            }
            if code == 1 {
                *mask &= !(1u32 << i);
            }
        }
        i += 1;
    }
    if i == 6 {
        return true;
    }
    false
}

// line511: update records: growth of the items array when count+2
// reaches capacity (grow by 10) and of the records array when
// index+1 reaches capacity (grow by 4); the argument fills the
// scratch vector (the pointer-walk loop over it has no effect);
// the transform seam produces the direction; 7 and the index are
// appended to the items array; the argument stores the record;
// the dot product against the position decides the record flag
// (0x3f when |dot - plane| > 5, else 0); the index increments.
pub struct RecordState {
    pub count: usize,
    pub index: usize,
    pub position: [f32; 3],
}

#[allow(clippy::too_many_arguments)]
pub fn update_records(
    state: &mut RecordState,
    items_capacity: i32,
    records_capacity: i32,
    plane_offset: f32,
    grow_items: &mut dyn FnMut(i32, bool),
    grow_records: &mut dyn FnMut(i32, bool),
    fill_scratch: &mut dyn FnMut() -> [f32; 3],
    transform: &mut dyn FnMut([f32; 3]) -> [f32; 3],
    append_item: &mut dyn FnMut(i32),
    store_record: &mut dyn FnMut(usize),
    set_record_flag: &mut dyn FnMut(usize, i32),
    abs: &mut dyn FnMut(f64) -> f64,
) {
    if (state.count as i32) + 2 >= items_capacity {
        grow_items(items_capacity + 10, true);
    }
    if 1 + (state.index as i32) >= records_capacity {
        grow_records(records_capacity + 4, true);
    }
    let scratch = fill_scratch();
    let dir = transform(scratch);
    append_item(7);
    state.count += 1;
    append_item(state.index as i32);
    state.count += 1;
    store_record(state.index);
    let dot = dir[0] * state.position[0] + dir[1] * state.position[1] + dir[2] * state.position[2];
    let records = dot - plane_offset;
    if abs(records as f64) as f32 > 5.0 {
        set_record_flag(state.index, 0x3f);
    } else {
        set_record_flag(state.index, 0);
    }
    state.index += 1;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_side_signs() {
        assert_eq!(get_point_side(0.0, 0.0, 1.0, 0.0, 0.0, 1.0), 1);
        assert_eq!(get_point_side(0.0, 0.0, 0.0, 1.0, 1.0, 0.0), -1);
        assert_eq!(get_point_side(0.0, 0.0, 1.0, 1.0, 2.0, 2.0), 0);
    }

    #[test]
    fn range_parse() {
        let (mut lo, mut hi) = (0, 0);
        parse_numeric_range("abc10-20", &mut lo, &mut hi, &mut |s| s.parse().unwrap());
        assert_eq!((lo, hi), (10, 20));
        parse_numeric_range("abc7", &mut lo, &mut hi, &mut |s| s.parse().unwrap());
        assert_eq!((lo, hi), (7, 7));
        parse_numeric_range("abc", &mut lo, &mut hi, &mut |s| s.parse().unwrap());
        assert_eq!((lo, hi), (0, 255));
        parse_numeric_range("x20-10", &mut lo, &mut hi, &mut |s| s.parse().unwrap());
        assert_eq!((lo, hi), (10, 20));
    }

    #[test]
    fn balance_check() {
        let mut breaks = 0;
        validate_balance(&[4, 5, 6, 6], &mut || breaks += 1);
        assert_eq!(breaks, 0);
        validate_balance(&[6], &mut || breaks += 1);
        assert_eq!(breaks, 2); // negative break + final non-zero break
        validate_balance(&[7, 6, 4], &mut || breaks += 1);
        assert_eq!(breaks, 3); // 7 skips the 6; 4 leaves balance 1 → one final break
    }

    #[test]
    fn process_entries_codes() {
        let mut mask = 0b11u32;
        let codes = [1, 2];
        let mut i = 0;
        let r = process_entries(&mut mask, &mut |_| {
            let c = codes[i];
            i += 1;
            c
        });
        assert!(!r);
        assert_eq!(mask, 0b10);
    }
}
