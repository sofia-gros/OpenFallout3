//! Fifteenth group of the 005e0000 block: the edge build, the
//! obstacle pairing, and the path entry step.

/// A built vertex.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct BuiltVertex {
    pub id: u16,
    pub f02: bool,
    pub f03: bool,
    pub f04: bool,
    pub f05: bool,
    pub f06: bool,
}

/// A built edge (field order follows the canon construction).
#[derive(Clone, PartialEq, Debug)]
pub struct BuiltEdge {
    pub start: usize,
    pub end: usize,
    pub w08: u16,
    pub w0a: u16,
    pub w0c: u16,
    pub w0e: u16,
    pub kind: i32,
    pub w14: u16,
    pub w16: u16,
    pub b18: bool,
    pub b19: bool,
    pub ptr1c: u64,
    pub i20: i32,
    pub w24: u16,
    pub i28: i32,
    pub w2c: u16,
    pub b2e: bool,
}

impl BuiltEdge {
    pub fn new(start: usize, end: usize, kind: i32) -> Self {
        BuiltEdge {
            start,
            end,
            w08: 0xffff,
            w0a: 0xffff,
            w0c: 0xffff,
            w0e: 0xffff,
            kind,
            w14: 0xffff,
            w16: 0,
            b18: false,
            b19: false,
            ptr1c: 0,
            i20: 0,
            w24: 0xffff,
            i28: -1,
            w2c: 0xffff,
            b2e: false,
        }
    }
}

/// A mesh triangle.
#[derive(Clone, Copy)]
pub struct Tri {
    pub vertices: [u16; 3],
    pub adjacent: [u16; 3],
    pub flags: u32,
}

/// 0x005e1810: builds edges for the input triangles: each edge of
/// each triangle is classified — flag bit set means kind 4
/// (boundary), a 65535 neighbour means kind 3 (boundary), a
/// neighbour outside the input set means kind 2 (exterior), and a
/// neighbour inside the set is skipped. The two endpoint vertices
/// (ids from the vertex index slots e and (e+1)%3) are found or
/// created through the arena seam (8 bytes; new vertices take the
/// exterior/boundary flags and an in-area result from the area seam
/// unless already flagged, existing vertices accumulate the flags).
/// The edge is allocated (48 bytes) and constructed; kind 2 links
/// through the link seam into the first free link slot, kind 3
/// resolves its pointer through the resolve seam, kind 4 records
/// the triangle, edge index, and neighbour. The edge is appended
/// even when allocation failed (null); the flag fields are set for
/// edges 0 and 1 from the triangle's packed flags. Null-allocation
/// dereferences in the original are not reproduced.
pub fn build_edges(
    input: &[u16],
    triangles: &[Tri],
    in_area: &dyn Fn(u16) -> bool,
    link: &dyn Fn(u16, i32) -> Option<(u16, u32)>,
    resolve_ptr: &dyn Fn(u16) -> u64,
    allocate: &dyn Fn(u32) -> bool,
    vertices: &mut Vec<BuiltVertex>,
    edges: &mut Vec<Option<BuiltEdge>>,
) {
    for &t_id in input {
        let tri = &triangles[t_id as usize];
        for e in 0..3i32 {
            let adj = tri.adjacent[e as usize];
            let (kind, exterior, boundary) = if tri.flags & (1 << e) != 0 {
                (4, false, true)
            } else if adj == 65535 {
                (3, false, true)
            } else {
                if input.contains(&adj) {
                    continue;
                }
                (2, true, false)
            };
            let ids = [tri.vertices[e as usize], tri.vertices[((e + 1) % 3) as usize]];
            let mut ends = [0usize; 2];
            for k in 0..2 {
                let id = ids[k];
                match vertices.iter().position(|v| v.id == id) {
                    Some(i) => {
                        vertices[i].f03 = vertices[i].f03 || exterior;
                        vertices[i].f04 = vertices[i].f04 || boundary;
                        ends[k] = i;
                    }
                    None => {
                        let _ = allocate(8);
                        let mut v = BuiltVertex {
                            id,
                            f02: false,
                            f03: exterior,
                            f04: boundary,
                            f05: false,
                            f06: false,
                        };
                        v.f05 = if !v.f03 && !v.f04 { in_area(id) } else { true };
                        vertices.push(v);
                        ends[k] = vertices.len() - 1;
                    }
                }
            }
            let allocated = allocate(48);
            let mut edge = if allocated {
                Some(BuiltEdge::new(ends[0], ends[1], kind))
            } else {
                None
            };
            if let Some(edge) = edge.as_mut() {
                match kind {
                    2 => {
                        if let Some((linked_tri, linked_edge)) = link(t_id, e) {
                            if edge.w08 == 65535 {
                                edge.w08 = linked_tri;
                                edge.w0c = linked_edge as u16;
                            } else if edge.w0a == 65535 {
                                edge.w0a = linked_tri;
                                edge.w0e = linked_edge as u16;
                            }
                        }
                    }
                    3 => {
                        edge.ptr1c = resolve_ptr(t_id);
                    }
                    4 => {
                        edge.i20 = 0;
                        edge.w24 = t_id;
                        edge.i28 = e;
                        edge.w2c = adj;
                    }
                    _ => {}
                }
                if e < 2 {
                    let f = tri.flags >> (e * 6 + 16);
                    edge.w16 = (f & 15) as u16;
                    edge.b18 = (f & 16) > 0;
                    edge.b19 = (f & 32) > 0;
                }
            }
            edges.push(edge);
        }
    }
}

/// A vertex for the obstacle pairing.
#[derive(Clone, Copy)]
pub struct ObstacleVertex {
    pub on_obstacle: bool,
    pub in_area: bool,
    pub on_bounds: bool,
    pub on_open_edge: bool,
}

/// 0x005e0a60: pairs obstacle vertices: for each on-obstacle first
/// vertex, each second vertex that is not in the obstacle area and
/// is on the bounds or on an open edge and passes the helper seam
/// yields an edge: allocated (0x30) through the heap seam,
/// constructed when allocation succeeds (event), and added through
/// the add seam in all cases.
pub fn pair_obstacle_vertices(
    vertices: &[u64],
    props: &[ObstacleVertex],
    helper: &dyn Fn(u64, u64) -> bool,
    allocate: &dyn Fn() -> Option<u64>,
    events: &mut Vec<(&'static str, u64, u64)>,
) {
    for (i, first) in vertices.iter().enumerate() {
        if !props[i].on_obstacle {
            continue;
        }
        for (j, second) in vertices.iter().enumerate() {
            let p = &props[j];
            if p.in_area {
                continue;
            }
            if !p.on_bounds && !p.on_open_edge {
                continue;
            }
            if !helper(*first, *second) {
                continue;
            }
            let allocated = allocate();
            if allocated.is_some() {
                events.push(("construct_edge", *first, *second));
            }
            events.push(("add_edge", allocated.unwrap_or(0), 0));
        }
    }
}

/// A path entry for the step body.
#[derive(Clone, Copy)]
pub struct PathEntry {
    pub flags: u8,
    pub point: u64,
}

/// 0x005efc20: steps one path entry: with a nonzero index and no
/// busy flag, the merge build (the 0x005edc00 body) is attempted —
/// past the table end only when the previous entry has flag 2,
/// within the table only when the entry lacks flag 2 — and a built
/// point goes to the output seam with result 1. An entry with
/// flag 2 whose point passes the check seam and fails the accept
/// seam goes through the mode seam: 1 falls through to the output,
/// 2 defers to the sub-step seam's result, anything else returns
/// 2; a passing point is output with result 1. All other paths
/// return 2.
pub fn step_path_entry(
    entries: &[PathEntry],
    index: usize,
    count: i32,
    busy: bool,
    build: &dyn Fn(usize, usize) -> Option<u64>,
    check: &dyn Fn(u64) -> bool,
    accept: &dyn Fn(u64) -> bool,
    mode: &dyn Fn(u64) -> i32,
    sub_step: &dyn Fn(u64) -> i32,
    output: &mut Vec<u64>,
) -> i32 {
    let entry = &entries[index];
    if index != 0 && !busy {
        let previous = index - 1;
        if (index as i32) > count {
            if entries[previous].flags & 2 != 0 {
                if let Some(merged) = build(previous, index) {
                    output.push(merged);
                    return 1;
                }
            }
        } else if entry.flags & 2 == 0 {
            if let Some(merged) = build(previous, index) {
                output.push(merged);
                return 1;
            }
        }
    }
    if entry.flags & 2 != 0 {
        let point = entry.point;
        if check(point) {
            if !accept(point) {
                match mode(point) {
                    1 => {}
                    2 => return sub_step(point),
                    _ => return 2,
                }
            }
            output.push(point);
            return 1;
        }
    }
    2
}
