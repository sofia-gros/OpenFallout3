//! Ninth group: registry entry push, version parsing, object
//! creation, top-level finish, slot fixups, the handle chain
//! write and the XML read dispatch.

/// 00a48200: pushes the entry into the registry array and stores
/// it as the last name/object.
pub fn entry_push(
    entries: &mut Vec<(usize, usize, i32)>,
    capacity_and_flags: i32,
    entry: (usize, usize, i32),
    last: &mut (usize, usize),
    events: &mut Vec<i32>,
) {
    if entries.len() as i32 == (capacity_and_flags & 0x3fff_ffff) {
        events.push(0x18);
    }
    entries.push(entry);
    *last = (entry.0, entry.1);
}

/// 00a484b0: version parse: a present classversion attribute is
/// converted and stored; versions 2..=5 take the contentsversion
/// attribute or the default 3.1 string; anything else out of
/// range returns 1; version 1 and a missing attribute fall through
/// to the 3.0 string. The intern seam returns the stored token.
pub fn version_parse(
    class_version_text: Option<&str>,
    contents_version_text: Option<&str>,
    parse_int: &dyn Fn(&str) -> i32,
    intern: &dyn Fn(&str) -> usize,
    class_version: &mut i32,
    contents_version: &mut usize,
) -> i32 {
    if let Some(text) = class_version_text {
        let version = parse_int(text);
        *class_version = version;
        if version != 1 {
            if version < 2 || version > 5 {
                return 1;
            }
            if let Some(contents) = contents_version_text {
                *contents_version = intern(contents);
                return 0;
            }
            *contents_version = intern("Havok-3.1.0");
            return 0;
        }
    }
    *contents_version = intern("Havok-3.0.0");
    0
}

/// 00a48550: object creation: the target's create runs first; on
/// a zero result the context handle is opened and its flag read —
/// a set flag fetches the object, closes the handle, forwards it,
/// registers it under the flag, and attaches it; the result is
/// returned on every path.
#[allow(clippy::too_many_arguments)]
pub fn object_create(
    data: i32,
    create: &dyn Fn(i32) -> i32,
    open: &dyn Fn(i32) -> i32,
    read_flag: &dyn Fn(i32) -> u8,
    fetch: &dyn Fn(i32) -> i32,
    c: i32,
    a: i32,
    b: i32,
    events: &mut Vec<(&'static str, i32)>,
) -> i32 {
    let mut result = create(data);
    if result == 0 {
        let handle = open(data);
        let flag = read_flag(handle);
        if flag != 0 {
            result = fetch(handle);
            events.push(("close_handle", handle));
            events.push(("forward_object", result));
            let _ = (a, b);
            events.push(("flag_destruct", 0));
            events.push(("flag_register", c));
            events.push(("attach", result));
            return result;
        }
    }
    result
}

/// 00a485f0: top-level finish: warns, returns the top-level object
/// immediately when tracking already happened; otherwise finishes
/// every loaded object that has a class name (tracking the ones
/// the registry finishes), then checks the expected class name
/// against the top-level one.
pub fn top_level_finish(
    has_tracked: bool,
    top_level: usize,
    loaded: &[usize],
    class_of: &dyn Fn(usize) -> Option<String>,
    finish: &dyn Fn(usize, &str) -> Option<usize>,
    expected: Option<&str>,
    events: &mut Vec<(&'static str, usize)>,
) -> Option<usize> {
    events.push(("warn", 0));
    if has_tracked {
        return Some(top_level);
    }
    for object in loaded {
        if let Some(name) = class_of(*object) {
            if let Some(info) = finish(*object, &name) {
                events.push(("track_object", info));
            }
        }
    }
    let top_name = class_of(top_level);
    if let Some(expected) = expected {
        if top_name.as_deref() != Some(expected) {
            return None;
        }
    }
    Some(top_level)
}

/// 00a48780: slot fixup apply: a found tracker entry applies its
/// data to the base; the global is patched when present; each
/// fixup either patches the resolved target or, when the resolver
/// succeeds, routes through the tracker and the fixup table.
pub fn slot_fixups(
    found_size: Option<i32>,
    global: Option<(i32, i32)>,
    fixups: &[(i32, i32)],
    resolve: &dyn Fn(i32) -> (bool, usize),
    tracker_value: &dyn Fn(i32) -> i32,
    table_apply: &dyn Fn(i32, i32) -> i32,
    events: &mut Vec<(&'static str, i32)>,
) {
    if let Some(size) = found_size {
        events.push(("apply_data", size));
        events.push(("close_entry", 0));
    }
    if let Some((offset, value)) = global {
        events.push(("patch_global", offset + value));
    }
    for (offset, id) in fixups {
        let (success, target) = resolve(*id);
        if !success {
            events.push(("patch", target as i32 + offset));
        } else {
            let v = tracker_value(*id);
            let applied = table_apply(*offset, v);
            events.push(("tracker_set", applied));
        }
    }
}

/// One handle of 00a49610: a block pointer token and the next
/// index (-1 ends the chain).
#[derive(Clone, Copy)]
pub struct Handle {
    pub block: usize,
    pub next: i32,
}

/// 00a49610: writes the value through every block pointer in the
/// index chain (the header array is re-read each step in canon),
/// then forwards both arguments to the embedded header routine.
pub fn handle_chain_write(
    handles: &[Handle],
    value: usize,
    index: i32,
    writes: &mut Vec<(usize, usize)>,
    events: &mut Vec<(&'static str, i32)>,
) {
    let mut cursor = index;
    if index != -1 {
        while cursor != -1 {
            let slot = handles[cursor as usize];
            writes.push((slot.block, value));
            cursor = handles[cursor as usize].next;
        }
    }
    events.push(("header_forward", index));
}

/// 00a49730: XML read dispatch: after a successful raw read with
/// no stop flag, an element node is routed by the canon conditions
/// (the name comparison enters as the raw compare result — see
/// the preserved quirk in the outer test), an end node unwinds
/// the depth.
pub struct ReadState {
    pub depth: u32,
    pub read_objects: bool,
    pub stop: bool,
}

/// Returns the (possibly replaced) result.
#[allow(clippy::too_many_arguments)]
pub fn read_dispatch(
    result: i32,
    state: &mut ReadState,
    node_kind: i32,
    name_is_object: bool,
    name_differs: bool,
    class_unreserved: bool,
    name_is_param: bool,
    attr_name_is_attributes: bool,
    read_object: &dyn Fn() -> i32,
) -> i32 {
    let mut result = result;
    if result == 0 && !state.stop {
        if node_kind == 1 {
            if !(state.depth > 0) && (name_differs || class_unreserved) {
                if state.read_objects && name_is_object && class_unreserved {
                    result = read_object();
                }
            } else {
                state.depth += 1;
                if name_is_param && attr_name_is_attributes {
                    state.depth -= 1;
                    result = read_object();
                }
            }
        } else if node_kind == 2 {
            if state.depth > 0 {
                state.depth -= 1;
            }
        }
    }
    result
}
