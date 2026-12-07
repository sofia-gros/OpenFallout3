//! Seventh group: the cached object-graph build, conditional and
//! buffer section loads, a section unload, a triple push and a
//! remap.

/// 00a46b50: builds and caches the object graph: the registry is
/// built, the types section is located when the version passes
/// the prefix check, class entries are collected from every
/// section's virtual fixups (canon compares the types-section
/// index against the per-section word index — preserved), the
/// collector runs over the root, and the registry reference is
/// released. A cached array short-circuits everything.
#[allow(clippy::too_many_arguments)]
pub fn graph_build(
    cached: &mut bool,
    prefix_ok: bool,
    types_index: i32,
    sections: &[Option<(usize, &[i32], i32, i32)>],
    resolve_name: &dyn Fn(i32, i32) -> String,
    get_class: &dyn Fn(&str) -> usize,
    is_unreserved: &dyn Fn(usize) -> bool,
    class_count: i32,
    cached_capacity: i32,
    events: &mut Vec<(&'static str, i32)>,
) {
    if *cached {
        return;
    }
    events.push(("build_registry", 0));
    let types = if prefix_ok { types_index } else { -1 };
    events.push(("map_construct", 0));
    let mut inserted = 0i32;
    for section in sections.iter().flatten() {
        let (base, words, virtual_offset, exports_offset) = *section;
        let start = (virtual_offset / 4) as usize;
        let count = ((exports_offset - virtual_offset) / 4) as usize;
        let mut word_index = 0usize;
        while word_index < count {
            let source = words[start + word_index];
            if source != -1 {
                let name = resolve_name(words[start + word_index + 1], words[start + word_index + 2]);
                let class = get_class(&name);
                if types != word_index as i32 && is_unreserved(class) {
                    events.push(("insert_class", (base as i64 + source as i64) as i32));
                    inserted += 1;
                }
            }
            word_index += 3;
        }
        let _ = inserted;
    }
    events.push(("allocate_cached", 0));
    events.push(("collector_setup", class_count));
    let needed0 = class_count & 0x7fff_ffff;
    if cached_capacity < needed0 {
        let doubled = cached_capacity * 2;
        let needed = if needed0 < doubled { doubled } else { needed0 };
        events.push(("reserve_cached", needed));
    }
    events.push(("collect_graph", 0));
    events.push(("release_registry", 0));
    events.push(("destruct_maps", 0));
    *cached = true;
}

/// 00a47170: conditional section load: when the source cannot
/// read the section's data the full section load runs; otherwise
/// the result is 1.
pub fn conditional_load(can_read: bool, load: &dyn Fn() -> i32) -> i32 {
    if !can_read {
        return load();
    }
    1
}

/// 00a471c0: section unload: the added imports are announced, the
/// removed exports are announced, the fixup callbacks fire over
/// the probed count, the entry is removed, and the slot is
/// cleared. Returns 0.
pub fn section_unload(
    added: &[i32],
    removed: &[i32],
    span_bytes: i32,
    data: &[i32],
    events: &mut Vec<(&'static str, i32)>,
) -> i32 {
    for id in added {
        events.push(("announce_add", *id));
    }
    for id in removed {
        events.push(("announce_remove", *id));
    }
    let count = if span_bytes == 0 {
        0
    } else {
        let n = span_bytes / 4;
        let mut i = n - n % 3;
        while data[i as usize] < 0 {
            i -= 3;
        }
        i + 3
    };
    let mut i = 0;
    while i < count {
        events.push(("dispatch_fixup", data[i as usize]));
        i += 3;
    }
    events.push(("remove_entry", 0));
    events.push(("clear_slot", 0));
    0
}

/// 00a47ca0: buffer load: on a magic match the header is stored,
/// the version is set, old files get the section fixup, every
/// section's local fixups are applied and its data pointer stored,
/// the class-name offset is rebased for old files, and the full
/// load runs; a mismatch returns 1.
pub fn buffer_load(
    magic_ok: bool,
    num_sections: i32,
    file_version: i32,
    fixup_writes: &[Vec<(i32, i32)>],
    name_index: i32,
    name_offset: i32,
    load_all: &dyn Fn() -> i32,
    events: &mut Vec<(&'static str, i32)>,
) -> i32 {
    if !magic_ok {
        return 1;
    }
    events.push(("store_header", 0));
    events.push(("set_version", 0));
    if file_version < 4 {
        events.push(("section_fixup", num_sections));
    }
    events.push(("size_section_data", num_sections));
    for (index, writes) in fixup_writes.iter().enumerate() {
        for (source, dest) in writes {
            if *source != -1 {
                events.push(("fixup_write", *dest));
            }
        }
        events.push(("store_section_data", index as i32));
    }
    if name_index >= 0 && name_offset >= 0 && file_version < 3 {
        events.push(("rebase_name", name_index));
    }
    load_all()
}

/// 00a47fc0: pushes the (name, object, type) triple, growing
/// through the seam event when full.
pub fn triple_push(
    items: &mut Vec<(usize, usize, i32)>,
    capacity_and_flags: i32,
    item: (usize, usize, i32),
    events: &mut Vec<i32>,
) {
    if items.len() as i32 == (capacity_and_flags & 0x3fff_ffff) {
        events.push(0x18);
    }
    items.push(item);
}

/// 00a48010: remap: the chain for the old key is found and (for a
/// nonzero new key) registered; every chain node's value becomes
/// the new key; every matching entry field is rewritten; the
/// notify slot fires with the old key; and with an argument object
/// the second notify fires with the new key and its id.
pub fn remap(
    nodes: &mut [crate::wv_b35::m4::ChainNode],
    start: i32,
    entries: &mut [i32],
    old_key: i32,
    new_key: i32,
    arg_id: Option<u32>,
    events: &mut Vec<(&'static str, i32)>,
) {
    if new_key != 0 {
        events.push(("register_remap", start));
    }
    let mut i = start;
    while i != -1 {
        nodes[i as usize].value = new_key as usize;
        i = nodes[i as usize].next;
    }
    for entry in entries.iter_mut() {
        if *entry == old_key {
            *entry = new_key;
        }
    }
    events.push(("notify_old", old_key));
    if let Some(id) = arg_id {
        events.push(("notify_new", new_key));
        let _ = id;
    }
}
