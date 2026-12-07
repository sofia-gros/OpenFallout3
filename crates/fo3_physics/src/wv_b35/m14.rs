//! Fourteenth group: collision contact generation, reference
//! handling, vertex record writes, shape constructs and the edge
//! compatibility test.

/// 00a4d550: generates contact points: every entity's collidable
/// is inserted into the set; for each collision entry whose
/// partner is not yet in the set, a contact object is created,
/// generated, added to the output on success, and released.
pub fn contact_generate(
    entities: &[Vec<usize>],
    generate: &dyn Fn(usize) -> i32,
    events: &mut Vec<(&'static str, usize)>,
) {
    let mut set: Vec<usize> = Vec::new();
    for (entity, entries) in entities.iter().enumerate() {
        set.push(entity);
        for partner in entries {
            if !set.contains(partner) {
                events.push(("create_contact", *partner));
                if generate(*partner) == 0 {
                    events.push(("add_contact", *partner));
                }
                events.push(("release_contact", *partner));
            }
        }
    }
    events.push(("destruct_set", 0));
}

/// 00a4e1f0: adds the reference (bumping its count when it has a
/// size) and pushes it into the array.
pub fn ref_add_push(
    refs: &mut Vec<usize>,
    capacity_and_flags: i32,
    object: Option<(usize, u16, u16)>,
    events: &mut Vec<i32>,
) -> Option<u16> {
    if let Some((token, size_flags, count)) = object {
        let new_count = if size_flags != 0 { count + 1 } else { count };
        if refs.len() as i32 == (capacity_and_flags & 0x3fff_ffff) {
            events.push(4);
        }
        refs.push(token);
        return Some(new_count);
    }
    None
}

/// 00a4e240: teardown: the table is replaced, every held reference
/// is removed, the array is freed, and the base teardown runs.
pub fn ref_teardown(held: &[u16], events: &mut Vec<&'static str>) {
    events.push("replace_table");
    for _ in held {
        events.push("remove_reference");
    }
    events.push("free_array");
    events.push("base_teardown");
}

/// 00a50a80: writes one vertex record: the destination field takes
/// scale.z * v.x; the record's first float gains the global offset
/// (double precision) and its first byte becomes 9; the cursor
/// advances one record; the record's tail fields take the scaled
/// components.
pub fn vertex_record_write(
    v: [f32; 6],
    s: [f32; 3],
    offset: f64,
    record: &mut [f32; 20],
) -> f32 {
    let dest = s[2] * v[0];
    let widened = (record[0] as f64 + offset) as f32;
    let mut bytes = widened.to_le_bytes();
    bytes[0] = 9;
    record[0] = f32::from_le_bytes(bytes);
    record[12] = v[2] * s[1];
    record[13] = v[3] * s[1];
    record[14] = v[1];
    record[15] = v[4];
    record[16] = v[5];
    dest
}

/// 00a50bd0: construct: the base is built with flag 1; the
/// reference is stored and its second count rises when the first
/// is nonzero; the sub-object is allocated (0x1c, tag 0x29),
/// zeroed, back-linked, sized and referenced.
pub fn sub_construct(ref_counts: (u16, u16), events: &mut Vec<(&'static str, i32)>) -> (u16, u16) {
    events.push(("base_construct", 1));
    let (first, mut second) = ref_counts;
    if first != 0 {
        second += 1;
    }
    events.push(("alloc_sub", 0x1c));
    events.push(("sub_tag", 0x29));
    (first, second)
}

/// 00a558b0: destruct step: the table is set to the derived one,
/// the field clears, the array is freed, and the table falls back
/// to the base one.
pub fn destruct_step(events: &mut Vec<&'static str>) {
    events.push("table_derived");
    events.push("clear_field");
    events.push("free_array");
    events.push("table_base");
}

/// 00a568d0: the sub-shape computes into b, then the translation
/// is added to b's first three components.
pub fn translated_call(translation: [f32; 3], b: &mut [f32; 4], events: &mut Vec<&'static str>) {
    events.push("sub_call");
    b[0] += translation[0];
    b[1] += translation[1];
    b[2] += translation[2];
}

/// 00a56910: converts the child's vertices, then adds the
/// translation to each vertex's first three components.
pub fn convert_and_translate(translation: [f32; 3], vertices: &mut [[f32; 4]], events: &mut Vec<&'static str>) {
    events.push("child_convert");
    for vertex in vertices.iter_mut() {
        vertex[0] += translation[0];
        vertex[1] += translation[1];
        vertex[2] += translation[2];
    }
}

/// 00a56a00: the sub-shape computes into v, then the offset is
/// added to all four components.
pub fn offset_call_a(offset: [f32; 4], v: &mut [f32; 4], events: &mut Vec<&'static str>) {
    events.push("sub_call");
    for i in 0..4 {
        v[i] += offset[i];
    }
}

/// 00a56a40: the second offset shape (same trace as its sibling).
pub fn offset_call_b(offset: [f32; 4], v: &mut [f32; 4], events: &mut Vec<&'static str>) {
    events.push("sub_call");
    for i in 0..4 {
        v[i] += offset[i];
    }
}

/// State built by 00a56ba0.
pub struct ScaledShape {
    pub refs: u16,
    pub scale: f32,
    pub stride: i32,
    pub offset: [f32; 4],
}

/// 00a56ba0: scaled-shape construct: refs start at 1, the scale is
/// taken from the source, the stride is 0xc, the source reference
/// rises when its flag is set, and the offset takes the position
/// with w ending at 0 (canon's volatile write-then-clear).
pub fn scaled_construct(
    source_scale: f32,
    source_flag: u16,
    source_refs: &mut u16,
    position: [f32; 4],
    events: &mut Vec<&'static str>,
) -> ScaledShape {
    let shape = ScaledShape {
        refs: 1,
        scale: source_scale,
        stride: 0xc,
        offset: [position[0], position[1], position[2], 0.0],
    };
    if source_flag != 0 {
        *source_refs += 1;
    }
    events.push("install_tables");
    shape
}

/// One edge of 00a58840.
#[derive(Clone, Copy, Default)]
pub struct Edge {
    pub vertex: u16,
    pub next: u16,
    pub mirror: u16,
    pub info: u16,
}

fn same_start_different_end(edges: &[Edge], x: usize, y: usize) -> bool {
    x != y
        && edges[x].vertex == edges[y].vertex
        && edges[edges[x].next as usize].vertex != edges[edges[y].next as usize].vertex
}

fn not_duplicate(edges: &[Edge], x: usize, y: usize) -> bool {
    if x != y && edges[x].vertex == edges[y].vertex {
        edges[edges[x].next as usize].vertex != edges[edges[y].next as usize].vertex
    } else {
        true
    }
}

fn compatible(edges: &[Edge], x: usize, y: usize) -> bool {
    let next = edges[x].next as usize;
    if edges[next].vertex == edges[y].vertex && edges[edges[y].next as usize].vertex == edges[x].vertex {
        next == y
    } else {
        true
    }
}

fn evaluate(edges: &[Edge], a: usize, c: usize, other: usize) -> bool {
    let mut word = 1i32;
    if (not_duplicate(edges, a, other) && !not_duplicate(edges, c, other)) || compatible(edges, a, other) {
        let next = edges[c].next as usize;
        if edges[next].vertex == edges[other].vertex && edges[edges[other].next as usize].vertex == edges[c].vertex {
            word = (next == other) as i32;
            return (word as u8) != 0;
        }
    }
    (word as u8) != 0
}

/// 00a58840: edge group compatibility: both pairs must share a
/// start with different ends, and both cross evaluations must
/// accept.
pub fn edge_group_compatible(edges: &[Edge], a: usize, b: usize, c: usize, d: usize) -> bool {
    let first = same_start_different_end(edges, a, b);
    let second = same_start_different_end(edges, c, d);
    let mut result = first && second;
    if result {
        let group_d = evaluate(edges, a, c, d);
        let group_b = evaluate(edges, a, c, b);
        result = group_d && group_b;
    }
    result
}
