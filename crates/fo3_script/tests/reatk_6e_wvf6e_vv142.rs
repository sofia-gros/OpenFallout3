use std::cell::RefCell;
use std::rc::Rc;
use fo3_script::reatk_6e_wvf6e::m01::*;
use fo3_script::reatk_6e_wvf6e::m02::*;
use fo3_script::reatk_6e_wvf6e::m04::{initialise_collection, renderer_enable_sequence};
use fo3_script::reatk_6e_wvf6e::m05::*;
use fo3_script::reatk_6e_wvf6e::m06::*;

#[derive(Default)]
struct EvLog(Vec<String>);
impl fo3_script::reatk_6e_wvf6e::m04::Events for EvLog {
    fn record(&mut self, e: &'static str) { self.0.push(e.to_string()); }
    fn record_value(&mut self, e: &'static str, v: i64) { self.0.push(format!("{e}:{v}")); }
}
impl fo3_script::reatk_6e_wvf6e::m06::Events for EvLog {
    fn record(&mut self, e: &'static str) { self.0.push(e.to_string()); }
    fn record_value(&mut self, e: &'static str, v: i64) { self.0.push(format!("{e}:{v}")); }
}

// 006e0960: buffer is constructed, init seam runs with (source,total,start),
// and the source pointer is cleared.
#[test]
fn vv142_create_buffer_constructs_and_clears_source() {
    let bytes = [7u8, 1, 2, 3];
    let mut source = Some(&bytes[..]);
    let init_args = Rc::new(RefCell::new((0u32, 0u32)));
    let ia = init_args.clone();
    let out = create_buffer(&mut source, 42, &mut |_| (2, 10), &mut |_, t, s| *ia.borrow_mut() = (t, s));
    assert_eq!((out.form_id, out.kind, out.total, out.start), (42, 7, 13, 3));
    assert_eq!(*init_args.borrow(), (13, 3));
    assert!(source.is_none());
}

// 006e0e30: the store lands in entries[index] through the sink.
struct Sink;
impl EntrySink for Sink {
    fn store(&mut self, _k: u32, _v: &[u8]) { panic!("store without entry must not be used"); }
    fn store_at(&mut self, entry: &mut Vec<u8>, key: u32, value: &[u8]) {
        assert_eq!(key, 5);
        entry.clear();
        entry.extend_from_slice(value);
    }
}
struct Stream;
impl ReadStream for Stream {
    fn read_raw(&mut self, _o: &mut [u8]) {}
    fn read_value(&mut self, _o: &mut [u8]) {}
    fn read_length(&mut self) -> u32 { 0 }
    fn read_byte(&mut self) -> u8 { 0 }
    fn get_key(&mut self) -> u32 { 5 }
    fn remaining(&self) -> &[u8] { &[] }
    fn position(&self) -> usize { 0 }
    fn advance(&mut self, _by: usize) {}
}
#[test]
fn vv142_store_stream_value_writes_into_indexed_entry() {
    let mut entries = vec![vec![1u8], vec![2u8], vec![3u8]];
    let mut stream = Stream;
    let mut sink = Sink;
    store_stream_value(&mut entries, 1, &mut stream, 0, &mut |_| Some(vec![9u8, 8]), &mut sink);
    assert_eq!(entries, vec![vec![1u8], vec![9u8, 8], vec![3u8]]);
}

// 006e1360: kind is a 2-bit field packed into data[7] high bits.
#[test]
fn vv142_write_form_record_packs_kind_into_byte7() {
    let mut rec = FormRecord { form: 3, data: [0, 0, 0, 0, 0, 0, 0, 0x2a, 0], kind: 0 };
    let written = Rc::new(RefCell::new([0u8; 9]));
    let w = written.clone();
    write_form_record(&mut rec, &mut |d| w.borrow_mut().copy_from_slice(d), &mut |_| 0x105, &mut |_, _| {}, &mut |_| {});
    assert_eq!(rec.kind, 1);
    assert_eq!(written.borrow()[7], 0x2a | 0x40);
}

// 006e1590: the size is read from the file first (4-byte read seam).
#[test]
fn vv142_sized_buffer_read_request_reads_size_first() {
    let mut calls = 0;
    let r = sized_buffer_read_request(&mut || { calls += 1; 5 }, true, 0);
    assert_eq!(calls, 1);
    assert_eq!(r, Some(ReadRequest::Discard(5)));
}

// 006e1970: assignment returns `this` (self id), not the input.
#[test]
fn vv142_assign_value_cell_returns_this() {
    let mut cell = None;
    assert_eq!(assign_value_cell(&mut cell, 77, 5), 77);
    assert_eq!(cell, Some(5));
}

// 006e23e0: flag06 is re-read after the two calls, so a flag that flips
// during enable suppresses the second branch.
#[test]
fn vv142_renderer_enable_sequence_rereads_flag() {
    let state = Rc::new(RefCell::new(false));
    let st = state.clone();
    let mut flag = move || { let v = *st.borrow(); *st.borrow_mut() = true; v };
    let mut global = false;
    let mut ev = EvLog::default();
    renderer_enable_sequence(&mut flag, &mut global, &mut ev);
    assert_eq!(ev.0, vec!["enable".to_string(), "post_mode:12290".to_string()]);
    assert!(global);
}

// 006e2840: derived value is computed in double and stored into the fifth
// member's field; all six lookups are stored; count zeroed.
// Binary: fld DWORD [ecx+0x24]; fdiv QWORD ds:0xdd2740 (.rdata offset
// 0x9d1140, LE 0000000000003840 = 24.0 f64); fadd/fstp DWORD [eax+0x24].
#[test]
fn vv142_initialise_collection_stores_double_result() {
    let mut members = [0u32; 6];
    let mut values = vec![0.0f32; 6];
    values[3] = 36.0;
    values[4] = 0.25;
    let mut count = 9;
    initialise_collection(&mut |k| k - 0x35, &mut members, &mut values, &mut count);
    assert_eq!(members, [0, 1, 2, 3, 4, 5]);
    assert_eq!(values[4], (36.0f64 / 24.0 + 0.25f64) as f32);
    assert_eq!(count, 0);
}

// 006e2b00: multiplication and floor happen in double, then back to float.
// Binary: fmul QWORD ds:0xdd2740 (24.0 f64), fstp QWORD, call floor.
#[test]
fn vv142_query_unsigned_value_scaled_uses_double() {
    assert_eq!(query_unsigned_value_scaled(Some(2.5)), 60);
    assert_eq!(query_unsigned_value_scaled(None), 24);
}

// 006e2c90: the formatted string "%02d.%02d.%02d" is produced.
#[test]
fn vv142_date_parts_formats_string() {
    assert_eq!(date_parts(Some(2077.0), Some(9.0), Some(3.0), 2000.0, 1.0), "10.03.77");
    assert_eq!(date_parts(None, None, None, 2001.0, 2.0), "08.02.01");
}

// 006e4430: the extra condition term key_query(0x3e9, 0) gates the last step.
#[test]
fn vv142_scene_update_sequence_checks_key_query() {
    let mut ev = EvLog::default();
    scene_update_sequence(true, false, false, true, false, None, &mut |code, arg| {
        assert_eq!((code, arg), (0x3e9, 0));
        true
    }, &mut ev);
    assert_eq!(ev.0, vec!["scene_scaled".to_string()]);
    let mut ev2 = EvLog::default();
    scene_update_sequence(true, false, false, true, false, None, &mut |_, _| false, &mut ev2);
    assert_eq!(ev2.0, vec!["scene_scaled".to_string(), "scene_last".to_string()]);
}

// 006e4f40: the constructed object's identity is assigned to the global.
#[test]
fn vv142_replace_stream_object_assigns_global() {
    let mut ev = EvLog::default();
    let mut global = 0u32;
    let r = replace_stream_object(true, &mut |n| { assert_eq!(n, 0x1c04); true }, &mut |_| 55, "path", &mut global, &mut ev);
    assert_eq!(r, 55);
    assert_eq!(global, 55);
    let mut global2 = 99u32;
    let r2 = replace_stream_object(false, &mut |_| false, &mut |_| 55, "path", &mut global2, &mut ev);
    assert_eq!(r2, 0);
    assert_eq!(global2, 0);
}

// 006f0600: the returned tuple carries owned = 0 as its fifth element.
#[test]
fn vv142_construct_seen_data_includes_owned_zero() {
    let (seen, first, second, table, owned) = construct_seen_data(3, 4);
    assert_eq!(seen, [0; 8]);
    assert_eq!((first, second, table, owned), (3, 4, true, 0));
}

// 006f0930: count is obtained by the buffer count seam (input-consuming
// read), not supplied by the caller.
#[test]
fn vv142_load_item_chain_reads_count_from_buffer() {
    let mut reads = 0usize;
    let mut allocs = 0usize;
    load_item_chain(&mut || 2, &mut |_| reads += 1, &mut || allocs += 1);
    assert_eq!(reads, 6);
    assert_eq!(allocs, 1);
}
