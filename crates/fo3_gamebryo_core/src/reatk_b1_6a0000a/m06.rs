//! Module m06: first-match clearing, bulk tick, type search, list
//! draining, typed notification, door/container test and reanimate
//! construction.

use crate::{ev, Events};

// 0x006b7330: find the first entry matching kind, target and form
// rules, zero its value and report success. The target rule treats 0
// as "any"; the form rule passes when the form is absent or its key
// does NOT compare equal through the key seam.
#[derive(Clone, Copy)]
pub struct ClearItem {
    pub removed: bool,
    pub kind: i32,
    pub target: i32,
    pub key: i64,
    pub value: f32,
}

#[derive(Clone, Copy)]
pub struct ClearNode {
    pub has_next: bool,
    pub item: usize,
}

pub fn clear_first_match(
    items: &mut [ClearItem],
    nodes: &[ClearNode],
    kind: i32,
    target: i32,
    form_key: Option<i64>,
    key_equal: &dyn Fn(i64, i64) -> bool,
) -> bool {
    let mut found = false;
    let mut idx = 0usize;
    while !found && idx < nodes.len() {
        let node = &nodes[idx];
        let next_exists = node.has_next;
        idx += 1;
        if !next_exists && node.item == usize::MAX {
            break;
        }
        if node.item >= items.len() {
            continue;
        }
        let item = &mut items[node.item];
        let target_ok = if target != 0 { item.target == target } else { true };
        let form_ok = match form_key {
            Some(fk) => !key_equal(item.key, fk),
            None => true,
        };
        if !item.removed && item.kind == kind && target_ok && form_ok {
            item.value = 0.0;
            found = true;
        }
    }
    found
}

// 0x006b7520: tick every entry whose flag bit 7 is set or whose extra
// field is non-zero, with (0.0, 1).
#[derive(Clone, Copy)]
pub struct TickItem {
    pub id: i64,
    pub flags: u32,
    pub extra: i32,
}

pub fn tick_all(items: &[TickItem], events: &mut Events) {
    for item in items {
        if ((item.flags >> 7) & 1) == 1 || item.extra != 0 {
            ev(events, &format!("tick:{}:0:1", item.id));
        }
    }
}

// 0x006b7560: search for an entry whose object type is 10, passing the
// filter gate (absent filter matches all) and the enabled gate.
#[derive(Clone, Copy)]
pub struct TypeEntry {
    pub object_type: Option<i32>,
    pub filter: i64,
    pub enabled: bool,
}

pub fn search_by_type(entries: &[TypeEntry], filter: Option<i64>, include: bool) -> bool {
    let mut found = false;
    let mut idx = 0usize;
    while idx < entries.len() && !found {
        let entry = &entries[idx];
        if entry.object_type == Some(10)
            && filter.map_or(true, |f| entry.filter == f)
            && (include || entry.enabled)
        {
            found = true;
        }
        idx += 1;
    }
    found
}

// 0x006b7a20: drain a node list: emit and free each present data block
// in order, then clear the list head.
#[derive(Clone, Copy)]
pub struct DrainNode {
    pub has_next: bool,
    pub data: Option<[i32; 3]>,
}

pub fn drain_list(nodes: &[DrainNode], events: &mut Events) {
    for node in nodes {
        let empty = !node.has_next && node.data.is_none();
        if empty {
            break;
        }
        if let Some(data) = node.data {
            ev(events, &format!("emit:{}:{}:{}", data[0], data[1], data[2]));
            ev(events, "free");
        }
    }
    ev(events, "clear_list");
}

// 0x006b8530: notify entries whose spell type id equals the given type
// and whose context matches (any context when none is given). On a
// match the walk does NOT advance: the notify seam is what changes the
// entry (the original relies on the callee), and the entry's flag bit
// 0x80000000 is set. Non-matching entries advance the walk.
#[derive(Clone, Copy)]
pub struct TypeNotifyItem {
    pub id: i64,
    pub disabled: bool,
    pub spell_type: Option<u32>,
    pub context: i64,
    pub flags: u32,
}

#[derive(Clone, Copy)]
pub struct TypeNotifyNode {
    pub has_next: bool,
    pub item: usize,
}

pub fn notify_by_type(
    items: &mut [TypeNotifyItem],
    nodes: &[TypeNotifyNode],
    type_id: u32,
    context: Option<i64>,
    notify: &mut dyn FnMut(&mut TypeNotifyItem, &mut Events),
    events: &mut Events,
) {
    let mut idx = 0usize;
    while idx < nodes.len() {
        let node = &nodes[idx];
        if !node.has_next && node.item == usize::MAX {
            break;
        }
        if node.item >= items.len() {
            idx += 1;
            continue;
        }
        let item = &mut items[node.item];
        let context_ok = match context {
            Some(c) => c == item.context,
            None => true,
        };
        if !item.disabled && item.spell_type == Some(type_id) && context_ok {
            notify(item, events);
            item.flags |= 0x8000_0000;
            // no advance: the same node is re-examined, as in the original
        } else {
            idx += 1;
        }
    }
}

// 0x006b8ee0: a non-actor target counts when its parent reference's
// base form is a door or a container.
#[derive(Clone, Copy, PartialEq)]
pub enum FormKind {
    Door,
    Container,
    Other,
}

pub fn is_door_or_container(base_form: Option<FormKind>) -> bool {
    match base_form {
        Some(kind) => kind == FormKind::Door || kind == FormKind::Container,
        None => false,
    }
}

// 0x006b91e0: reanimate-effect construction: base construction first,
// then the zeroed fields, table tag, origin point and identity
// quaternion (w, x, y, z).
pub struct Reanimate {
    pub field_48: i32,
    pub field_4c: i32,
    pub field_50: f32,
    pub table_tag: u32,
    pub point: [f32; 3],
    pub quat: [f32; 4],
}

pub fn construct_reanimate(a: i64, b: i64, c: i64, table_tag: u32, events: &mut Events) -> Reanimate {
    ev(events, &format!("base:{a}:{b}:{c}"));
    Reanimate {
        field_48: 0,
        field_4c: 0,
        field_50: 0.0,
        table_tag,
        point: [0.0, 0.0, 0.0],
        quat: [1.0, 0.0, 0.0, 0.0],
    }
}
