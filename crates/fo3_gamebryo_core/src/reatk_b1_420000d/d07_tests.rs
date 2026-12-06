// Tests for d07 (0x0043c730), written from the trace before implementation.
// Entry zeroes px, then the result, then py, under context tag 0x16.
// First pass: the first file passing the form-list check has its cell list
// probed in order; a hit sets px/py and the result, and the function returns
// at once (also when nothing hits). Second pass per file: skip missing or
// unopenable files; phase 1 scans headers for a group header with f0c == 0
// and f08 == the cell type (found, read via skip-record; other group headers
// read via skip-group; anything else via skip-record). Phase 2 walks headers
// again: a cell header resolves its form id through the master file and the
// cast (the result is still discarded unless found ends true), a record
// header reads subrecords: EDID reads the name buffer, and on a match the
// XCLC subrecord supplies px/py as two little-endian i32 (byte-swapped when
// the file flag is set); group headers dispatch on f0c (0 with a foreign f08
// loads that form and bails to the close step; 1/4/5 skip-record; 6
// skip-group; others bail). Every processed file is closed; the result is
// reset to 0 after any file that did not finish with found set.
use super::*;
use std::collections::VecDeque;

#[derive(Default)]
struct FakeFile {
    form_list: bool,
    open_ok: bool,
    headers: VecDeque<Option<HeaderRec>>,
    reads: VecDeque<bool>,
    subtypes: VecDeque<u32>,
    buffers: VecDeque<Vec<u8>>,
    swap: bool,
    remaining: u32,
    masters: Vec<(u32, Option<u32>)>,
    closed: bool,
}

impl SearchFile for FakeFile {
    fn form_list_check(&mut self) -> bool {
        self.form_list
    }
    fn open(&mut self) -> bool {
        self.open_ok
    }
    fn header(&mut self) -> Option<HeaderRec> {
        self.headers.pop_front().unwrap_or(None)
    }
    fn skip_record(&mut self) -> bool {
        self.reads.pop_front().unwrap_or(false)
    }
    fn skip_group(&mut self) -> bool {
        self.reads.pop_front().unwrap_or(false)
    }
    fn own_index(&mut self) -> u32 {
        0
    }
    fn master_for(&mut self, idx: u32) -> Option<u32> {
        self.masters
            .iter()
            .find(|(k, _)| *k == idx)
            .and_then(|(_, v)| *v)
    }
    fn read_subtype(&mut self) -> u32 {
        self.subtypes.pop_front().unwrap_or(0)
    }
    fn read_bytes(&mut self, _n: usize) -> Vec<u8> {
        self.buffers.pop_front().unwrap_or_default()
    }
    fn byte_swap_flag(&self) -> bool {
        self.swap
    }
    fn skip_sub(&mut self) -> bool {
        self.reads.pop_front().unwrap_or(false)
    }
    fn close(&mut self) {
        self.closed = true;
    }
    fn remaining(&self) -> u32 {
        self.remaining
    }
}

const GRUP: u32 = 100;
const CELL: u32 = 200;
const REC: u32 = 300;

fn seams() -> SearchSeams {
    SearchSeams {
        grup_type: GRUP,
        cell_type: CELL,
        record_type: REC,
        cell_items: Vec::new(),
        probe_cell: Box::new(move |_id, _name| None),
        form_by_id: Box::new(move |_id| 0),
        master_index: Box::new(move |_f| 0),
        cast_form: Box::new(move |_f| 0),
        load_form: Box::new(move |_id| {}),
        name_eq: Box::new(move |buf, name| {
            let s = String::from_utf8_lossy(buf);
            s.trim_end_matches('\0') == name
        }),
    }
}

#[test]
fn first_pass_hit_returns_immediately() {
    let mut files: Vec<Box<dyn SearchFile>> = vec![
        Box::new(FakeFile {
            form_list: true,
            ..Default::default()
        }),
        Box::new(FakeFile {
            form_list: true,
            ..Default::default()
        }),
    ];
    let mut s = seams();
    s.cell_items = vec![10, 11];
    s.probe_cell = Box::new(move |id, _name| if id == 11 { Some((3, 4)) } else { None });
    let mut events = Vec::new();
    let (r, px, py) = find_cell_by_name(&mut events, &mut s, "name", &mut files);
    assert_eq!((r, px, py), (11, 3, 4));
}

#[test]
fn first_pass_miss_still_returns() {
    let mut files: Vec<Box<dyn SearchFile>> = vec![Box::new(FakeFile {
        form_list: true,
        open_ok: true,
        ..Default::default()
    })];
    let mut s = seams();
    s.cell_items = vec![10];
    let mut events = Vec::new();
    let (r, px, py) = find_cell_by_name(&mut events, &mut s, "name", &mut files);
    assert_eq!((r, px, py), (0, 0, 0));
}

#[test]
fn second_pass_edid_xclc_sets_position() {
    let mut xclc = Vec::new();
    xclc.extend_from_slice(&7i32.to_le_bytes());
    xclc.extend_from_slice(&(-2i32).to_le_bytes());
    xclc.extend_from_slice(&0i32.to_le_bytes());
    let file = FakeFile {
        form_list: false,
        open_ok: true,
        headers: VecDeque::from(vec![
            Some(HeaderRec {
                ty: GRUP,
                f08: CELL,
                f0c: 0,
            }),
            None,
            Some(HeaderRec {
                ty: REC,
                f08: 0,
                f0c: 0,
            }),
            None,
        ]),
        reads: VecDeque::from(vec![true, true, true]),
        subtypes: VecDeque::from(vec![0x4449_4445, 0x434c_4358]),
        buffers: VecDeque::from(vec![b"TargetCell\0".to_vec(), xclc]),
        remaining: 10,
        ..Default::default()
    };
    let mut files: Vec<Box<dyn SearchFile>> = vec![Box::new(file)];
    let mut s = seams();
    let mut events = Vec::new();
    let (r, px, py) = find_cell_by_name(&mut events, &mut s, "TargetCell", &mut files);
    assert_eq!((r, px, py), (0, 7, -2));
}

#[test]
fn second_pass_cell_result_discarded_without_found() {
    let file = FakeFile {
        form_list: false,
        open_ok: true,
        headers: VecDeque::from(vec![
            Some(HeaderRec {
                ty: GRUP,
                f08: CELL,
                f0c: 0,
            }),
            None,
            Some(HeaderRec {
                ty: CELL,
                f08: 0,
                f0c: 0x0200_1234,
            }),
            None,
        ]),
        reads: VecDeque::from(vec![true, true]),
        masters: vec![(3, Some(9))],
        ..Default::default()
    };
    let mut files: Vec<Box<dyn SearchFile>> = vec![Box::new(file)];
    let mut s = seams();
    s.form_by_id = Box::new(move |id| {
        assert_eq!(id, 0x0500_1234);
        77
    });
    s.master_index = Box::new(move |f| {
        assert_eq!(f, 9);
        5
    });
    s.cast_form = Box::new(move |f| {
        assert_eq!(f, 77);
        66
    });
    let mut events = Vec::new();
    let (r, _, _) = find_cell_by_name(&mut events, &mut s, "name", &mut files);
    // The cell branch sets the result mid-loop, but the per-file tail resets
    // it to 0 because found never became true.
    assert_eq!(r, 0);
}
