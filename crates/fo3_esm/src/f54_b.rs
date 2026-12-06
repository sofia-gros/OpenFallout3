//! Drafts for canon block f3blk_00540000 (part B).
use crate::be_a::Log;

fn sw32(v: u32) -> u32 { v.swap_bytes() }
fn sw16(v: u16) -> u16 { v.swap_bytes() }

// 0x0055ca80: best = max over list nodes (condition: node has next or data) of data.value
// where data.active; if best > maximum byte, maximum = best.
pub fn update_maximum(nodes: &[(bool, Option<(u8, bool)>)], maximum: &mut u8) {
    let mut best: u8 = 0;
    for (i, (has_next, data)) in nodes.iter().enumerate() {
        let has_data = data.is_some();
        if !(i + 1 < nodes.len() && *has_next || has_data) && !has_next && !has_data { break; }
        if let Some((value, active)) = data { if *active && *value > best { best = *value; } }
        let _ = has_next;
    }
    if best > *maximum { *maximum = best; }
}

// 0x005471b0: search: stop at null node or null entry; entry.tag+1 (u8 promoted) == wanted -> return it.
pub fn find_by_tag(entries: &[Option<u8>], wanted: u8) -> Option<usize> {
    for (i, e) in entries.iter().enumerate() {
        let tag = (*e)? as u32;
        if tag + 1 == wanted as u32 { return Some(i); }
    }
    None
}

// 0x005414b0: swap u32 at +0x04, u16 at +0x08..+0x16 (8 fields), u32 at +0x18,+0x1c,+0x20.
pub fn swap_record_14b0(dwords: &mut [u32; 4], words: &mut [u8; 8]) {
    // dwords: [v04, v18, v1c, v20]; words are u16 fields modelled as index list
    let _ = words;
    for d in dwords.iter_mut() { *d = sw32(*d); }
}
pub fn swap_record_14b0_words(words: &mut [u16; 8]) { for w in words.iter_mut() { *w = sw16(*w); } }

// 0x0054a8d0: result=true; if byte04=='+' (0x2b) and !flag6 and !flag0 -> false.
// flag0 = bit0, flag6 = bit6 of the flags word at +0x34.
pub fn gate_plus(byte04: u8, flags: u32) -> bool {
    let flag0 = flags & 1;
    let flag6 = (flags >> 6) & 1;
    if byte04 == 0x2b && flag6 == 0 && flag0 == 0 { return false; }
    true
}

// 0x00541d20: swap u32 fields at offsets 00,14,18,28,2c,30,34,38,3c,40,50 (indices 0,5,6,10..16,20)
// of a 21-dword block; other dwords untouched.
pub fn swap_sparse_fields(block: &mut [u32; 21]) {
    for i in [0usize, 5, 6, 10, 11, 12, 13, 14, 15, 16, 20] { block[i] = sw32(block[i]); }
}

// 0x00547180: walk list; each non-null item gets Apply(value) (vtable slot 13).
pub fn apply_to_items(items: &[bool], log: &mut Log) {
    for it in items { if *it { log.rec("apply(value)"); } }
}

// 0x0054d4a0: if (value-32) as u32 <= 13 or value == -1: values[index]=value; MarkChanged(2).
pub fn set_ranged_value(values: &mut [i32; 14], index: u32, value: i32, log: &mut Log) {
    if (value.wrapping_sub(32) as u32) <= 13 || value == -1 {
        values[index as usize] = value;
        log.rec("mark_changed(2)");
    }
}

// 0x005515e0: value40 += amount (u32 wrapping); MarkChanged(0x80000000).
pub fn add_value40(value40: &mut u32, amount: u32, log: &mut Log) {
    *value40 = value40.wrapping_add(amount);
    log.rec("mark_changed(0x80000000)");
}

// 0x0055c7d0: list search by key pointer at item+0x04; end sentinel is a node with
// no next and no item; null advance returns null.
pub fn find_by_ptr(items: &[Option<usize>], key: usize) -> Option<usize> {
    for it in items.iter() {
        let item = (*it)?;
        if item == key { return Some(item); }
    }
    None
}

// 0x00555900: if link && link->next: return link->next->result else null.
pub fn chained_result(link: Option<Option<usize>>) -> Option<usize> { link.flatten() }

// 0x00548350: difference test: item counts differ -> diff; else any item triple differs -> diff;
// string counts differ -> diff; else if !diff any strcmp differs -> diff;
// finally diff || flag00 differs.
pub fn struct_differs(a_items: &[[u16; 3]], b_items: &[[u16; 3]], a_strs: &[&str], b_strs: &[&str], a_flag: u8, b_flag: u8) -> bool {
    let mut diff = false;
    if a_items.len() != b_items.len() { diff = true; }
    else { for i in 0..a_items.len() { if diff { break; } diff = a_items[i] != b_items[i]; } }
    if a_strs.len() != b_strs.len() { diff = true; }
    else if !diff { for i in 0..a_strs.len() { if diff { break; } diff = a_strs[i] != b_strs[i]; } }
    if diff || a_flag != b_flag { diff = true; }
    diff
}

// 0x0055f610: search by id: stop (break) at null data; match -> return index.
pub fn find_by_id(items: &[Option<u32>], id: u32) -> Option<usize> {
    for (i, it) in items.iter().enumerate() {
        let v = (*it)?;
        if v == id { return Some(i); }
    }
    None
}

// 0x0055c7b0: flags3C |= 1; barrier; MarkChanged(2); state60 = 0.
pub fn mark_state(flags3c: &mut u8, state60: &mut u8, log: &mut Log) {
    *flags3c |= 1;
    log.rec("mark_changed(2)");
    *state60 = 0;
}

// 0x0054a860: component at +0xb0 Reset() (vtable slot 4).
pub fn reset_component(log: &mut Log) { log.rec("component_reset"); }

// 0x0055f5e0: search: while node && item: item.field0c == key -> return; advance.
pub fn find_by_field0c(items: &[Option<i32>], key: i32) -> Option<usize> {
    for (i, it) in items.iter().enumerate() {
        let v = (*it)?;
        if v == key { return Some(i); }
    }
    None
}

// 0x0054df30: state = (flags34 >> 8) as u8 & 1; if state: return value128 else null.
pub fn gated_value(flags34: u32, value128: Option<usize>) -> Option<usize> {
    if ((flags34 >> 8) as u8 & 1) != 0 { value128 } else { None }
}

// 0x0054deb0: inverse gate: if bit8 of flags word set -> null else value at +0x128.
pub fn gated_value_inv(flags34: u32, value128: Option<usize>) -> Option<usize> {
    if ((flags34 >> 8) as u8 & 1) != 0 { None } else { value128 }
}

// 0x00554cb0: if override pointer non-null return it else the embedded fallback.
pub fn pick_payload(override_: Option<u32>, fallback: u32) -> u32 { override_.unwrap_or(fallback) }

// 0x00546b30: target->Apply(this) - virtual slot at byte offset 0x494.
pub fn apply_owner(log: &mut Log) { log.rec("target_apply(this)"); }

// 0x0054ae40: if form.id (at +0x1c) == this.id: target = form.target (at +0x60);
// if target: target slot 0x464 (bool flag).
pub fn notify_if_id(form_id: i32, self_id: i32, has_target: bool, flag: bool, log: &mut Log) {
    if form_id == self_id && has_target { log.rec(&format!("fn464({flag})")); }
}

// 0x00546b10: target->Slot494(this) - virtual slot at byte offset 0x494.
pub fn call_slot494(log: &mut Log) { log.rec("slot494(this)"); }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t_gate_plus() { assert!(!gate_plus(0x2b, 0)); assert!(gate_plus(0x2b, 1)); assert!(gate_plus(0x2b, 0x40)); assert!(gate_plus(0x2c, 0)); }
    #[test] fn t_ranged() {
        let mut l = Log::default(); let mut v = [0i32; 14];
        set_ranged_value(&mut v, 0, 31, &mut l); assert_eq!(v[0], 0); assert!(l.0.is_empty());
        set_ranged_value(&mut v, 0, 32, &mut l); assert_eq!(v[0], 32);
        set_ranged_value(&mut v, 1, 45, &mut l); assert_eq!(v[1], 45);
        set_ranged_value(&mut v, 2, 46, &mut l); assert_eq!(v[2], 0);
        set_ranged_value(&mut v, 3, -1, &mut l); assert_eq!(v[3], -1);
        set_ranged_value(&mut v, 4, -2, &mut l); assert_eq!(v[4], 0);
    }
    #[test] fn t_gates() {
        assert_eq!(gated_value(0x100, Some(7)), Some(7));
        assert_eq!(gated_value(0x000, Some(7)), None);
        assert_eq!(gated_value(0x300, Some(7)), Some(7));
        assert_eq!(gated_value_inv(0x100, Some(7)), None);
        assert_eq!(gated_value_inv(0x000, Some(7)), Some(7));
    }
    #[test] fn t_sparse() { let mut b = [0x01020304u32; 21]; swap_sparse_fields(&mut b); assert_eq!(b[0], 0x04030201); assert_eq!(b[1], 0x01020304); assert_eq!(b[20], 0x04030201); assert_eq!(b[17], 0x01020304); }
    #[test] fn t_diff() {
        assert!(!struct_differs(&[[1, 2, 3]], &[[1, 2, 3]], &["a"], &["a"], 1, 1));
        assert!(struct_differs(&[[1, 2, 3]], &[[1, 2, 4]], &["a"], &["a"], 1, 1));
        assert!(struct_differs(&[], &[], &["a"], &["b"], 1, 1));
        assert!(struct_differs(&[], &[], &[], &[], 1, 2));
        assert!(struct_differs(&[[1, 2, 3]], &[], &[], &[], 1, 1));
    }
    #[test] fn t_max() { let mut m = 3u8; update_maximum(&[(true, Some((5, true))), (false, Some((9, false))), (false, None)], &mut m); assert_eq!(m, 5); }
    // canon promotes the tag to unsigned int: 255+1=256, never equal to wanted 0.
    #[test] fn t_tag() { assert_eq!(find_by_tag(&[Some(1), Some(2)], 3), Some(1)); assert_eq!(find_by_tag(&[Some(1), None, Some(2)], 3), None); assert_eq!(find_by_tag(&[Some(255)], 0), None); }
}
