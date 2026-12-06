//! Drafts for canon block f3blk_00be0000 (part A).
//! External calls are named seams recorded in `Log` in call order.

#[derive(Default, Debug, PartialEq)]
pub struct Log(pub Vec<String>);
impl Log {
    pub fn rec(&mut self, s: &str) { self.0.push(s.to_string()); }
}

// 0x00be4870: destructor-like body whose whole trace is one Close call.
pub fn close_writer(log: &mut Log) { log.rec("Close"); }

// 0x00bf37a0: forwards constant 0 to the callee, ignoring its own argument.
pub fn forward_zero(_value: i32, log: &mut Log) -> i32 { log.rec("callee(0)"); 0 }

// 0x00be75c0: query seam (0,1,&state); success (>=0) and state word2 bit0 decide.
pub fn query_flag(seam_result: i32, state_words: [u32; 10]) -> bool {
    seam_result >= 0 && (state_words[2] & 1) != 0
}

// 0x00be7490: single seam call with (0,0,0,0,-1).
pub fn init_call(log: &mut Log) { log.rec("seam(0,0,0,0,-1)"); }

// 0x00bf98b0: constructor: base init, store tile/node, then register pooled name.
#[derive(Default, Debug, PartialEq)]
pub struct TileNodeEntry { pub tile: usize, pub node: usize, pub registered: String }
pub fn make_tile_node_entry(tile: usize, node: usize, log: &mut Log) -> TileNodeEntry {
    log.rec("base_init");
    let e = TileNodeEntry { tile, node, registered: "Tileptr".to_string() };
    log.rec("register_name(Tileptr)");
    e
}

// 0x00bfb4d0: entries[index] = value (flexible array after 0x2284-byte header).
pub fn indexed_store(entries: &mut [u32], index: u32, value: u32) { entries[index as usize] = value; }

// 0x00bf11a0: look up value by id; if non-null, forward (name, flag).
pub fn forward_to_value(found: bool, log: &mut Log) {
    if found { log.rec("value_call(name,flag)"); }
}

// 0x00bf9950: three calls in order: fwd(first,second,third); trait 0xFA3=1.0,update; state 3.
pub fn apply_triple(first: u32, second: u32, third: u32, log: &mut Log) {
    log.rec(&format!("fwd({first},{second},{third})"));
    log.rec("set_trait(4003,1.0,true)");
    log.rec("set_state(3)");
}

// 0x00bf9bf0: slot[index] += factor * value; factor at +0x2280, slots at +0x2284 (i32 elements).
pub fn accumulate_scaled(factor: i32, slots: &mut [i32], index: i32, value: i32) {
    slots[index as usize] += factor * value;
}

// 0x00bede40: constructor: allocate named list "main" owned by self; value=0; owns=true.
#[derive(Debug, PartialEq)]
pub struct MainListOwner { pub list_name: String, pub value: i32, pub owns: bool }
pub fn make_main_list_owner(log: &mut Log) -> MainListOwner {
    log.rec("alloc_list(main)");
    MainListOwner { list_name: "main".to_string(), value: 0, owns: true }
}

// 0x00bf6520: lazy singleton creation guarded by null check.
pub fn ensure_singleton(slot: &mut Option<u32>, log: &mut Log) {
    if slot.is_none() { log.rec("create_singleton"); *slot = Some(1); }
}

// 0x00be74a0: compare seam called with (first+4, second+4); return value discarded.
pub fn compare_times(first: usize, second: usize, log: &mut Log) {
    log.rec(&format!("compare({},{})", first + 4, second + 4));
}

// 0x00becde0: destructor with empty body (three member destructors run implicitly).
pub fn destroy_triple(log: &mut Log) { log.rec("member_dtors(a,b,c)"); }

// 0x00bed4b0: constructor with empty body; members default-init (empty strings, zero rect).
#[derive(Default, Debug, PartialEq)]
pub struct ZeroRect { pub left: f32, pub right: f32, pub top: f32, pub bottom: f32 }
#[derive(Default, Debug, PartialEq)]
pub struct DefaultPanel { pub strings_empty: [bool; 3], pub rect: ZeroRect }
pub fn make_default_panel() -> DefaultPanel { DefaultPanel::default() }

// 0x00beb1b0: map lookup by key; on hit walk list calling item seam with flag 0.
pub fn notify_items(found: bool, item_count: usize, log: &mut Log) {
    if found { for _ in 0..item_count { log.rec("item_call(0)"); } }
}

// 0x00bf9d00: virtual slot at +0x18 called with permuted args (b,c,d,&e,a).
pub fn dispatch_slot18(a: u32, b: u32, c: u32, d: u32, e: u32, seam: impl Fn(u32, u32, u32, u32, u32) -> i32) -> i32 {
    seam(b, c, d, e, a)
}

// 0x00bfd050: if item non-null, append seam called with &item.
pub fn append_if_present(present: bool, log: &mut Log) { if present { log.rec("append(&item)"); } }

// 0x00bea990: if item && item.value: get ref object; if non-null: inc, clear +0x0c,
// dec; if dec hits 0, Release (virtual slot +0x04).
pub fn cycle_ref(item_value: u16, got: Option<(i32, i32)>, log: &mut Log) -> Option<i32> {
    if item_value == 0 { return None; }
    let (mut refs, mut field0c) = got?;
    refs += 1; log.rec("inc");
    field0c = 0;
    refs -= 1; log.rec("dec");
    if refs == 0 { log.rec("Release"); }
    Some(field0c)
}

// 0x00bfcc60: index = menu_id - 1001; bounds 0 <= index < capacity (u16) gates insert seam.
pub fn insert_menu_tile(menu_id: i32, capacity: u16, log: &mut Log) {
    let index = menu_id - 1001;
    if index >= 0 && index < capacity as i32 { log.rec(&format!("insert({index})")); }
}

// 0x00bf1990: ctor: if parent non-null, link seam (parent, 0); flag byte at +0x48 = 0.
pub fn make_linked_node(parent_present: bool, log: &mut Log) -> u8 {
    if parent_present { log.rec("link(parent,0)"); }
    0
}

// 0x00bf9c40: varargs dispatch seam (a,b,c,d,args,0); result returned.
pub fn dispatch_varargs(a: i32, b: i32, c: i32, d: i32, seam: impl Fn(i32, i32, i32, i32, i32) -> i32) -> i32 {
    seam(a, b, c, d, 0)
}

// 0x00bfa080: string-owner destructor: free data if non-null, then data=0, capacity=0, length=0.
#[derive(Debug, PartialEq)]
pub struct StringOwner { pub has_data: bool, pub length: u16, pub capacity: u16 }
pub fn destroy_string_owner(mut s: StringOwner, log: &mut Log) -> StringOwner {
    if s.has_data { log.rec("free(data)"); }
    s.has_data = false; s.capacity = 0; s.length = 0; s
}

// 0x00be7890: lazy buffer: if global null, alloc 0x14280 and init seam; then byte0 = (seam(0)!=0).
pub fn ensure_buffer(global: &mut Option<Vec<u8>>, log: &mut Log, seam_result: i32) {
    if global.is_none() { log.rec("alloc(83136)"); log.rec("init_buffer"); *global = Some(vec![0u8; 0x14280]); }
    global.as_mut().unwrap()[0] = (seam_result != 0) as u8;
}

// 0x00bfc3f0: global = new NameHolder("Tileptr").
pub fn create_name_holder(log: &mut Log) -> String { log.rec("alloc_name_holder"); "Tileptr".to_string() }

// 0x00beb880: walk list: repeatedly take value via GetNext (advances position), delete it;
// after loop, list-clear seam.
pub fn drain_list(values: Vec<i32>, log: &mut Log) {
    for v in values { log.rec(&format!("delete({v})")); }
    log.rec("clear_list");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t_close() { let mut l = Log::default(); close_writer(&mut l); assert_eq!(l.0, ["Close"]); }
    #[test] fn t_forward_zero_ignores_arg() { let mut l = Log::default(); forward_zero(7, &mut l); assert_eq!(l.0, ["callee(0)"]); }
    #[test] fn t_query_flag_boundaries() {
        let mut w = [0u32; 10];
        assert!(!query_flag(-1, w)); assert!(!query_flag(0, w));
        w[2] = 1; assert!(query_flag(0, w)); assert!(!query_flag(-1, w));
        w[2] = 2; assert!(!query_flag(0, w));
    }
    #[test] fn t_accumulate() { let mut s = [0i32; 3]; accumulate_scaled(3, &mut s, 1, 5); assert_eq!(s[1], 15); }
    #[test] fn t_menu_bounds() {
        let mut l = Log::default();
        insert_menu_tile(1000, 4, &mut l); assert!(l.0.is_empty());
        insert_menu_tile(1001, 4, &mut l); assert_eq!(l.0, ["insert(0)"]);
        let mut l2 = Log::default(); insert_menu_tile(1005, 4, &mut l2); assert!(l2.0.is_empty());
        let mut l3 = Log::default(); insert_menu_tile(1004, 4, &mut l3); assert_eq!(l3.0, ["insert(3)"]);
    }
    #[test] fn t_cycle_ref() {
        let mut l = Log::default();
        assert_eq!(cycle_ref(0, Some((1, 9)), &mut l), None);
        assert_eq!(cycle_ref(1, Some((0, 9)), &mut l), Some(0));
        assert_eq!(l.0, ["inc", "dec", "Release"]);
        let mut l2 = Log::default();
        assert_eq!(cycle_ref(1, Some((1, 9)), &mut l2), Some(0));
        assert_eq!(l2.0, ["inc", "dec"]);
    }
    #[test] fn t_dispatch_permute() { assert_eq!(dispatch_slot18(1, 2, 3, 4, 5, |b, c, d, e, a| (b * 10000 + c * 1000 + d * 100 + e * 10 + a) as i32), 23451); }
    #[test] fn t_string_owner() { let mut l = Log::default(); let s = destroy_string_owner(StringOwner { has_data: true, length: 3, capacity: 8 }, &mut l); assert_eq!(s, StringOwner { has_data: false, length: 0, capacity: 0 }); assert_eq!(l.0, ["free(data)"]); }
    #[test] fn t_buffer() { let mut l = Log::default(); let mut g = None; ensure_buffer(&mut g, &mut l, 5); assert_eq!(g.as_ref().unwrap()[0], 1); ensure_buffer(&mut g, &mut l, 0); assert_eq!(g.as_ref().unwrap()[0], 0); assert_eq!(l.0.len(), 2); }
}
