//! Tile / menu value helpers: name classification, trait lookups, linked
//! walks, fade state, and the user-trait id allocation rules. Map lookups,
//! the entity table, and the global list head are named seams.

/// True when a name is a "special" trait name: it starts with '_' or with
/// the two-byte prefix "&_". Null and empty names are not special.
pub fn is_special_name(name: Option<&[u8]>) -> i32 {
    if let Some(name) = name {
        if !name.is_empty() && (name[0] == b'_' || name.starts_with(b"&_")) {
            return 1;
        }
    }
    0
}

/// qsort-style comparator over pointers to pointers to ints.
pub fn compare_pointed_ints(x: i32, y: i32) -> i32 {
    if x < y {
        return -1;
    }
    (x > y) as i32
}

/// Resolves a named value through the lookup seam: when the seam returns a
/// string, a non-empty tail (from the second byte) is parsed by the parse
/// seam; an empty tail yields u32::MAX. No string yields 0.
pub fn resolve_numeric_value(
    value: i32,
    lookup: &mut dyn FnMut(i32, i32) -> Option<Vec<u8>>,
    parse: &mut dyn FnMut(&[u8]) -> u32,
) -> u32 {
    let result = lookup(value, 0x5f);
    match result {
        Some(text) => {
            if text.len() > 1 {
                parse(&text[1..])
            } else if text.len() == 1 {
                // Canon reads text[1]; a one-byte string has its terminator
                // there, which is "not zero" only for length >= 2 in
                // practice; the empty tail case yields u32::MAX.
                u32::MAX
            } else {
                0
            }
        }
        None => 0,
    }
}

/// Preferred of two fields: the field at offset 0x0c when non-zero, else
/// the field at offset 0.
pub fn preferred_field(field0: i32, field0c: i32) -> i32 {
    if field0c != 0 {
        return field0c;
    }
    field0
}

/// Optional float field: the pointed value's float when present, else 0.0.
pub fn optional_float(value: Option<f32>) -> f32 {
    value.unwrap_or(0.0)
}

/// Trait record lookup by id under a lock seam: scans the sorted record
/// ids while they are below the target, then matches exactly. The lock is
/// released before returning in all paths (modelled by the seam scope).
pub fn find_trait_record<'a, T>(
    records: &'a [T],
    id_of: impl Fn(&T) -> i32,
    target: i32,
    lock: &mut dyn FnMut(),
    unlock: &mut dyn FnMut(),
) -> Option<&'a T> {
    lock();
    let mut index = 0usize;
    while index < records.len() && id_of(&records[index]) < target {
        index += 1;
    }
    let found = if index < records.len() && id_of(&records[index]) == target {
        Some(&records[index])
    } else {
        None
    };
    unlock();
    found
}

/// Looks a name up in the name map seam; the output starts at i32::MIN and
/// is only overwritten by the seam.
pub fn name_to_id(lookup: &mut dyn FnMut(&str, &mut i32) -> bool, name: &str) -> i32 {
    let mut id = i32::MIN;
    lookup(name, &mut id);
    id
}

/// Walks to the effective root: climbs while the node and its parent and
/// the parent's parent all exist.
pub fn effective_root(mut node: Option<usize>, parents: &[Option<usize>]) -> Option<usize> {
    while let Some(n) = node {
        match parents[n] {
            Some(p) if parents[p].is_some() => node = Some(p),
            _ => break,
        }
    }
    node
}

/// True when no child in the list has bit 0 of its flag byte set; the scan
/// stops at the first set bit.
pub fn no_flagged_child(flags: &[u8], nexts: &[Option<usize>], first: Option<usize>) -> bool {
    let mut found = false;
    let mut current = first;
    while !found && current.is_some() {
        let i = current.unwrap();
        found |= flags[i] & 1 != 0;
        current = nexts[i];
    }
    !found
}

/// One entry of the shared fade/value list.
pub struct ListEntry<T> {
    pub id: i32,
    pub owner: usize,
    pub value: i32,
    pub from: f32,
    pub to: f32,
    pub start: u32,
    pub duration: f32,
    pub mode: i32,
    pub marker: T,
}

/// True when the list holds an entry with this id owned by `tile`.
pub fn list_has_entry<T>(entries: &[ListEntry<T>], tile: usize, trait_id: i32) -> bool {
    for e in entries {
        if e.id == trait_id && e.owner == tile {
            return true;
        }
    }
    false
}

/// Fade completion for the matching entry: mode 1 never completes here
/// (returns false); other modes complete when (now - start) / duration
/// reaches 1.0. No matching entry means complete (true).
pub fn fade_complete<T>(entries: &[ListEntry<T>], tile: usize, trait_id: i32, now: u32) -> bool {
    for e in entries {
        if e.id == trait_id && e.owner == tile {
            if e.mode != 1 {
                return (now.wrapping_sub(e.start)) as f32 / e.duration >= 1.0;
            }
            return false;
        }
    }
    true
}

/// Value of the list entry whose key matches and whose owner is `this`.
pub fn list_value_for_key<T>(entries: &[ListEntry<T>], owner: usize, key: i32) -> i32 {
    for e in entries {
        if e.id == key && e.owner == owner {
            return e.value;
        }
    }
    0
}

/// Menu pointer by index: valid indices are 1001..=1060 and must be below
/// the current size; the slot is index - 1001.
pub fn menu_at<T>(base: &[T], size: u16, index: u32) -> Option<&T> {
    if (1001..=1060).contains(&index) && size as u32 > index - 1001 {
        return base.get((index - 1001) as usize);
    }
    None
}

/// Sets a float trait value and frees any text it held: the changed flag is
/// (old != replacement || text present); the text is freed through the seam
/// before the notifications, in notify-then-refresh order.
pub struct FloatValue {
    pub number: f32,
    pub has_text: bool,
}

pub fn set_float_value(
    value: &mut FloatValue,
    replacement: f32,
    notify: bool,
    free_text: &mut dyn FnMut(),
    notify_change: &mut dyn FnMut(),
    refresh: &mut dyn FnMut(bool),
) {
    let changed = value.number != replacement || value.has_text;
    value.number = replacement;
    if value.has_text {
        free_text();
        value.has_text = false;
    }
    if notify {
        notify_change();
    }
    refresh(changed);
}

/// First child render object of a node, unwrapped with flags 3 through the
/// seam; missing node or child yields None.
pub fn first_child_render<'a, T>(
    children: Option<&'a [T]>,
    count: u16,
    unwrap: &mut dyn FnMut(&T, i32) -> Option<&'a T>,
) -> Option<&'a T> {
    let child = children.and_then(|c| {
        if (0usize) < count as usize {
            c.get(0)
        } else {
            None
        }
    });
    match child {
        Some(c) => unwrap(c, 3),
        None => None,
    }
}

