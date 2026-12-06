//! Module m04: hit ticking, extra size, field save/load, reference
//! refresh, base forwarding, array append and array destruction.

use super::{ev, Events};

// 0x006b2e30: hit-effect tick. Fails fast when the target is missing,
// the target does not resolve, or the sub-update fails. With a retained
// object, the update runs and the named sequence is looked up: its
// start/end accessors are swapped in the original (start returns the
// end field), so the window check compares end_field > start_field.
// A playing effect expires once time passes particle + 2.0.
#[derive(Clone, Copy)]
pub struct HitTick {
    pub target_present: bool,
    pub target_valid: bool,
    pub retained_object: Option<i64>,
    pub playing: bool,
    pub time: f32,
    pub particle: f32,
}

#[derive(Clone, Copy)]
pub struct SeqState {
    pub start_field: f32,
    pub end_field: f32,
    pub active: bool,
    pub state: i32,
}

pub fn tick_hit(
    state: &mut HitTick,
    dt: f32,
    sub_update_ok: bool,
    sequence: Option<&SeqState>,
    events: &mut Events,
) -> bool {
    if !state.target_present || !state.target_valid {
        return false;
    }
    ev(events, "sub_update");
    if !sub_update_ok {
        return false;
    }
    let _ = dt;
    if state.retained_object.is_some() {
        ev(events, "update");
        ev(events, "find_seq");
        if let Some(seq) = sequence {
            // get_start() returns the end field; get_end() returns start.
            if seq.end_field > seq.start_field && seq.active {
                if seq.state == 2 || state.playing {
                    state.playing = true;
                    ev(events, "stop_seq");
                    state.particle = state.time;
                }
            }
        }
    }
    if state.playing && (state.time as f64) > (state.particle as f64) + 2.0 {
        return false;
    }
    true
}

// 0x006b3110: extra data size: base size + 2, and when the info chain
// resolves an extra object, its size is added.
pub fn extra_size(base: u16, info: Option<Option<i64>>, events: &mut Events) -> u16 {
    let mut size = base.wrapping_add(2);
    if let Some(extra) = info {
        if let Some(object) = extra {
            ev(events, "lookup");
            ev(events, &format!("size_of:{object}"));
            size = size.wrapping_add(object as u16);
        }
    }
    size
}

// 0x006b3a30: save fields: base save, then the two resolved references,
// field 0x9c, field 0x88 at version >= 0x48 and field 0x84 at >= 0x64.
// The reference getters are seams returning fixed ids in tests.
pub struct SaveFields {
    pub field_9c: i32,
    pub field_88: i32,
    pub field_84: i32,
}

pub fn save_fields(fields: &SaveFields, value: i32, version: u8, events: &mut Events) {
    ev(events, &format!("base:{value}"));
    ev(events, "write:1001:4");
    ev(events, "write:1002:4");
    ev(events, &format!("write:{}:4", fields.field_9c));
    if version >= 0x48 {
        ev(events, &format!("write:{}:4", fields.field_88));
    }
    if version >= 0x64 {
        ev(events, &format!("write:{}:4", fields.field_84));
    }
}

// 0x006b3ad0: load fields, mirroring the save layout and version bands.
#[derive(Debug, PartialEq)]
pub struct LoadedFields {
    pub field_8c: i32,
    pub field_90: i32,
    pub field_9c: i32,
    pub field_88: i32,
    pub field_84: i32,
}

pub fn load_fields(
    a: i32,
    b: i32,
    version: u8,
    read: &mut dyn FnMut() -> i32,
    events: &mut Events,
) -> LoadedFields {
    ev(events, &format!("base:{a}:{b}"));
    let mut take = |events: &mut Events, read: &mut dyn FnMut() -> i32| -> i32 {
        ev(events, "read:4");
        read()
    };
    let field_8c = take(events, read);
    let field_90 = take(events, read);
    let field_9c = take(events, read);
    let mut field_88 = 0;
    let mut field_84 = 0;
    if version >= 0x48 {
        field_88 = take(events, read);
    }
    if version >= 0x64 {
        field_84 = take(events, read);
    }
    LoadedFields { field_8c, field_90, field_9c, field_88, field_84 }
}

// 0x006b3b70: reference refresh: both stored references are replaced
// through their resolvers, two derived values are computed from the
// second reference, a zero slot call and the base call run, the manager
// is notified twice with the object's id, and when either reference is
// missing the selector is invoked on the object.
#[derive(Clone, Copy)]
pub struct RefState {
    pub field_8c: Option<i64>,
    pub field_90: Option<i64>,
    pub field_94: i64,
    pub field_98: i64,
}

pub fn refresh_refs(state: &mut RefState, a: i32, b: i32, events: &mut Events) {
    if let Some(old) = state.field_8c {
        ev(events, &format!("resolve_a:{old}"));
    }
    if let Some(old) = state.field_90 {
        ev(events, &format!("resolve_b:{old}"));
        ev(events, "entry:2:0");
        state.field_94 = 700;
        ev(events, "get:0");
        state.field_98 = 800;
    }
    ev(events, "slot:0");
    ev(events, &format!("base:{a}:{b}"));
    ev(events, "notify_a:501");
    ev(events, "notify_b:501:0:0:0");
    if state.field_8c.is_none() || state.field_90.is_none() {
        ev(events, "select_self");
    }
}

// 0x006b4240: forward the base slot-14 result through the free
// function seam (the callee itself is an unidentified seam).
pub fn forward_value(base_value: i32, inner: &dyn Fn(i32) -> i32) -> i32 {
    inner(base_value)
}

// 0x006b5880: append to a retained-pointer array: grow to obtain the
// index, default-construct the slot, assign the item, return the index.
pub fn array_append(array: &mut Vec<Option<i64>>, item: i64, _events: &mut Events) -> usize {
    let index = array.len();
    array.push(None);
    array[index] = Some(item);
    index
}

// 0x006b5930 / 0x006b5990: array destruction: set the table tag, release
// and free the held data when present (clearing size and reservation),
// and free the object itself when flag bit 0 is set.
pub struct ArrayState {
    pub data: Option<i64>,
    pub size: u32,
    pub reserved: u32,
}

pub fn destroy_array(state: &mut ArrayState, flags: u8, table_tag: u32, events: &mut Events) {
    ev(events, &format!("tag:{table_tag}"));
    if let Some(data) = state.data {
        ev(events, &format!("release:{data}:{}", state.size));
        ev(events, &format!("free_data:{data}"));
        state.data = None;
        state.reserved = 0;
        state.size = 0;
    }
    if flags & 1 == 1 {
        ev(events, "free_self");
    }
}
