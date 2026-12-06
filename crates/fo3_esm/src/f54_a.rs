//! Drafts for canon block f3blk_00540000 (part A). Byte swaps use swap_bytes,
//! identical to the canon _byteswap_ulong/_byteswap_ushort intrinsics.
use crate::be_a::Log;

fn sw32(v: u32) -> u32 { v.swap_bytes() }
fn sw16(v: u16) -> u16 { v.swap_bytes() }

// 0x0054bd10: sqrt(f1c^2 + f20^2 + f24^2), computed in f64 then narrowed to f32.
pub fn vec_length(x: f32, y: f32, z: f32) -> f32 {
    let square = x * x + y * y + z * z;
    (square as f64).sqrt() as f32
}

// 0x0055cbd0: linear list search: first entry whose byte key matches; null entries skipped.
pub fn find_by_key(entries: &[Option<u8>], key: u8) -> Option<usize> {
    entries.iter().position(|e| *e == Some(key))
}

// 0x005451e0: if flag byte +0x7d differs: store; if value!=0 call vtable[18] else vtable[19],
// both with 0x80000000.
pub fn set_flag_7d(current: &mut u8, value: u8, log: &mut Log) {
    if *current != value {
        *current = value;
        if value != 0 { log.rec("slot18(0x80000000)"); } else { log.rec("slot19(0x80000000)"); }
    }
}

// 0x0054a8a0: if byte04==0x2b and !flag4 and !flag0 -> false; if byte04==0x2b and flag18 -> false; else true.
// flags are bits 0, 4, 18 of word at +0x34.
pub fn gate_2b(byte04: u8, flags: u32) -> bool {
    let f0 = flags & 1;
    let f4 = (flags >> 4) & 1;
    let f18 = (flags >> 18) & 1;
    if byte04 == 0x2b && f4 == 0 && f0 == 0 { return false; }
    if byte04 == 0x2b && f18 != 0 { return false; }
    true
}

// 0x00542b30: exactly 15 entries (do-while), each non-null entry processed via its table.
pub fn process_entries(entries: &[bool; 15], log: &mut Log) {
    for (i, e) in entries.iter().enumerate() { if *e { log.rec(&format!("process({i})")); } }
}

// 0x0054bd40: return the vector at +0x1c by value.
pub fn get_vector(v: [f32; 3]) -> [f32; 3] { v }

// 0x0055f040: for i in 0..2 swap first[i], second[i]; then swap last. All u32.
pub fn swap_pairs(first: &mut [u32; 2], second: &mut [u32; 2], last: &mut u32) {
    for i in 0..2 { first[i] = sw32(first[i]); second[i] = sw32(second[i]); }
    *last = sw32(*last);
}

// 0x005471f0: walk list; item with category+1 == category arg and kind seam == 2 -> save seam.
pub fn save_by_category(items: &[Option<(u8, i32)>], category: u8, log: &mut Log) {
    for it in items.iter().flatten() {
        if it.0.wrapping_add(1) == category && it.1 == 2 { log.rec("save(item)"); }
    }
}

// 0x00555c10: assign null to both smart-pointer fields (releasing prior refs via seam model).
pub fn clear_two_refs(log: &mut Log) { log.rec("release(1a4)"); log.rec("release(1a8)"); }

// 0x005573d0: rows[0..4] of (a,b) i16 pairs at stride 0x18: two iterations over rows 0,1 then 2,3:
// t = (short)(prev.a*prev.b) + (short)(row.b*row.a); word += (u16)(t*4) wrapping in u16; result + 21.
// Multiplications are i32 then truncated to i16 (canon (short) cast).
pub fn row_checksum(rows: [(i16, i16); 4]) -> u32 {
    let mut word: u16 = 0;
    let mut idx = 1usize;
    for _ in 0..2 {
        let prev = rows[idx - 1];
        let row = rows[idx];
        let first = (prev.0 as i32 * prev.1 as i32) as i16;
        let second = (row.1 as i32 * row.0 as i32) as i16;
        let sum = first.wrapping_add(second);
        word = word.wrapping_add((sum as i32 * 4) as u16);
        idx += 2;
    }
    word as u32 + 21
}

// 0x00547130: walk list; kind = item.kind+1; == first -> vtable[13]; else == second -> vtable[12].
pub fn dispatch_by_kind(items: &[Option<u8>], first: u8, second: u8, log: &mut Log) {
    for it in items.iter().flatten() {
        let kind = it.wrapping_add(1);
        if kind == first { log.rec("slot13(value)"); }
        else if kind == second { log.rec("slot12(value)"); }
    }
}

// 0x00547cd0: swap four u16 fields in order.
pub fn swap_words4(w: &mut [u16; 4]) { for v in w.iter_mut() { *v = sw16(*v); } }

// 0x0054baf0: if index < count && array non-null: entries[index].float08 = value.
pub fn set_entry_float(entries: Option<&mut Vec<[f32; 1]>>, count: u32, index: u32, value: f32) {
    if index < count { if let Some(e) = entries { e[index as usize][0] = value; } }
}

// 0x0054bdd0: code byte in {0xa9, 0xae, 0xaf, 0xb0, 0xb1} -> true else false.
pub fn is_special_code(code: u8) -> bool { matches!(code, 0xa9 | 0xae | 0xaf | 0xb0 | 0xb1) }

// 0x00547c50: swap fifteen u32 values in order.
pub fn swap_fifteen(v: &mut [u32; 15]) { for x in v.iter_mut() { *x = sw32(*x); } }

// 0x0054d260: swap field at +0x14 first, then the 4-dword array at +0x00.
pub fn swap_field_then_array(field14: &mut u32, values: &mut [u32; 4]) {
    *field14 = sw32(*field14);
    for v in values.iter_mut() { *v = sw32(*v); }
}

// 0x0054d230: swap field at +0x10 first, then dwords [0..3] of the object.
pub fn swap_field_then_three(field10: &mut u32, words: &mut [u32; 3]) {
    *field10 = sw32(*field10);
    for v in words.iter_mut() { *v = sw32(*v); }
}

// 0x0054dbc0: (int)floor(v08(arg)): floor in f64, then truncation toward zero on cast.
// Canon cast of an out-of-i32-range double is undefined; modelled with Rust `as` (saturating)
// only outside that undefined range - in-range results are identical.
pub fn floored_slot(arg: i32, seam: impl Fn(i32) -> f32) -> i32 {
    (seam(arg) as f64).floor() as i32
}

// 0x0054a3b0: group-difference test: null other -> true. For each of 12 lists, walk pairs:
// while left non-empty: right empty -> true; flag or value differ -> true; advance both.
// After loop, if either list pointer remains -> true. All equal -> false.
pub fn groups_differ(other_present: bool, groups: &[Vec<Option<(u32, u8)>>; 12], other: &[Vec<Option<(u32, u8)>>; 12]) -> bool {
    if !other_present { return true; }
    for i in 0..12 {
        let l = &groups[i]; let r = &other[i];
        let mut li = 0usize; let mut ri = 0usize;
        while li < l.len() && l[li].is_some() {
            if ri >= r.len() || r[ri].is_none() { return true; }
            if l[li] != r[ri] { return true; }
            li += 1; ri += 1;
        }
        if li < l.len() || ri < r.len() { return true; }
    }
    false
}

// 0x0054bcf0: position = value (three floats copied).
pub fn set_position(value: [f32; 3]) -> [f32; 3] { value }

// 0x00547d00: swap u16 a,b,c (u16 at +0x06 untouched), then u32 d,e,f,g.
pub fn swap_header(a: &mut u16, b: &mut u16, c: &mut u16, rest: &mut [u32; 4]) {
    *a = sw16(*a); *b = sw16(*b); *c = sw16(*c);
    for v in rest.iter_mut() { *v = sw32(*v); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t_len() { assert_eq!(vec_length(3.0, 4.0, 0.0), 5.0); assert_eq!(vec_length(0.0, 0.0, 0.0), 0.0); }
    #[test] fn t_gate() {
        assert!(!gate_2b(0x2b, 0));
        assert!(gate_2b(0x2b, 1));
        assert!(gate_2b(0x2b, 0x10));
        assert!(!gate_2b(0x2b, 0x10 | 0x40000));
        assert!(gate_2b(0x2c, 0));
    }
    #[test] fn t_flag7d() { let mut l = Log::default(); let mut c = 0u8; set_flag_7d(&mut c, 1, &mut l); set_flag_7d(&mut c, 1, &mut l); set_flag_7d(&mut c, 0, &mut l); assert_eq!(l.0, ["slot18(0x80000000)", "slot19(0x80000000)"]); }
    #[test] fn t_checksum() {
        assert_eq!(row_checksum([(0, 0), (0, 0), (0, 0), (0, 0)]), 21);
        assert_eq!(row_checksum([(1, 2), (3, 4), (0, 0), (0, 0)]), 21 + ((2 + 12) * 4) as u32);
    }
    #[test] fn t_code() { assert!(is_special_code(0xa9)); assert!(is_special_code(0xb1)); assert!(!is_special_code(0xad)); assert!(!is_special_code(0xb2)); assert!(!is_special_code(0xa8)); }
    #[test] fn t_floor() { assert_eq!(floored_slot(0, |_| 2.7), 2); assert_eq!(floored_slot(0, |_| -2.7), -3); assert_eq!(floored_slot(0, |_| -2.0), -2); }
    #[test] fn t_swap() { let mut f = [0x11223344u32; 2]; let mut s = [0u32; 2]; let mut l = 0xAABBCCDDu32; swap_pairs(&mut f, &mut s, &mut l); assert_eq!(f[0], 0x44332211); assert_eq!(l, 0xDDCCBBAA); }
    #[test] fn t_groups() {
        let empty: [Vec<Option<(u32, u8)>>; 12] = Default::default();
        assert!(groups_differ(false, &empty, &empty));
        assert!(!groups_differ(true, &empty, &empty));
        let mut a: [Vec<Option<(u32, u8)>>; 12] = Default::default();
        a[0] = vec![Some((1, 2))];
        assert!(groups_differ(true, &a, &empty));
        assert!(!groups_differ(true, &a, &a));
    }
}
