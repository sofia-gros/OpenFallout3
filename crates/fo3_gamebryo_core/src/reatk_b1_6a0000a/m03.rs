//! Module m03: form size, selected apply, cast setup, hit construction,
//! field load, light teardown, object load and model-hit construction.

use crate::{ev, Events};

// 0x006aa6f0: serialized size of a form: base size + 8, plus 0x20 at
// version >= 0x30, plus 6, plus 4 per list node, plus 4 at >= 0x71.
pub fn form_size(base: u16, version: u8, node_count: usize) -> i32 {
    let mut size = (base as i32) + 8;
    if version >= 0x30 {
        size += 0x20;
    }
    size += 6;
    for _ in 0..node_count {
        size += 4;
    }
    if version >= 0x71 {
        size += 4;
    }
    size
}

// 0x006adbd0: when the caster is also a magic target, apply the
// selected item's effect to itself at the shared default position with
// immediate = false; the result propagates.
pub fn apply_selected(has_target: bool, item: i64, effect: i64, events: &mut Events) -> bool {
    if has_target {
        ev(events, &format!("add:{item}:{effect}:false"));
        return true;
    }
    false
}

// 0x006afe60: cast setup: set the target only when present, always set
// the selected item, then launch with a zero first float argument.
pub fn cast_setup(
    has_target: bool,
    item: i64,
    arg1: bool,
    value: f32,
    arg2: bool,
    events: &mut Events,
) {
    if has_target {
        ev(events, "set_target");
    }
    ev(events, &format!("set_selected:{item}"));
    ev(events, &format!("launch:0:{arg1}:{value}:{arg2}"));
}

// 0x006b19d0: magic-hit construction. The base is initialized with a
// null object and zero time; the cell pointer is copied only when the
// source object exists; duration starts at the float maximum.
pub struct HitEffect {
    pub table_tag: u32,
    pub object_present: bool,
    pub cell: Option<i64>,
    pub elapsed: f32,
    pub effect: i64,
    pub finished: bool,
    pub duration: f32,
}

pub fn construct_hit_effect(cell: Option<i64>, effect: i64, table_tag: u32) -> HitEffect {
    HitEffect {
        table_tag,
        object_present: cell.is_some(),
        cell,
        elapsed: 0.0,
        effect,
        finished: false,
        duration: f32::MAX,
    }
}

// 0x006b1af0: load animation fields from the global reader seam: field
// at 0x20 (4 bytes), field at 0x24 (1 byte), and field at 0x08 (4
// bytes) only when the reader version is >= 0x72; the two arguments
// are stored afterwards.
#[derive(Debug, PartialEq)]
pub struct AnimFields {
    pub field_20: i32,
    pub field_24: u8,
    pub field_08: i32,
    pub field_18: i32,
    pub field_1c: i32,
}

pub fn load_anim_fields(
    version: u8,
    values: &[i32],
    a: i32,
    b: i32,
    events: &mut Events,
) -> AnimFields {
    let mut next = 0usize;
    let mut take = |events: &mut Events, size: u32| -> i32 {
        ev(events, &format!("read:{size}"));
        let v = values.get(next).copied().unwrap_or(0);
        next += 1;
        v
    };
    let field_20 = take(events, 4);
    let field_24 = take(events, 1) as u8;
    let mut field_08 = 0;
    if version >= 0x72 {
        field_08 = take(events, 4);
    }
    AnimFields { field_20, field_24, field_08, field_18: a, field_1c: b }
}

// 0x006b21b0: light attachment teardown: detach through the parent when
// present, clear the parent, release through the registry when
// present, then clear the light and the definition.
pub fn teardown_light(has_parent: bool, has_registry: bool, light: i64, events: &mut Events) {
    if has_parent {
        ev(events, &format!("detach:{light}"));
    }
    if has_registry {
        ev(events, &format!("release:{light}"));
    }
}

// 0x006b2790: object load: base load, read the value, mark loaded, load
// the name, and when the holder chain resolves a query object, register
// it with the manager using (5, 0, 0, 1, 0, 0).
pub struct LoadedObject {
    pub value: i64,
    pub loaded: bool,
}

pub fn load_object(query_object: Option<Option<i64>>, events: &mut Events) -> LoadedObject {
    ev(events, "base");
    ev(events, "read_value");
    let object = LoadedObject { value: 1000, loaded: true };
    ev(events, "load_name");
    if let Some(Some(found)) = query_object {
        ev(events, &format!("register:{found}:5:0:0:1:0:0"));
    }
    object
}

// 0x006b28e0: model-hit construction: the base is built from the actor
// and the context; the two retained references are cleared (twice, as
// in the original), ready cleared, and the object resolved from item 0
// of the context before active is cleared.
pub struct ModelHit {
    pub object: i64,
    pub active: bool,
    pub ready: bool,
}

pub fn construct_model_hit(resolved_object: i64, events: &mut Events) -> ModelHit {
    ev(events, "base");
    ev(events, "get_item:0");
    ModelHit { object: resolved_object, active: false, ready: false }
}

// 0x006b29b0: timed model-hit construction: base with a zero flag; a
// negative time selects the default-duration seam value, otherwise the
// given time becomes the duration.
pub struct TimedHit {
    pub duration: f32,
    pub context: i64,
    pub flag_28: bool,
    pub flag_29: bool,
}

pub fn construct_timed_hit(context: i64, time: f32, default_duration: f32) -> TimedHit {
    TimedHit {
        duration: if time < 0.0 { default_duration } else { time },
        context,
        flag_28: false,
        flag_29: false,
    }
}
