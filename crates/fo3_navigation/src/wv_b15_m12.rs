//! Twelfth group of the 005e0000 block: the control body, the
//! element insert, the pointer assign variant, the map serialize,
//! and the form toggle.

use crate::wv_b15_m1::ArrayHeader;
use crate::wv_b15_m2::grow_slot_a;
use crate::wv_b15_m3::assign_smart_pointer;

/// State for the control body.
#[derive(Default)]
pub struct ControlState {
    pub count: u32,
    pub field18: i32,
    pub current: i32,
    pub flag40: bool,
}

/// 0x005f0eb0: the control body: the find seam (the 0x005eacb0 body)
/// fills first/last. On a miss, an empty state returns 0; otherwise
/// the reset-all seam runs and the result is 1. With elements: the
/// current index must be below last; the field takes the index
/// argument; a temp object is constructed against the element
/// (event) and applied (event; the temp is destroyed right after);
/// the count is read, nodes are reset through the seam, the current
/// takes last, and the control flag sets; the process seam failing
/// or the state flag set returns -1; the list resets once more.
/// With no elements the finish seam gates -1. Success returns 2.
pub fn control_body(
    state: &mut ControlState,
    ctl_flag: &mut bool,
    index: i32,
    find: &dyn Fn(&mut i32, &mut i32) -> bool,
    process: &dyn Fn() -> bool,
    finish: &dyn Fn() -> bool,
    events: &mut Vec<(&'static str, i32)>,
) -> i32 {
    let mut first = -1;
    let mut last = -1;
    if !find(&mut first, &mut last) {
        if state.count == 0 {
            return 0;
        }
        events.push(("reset_all", 0));
        return 1;
    }
    let _ = first;
    if state.count > 0 {
        let cur = state.current;
        if cur >= last {
            return 0;
        }
        state.field18 = index;
        events.push(("construct_temp", index));
        events.push(("apply_temp", index));
        events.push(("destroy_temp", index));
        let n = state.count;
        events.push(("reset_nodes", n as i32 - 1));
        state.current = last;
        *ctl_flag = true;
        if !process() {
            return -1;
        }
        if state.flag40 {
            return -1;
        }
        events.push(("reset_list", n as i32 - 1));
    } else if !finish() {
        return -1;
    }
    2
}

/// An element array for the insert body.
#[derive(Default)]
pub struct ElemInsertArray {
    pub data: Vec<i32>,
    pub capacity: u32,
}

/// 0x005f42a0: inserts an element: at the end, the grow body
/// (0x005f2550 trace) yields the slot, the element is constructed
/// there (event) and copy-assigned (event). In the middle, a full
/// array reallocates (allocate seam; head copy, construct, tail
/// copy, free — events), otherwise the tail shifts and the slot is
/// constructed in place; the count grows and the copy-assign runs.
pub fn insert_element(
    array: &mut ElemInsertArray,
    index: u32,
    item: i32,
    events: &mut Vec<(&'static str, u32)>,
) {
    let count = array.data.len() as u32;
    if index == count {
        let mut header = ArrayHeader {
            data: None,
            size: count,
            capacity: array.capacity,
        };
        let slot = grow_slot_a(&mut header, events);
        array.capacity = header.capacity;
        events.push(("construct", slot));
        array.data.push(item);
        events.push(("copy_assign", slot));
        return;
    }
    if count == array.capacity {
        let new_cap = if array.capacity > 0x400 {
            array.capacity + 0x400
        } else {
            array.capacity * 2
        };
        events.push(("allocate", new_cap));
        events.push(("copy_head", index));
        events.push(("construct", index));
        events.push(("copy_tail", count - index));
        events.push(("free_old", 0));
        array.capacity = new_cap;
    } else {
        events.push(("shift_tail", count - index));
        events.push(("construct", index));
    }
    array.data.insert(index as usize, item);
    events.push(("copy_assign", index));
}

/// 0x005f1490: the pointer-assign trace of 0x005f1300 (see m3) on a
/// plain integer slot (0 = empty).
pub fn assign_pointer_value(
    slot: &mut i32,
    new_value: i32,
    counts: &mut [i32],
    index_of: &dyn Fn(i32) -> usize,
    events: &mut Vec<(&'static str, usize)>,
) {
    let mut opt_slot = if *slot == 0 { None } else { Some(index_of(*slot)) };
    let opt_new = if new_value == 0 { None } else { Some(index_of(new_value)) };
    assign_smart_pointer(&mut opt_slot, opt_new, counts, events);
    *slot = new_value;
}

/// One map value for the serialize body.
pub struct SerValue {
    pub id: Option<u32>,
    pub items: Vec<u64>,
}

/// 0x005fe1c0: serializes the map: the stream start is taken; each
/// present value writes its key and its id (0 when the id pointer is
/// absent) through the id seam, its count through the count seam,
/// and each item through the item serialize seam; the entry count
/// is backpatched through the patch seam; three fields are written
/// (4 bytes each); the member serialize seam runs.
pub fn serialize_map(
    values: &[Option<(u32, SerValue)>],
    events: &mut Vec<(&'static str, u32)>,
) {
    events.push(("start", 0));
    let mut count = 0u32;
    for value in values {
        if let Some((key, v)) = value {
            events.push(("write_id", *key));
            events.push(("write_id", v.id.unwrap_or(0)));
            events.push(("write_count", v.items.len() as u32));
            for item in &v.items {
                events.push(("write_item", *item as u32));
            }
            count += 1;
        }
    }
    events.push(("patch_count", count));
    events.push(("write", 4));
    events.push(("write", 4));
    events.push(("write", 4));
    events.push(("serialize_member", 0));
}

/// A byte buffer for the form toggle.
#[derive(Default)]
pub struct ToggleBuffer {
    pub data: Vec<i8>,
}

/// 0x005feb30: toggles the form in the buffer: when the entry's
/// busy bit (bit 4) is clear, the resolve seam yields the resource;
/// its list (through the list seam) drives two modes. With a
/// nonzero kind: enabling returns true at once; disabling clears
/// the kind, resizes the buffer to the list count through the
/// resize seam (the 0x005fe850 body), and fills each slot with -1
/// where the id matches the form's and 1 elsewhere. With a zero
/// kind: a count mismatch returns false; the first matching id
/// sets its slot to 1 when enabling and -1 when disabling and
/// returns true. The resource is released on scope exit (event)
/// whenever it was acquired.
pub fn toggle_form(
    kind: &mut u8,
    buffer: &mut ToggleBuffer,
    entry_flags: u32,
    form_id: u16,
    enable: bool,
    resolve: &dyn Fn() -> Option<u64>,
    list_of: &dyn Fn(u64) -> Vec<u16>,
    events: &mut Vec<&'static str>,
) -> bool {
    let mut result = false;
    let mut acquired = false;
    if ((entry_flags >> 4) as u8) & 1 == 0 {
        let resource = resolve();
        if let Some(res) = resource {
            acquired = true;
            let list = list_of(res);
            if *kind != 0 {
                if enable {
                    result = true;
                } else {
                    *kind = 0;
                    events.push("resize_buffer");
                    buffer.data = vec![0; list.len()];
                    for (i, id) in list.iter().enumerate() {
                        buffer.data[i] = if *id == form_id { -1 } else { 1 };
                    }
                    result = true;
                }
            } else if list.len() != buffer.data.len() {
                result = false;
            } else {
                for (i, id) in list.iter().enumerate() {
                    if *id == form_id {
                        buffer.data[i] = if enable { 1 } else { -1 };
                        result = true;
                        break;
                    }
                }
            }
        }
    }
    if acquired {
        events.push("release_resource");
    }
    result
}
