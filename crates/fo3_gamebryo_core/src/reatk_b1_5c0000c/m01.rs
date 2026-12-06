//! Constructors and bulk initialisers. Globals and callees are seam parameters; no values are invented.

/// 005d0170: base init seam runs first, then max cost = 0.0, vtable seam assigned, flag byte = 0; returns self fields.
pub fn v005d0170(vtable_seam: i32, mut base_init: impl FnMut()) -> (i32, f32, u8) {
    base_init();
    (vtable_seam, 0.0, 0)
}

/// Result of the 005dba90 construction: member seams and the fields the body writes, in write order.
#[derive(Debug, PartialEq)]
pub struct CtorBa90 {
    pub table_seam: i32,
    pub storage_size: u32,
    pub region_bytes: u32,
    pub region_count: i32,
    pub float_field: f32,
    pub tail_bytes: u32,
    pub tail: [i32; 3],
    pub flag: bool,
}

/// 005dba90: table = global seam, storage member constructed with size 0x4800, region member zeroed over
/// 0x1fdc bytes with count 0; body then stores the global float seam, zeroes 0x50 tail bytes, zeroes
/// three fields and clears the bool.
pub fn v005dba90(table_seam: i32, float_seam: f32) -> CtorBa90 {
    CtorBa90 {
        table_seam,
        storage_size: 0x4800,
        region_bytes: 0x1fdc,
        region_count: 0,
        float_field: float_seam,
        tail_bytes: 0x50,
        tail: [0, 0, 0],
        flag: false,
    }
}

/// One colour entry of the 005c9200 debug-geometry set.
pub type Rgba = [f32; 4];

/// 005c9200 construction result: the colour table and both alpha tables as written by the body,
/// plus an event log (kind, index): 1 = shared alpha property created with blending on,
/// 2 = material A created, 3 = material B created, 4 = geometry created, 5 = shader flag bit
/// tested set (its field zeroed), 6 = shader flag bit cleared, 7 = property type 3 removed,
/// 8 = shader attached, 9 = trailing shared material created.
#[derive(Debug, PartialEq)]
pub struct DebugGeomSet {
    pub colors: [Rgba; 17],
    pub alpha_a: [f32; 17],
    pub alpha_b: [f32; 17],
    pub events: Vec<(u8, usize)>,
}

/// 005c9200: flag word starts false; the 17 colours and alpha table A are stored in index order;
/// alpha table B index 5 is never stored by the original (an uninitialised read downstream), so it
/// arrives as the `alpha_b5_seam` parameter and is not invented here. A shared alpha property
/// (flags 0xec, blending switched on) is created, then for each index 0..17 in order: material A
/// (white emittance seam, alpha A), material B (white emittance seam, alpha B), geometry created
/// with size 5.0 and the colour and `true`, material A attached, a shader property created whose
/// flag bit 1, when set, zeroes its field before the bit is cleared, property type 3 removed and
/// the shader attached. Finally a shared material (white emittance seam, alpha 0.5) is created.
pub fn v005c9200(
    alpha_b5_seam: f32,
    mut make_geometry: impl FnMut(usize, Rgba) -> i32,
    mut shader_flag_seam: impl FnMut(usize) -> bool,
) -> DebugGeomSet {
    let colors: [Rgba; 17] = [
        [1.0, 0.0, 0.0, 1.0], [1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0],
        [0.0, 1.0, 0.5, 1.0], [0.0, 0.5, 1.0, 1.0], [1.0, 1.0, 0.0, 1.0], [0.0, 0.0, 1.0, 1.0],
        [0.5, 0.5, 1.0, 1.0], [1.0, 1.0, 1.0, 1.0], [0.0, 0.0, 0.0, 1.0], [1.0, 0.0, 1.0, 1.0],
        [0.75, 0.25, 1.0, 1.0], [1.0, 0.5, 0.0, 1.0], [1.0, 0.5, 0.5, 1.0], [1.0, 0.0, 1.0, 1.0],
        [0.75, 0.0, 0.0, 1.0],
    ];
    let alpha_a: [f32; 17] = [
        0.5, 1.0, 0.5, 1.0, 1.0, 1.0, 0.5, 0.5, 0.5, 0.5, 0.75, 0.25, 0.25, 0.5, 0.5, 0.5, 0.5,
    ];
    let mut alpha_b: [f32; 17] = [
        0.175, 0.35, 0.175, 0.35, 0.175, alpha_b5_seam, 0.175, 0.175, 0.175, 1.0, 0.175, 0.25,
        0.25, 0.175, 0.175, 0.175, 0.175,
    ];
    alpha_b[5] = alpha_b5_seam;
    let mut events: Vec<(u8, usize)> = Vec::new();
    events.push((1, 0));
    for i in 0..17usize {
        events.push((2, i));
        events.push((3, i));
        let _geom = make_geometry(i, colors[i]);
        events.push((4, i));
        if shader_flag_seam(i) {
            events.push((5, i));
        }
        events.push((6, i));
        events.push((7, i));
        events.push((8, i));
    }
    events.push((9, 0));
    DebugGeomSet { colors, alpha_a, alpha_b, events }
}

/// One point of view entry built by 005d5490.
#[derive(Debug, Clone, PartialEq)]
pub struct PovPoint {
    pub kind: i32,
    pub center: [f32; 3],
    pub radius: f32,
    pub weight: f32,
    pub reference_index: u32,
    pub composite_id: u32,
}

/// 005d5490: collect the distinct meshes of the triangle references in first-seen order; for each
/// distinct mesh (outer index i) and each of its triangles (inner index j) build one point:
/// kind 4, both edge points the zero seam point (so only the centre is observable), centre =
/// triangle centre, weight 1.0, radius = triangle radius + request field * 1.2000000476837158,
/// reference index all-ones, composite id i * 1000 + j. Each point is appended to the path list
/// and to the request list, in that order. `meshes` maps a mesh key to its (centre, radius) list.
pub fn v005d5490(
    reference_mesh_keys: &[usize],
    meshes: &[Vec<([f32; 3], f32)>],
    request_field: f32,
) -> (Vec<PovPoint>, Vec<PovPoint>) {
    let mut unique: Vec<usize> = Vec::new();
    for &key in reference_mesh_keys {
        if !unique.contains(&key) {
            unique.push(key);
        }
    }
    let mut path_points: Vec<PovPoint> = Vec::new();
    let mut request_points: Vec<PovPoint> = Vec::new();
    for (i, &key) in unique.iter().enumerate() {
        for (j, &(center, tri_radius)) in meshes[key].iter().enumerate() {
            let point = PovPoint {
                kind: 4,
                center,
                radius: tri_radius + request_field * 1.2000000476837158,
                weight: 1.0,
                reference_index: 0xffff_ffff,
                composite_id: (i * 1000 + j) as u32,
            };
            path_points.push(point.clone());
            request_points.push(point);
        }
    }
    (path_points, request_points)
}
