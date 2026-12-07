//! Module m06: record bodies — a state reset, a record reset that
//! calls it, a forwarding call, a buffer-owner teardown, an array
//! build from a source record, a point writer, and two range copies.

use crate::{ev, Events, Point3};

// 0x00ba11c0 (callee of the record reset below, drafted in this lane
// because it was still unported): reset a state record: value -1,
// active false, index -1, flags 0, then the eleven int fields from
// 0x10 to 0x38 zeroed in order. Returns the record itself.
#[derive(Clone, Debug, PartialEq)]
pub struct StateRecord {
    pub active: bool,
    pub value: f32,
    pub index: i32,
    pub flags: u16,
    pub fields_10_38: [i32; 11],
}

impl Default for StateRecord {
    fn default() -> Self {
        Self {
            active: true,
            value: 0.0,
            index: 0,
            flags: 0xffff,
            fields_10_38: [1; 11],
        }
    }
}

pub fn reset_state(rec: &mut StateRecord) {
    rec.value = -1.0;
    rec.active = false;
    rec.index = -1;
    rec.flags = 0;
    for f in rec.fields_10_38.iter_mut() {
        *f = 0;
    }
}

// 0x00bb2ba0: reset an object: the global reset call runs first (the
// callee at 0x00ba11c0 in its free-function form — a seam here; the
// same address's member-form body is drafted above), then the byte
// at 0x3c and the int at 0x40 are zeroed, and the object returns
// itself (its identity id).
pub struct ResetObject {
    pub id: u32,
    pub byte_3c: u8,
    pub field_40: i32,
}

pub fn reset_object(obj: &mut ResetObject, events: &mut Events) -> u32 {
    ev(events, "reset_state_call");
    obj.byte_3c = 0;
    obj.field_40 = 0;
    obj.id
}

// 0x00bb98e0: forward to the insertion callee (already drafted by an
// earlier lane) with (a, b read as unsigned, this, b reinterpreted
// as a pointer) — the second and fourth arguments carry the same
// numeric value in different forms.
pub fn forward_insert(this_id: u32, a: u32, b: u32, events: &mut Events) {
    ev(events, &format!("forward:{a},{b},{this_id},{b}"));
}

// 0x00bb2bc0: tear down a buffer owner: delete the eleven arrays in
// the original's exact order (offsets 0x10, 0x14, 0x18, 0x24, 0x28,
// 0x2c, 0x30, 0x1c, 0x20, 0x34, 0x38), zero them in the same order,
// then delete the array at 0x40, zero it, and run the base reset
// callee (already drafted by an earlier lane).
#[derive(Default)]
pub struct BufferOwner {
    pub buffer_10: Option<u32>,
    pub buffer_14: Option<u32>,
    pub buffer_18: Option<u32>,
    pub buffer_1c: Option<u32>,
    pub buffer_20: Option<u32>,
    pub buffer_24: Option<u32>,
    pub buffer_28: Option<u32>,
    pub buffer_2c: Option<u32>,
    pub buffer_30: Option<u32>,
    pub buffer_34: Option<u32>,
    pub buffer_38: Option<u32>,
    pub buffer_40: Option<u32>,
}

pub fn teardown_buffers(owner: &mut BufferOwner, events: &mut Events) {
    // Buffer ids collected in the original's delete order.
    let ids: [Option<u32>; 11] = [
        owner.buffer_10,
        owner.buffer_14,
        owner.buffer_18,
        owner.buffer_24,
        owner.buffer_28,
        owner.buffer_2c,
        owner.buffer_30,
        owner.buffer_1c,
        owner.buffer_20,
        owner.buffer_34,
        owner.buffer_38,
    ];
    let names = ["10", "14", "18", "24", "28", "2c", "30", "1c", "20", "34", "38"];
    for (name, id) in names.iter().zip(ids.iter()) {
        ev(events, &format!("delete_array:{name}:{}", id.unwrap_or(0)));
    }
    owner.buffer_10 = None;
    owner.buffer_14 = None;
    owner.buffer_18 = None;
    owner.buffer_24 = None;
    owner.buffer_28 = None;
    owner.buffer_2c = None;
    owner.buffer_30 = None;
    owner.buffer_1c = None;
    owner.buffer_20 = None;
    owner.buffer_34 = None;
    owner.buffer_38 = None;
    ev(
        events,
        &format!("delete_array:40:{}", owner.buffer_40.unwrap_or(0)),
    );
    owner.buffer_40 = None;
    ev(events, "base_reset");
}

// 0x00bb3d00: build an owner's arrays from a source record: four
// scalar fields copy (0x38 as unsigned short, then 0x4c, 0x44, 0x48),
// the element count becomes the unsigned-short field at 0x1c, two
// point arrays are allocated and filled from each element's points
// at 0x48 and 0x30 respectively, a float array of
// field_38 * count * 32 is allocated, and the build callee (already
// drafted by an earlier lane) runs with the two arguments.
pub struct SourceRecord {
    pub field_38: u16,
    pub field_44: i32,
    pub field_48: i32,
    pub field_4c: i32,
    pub elements: Vec<(Point3, Point3)>, // (point at 0x48, point at 0x30)
}

#[derive(Default)]
pub struct BuiltOwner {
    pub field_08: u16,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub count_1c: u16,
    pub points_20: Vec<Point3>,
    pub points_24: Vec<Point3>,
    pub floats_18: Vec<f32>,
}

pub fn build_from_source(
    owner: &mut BuiltOwner,
    src: &SourceRecord,
    a: i32,
    b: i32,
    events: &mut Events,
) {
    owner.field_08 = src.field_38;
    owner.field_0c = src.field_4c;
    owner.field_10 = src.field_44;
    owner.field_14 = src.field_48;
    owner.count_1c = src.elements.len() as u16;
    owner.points_20 = src.elements.iter().map(|e| e.0).collect();
    owner.points_24 = src.elements.iter().map(|e| e.1).collect();
    let n = (owner.field_08 as usize) * (owner.count_1c as usize) * 32;
    ev(events, &format!("alloc_floats:{n}"));
    owner.floats_18 = vec![0.0; n];
    ev(events, &format!("build:{a},{b}"));
}

// 0x00bb0ce0: write one point: a local copy of the source point is
// made, and its x, y, z are handed to the writer callee in order
// (cross-file seam; one event per component).
pub fn write_point(source: &Point3, events: &mut Events) {
    let local = *source;
    ev(events, &format!("write_float:{}", local.x));
    ev(events, &format!("write_float:{}", local.y));
    ev(events, &format!("write_float:{}", local.z));
}

// 0x00bb50f0: copy a range of 0x38-byte records (14 words each) to
// an output address. The output address advances per record whether
// or not it is null; stores happen only for a non-null output. The
// result is the final output position, expressed here as a record
// count.
pub type Record14 = [u32; 14];

pub fn copy_range(first: &[Record14], out: Option<&mut Vec<Record14>>) -> usize {
    let mut written = 0usize;
    let mut out = out;
    for rec in first {
        if let Some(o) = out.as_deref_mut() {
            o.push(*rec);
        }
        written += 1;
    }
    written
}

// 0x00bb5f90: copy a range of 0x2c-byte elements (seven words plus
// four floats) backwards: from the last source element down to the
// first, each destination slot (also walking backwards) receives the
// word part through the copy callee (cross-file seam, arguments
// (source, 0, -1)) and then the four floats by direct assignment in
// offset order. Returns the final destination index — the first
// written slot.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Elem2c {
    pub words: [i32; 7],
    pub floats: [f32; 4],
}

pub fn copy_reverse(first: &[Elem2c], dest: &mut [Elem2c], events: &mut Events) -> usize {
    if first.is_empty() {
        return dest.len();
    }
    let mut li = first.len();
    let mut di = dest.len();
    loop {
        li -= 1;
        di -= 1;
        ev(events, &format!("copy_elem:{li}->{di}"));
        dest[di].words = first[li].words;
        dest[di].floats = first[li].floats;
        if li == 0 {
            break;
        }
    }
    di
}
