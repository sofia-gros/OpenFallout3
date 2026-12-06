//! Tests for module group G. Expectations derived from the canon traces
//! (see MAPPING.md derivation table) before any test run.
use crate::reatk_b1_5a0000::measured_g_005b0340::*;
use std::collections::VecDeque;

#[derive(Default)]
struct StreamRec {
    has: VecDeque<bool>,
    tag: u32,
    count: u16,
    cursors: VecDeque<u32>,
    header: Option<(u32, u8, i32)>,
    reports: Vec<(u32, u32, u32)>,
}
impl StreamVerifySeams for StreamRec {
    fn stream_has_data(&mut self) -> bool { self.has.pop_front().unwrap_or(false) }
    fn read_u32(&mut self) -> u32 { self.tag }
    fn read_u16(&mut self) -> u16 { self.count }
    fn cursor(&mut self) -> u32 { self.cursors.pop_front().unwrap_or(0) }
    fn header(&mut self) -> Option<(u32, u8, i32)> { self.header }
    fn form_name(&mut self, _f: usize) -> u32 { 42 }
    fn form_by_id(&mut self, _id: u32) -> usize { 7 }
    fn manager_version(&mut self) -> u8 { 3 }
    fn report(&mut self, variant: u32, line: u32, diff: u32, _f: u32, _n: u32, _v: u32, _s: i32) {
        self.reports.push((variant, line, diff));
    }
}

#[test]
fn stream_verify_cases() {
    // no data at all -> true, no reports
    let mut rec = StreamRec { has: [false, false].into_iter().collect(), ..Default::default() };
    assert!(verify_stream_block(&mut rec));
    assert!(rec.reports.is_empty());
    // tag matches, cursor equal -> no reports
    let mut rec = StreamRec {
        has: [true, true].into_iter().collect(),
        tag: 0x424c4f4b,
        count: 10,
        cursors: [100, 110].into_iter().collect(),
        header: Some((55, 1, 200)),
        ..Default::default()
    };
    assert!(verify_stream_block(&mut rec));
    assert!(rec.reports.is_empty());
    // tag mismatch with header -> variant 0 line 1932; cursor over by 5 -> variant 1
    let mut rec = StreamRec {
        has: [true, true].into_iter().collect(),
        tag: 0x1234,
        count: 10,
        cursors: [100, 115].into_iter().collect(),
        header: Some((55, 1, 200)),
        ..Default::default()
    };
    assert!(verify_stream_block(&mut rec));
    assert_eq!(rec.reports, vec![(0, 1932, 0), (1, 2104, 5)]);
    // cursor under by 4, no header -> variant 4
    let mut rec = StreamRec {
        has: [true, true].into_iter().collect(),
        tag: 0x424c4f4b,
        count: 10,
        cursors: [100, 106].into_iter().collect(),
        header: None,
        ..Default::default()
    };
    assert!(verify_stream_block(&mut rec));
    assert_eq!(rec.reports, vec![(4, 2104, 4)]);
}
