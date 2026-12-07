//! Small structural bodies (addresses in MAPPING.md).

/// 0059c2f0: lookup thread by manager key; create on miss; forward (input, &value).
pub fn thread_dispatch(key: u32, input: i32, value: u32, mut lookup: impl FnMut(u32) -> Option<i32>, mut create: impl FnMut() -> i32, mut call: impl FnMut(i32, i32, u32) -> i32) -> i32 {
    let mut thread = lookup(key);
    if thread.is_none() { thread = Some(create()); }
    call(thread.unwrap(), input, value)
}
/// 0058c1e0 and 0058c300 (identical trace): global owner present and its child present -> call child.
pub fn global_child_call(child_present: Option<bool>) -> bool {
    match child_present { Some(true) => true, _ => false }
}
/// 0058aa00: fill first buffer, fill second from first, emit second.
pub fn two_step_output(mut first: impl FnMut(&str), mut second: impl FnMut(&str, &str), mut emit: impl FnMut(&str)) {
    first("buf1");
    second("buf1", "buf2");
    emit("buf2");
}
/// 0058f2a0: ensure global (init seam on miss), return values[row][column].size()-1 (wrapping).
pub fn vec_last_index(owner: Option<&[[[usize; 2]; 2]; 4]>, init: impl FnOnce() -> [[[usize; 2]; 2]; 4], row: usize, column: usize) -> usize {
    let table;
    let values = match owner { Some(v) => v, None => { table = init(); &table } };
    // each cell is [size, unused]; the body returns size()-1 (wrapping for size 0)
    values[row][column][0].wrapping_sub(1)
}
/// 00592370
pub fn axis_values(axis: i32, key: i32, value: f32, mut fetch: impl FnMut(i32, i32) -> f32, mut ensure: impl FnMut(), mut apply: impl FnMut(i32, [f32; 2])) -> [f32; 2] {
    let mut values = [0.0f32; 2];
    for i in 0..2 {
        if i == axis { values[i as usize] = value; } else { ensure(); values[i as usize] = fetch(i, key); }
    }
    ensure();
    apply(key, values);
    values
}
/// 0059ac40
pub fn read_or_release(mut read: impl FnMut(u32, Option<i32>) -> bool, key: u32, item: Option<i32>, mut release: impl FnMut(i32, i32)) {
    if !read(key, item) { if let Some(it) = item { release(it, 1); } }
}
/// 00599910
pub fn assign_slot(slot: &mut Option<i32>, object: Option<i32>) { *slot = object; }
/// 0058ab70: null begin -> 0 (the pointer itself), else end-begin.
pub fn array_len(begin_present: bool, len: usize) -> u32 { if !begin_present { 0 } else { len as u32 } }
/// 0059fd90 state ctor.
#[derive(Debug, PartialEq)]
pub struct StateCtor { pub unk00: i32, pub weight: f32, pub unk08: i32, pub unk0c: i32, pub first: [f32; 4], pub second: [f32; 4] }
pub fn state_ctor(weight_global: f32) -> StateCtor {
    StateCtor { unk00: 0, weight: weight_global, unk08: 0, unk0c: 0, first: [0.0, 0.0, 0.0, 0.0], second: [1.0, 0.0, 0.0, 0.0] }
}
/// 0058d890 ctor + member init, as an event log in body order.
pub fn member_ctor(alloc_size: usize) -> Vec<String> {
    let mut log = Vec::new();
    log.push("table:init".to_string());
    log.push(format!("alloc:{alloc_size}"));
    log.push("memset:0:148".to_string());
    log.push("flag:1".to_string());
    log.push("table:member".to_string());
    log.push("field18:268435456".to_string());
    log.push("field1c:268435456".to_string());
    log.push("field20:0".to_string());
    log
}
/// 0058ad40
pub fn stored_or_none(owner_present: bool, stored: Option<i32>) -> Option<i32> {
    if owner_present { stored } else { None }
}
