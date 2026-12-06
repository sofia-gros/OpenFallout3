// Module m03: geometry command emission (0x00aa8910), bound box geometry
// (0x00aa04a0 and 0x00aa1800, identical traces apart from the corner
// helper's name), cylinder mesh generation (0x00ab27e0).
use crate::Pt;

// ---- 0x00aa8910: geometry command emission ----
#[derive(Clone, Copy, Debug)]
pub struct PolyInfo {
    pub kind: i32,
    pub neighbors: [Option<usize>; 4],
}

#[derive(Clone, Copy, Debug)]
pub struct RecordState {
    pub mask: u32,
}

pub struct GeomCommandState {
    pub records: Vec<RecordState>,
    pub record_capacity: i32,
    pub commands: Vec<i32>,
    pub command_capacity: i32,
    pub record_count: i32,
    pub command_count: i32,
}

fn classify(normal: Pt, distance: f32, point: Pt) -> i32 {
    let value = normal.x * point.x + normal.y * point.y + normal.z * point.z - distance;
    if value < 0.0 {
        2
    } else if value > 0.0 {
        1
    } else {
        0
    }
}

fn side_index(p: &PolyInfo) -> usize {
    if p.neighbors[1].is_some() { 1 } else { 3 }
}
fn end_index(p: &PolyInfo) -> usize {
    if p.neighbors[0].is_some() { 0 } else { 2 }
}

#[allow(clippy::too_many_arguments)]
fn emit_single<V, Pn>(
    st: &mut GeomCommandState,
    polys: &[PolyInfo],
    poly: usize,
    origin: Pt,
    get_vertices: &mut V,
    plane_new: &mut Pn,
) where
    V: FnMut(usize, Pt) -> [Pt; 4],
    Pn: FnMut(Pt, Pt, Pt) -> (Pt, f32),
{
    let _ = (polys, origin, get_vertices, plane_new);
    if st.command_count + 2 >= st.command_capacity {
        st.command_capacity += 10;
    }
    if st.record_count + 1 >= st.record_capacity {
        st.record_capacity += 4;
    }
    while st.commands.len() <= st.command_count as usize {
        st.commands.push(0);
    }
    st.commands[st.command_count as usize] = 8;
    st.command_count += 1;
    while st.commands.len() <= st.command_count as usize {
        st.commands.push(0);
    }
    st.commands[st.command_count as usize] = st.record_count;
    st.command_count += 1;
    while st.records.len() <= st.record_count as usize {
        st.records.push(RecordState { mask: 0x3f });
    }
    let _ = poly;
    st.record_count += 1;
}

/// Trace: the neighbor is the side neighbor for kind 1, else the end
/// neighbor. When a neighbor exists, both polygons' planes are built from
/// their first three vertices and the origin classifications compared.
/// A neighbor of another kind, or a classification mismatch, emits the
/// single-record command pair (8, record) and returns. Kind 0 does the
/// same. Kind 1 emits the twelve-command quad sequence, fills records at
/// record, record+2 (self) and record+1, record+3 (side neighbor), and
/// clears one plane bit in record+2 and the paired bit in record+3:
/// with side fixed at 1, the first bit is 2 (side index 1) or 3 (side
/// index 3); the second flips 2<->3 on side 1, or 4<->5 (else branch
/// yields 4) on side 3.
pub fn emit_geometry_commands<V, Pn>(
    st: &mut GeomCommandState,
    polys: &[PolyInfo],
    poly: usize,
    origin: Pt,
    mut get_vertices: V,
    mut plane_new: Pn,
) where
    V: FnMut(usize, Pt) -> [Pt; 4],
    Pn: FnMut(Pt, Pt, Pt) -> (Pt, f32),
{
    let kind = polys[poly].kind;
    let neighbor = if kind == 1 {
        polys[poly].neighbors[side_index(&polys[poly])]
    } else {
        polys[poly].neighbors[end_index(&polys[poly])]
    };
    let mut same_side = false;
    if let Some(nb) = neighbor {
        let verts = get_vertices(poly, origin);
        let (n0, d0) = plane_new(verts[0], verts[1], verts[2]);
        let side = classify(n0, d0, origin);
        let verts = get_vertices(nb, origin);
        let (n1, d1) = plane_new(verts[0], verts[1], verts[2]);
        same_side = side == classify(n1, d1, origin);
    }
    if (neighbor.is_some() && polys[neighbor.unwrap()].kind != 1) || !same_side {
        emit_single(st, polys, poly, origin, &mut get_vertices, &mut plane_new);
        return;
    }
    match kind {
        0 => {
            emit_single(st, polys, poly, origin, &mut get_vertices, &mut plane_new);
        }
        1 => {
            if st.command_count + 12 >= st.command_capacity {
                st.command_capacity += 12;
            }
            if st.record_count + 4 >= st.record_capacity {
                st.record_capacity += 4;
            }
            let base = st.record_count;
            let seq = [4, 8, base, 8, base + 1, 5, 8, base + 2, 8, base + 3, 6, 6];
            for v in seq {
                while st.commands.len() <= st.command_count as usize {
                    st.commands.push(0);
                }
                st.commands[st.command_count as usize] = v;
                st.command_count += 1;
            }
            while st.records.len() <= (base + 3) as usize {
                st.records.push(RecordState { mask: 0x3f });
            }
            let index1 = side_index(&polys[poly]);
            let side = 1;
            let mut clear_bit = if index1 == 1 {
                if side == 1 { 2 } else { 3 }
            } else if side == 1 {
                3
            } else {
                5
            };
            st.records[(base + 2) as usize].mask &= !(1u32 << clear_bit);
            if index1 == 1 {
                clear_bit = if clear_bit == 2 { 3 } else { 2 };
            } else {
                clear_bit = if clear_bit == 4 { 5 } else { 4 };
            }
            st.records[(base + 3) as usize].mask &= !(1u32 << clear_bit);
            st.record_count += 4;
        }
        _ => {}
    }
}

// ---- 0x00aa04a0 / 0x00aa1800: bound box lines and triangles ----
pub struct GeomArrays {
    pub vertices: Vec<Pt>,
    pub colors: Vec<[f32; 4]>,
    pub flags: Vec<bool>,
    pub indices: Vec<u16>,
    pub position: Pt,
}

impl GeomArrays {
    pub fn new(nv: usize, nc: usize, ni: usize) -> Self {
        GeomArrays {
            vertices: vec![Pt::default(); nv],
            colors: vec![[0.0; 4]; nc],
            flags: vec![false; nv],
            indices: vec![0; ni],
            position: Pt::default(),
        }
    }
}

const EDGES: [[usize; 2]; 12] = [
    [0, 1], [0, 2], [1, 3], [3, 2], [4, 5], [4, 6],
    [5, 7], [7, 6], [0, 4], [1, 5], [2, 6], [3, 7],
];
const FACES: [[usize; 3]; 12] = [
    [2, 3, 1], [2, 1, 0], [5, 7, 6], [5, 6, 4], [7, 2, 6], [7, 3, 2],
    [4, 0, 5], [5, 0, 1], [6, 0, 4], [6, 2, 0], [3, 7, 1], [7, 5, 1],
];

/// Trace (both VAs; they differ only in the corner helper's name): corners
/// are center plus/minus the scaled axes in the traced order. Line
/// geometry takes position=center and, per edge, both endpoints relative
/// to center with the global edge color seam value, flags true then false.
/// Triangle geometry takes position=center and, per face, three relative
/// vertices with the face color and sequential indices.
pub fn fill_bound_geometry(
    center: Pt,
    extents: (f32, f32, f32),
    axes: [Pt; 3],
    edge_color: [f32; 4],
    face_color: [f32; 4],
    lines: &mut GeomArrays,
    triangles: &mut GeomArrays,
) {
    let axis_x = axes[0].scale(extents.0);
    let axis_y = axes[1].scale(extents.1);
    let axis_z = axes[2].scale(extents.2);
    let mut corners = [Pt::default(); 8];
    corners[0] = center.add(axis_x).add(axis_y).add(axis_z);
    corners[1] = center.add(axis_x).add(axis_y).sub(axis_z);
    corners[2] = center.add(axis_x).sub(axis_y).add(axis_z);
    corners[3] = center.add(axis_x).sub(axis_y).sub(axis_z);
    corners[4] = center.sub(axis_x).add(axis_y).add(axis_z);
    corners[5] = center.sub(axis_x).add(axis_y).sub(axis_z);
    corners[6] = center.sub(axis_x).sub(axis_y).add(axis_z);
    corners[7] = center.sub(axis_x).sub(axis_y).sub(axis_z);
    lines.position = center;
    for edge in 0..12 {
        lines.vertices[2 * edge] = corners[EDGES[edge][0]].sub(center);
        lines.colors[2 * edge] = edge_color;
        lines.vertices[2 * edge + 1] = corners[EDGES[edge][1]].sub(center);
        lines.colors[2 * edge + 1] = edge_color;
        lines.flags[2 * edge] = true;
        lines.flags[2 * edge + 1] = false;
    }
    triangles.position = center;
    let mut t: u16 = 0;
    while t < 12 {
        let ti = t as usize;
        for k in 0..3 {
            triangles.vertices[3 * ti + k] = corners[FACES[ti][k]].sub(center);
            triangles.colors[3 * ti + k] = face_color;
            triangles.indices[3 * ti + k] = 3 * t + k as u16;
        }
        t += 1;
    }
}

// ---- 0x00ab27e0: tapered cylinder strip generation ----
pub struct CylinderData {
    pub points: Vec<Pt>,
    pub normals: Vec<Pt>,
    pub colors: Option<Vec<[f32; 4]>>,
    pub uvs: Vec<(f32, f32)>,
    pub lengths: Vec<u16>,
    pub indices: Vec<u16>,
    pub create_triples: (u32, u16),
}

/// Trace: strip size 2*slices+2, count stacks*strip. Per row and column
/// (0..=slices) two vertices are emitted (current radius/height, then the
/// stepped radius/height), with the seam at column==slices using
/// sine 0 / cosine 1; normals carry the slope (bottom-top)/height scaled
/// by 1; colors copy the input color when present; u advances per column,
/// v and radius and z advance per row; row lengths record the strip size.
/// The mesh is then created with (count, ..., 1, 0, 2*stacks*slices,
/// stacks, lengths, indices), named "BSTestObjects Cylinder", updated,
/// and returned (creation/naming/update via seams).
pub fn make_cylinder<T, C, N, U>(
    bottom: f32,
    top: f32,
    height: f32,
    slices: u16,
    stacks: u16,
    color: Option<[f32; 4]>,
    mut create: C,
    mut set_name: N,
    mut update: U,
) -> T
where
    C: FnMut(CylinderData) -> T,
    N: FnMut(&T, &str),
    U: FnMut(&T),
{
    let strip_size: u16 = 2 * slices + 2;
    let count = stacks as usize * strip_size as usize;
    let mut points: Vec<Pt> = Vec::with_capacity(count);
    let mut normals: Vec<Pt> = Vec::with_capacity(count);
    let mut colors: Option<Vec<[f32; 4]>> = color.map(|_| Vec::with_capacity(count));
    let mut uvs: Vec<(f32, f32)> = Vec::with_capacity(count);
    let mut indices: Vec<u16> = Vec::with_capacity(count);
    let mut lengths: Vec<u16> = Vec::with_capacity(stacks as usize);
    let mut index: u16 = 0;
    let angle_step: f64 = 6.2831854820251465 / slices as f64;
    let radius_step = (top - bottom) / stacks as f32;
    let height_step = height / stacks as f32;
    let u_step = 1.0f32 / slices as f32;
    let v_step = 1.0f32 / stacks as f32;
    let mut v = 1.0f32;
    let mut z = 0.0f32;
    let mut radius = bottom;
    let slope = (bottom - top) / height;
    let normal_scale = 1.0f32;
    for _row in 0..stacks {
        let mut u = 0.0f32;
        for col in 0..=slices {
            let (sine, cosine): (f32, f32) = if col == slices {
                (0.0, 1.0)
            } else {
                (
                    (col as f64 * angle_step).sin() as f32,
                    (col as f64 * angle_step).cos() as f32,
                )
            };
            points.push(Pt::new(sine * radius, cosine * radius, z));
            normals.push(Pt::new(sine * normal_scale, cosine * normal_scale, slope * normal_scale));
            if let (Some(cv), Some(c)) = (&mut colors, &color) {
                cv.push(*c);
            }
            uvs.push((u, v));
            indices.push(index);
            index += 1;
            points.push(Pt::new(
                sine * (radius + radius_step),
                cosine * (radius + radius_step),
                z + height_step,
            ));
            normals.push(Pt::new(sine * normal_scale, cosine * normal_scale, slope * normal_scale));
            if let (Some(cv), Some(c)) = (&mut colors, &color) {
                cv.push(*c);
            }
            uvs.push((u, v - v_step));
            indices.push(index);
            index += 1;
            u += u_step;
        }
        radius += radius_step;
        v -= v_step;
        z += height_step;
        lengths.push(strip_size);
    }
    let data = CylinderData {
        points,
        normals,
        colors,
        uvs,
        lengths,
        indices,
        create_triples: (2 * stacks as u32 * slices as u32, stacks),
    };
    let mesh = create(data);
    set_name(&mesh, "BSTestObjects Cylinder");
    update(&mesh);
    mesh
}
