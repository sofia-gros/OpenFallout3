//! Sixth group: packfile loading and registry building — the
//! header load, section data load, callback dispatch, fixup
//! visiting, pair-list processing, the registry build and the
//! section loader.

/// 00a46420: header load: the stream offset is captured (tell when
/// ok, else 0); a missing header is allocated (0x40 bytes, tag 5)
/// and tracked; a full 0x40 read with both magics matching stores
/// the header, sets the contents version and returns 0; anything
/// else clears the header and returns 1.
pub fn header_load(
    stream_ok: bool,
    tell: i32,
    header_present: bool,
    read_len: i32,
    magic: (i32, i32),
    events: &mut Vec<(&'static str, i32)>,
) -> (i32, i32, bool) {
    let stream_offset = if stream_ok { tell } else { 0 };
    if !header_present {
        events.push(("alloc_header", 0x40));
        events.push(("track_header", 5));
    }
    if read_len == 0x40 && magic == (0x57e0e057, 0x10c0c010) {
        events.push(("set_version", 0));
        return (stream_offset, 0, true);
    }
    (stream_offset, 1, false)
}

/// 00a46520: section data load: a missing buffer is allocated at
/// count * 48 bytes (tag 5) and tracked in the holder array; a full
/// read stores the buffer, resizes the section array to the count
/// (zero-filling growth), runs the section fixup seam for old
/// layout versions, and returns 0; a short read returns 1.
pub fn section_data_load(
    buffer_present: bool,
    count: i32,
    read_len: i32,
    layout_field: i32,
    array: &mut Vec<usize>,
    events: &mut Vec<(&'static str, i32)>,
) -> i32 {
    if !buffer_present {
        events.push(("alloc_buffer", count * 48));
        events.push(("track_buffer", 5));
    }
    let n = count * 48;
    if read_len == n {
        events.push(("store_buffer", 0));
        let old = array.len() as i32;
        if count > old {
            array.resize(count as usize, 0);
        } else {
            array.truncate(count as usize);
        }
        if layout_field < 4 {
            events.push(("section_fixup", count));
        }
        return 0;
    }
    1
}

/// 00a46670: callback dispatch: the index is the sub-object's base
/// plus its lookup result; the entry after it supplies the
/// callback, which fires with the parameter when non-null; the
/// lookup entry is then removed.
pub fn callback_dispatch(
    param: i32,
    lookup: &dyn Fn(i32) -> i32,
    base: i32,
    entries: &[Option<usize>],
    fired: &mut Vec<(i32, usize)>,
    removed: &mut Vec<i32>,
) {
    let n = lookup(param);
    let index = base + n;
    let entry = entries[(index + 1) as usize];
    if let Some(callback) = entry {
        fired.push((param, callback));
    }
    removed.push(n);
}

/// 00a466b0: fixup visiting: an already-satisfied output stops the
/// call. Without a map, every section's fixup triples are visited
/// (resolved target, object at base + source) and non-null results
/// are collected with the flag set; with a map, its entries are
/// visited the same way. Always returns 0.
pub fn visit_fixups(
    already_done: bool,
    sections: &[Option<(usize, &[i32], i32, i32)>],
    map_entries: Option<&[(usize, usize)]>,
    resolve: &dyn Fn(i32, i32) -> usize,
    visit: &dyn Fn(usize, usize) -> Option<usize>,
    collected: &mut Vec<(usize, usize)>,
    flag: &mut bool,
) -> i32 {
    if already_done {
        return 0;
    }
    match map_entries {
        None => {
            for section in sections.iter().flatten() {
                let (base, data, begin, end) = *section;
                let words = &data[((begin / 4) as usize)..((end / 4) as usize)];
                let mut j = 0;
                while j < words.len() {
                    let k = words[j];
                    if k != -1 {
                        let x = resolve(words[j + 1], words[j + 2]);
                        let object = (base as i64 + k as i64) as usize;
                        if let Some(r) = visit(object, x) {
                            *flag = true;
                            collected.push((object, r));
                        }
                    }
                    j += 3;
                }
            }
        }
        Some(entries) => {
            for (key, value) in entries {
                if let Some(r) = visit(*key, *value) {
                    *flag = true;
                    collected.push((*key, r));
                }
            }
        }
    }
    0
}

/// One pair of 00a46850.
#[derive(Clone, Copy)]
pub struct VisitPair {
    pub key: usize,
    pub second: i32,
}

/// 00a46850: pair processing: the new pair is pushed and marked
/// visited with 2; then the list is walked — an unvisited non-null
/// key takes the source map's value (or its own), is marked with
/// 1, and is forwarded; anything else is removed in place.
pub fn pair_process(
    pairs: &mut Vec<VisitPair>,
    list: &mut Vec<VisitPair>,
    source_get: &dyn Fn(usize, i32) -> i32,
    forwarded: &mut Vec<i32>,
    events: &mut Vec<(&'static str, usize)>,
) {
    let first = pairs[0];
    events.push(("push_pair", first.key));
    let mut visited: Vec<(usize, i32)> = vec![(first.key, 2)];
    let hash_mod: i64 = 0x7fff_ffff;
    let find = |visited: &Vec<(usize, i32)>, key: usize| -> i64 {
        for (i, (k, _)) in visited.iter().enumerate() {
            if *k == key {
                return i as i64;
            }
        }
        hash_mod + 1
    };
    let mut i = 0;
    while i < list.len() {
        let item = list[i];
        let key = item.key;
        if key != 0 && find(&visited, key) > hash_mod {
            let value = source_get(key, item.second);
            list[i].second = value;
            visited.push((key, 1));
            forwarded.push(value);
            i += 1;
        } else {
            list.remove(i);
        }
    }
}

/// 00a46950: registry build: the class list is collected once when
/// empty; the factory creates the root; with classes present a
/// registry wraps it, every class is forwarded and registered, and
/// the fixed global classes (the alternate pair in mode 1) are
/// registered; without classes the root just gains a reference.
pub fn registry_build(
    classes: &mut Vec<usize>,
    collected: &[usize],
    mode: i32,
    key_calls: &mut Vec<()>,
    events: &mut Vec<(&'static str, usize)>,
) -> bool {
    if classes.is_empty() {
        for class in collected {
            classes.push(*class);
        }
        events.push(("collect_classes", collected.len()));
    }
    key_calls.push(());
    events.push(("factory_create", 0));
    if !classes.is_empty() {
        events.push(("wrap_registry", 0));
        for class in classes.clone() {
            key_calls.push(());
            events.push(("forward_class", class));
            events.push(("register_class", class));
        }
        let fixed: &[usize] = if mode == 1 { &[0xF1, 0xF2] } else { &[0xE1, 0xE2, 0xE3, 0xE4] };
        for class in fixed {
            events.push(("register_class", *class));
        }
        return true;
    }
    events.push(("add_reference", 0));
    false
}

/// 00a46f50: section load: a missing buffer is allocated at the
/// section's end offset (tag 5) and tracked; a full read applies
/// the local fixups (pointer writes), registers exports and
/// imports, stores the section data, and — for the class-name
/// section of an old file — rebases the name offset. Returns 0 on
/// success, 1 on a short read.
#[allow(clippy::too_many_arguments)]
pub fn section_load(
    data_present: bool,
    end_offset: i32,
    read_len: i32,
    local_fixups: &[(i32, i32)],
    exports: &[(usize, usize)],
    imports: &[(usize, usize)],
    is_name_section: bool,
    name_offset: i32,
    file_version: i32,
    name_rebase: i32,
    events: &mut Vec<(&'static str, i32)>,
) -> (i32, Option<i32>) {
    if !data_present {
        events.push(("alloc_data", end_offset));
        events.push(("track_data", 5));
    }
    if read_len == end_offset {
        for (source, dest) in local_fixups {
            if *source != -1 {
                events.push(("fixup_write", *dest));
            }
        }
        for (name, _) in exports {
            events.push(("add_export", *name as i32));
        }
        for (name, _) in imports {
            events.push(("add_import", *name as i32));
        }
        events.push(("store_section", 0));
        let mut new_offset = None;
        if is_name_section && name_offset >= 0 && file_version < 3 {
            new_offset = Some(name_rebase);
        }
        return (0, new_offset);
    }
    (1, None)
}
