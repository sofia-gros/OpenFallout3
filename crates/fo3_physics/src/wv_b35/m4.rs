//! Fourth group: registry and action constructs, the pair-array
//! processing loop, section fixups, hash-chain update, contact
//! pairing, the object writer, an offset copy, a row cross product
//! and bounds computation.

/// 00a48890: world construct: the registry map is constructed,
/// the global class name is appended and registered with flag 0,
/// the world object is created, and the listener is created on it.
pub fn world_construct(events: &mut Vec<(&'static str, usize)>) {
    events.push(("registry_construct", 0));
    events.push(("append_class", 0));
    events.push(("register_class", 0));
    events.push(("create_world", 0));
    events.push(("create_listener", 0));
}

/// Action state built by 00a45d00.
#[derive(Default)]
pub struct ActionState {
    pub scale: [f32; 4],
    pub entity: usize,
    pub kind: u8,
    pub strength: f32,
}

/// 00a45d00: action construct: the base is constructed with type
/// 0x16 (event), the scale becomes all ones, the entity and
/// strength are stored, the kind is 6.
pub fn action_construct(strength: f32, entity: usize, events: &mut Vec<i32>) -> ActionState {
    events.push(0x16);
    ActionState { scale: [1.0, 1.0, 1.0, 1.0], entity, kind: 6, strength }
}

/// One pair item of 00a460c0.
#[derive(Clone, Copy)]
pub struct PairItem {
    pub key: i32,
    pub klass: usize,
}

/// 00a460c0: processes the pair array: each item's key is
/// registered with the sub-object; a nonzero key forwards its class
/// (and, when the class query is true, the looked-up replacement
/// class is stored and forwarded too); a zero key removes the item
/// by shifting the tail down. Returns 0.
pub fn pair_array_process(
    items: &mut Vec<PairItem>,
    fields: (i32, i32, i32),
    bool_query: &dyn Fn(usize) -> bool,
    lookup: &dyn Fn(i32) -> usize,
    events: &mut Vec<(&'static str, i32, usize)>,
) -> i32 {
    let mut i = 0usize;
    while i < items.len() {
        let key = items[i].key;
        events.push(("register_key", key, 0));
        if key != 0 {
            events.push(("forward_class", fields.0, items[i].klass));
            if bool_query(items[i].klass) {
                let new_klass = lookup(key);
                items[i].klass = new_klass;
                events.push(("forward_class", fields.0, new_klass));
            }
            i += 1;
        } else {
            items.remove(i);
        }
    }
    0
}

/// 00a45e90: for every section header, the end offset takes the
/// imports offset and the exports offset takes that end value.
pub fn section_fixup(sections: &mut [(i32, i32, i32)]) {
    for section in sections.iter_mut() {
        section.2 = section.1;
        section.0 = section.2;
    }
}

/// 00a47f80: appends the item to the target's array.
pub fn target_append(items: &mut Vec<usize>, item: usize) {
    items.push(item);
}

/// One hash-chain node of 00a48260.
#[derive(Clone, Copy)]
pub struct ChainNode {
    pub value: usize,
    pub next: i32,
}

/// 00a48260: hash-chain update: the index of the first value is
/// found; a non-null second value is registered with the observer
/// at that index; a -1 index stops there; otherwise every node in
/// the chain has its item value replaced with the second value.
pub fn chain_update(
    nodes: &mut [ChainNode],
    index: i32,
    second: Option<usize>,
    events: &mut Vec<(&'static str, i32)>,
) {
    if let Some(value) = second {
        events.push(("observer_insert", index));
        let _ = value;
    }
    if index == -1 {
        return;
    }
    let mut current = index;
    while current != -1 {
        nodes[current as usize].value = second.unwrap_or(0);
        current = nodes[current as usize].next;
    }
}

/// A stored contact of 00a5dfc0.
#[derive(Clone, Copy, Default)]
pub struct Contact {
    pub key: u32,
    pub distance: f32,
}

/// 00a5dfc0: contact pairing: requires exactly one contact on each
/// side; the selected object switches to the alternate when the
/// selector matches the key; when the distance difference is under
/// the threshold the pair is processed and the matching original
/// contact's distance is scaled by the global factor.
#[allow(clippy::too_many_arguments)]
pub fn contact_pair(
    first: &mut [Contact],
    second: &mut [Contact],
    threshold: f32,
    selector_matches: bool,
    primary: usize,
    alternate: usize,
    factor: f32,
    processed: &mut Vec<(f32, usize, u32, u32)>,
) {
    if first.len() != 1 || second.len() != 1 {
        return;
    }
    let mut selected = primary;
    if selector_matches {
        selected = alternate;
    }
    let a = first[0];
    let b = second[0];
    let difference = (a.distance - b.distance).abs();
    if difference < threshold {
        // The pair is built from copies of a then b (counts 1 then
        // 2) and processed with b's distance; pair_first_key is the
        // key read back from the pair's first slot afterwards.
        processed.push((b.distance, selected, a.key, b.key));
        let pair_first_key = a.key;
        if pair_first_key != first[0].key {
            second[0].distance = second[0].distance * factor;
        } else {
            first[0].distance = first[0].distance * factor;
        }
    }
}

/// 00a4c480: object writer: counts the null-terminated extras,
/// builds the attribute list (version pair when present, the class
/// name pair, the extras copy, a null terminator), writes the
/// object between the start and end seams, and returns whether the
/// stream is NOT ok (canon's inverted result, preserved).
pub fn object_write(
    extras: Option<&[usize]>,
    version: Option<usize>,
    class_name: usize,
    stream_ok: bool,
    events: &mut Vec<(&'static str, usize)>,
) -> i32 {
    let num_extras = extras.map(|list| list.iter().take_while(|item| **item != 0).count()).unwrap_or(0);
    events.push(("reserve", (num_extras + 5) as usize));
    let mut attributes: Vec<usize> = Vec::new();
    if let Some(v) = version {
        attributes.push(0xA1);
        attributes.push(v);
    }
    attributes.push(0xA2);
    attributes.push(class_name);
    if let Some(list) = extras {
        for item in list.iter().take(num_extras) {
            attributes.push(*item);
        }
    }
    attributes.push(0);
    events.push(("write_start", attributes.len()));
    events.push(("write_object", 0));
    events.push(("write_end", 0));
    let result = (stream_ok == false) as i32;
    events.push(("info_destruct", 0));
    events.push(("attributes_release", 0));
    result
}

/// 00a56a80: copies the provider's vectors into the output, adding
/// the offset component-wise.
pub fn offset_copy(src: &[[f32; 4]], out: &mut Vec<[f32; 4]>, offset: [f32; 4]) {
    out.clear();
    for value in src {
        out.push([
            value[0] + offset[0],
            value[1] + offset[1],
            value[2] + offset[2],
            value[3] + offset[3],
        ]);
    }
}

/// 00a56fa0: builds a row cross product: out takes the cross of
/// rows b and c (with the component order canon uses), and when
/// row d dots positive against it the vector is negated and the
/// global w value is stored.
pub fn row_cross(rows: &[[f32; 4]], b: usize, c: usize, d: usize, w_value: f32) -> [f32; 4] {
    let p3 = rows[c];
    let p2 = rows[b];
    let f2 = p2[2] * p3[0] - p3[2] * p2[0];
    let f3 = p2[0] * p3[1] - p2[1] * p3[0];
    let mut out = [0.0f32; 4];
    out[0] = p3[2] * p2[1] - p2[2] * p3[1];
    out[1] = f2;
    out[2] = f3;
    out[3] = 0.0;
    let p4 = rows[d];
    let dot = p4[1] * f2 + p4[0] * out[0] + p4[2] * f3;
    if dot > 0.0 {
        out[0] = -out[0];
        out[1] = -f2;
        out[2] = -f3;
        out[3] = w_value;
    }
    out
}

/// 00a58b30: bounds over the vectors: empty leaves the bounds
/// untouched; otherwise min and max start at the first element and
/// fold x, y, z over every element (w keeps the first element's).
pub fn compute_bounds(data: &[[f32; 4]]) -> Option<([f32; 4], [f32; 4])> {
    if data.is_empty() {
        return None;
    }
    let mut minimum = data[0];
    let mut maximum = data[0];
    for value in data {
        for axis in 0..3 {
            if value[axis] < minimum[axis] {
                minimum[axis] = value[axis];
            }
            if value[axis] > maximum[axis] {
                maximum[axis] = value[axis];
            }
        }
    }
    Some((minimum, maximum))
}
