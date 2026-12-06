//! Drafts for canon block f3blk_00be0000 (part B).
use crate::be_a::Log;

// 0x00bf9fb0: pop last link: last=prev; prev? prev.next=0 : first=0; data taken, link deleted, count-=1.
pub fn pop_last(mut items: Vec<i32>, log: &mut Log) -> (Vec<i32>, Option<i32>) {
    let data = items.pop();
    log.rec("delete_link");
    (items, data)
}

// 0x00bfb710: format into 200-byte buffer via seam; draw seam with (text, lineX[slot] as float,
// lineY[slot] as float, flags, -1, -1.0, 0, color); then lineY[slot] += lineHeight; return draw result.
// Canon casts int coords to float (exact for |v| < 2^24; modelled directly).
pub fn draw_debug_line(slot: usize, flags: i32, line_x: [i32; 3], line_y: &mut [i32; 3], line_height: i32, draw_result: i32, log: &mut Log) -> i32 {
    log.rec("format(200)");
    log.rec(&format!("draw({},{},{},-1,-1.0,0)", line_x[slot] as f32, line_y[slot] as f32, flags));
    line_y[slot] += line_height;
    draw_result
}

// 0x00bfd070: basename after last '\\'; map lookup (result ignored except val out);
// if val != 0 return val; else xml = load seam(path,0); if flag, insert(name, xml); return xml.
pub fn load_cached_xml(path: &str, flag: bool, cached: u32, loaded: u32, log: &mut Log) -> u32 {
    let name = path.rsplit('\\').next().unwrap_or(path);
    log.rec(&format!("lookup({name})"));
    if cached != 0 { return cached; }
    log.rec(&format!("load({path},0)"));
    if flag { log.rec(&format!("insert({name},{loaded})")); }
    loaded
}

// 0x00bf9ca0: virtual slot +0x10 called with (a, 0, 1, c, &d, b).
pub fn dispatch_v10(a: i32, b: i32, c: i32, d: i32, _e: i32, log: &mut Log) {
    log.rec(&format!("v10({a},0,1,{c},&{d},{b})"));
}

// 0x00be9e50: if active byte at +0x1b88: device at +0x1b80; zero pair; device +0x0c=0, +0x20=0; seam(0,&pair).
pub fn reset_device(active: bool, dev: &mut (i32, i32), log: &mut Log) {
    if active { dev.0 = 0; dev.1 = 0; log.rec("seam(0,&pair(0,0))"); }
}

// 0x00bf0f90: destructor: delete template if set; counter=0; if owns, walk list deleting items; clear list seam.
pub fn destroy_owned_list(has_template: bool, owns: bool, items: Vec<bool>, log: &mut Log) -> i32 {
    if has_template { log.rec("delete(template)"); }
    if owns { for it in items { if it { log.rec("delete(item)"); } } }
    log.rec("clear_list");
    0
}

// 0x00bf6160: ctor: total = src.second + src.first; store args/context; append node at tail
// (head if empty); count+=1; kind=35; src.owner = self; eight trailing fields zeroed.
#[derive(Debug, PartialEq)]
pub struct JoinedNode { pub total: i32, pub first_arg: i32, pub second_arg: i32, pub kind: i32, pub count: i32, pub appended_at_tail: bool }
pub fn join_source(src_first: i32, src_second: i32, first: i32, second: i32, had_tail: bool, count: i32) -> JoinedNode {
    JoinedNode { total: src_second + src_first, first_arg: first, second_arg: second, kind: 35, count: count + 1, appended_at_tail: had_tail }
}

// 0x00bfa1b0: destructor body: text.Clear() only (members destruct after).
pub fn destroy_text_holder(has_text: bool, log: &mut Log) -> (u16, u16) {
    if has_text { log.rec("free(text)"); }
    (0, 0)
}

// 0x00bf3ba0: memmove-like element copy of 0x20-byte elements: forward if dest<source,
// backward if dest>source, nothing if equal or count==0.
pub fn copy_elements(dest: &mut [i32], source: &[i32], count: usize, dest_addr: usize, source_addr: usize) {
    if count == 0 { return; }
    if dest_addr < source_addr { for i in 0..count { dest[i] = source[i]; } }
    else if dest_addr > source_addr { for i in (0..count).rev() { dest[i] = source[i]; } }
}

// 0x00bf4c60: wrap = x>0 ? x : FLT_MAX; mode = flags & 0xf;
// 2 -> x = -dims.x/2; 4 -> x = -dims.x; default -> x = 0. y untouched.
pub fn align_text_x(x: f32, flags: i32, dims_x: f32, log: &mut Log) -> f32 {
    let wrap = if x > 0.0 { x } else { 3.4028234663852886e+38f32 };
    match flags & 0xf {
        2 => { log.rec(&format!("measure(wrap={wrap})")); -dims_x / 2.0 }
        4 => { log.rec(&format!("measure(wrap={wrap})")); -dims_x }
        _ => 0.0,
    }
}

// 0x00bf5280: clone: new object from (font, character, color, flags); string assigned;
// width/height/depth/position copied; offset = 0.
#[derive(Debug, PartialEq, Clone)]
pub struct GlyphEntry { pub font: i32, pub character: u8, pub flags: i32, pub text: String, pub width: i32, pub height: i32, pub depth: i32, pub offset: i32, pub position: i32 }
pub fn clone_glyph(src: &GlyphEntry) -> GlyphEntry {
    let mut c = src.clone(); c.offset = 0; c
}

// 0x00bfe0c0: if value1 == 0xFC4 (4036), call seam on (this+0x40) with (callback, 0); always return 0.
pub fn handle_message(value1: i32, log: &mut Log) -> i32 {
    if value1 == 0xFC4 { log.rec("target_call(callback,0)"); }
    0
}

// 0x00bf9cd0: virtual slot +0x10 called with (a, c, d, e, &f, b).
pub fn dispatch_v10_wide(a: i32, b: i32, c: i32, d: i32, e: i32, f: i32, log: &mut Log) {
    log.rec(&format!("v10({a},{c},{d},{e},&{f},{b})"));
}

// 0x00bfc650: delete the global holder (its dtor decrements unless sentinel).
pub fn delete_global_holder(log: &mut Log) { log.rec("delete(global_holder)"); }

// 0x00bf3cf0: for i in 0..info.count (if info): if slot non-null: dec; if 0 DeleteThis; slot=0.
// Then free info, info=0. Slots beyond count untouched.
pub fn release_slots(mut slots: Vec<Option<i32>>, info_count: Option<i32>, log: &mut Log) -> Vec<Option<i32>> {
    if let Some(count) = info_count {
        for i in 0..count as usize {
            if let Some(refs) = slots[i] {
                let r = refs - 1;
                if r == 0 { log.rec("DeleteThis"); }
                slots[i] = None;
                let _ = r;
            }
        }
        log.rec("free(info)");
    }
    slots
}

// 0x00bf4bf0: resize: if buffer: preserve==capacity -> Reallocate; else Allocate new,
// copy preserveCount, Deallocate old, buffer=0 then =new (capacity NOT updated in this branch,
// per canon). If no buffer: Allocate and capacity = newCapacity.
pub fn resize_buffer(has_buffer: bool, capacity: u32, preserve: u32, new_capacity: u32, log: &mut Log) -> u32 {
    if has_buffer {
        if preserve == capacity { log.rec(&format!("Reallocate({new_capacity})")); capacity }
        else { log.rec(&format!("Allocate({new_capacity})")); log.rec(&format!("copy({preserve})")); log.rec("Deallocate(old)"); capacity }
    } else { log.rec(&format!("Allocate({new_capacity})")); new_capacity }
}

// 0x00bf9ff0: ctor: field0c=a; name set seam (text, 0); fields 18=c, 1c=d.
pub fn make_named_entry(a: i32, text: &str, c: i32, d: i32, log: &mut Log) -> (i32, i32, i32) {
    log.rec(&format!("set_name({text},0)"));
    (a, c, d)
}

// 0x00beb840: GetRoot walks parents until node whose parent is null or grandparent null;
// if root Type()==0x389 use root.owner else null; return that node's value byte.
// Canon dereferences the result even when null (undefined behaviour) - modelled as None.
pub fn root_value(chain_types: &[(i32, u8)], log: &mut Log) -> Option<u8> {
    // chain from self upward: (type, value); root = last element per GetRoot rule modelled by caller order
    let _ = log;
    let (ty, val) = chain_types.last()?;
    if *ty == 0x389 { Some(*val) } else { None }
}

// 0x00bebc00: ctor: i00=a; f04=b; name set seam (name, 0x1f); i10=c; i14=d.
pub fn make_float_entry(a: i32, b: f32, name: &str, c: i32, d: i32, log: &mut Log) -> (i32, f32, i32, i32) {
    log.rec(&format!("set_name({name},31)"));
    (a, b, c, d)
}

// 0x00be74c0: if enabled byte && handle && !pending: zero overlapped (0x1c bytes);
// if start seam == 0x3e5 (997 ERROR_IO_PENDING): pending=true, handle=0; always seam2(overlapped,0,1).
pub fn poll_watch(enabled: bool, handle: &mut Option<u32>, pending: &mut bool, start_result: i32, log: &mut Log) {
    if enabled && handle.is_some() && !*pending {
        log.rec("zero_overlapped");
        if start_result == 0x3e5 { *pending = true; *handle = None; }
        log.rec("seam2(0,1)");
    }
}

// 0x00be78d0: lazy global config singleton getter.
pub fn get_config(slot: &mut Option<u32>, log: &mut Log) -> u32 {
    if slot.is_none() { log.rec("create_config"); *slot = Some(1); }
    slot.unwrap()
}

// 0x00beadd0: walk chain via +0x28 links; return first non-zero +0x2c value, else 0. Null start -> 0.
pub fn find_chain_value(chain: &[(i32, bool)], log: &mut Log) -> i32 {
    let _ = log;
    for (value, _) in chain { if *value != 0 { return *value; } }
    0
}

// 0x00beb320: linear search: pooled key; for each node with item, Equal(name) -> return item index.
pub fn find_by_name(items: &[Option<&str>], name: Option<&str>) -> Option<usize> {
    for (i, it) in items.iter().enumerate() {
        if let Some(n) = it { if *n == name.unwrap_or("") { return Some(i); } }
        else { break; }
    }
    None
}

// 0x00bf0ec0: set string value: changed = (old none & name some) | (old some & name none) |
// (both some & differ); free old; copy new if present; num=0; if refresh seam A; seam B(changed).
pub fn set_value_string(old: Option<String>, name: Option<&str>, refresh: bool, log: &mut Log) -> (Option<String>, f32, bool) {
    let changed = match (&old, name) {
        (None, Some(_)) => true,
        (Some(_), None) => true,
        (Some(o), Some(n)) => o != n,
        (None, None) => false,
    };
    if old.is_some() { log.rec("free(old)"); }
    let new = name.map(|n| { log.rec(&format!("alloc_copy({})", n.len() + 1)); n.to_string() });
    if refresh { log.rec("refresh_seam"); }
    log.rec(&format!("notify({changed})"));
    (new, 0.0, changed)
}

// 0x00bfb3a0: ctor: 200 lines zeroed (x,y=0, active=0, node cleared, text empty, lifetime=-1);
// field2280=0; two 3-int arrays zeroed (12 bytes each).
pub fn make_debug_panel() -> (Vec<(f32, f32, i32, f32)>, i32) {
    (vec![(0.0, 0.0, 0, -1.0); 200], 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t_pop() { let mut l = Log::default(); let (v, d) = pop_last(vec![1, 2, 3], &mut l); assert_eq!(v, [1, 2]); assert_eq!(d, Some(3)); }
    #[test] fn t_xml_cache() {
        let mut l = Log::default();
        assert_eq!(load_cached_xml("a\\b\\c.xml", true, 0, 77, &mut l), 77);
        assert_eq!(l.0, ["lookup(c.xml)", "load(a\\b\\c.xml,0)", "insert(c.xml,77)"]);
        let mut l2 = Log::default();
        assert_eq!(load_cached_xml("x.xml", false, 5, 77, &mut l2), 5);
        assert_eq!(l2.0, ["lookup(x.xml)"]);
    }
    #[test] fn t_align() {
        let mut l = Log::default();
        assert_eq!(align_text_x(10.0, 2, 30.0, &mut l), -15.0);
        assert_eq!(align_text_x(10.0, 4, 30.0, &mut l), -30.0);
        assert_eq!(align_text_x(10.0, 1, 30.0, &mut l), 0.0);
        assert_eq!(align_text_x(-1.0, 0x12, 30.0, &mut l), -15.0);
    }
    #[test] fn t_msg_boundary() { let mut l = Log::default(); assert_eq!(handle_message(0xFC3, &mut l), 0); assert!(l.0.is_empty()); assert_eq!(handle_message(0xFC4, &mut l), 0); assert_eq!(l.0.len(), 1); assert_eq!(handle_message(0xFC5, &mut l), 0); }
    #[test] fn t_watch() {
        let mut l = Log::default(); let mut h = Some(9u32); let mut p = false;
        poll_watch(true, &mut h, &mut p, 0x3e5, &mut l); assert!(p); assert!(h.is_none());
        let mut l2 = Log::default(); let mut h2 = Some(9u32); let mut p2 = false;
        poll_watch(true, &mut h2, &mut p2, 0, &mut l2); assert!(!p2); assert_eq!(h2, Some(9));
    }
    #[test] fn t_set_string() {
        let mut l = Log::default();
        let (v, n, ch) = set_value_string(None, Some("abc"), false, &mut l);
        assert_eq!(v.as_deref(), Some("abc")); assert_eq!(n, 0.0); assert!(ch);
        let mut l2 = Log::default();
        let (_, _, ch2) = set_value_string(Some("abc".into()), Some("abc"), false, &mut l2);
        assert!(!ch2);
    }
    #[test] fn t_copy_dir() { let mut d = [0; 4]; copy_elements(&mut d, &[1, 2, 3, 4], 4, 0, 100); assert_eq!(d, [1, 2, 3, 4]); let mut d2 = [9; 4]; copy_elements(&mut d2, &[1, 2, 3, 4], 0, 0, 100); assert_eq!(d2, [9; 4]); }
    #[test] fn t_panel() { let (lines, f) = make_debug_panel(); assert_eq!(lines.len(), 200); assert_eq!(lines[199].3, -1.0); assert_eq!(f, 0); }
}
