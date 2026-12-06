//! Module m05: shader-effect construction and the list search /
//! notification family.

use super::{ev, Events};

// 0x006b5c50: shader-effect construction. The base is built from the
// actor; the duration clamps a negative time to the default seam
// value. The player flag requires the target to be the player and the
// player state (fetched twice, short-circuited) to exist with flag
// bit 0 clear. Finally the shader owner's list is walked, notifying
// each entry id, until the sentinel node.
#[derive(Clone, Copy)]
pub struct ShaderNode {
    pub has_next: bool,
    pub id: Option<i64>,
}

pub struct ShaderEffect {
    pub shader: Option<i64>,
    pub value_34: f32,
    pub flag_28: bool,
    pub unk_2c: i32,
    pub value_60: f32,
    pub value_64: f32,
    pub player: bool,
    pub duration: f32,
}

pub fn construct_shader_effect(
    target_is_player: bool,
    time: f32,
    default_duration: f32,
    shader: Option<i64>,
    owner_nodes: &[ShaderNode],
    player_state: &dyn Fn() -> Option<u8>,
    events: &mut Events,
) -> ShaderEffect {
    ev(events, "base");
    let mut fx = ShaderEffect {
        shader,
        value_34: 0.0,
        flag_28: false,
        unk_2c: 0,
        value_60: 1.0,
        value_64: 1.0,
        player: false,
        duration: 0.0,
    };
    if target_is_player {
        if let Some(_first) = player_state() {
            let second = player_state();
            fx.player = match second {
                Some(flags) => flags & 1 == 0,
                None => false,
            };
        }
    }
    fx.duration = if time < 0.0 { default_duration } else { time };
    if shader.is_some() {
        for node in owner_nodes {
            if !node.has_next && node.id.is_none() {
                break;
            }
            if let Some(id) = node.id {
                ev(events, &format!("notify:{id}:0:1:0:0:0"));
            }
        }
    }
    fx
}

// 0x006b6c70: return the derived object only when the validity check
// passes.
pub fn derived_or_none(valid: bool) -> Option<()> {
    if valid {
        Some(())
    } else {
        None
    }
}

// 0x006b6c90: when the check passes, return the full object's first
// slot; otherwise the inner interface's resolved value.
pub fn pick_full_or_mc(check_passes: bool, full_value: i64, mc_value: i64) -> i64 {
    if check_passes {
        full_value
    } else {
        mc_value
    }
}

// 0x006b6d00: search the list for an entry with the id that is enabled
// (unless any is allowed) and whose object is not in the blocked
// state; the scan stops at the first match.
#[derive(Clone, Copy)]
pub struct SearchItem {
    pub id: i32,
    pub enabled: bool,
    pub blocked: bool,
}

pub fn find_in_list(items: &[SearchItem], id: i32, any: bool) -> bool {
    let mut found = false;
    let mut idx = 0usize;
    while idx < items.len() && !found {
        let item = &items[idx];
        if item.id == id && (any || item.enabled) && !item.blocked {
            found = true;
        }
        idx += 1;
    }
    found
}

// 0x006b6d50: uniqueness check. A blocked excluded entry fails at
// once; otherwise the entry is unique when no other active, unblocked
// entry shares the key.
#[derive(Clone, Copy)]
pub struct UniqueItem {
    pub key: i64,
    pub active: bool,
    pub blocked: bool,
}

pub fn is_unique(key: i64, excluded_blocked: bool, entries: &[UniqueItem], excluded: usize) -> bool {
    if excluded_blocked {
        return false;
    }
    let mut count = 0u32;
    for (idx, item) in entries.iter().enumerate() {
        if item.key == key && item.active && !item.blocked && idx != excluded {
            count += 1;
        }
    }
    count == 0
}

// 0x006b6dc0: search for an entry whose nested key value equals the
// given key and whose flag passes (all, or the flag set).
#[derive(Clone, Copy)]
pub struct ValueItem {
    pub value: i64,
    pub flag: bool,
}

pub fn find_value(items: &[ValueItem], key: i64, all: bool) -> bool {
    let mut result = false;
    for item in items {
        if result {
            break;
        }
        if item.value == key && (all || item.flag) {
            result = true;
        }
    }
    result
}

// 0x006b6e10: menu list search with the original's empty-node walk:
// a node with no successor and no item ends the walk before the next
// node is examined.
#[derive(Clone, Copy)]
pub struct MenuNode {
    pub has_next: bool,
    pub id: Option<i32>,
}

pub fn menu_find(nodes: &[MenuNode], id: i32) -> bool {
    let mut found = false;
    let mut idx = 0usize;
    if !nodes.is_empty() {
        loop {
            let node = &nodes[idx];
            let empty = !node.has_next && node.id.is_none();
            if empty || found {
                break;
            }
            if node.id == Some(id) {
                found = true;
            }
            idx += 1;
            if idx >= nodes.len() {
                break;
            }
        }
    }
    found
}

// 0x006b7070 / 0x006b71f0 shared node shape: a sentinel node has no
// successor and no item.
#[derive(Clone, Copy)]
pub struct NotifyItem {
    pub id: i64,
    pub inactive: bool,
    pub category: i64,
    pub owner: i64,
    pub filter: i64,
}

#[derive(Clone, Copy)]
pub struct NotifyNode<'a> {
    pub has_next: bool,
    pub item: Option<&'a NotifyItem>,
}

// 0x006b7070: notify entries matching category and owner; when a
// filter is given the entry's filter must match it too. Inactive
// entries are skipped.
pub fn notify_matching(
    nodes: &[NotifyNode],
    owner: i64,
    category: i64,
    filter: Option<i64>,
    events: &mut Events,
) {
    let mut idx = 0usize;
    if nodes.is_empty() {
        return;
    }
    loop {
        let node = &nodes[idx];
        let next_exists = node.has_next;
        if !next_exists && node.item.is_none() {
            break;
        }
        if let Some(item) = node.item {
            if !item.inactive && item.category == category {
                let valid = match filter {
                    Some(f) => item.filter == f,
                    None => true,
                };
                if valid && item.owner == owner {
                    ev(events, &format!("notify:{}:1", item.id));
                }
            }
        }
        idx += 1;
        if idx >= nodes.len() {
            break;
        }
    }
}

// 0x006b71f0: notify entries owned by the filter value with the given
// action; without a filter nothing happens at all.
pub fn notify_by_owner(nodes: &[NotifyNode], filter: Option<i64>, action: i32, events: &mut Events) {
    if let Some(filter) = filter {
        let mut idx = 0usize;
        if nodes.is_empty() {
            return;
        }
        loop {
            let node = &nodes[idx];
            if !node.has_next && node.item.is_none() {
                break;
            }
            let item = node.item;
            idx += 1;
            if let Some(item) = item {
                if !item.inactive && item.owner == filter {
                    ev(events, &format!("notify:{}:{}", item.id, action));
                }
            }
            if idx >= nodes.len() {
                break;
            }
        }
    }
}
