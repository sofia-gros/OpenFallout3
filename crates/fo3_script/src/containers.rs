// Container cleanup / removal rows (canon f3blk_005e0000_o2.cpp and
// f3blk_00600000_o2.cpp). The per-element reset (canon 0x00600960,
// landed in wave A6) is a named seam: `reset` is called once per
// element, in storage order. Storage release is a named seam too.

pub struct Container {
    pub elements: Vec<u64>,
    pub capacity: u32,
    pub has_storage: bool,
}

// Shared trace of 0x005eb290 and 0x005eb3e0 (identical bodies):
// if storage: reset each element (count iterations); if release:
// free storage, storage=None, capacity=0; count=0 (inside the
// storage check only).
pub fn cleanup_container(c: &mut Container, release: bool, reset: &mut dyn FnMut(u64), free: &mut dyn FnMut(&[u64])) {
    if c.has_storage {
        let snapshot = c.elements.clone();
        for e in &snapshot { reset(*e); }
        if release {
            free(&snapshot);
            c.has_storage = false;
            c.capacity = 0;
        }
        c.elements.clear();
    }
}

// 0x005ec100: owner array clear (always releases) + two owner fields
// at +0x18/+0x1c set to -1 afterwards, unconditionally.
pub struct OwnerArray {
    pub array: Container,
    pub field18: i32,
    pub field1c: i32,
}
pub fn clear_owner_array(o: &mut OwnerArray, reset: &mut dyn FnMut(u64), free: &mut dyn FnMut(&[u64])) {
    if o.array.has_storage {
        let snapshot = o.array.elements.clone();
        for e in &snapshot { reset(*e); }
        free(&snapshot);
        o.array.has_storage = false;
        o.array.capacity = 0;
        o.array.elements.clear();
    }
    o.field18 = -1;
    o.field1c = -1;
}

// 0x006060b0: the array vtable pointer is first overwritten with the
// fixed table (modelled as `table_id := FIXED_TABLE_ID`), then the
// same cleanup trace with unconditional release.
pub const FIXED_TABLE_ID: u32 = 0x00e02718;
pub struct Array6060 { pub table_id: u32, pub array: Container }
pub fn cleanup_array_6060(a: &mut Array6060, reset: &mut dyn FnMut(u64), free: &mut dyn FnMut(&[u64])) {
    a.table_id = FIXED_TABLE_ID;
    if a.array.has_storage {
        let snapshot = a.array.elements.clone();
        for e in &snapshot { reset(*e); }
        free(&snapshot);
        a.array.has_storage = false;
        a.array.capacity = 0;
        a.array.elements.clear();
    }
}

// 0x005eb2f0: remove element at `index` (precondition index < len).
// `move_elems` seam records canon's block-move call arguments;
// `alloc` seam returns the new capacity decision's storage marker.
// Canon trace:
//   if shrink:
//     if cap > 0x400 { if len <= cap.wrapping_sub(0x800) { resize } }
//     else if len <= cap/4 { resize }
//   normal: reset(elem[index]); move(index, index+1, len-index-1); len-=1
//   resize: newcap = cap>0x800 ? cap-0x400 : cap/2;
//           copy prefix [0..index]; reset(elem[index]);
//           copy suffix starting at index+1 (canon count arg len-1,
//           recorded on the seam; the defined content is the
//           len-1-index suffix elements); free old; len-=1;
//           storage=new; cap=newcap
#[derive(Clone, Debug, PartialEq)]
pub enum RemoveEvent {
    Reset(u64),
    Move { dst: usize, src: usize, count: usize },
    Alloc { capacity: u32 },
    Free,
}
pub fn remove_at(
    c: &mut Container,
    index: usize,
    shrink: bool,
    events: &mut Vec<RemoveEvent>,
) {
    let len = c.elements.len() as u32;
    let cap = c.capacity;
    let mut resize = false;
    if shrink {
        if cap > 0x400 {
            if len <= cap.wrapping_sub(0x800) { resize = true; }
        } else if len <= cap / 4 {
            resize = true;
        }
    }
    if !resize {
        events.push(RemoveEvent::Reset(c.elements[index]));
        events.push(RemoveEvent::Move { dst: index, src: index + 1, count: (len as usize) - index - 1 });
        c.elements.remove(index);
        return;
    }
    let newcap = if cap > 0x800 { cap - 0x400 } else { cap / 2 };
    events.push(RemoveEvent::Alloc { capacity: newcap });
    events.push(RemoveEvent::Reset(c.elements[index]));
    events.push(RemoveEvent::Move { dst: index, src: index + 1, count: (len as usize) - 1 });
    events.push(RemoveEvent::Free);
    c.elements.remove(index);
    c.capacity = newcap;
}
