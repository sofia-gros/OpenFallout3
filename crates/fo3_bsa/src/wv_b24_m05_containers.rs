//! Module m05: container bodies — a vector range-construction guard,
//! a weighted-object constructor, a nested list clear, an
//! apply-to-last-element body, and a vector push-back.

use crate::{ev, Events};

// 0x00babba0: guard and set up construction of the storage's free
// range. The end pointer is read once; two range checks follow (the
// second re-reads the last pointer) and each failure goes to the
// invalid-range handler (cross-file seam; it does not return in the
// original, so the draft stops there too). The count is the pointer
// difference end - last, and the construction callee (already drafted
// by an earlier lane) receives the zero flag byte as an int.
#[derive(Clone, Copy, Default)]
pub struct VectorStorage {
    pub first: i32,
    pub last: i32,
    pub end: i32,
}

pub fn construct_free_range(storage: &VectorStorage, events: &mut Events) {
    let end = storage.end;
    if storage.last > end {
        ev(events, "range_fail");
        return;
    }
    let last = storage.last;
    if last > storage.end {
        ev(events, "range_fail");
        return;
    }
    let count = end - last;
    ev(events, &format!("construct_range:{last},{end},{count},0"));
}

// 0x00babd50: weighted-object constructor. Members initialize in
// declaration order: owner, weight 0, the first vector, field 0x18 =
// 0, index 0x1c = -1, field 0x20 = 0 (short), index 0x24 = -1, fields
// 0x28 and 0x2c = 0.0, then the second vector.
pub struct WeightedObject {
    pub owner: u32,
    pub weight: f32,
    pub first: Vec<i32>,
    pub field_18: i32,
    pub index_1c: i32,
    pub field_20: i16,
    pub index_24: i32,
    pub field_28: f32,
    pub field_2c: f32,
    pub second: Vec<i32>,
}

pub fn construct_weighted(owner: u32, events: &mut Events) -> WeightedObject {
    ev(events, "init:owner");
    ev(events, "init:weight=0");
    ev(events, "vec_ctor:first");
    ev(events, "init:18=0");
    ev(events, "init:1c=-1");
    ev(events, "init:20=0");
    ev(events, "init:24=-1");
    ev(events, "init:28=0");
    ev(events, "init:2c=0");
    ev(events, "vec_ctor:second");
    WeightedObject {
        owner,
        weight: 0.0,
        first: Vec::new(),
        field_18: 0,
        index_1c: -1,
        field_20: 0,
        index_24: -1,
        field_28: 0.0,
        field_2c: 0.0,
        second: Vec::new(),
    }
}

// 0x00bb1100: clear an owner's nested item lists: for each inner list
// in order, delete each item in order and zero its slot, clear the
// inner list, and finally clear the outer list. Deleting a null item
// has no effect in the original and records no event.
pub fn clear_nested_lists(lists: &mut Vec<Vec<Option<u32>>>, events: &mut Events) {
    for (i, inner) in lists.iter_mut().enumerate() {
        for item in inner.iter_mut() {
            if let Some(id) = *item {
                ev(events, &format!("delete:{id}"));
                *item = None;
            }
        }
        inner.clear();
        ev(events, &format!("clear_inner:{i}"));
    }
    lists.clear();
    ev(events, "clear_outer");
}

// 0x00bb71d0: apply an argument block to the owner's last element.
// The block is assembled field by field (three ints, a 36-byte block,
// a float, an int), the size is read, and the element at size-1 is
// fetched through the checked accessor: an out-of-range index goes
// to the invalid-range handler (it does not return in the original).
// The element-apply callee is a seam: note the address also carries
// an unrelated vector body elsewhere in the canon file; the call
// here is the element application declared in this body.
#[derive(Clone, Copy, Default)]
pub struct ApplyArgs {
    pub a00: i32,
    pub a04: i32,
    pub a08: i32,
    pub block: [i32; 9],
    pub f30: f32,
    pub a34: i32,
}

pub fn apply_to_last(
    element_count: usize,
    a0: i32,
    a1: i32,
    a2: i32,
    block: [i32; 9],
    f: f32,
    a13: i32,
    events: &mut Events,
) {
    let args = ApplyArgs {
        a00: a0,
        a04: a1,
        a08: a2,
        block,
        f30: f,
        a34: a13,
    };
    let _ = args;
    ev(events, "size");
    let index = element_count.wrapping_sub(1);
    ev(events, &format!("at:{index}"));
    if index >= element_count {
        ev(events, "range_fail");
        return;
    }
    ev(events, &format!("apply:{index},{a0},{a1},{a2},{f},{a13}"));
}

// 0x00bb6ab0: vector push-back. With spare capacity the new element
// is constructed in place at the end (construction callee seam) and
// the last pointer advances by one. Otherwise the range is checked
// (first past last fails through the handler) and the insert callee
// (seam) appends at the end. Returns the new size.
pub struct PushVec {
    pub size: usize,
    pub capacity: usize,
    /// Whether the storage's first pointer is past its last pointer.
    pub first_after_last: bool,
}

pub fn push_back(vec: &mut PushVec, value: u32, events: &mut Events) {
    if vec.size < vec.capacity {
        ev(events, &format!("construct_at_end:{value}"));
        vec.size += 1;
    } else {
        if vec.first_after_last {
            ev(events, "range_fail");
            return;
        }
        ev(events, &format!("insert_at_end:{value}"));
        vec.size += 1;
    }
}
