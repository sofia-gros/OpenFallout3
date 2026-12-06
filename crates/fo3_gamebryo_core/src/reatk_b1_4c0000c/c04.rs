//! Quad location, terrain normals, colour blending, land texture
//! setup, land-data teardown and default land data creation
//! (addresses in MAPPING.md).

/// 0x004cb4f0: locates the triangle under a position. Rejects when
/// there is no loaded data / no mesh, or the position lies outside
/// [base, base+4096] on either axis (base = cell * 4096). Computes
/// the 2048-grid with the exact-multiple decrement, the cell index
/// gy*2+gx, the 128-quad likewise, then picks the triangle vertices
/// by flip parity and the fQuadX/fQuadY comparison (even: verts
/// [qy*17+qx, (qy+1)*17+qx+1] plus the comparison vertex; odd:
/// [qy*17+qx+1, (qy+1)*17+qx] plus the sum>128 comparison vertex).
/// Vertex-exact positions (both coordinates multiples of 128) take
/// the integer shortcut; otherwise the closest of the three
/// vertices by 2D distance wins (strict <, first wins ties). The
/// final position is land-base + the chosen vertex; with recurse
/// set, the body recurses once with recurse=false.
#[derive(Default)]
pub struct QuadData {
    pub fx: f32, pub fy: f32, pub grid_x: i32, pub grid_y: i32,
    pub cell: i32, pub cell_x: f32, pub cell_y: f32,
    pub quad_x: i32, pub quad_y: i32, pub quad: i32,
    pub fquad_x: f32, pub fquad_y: f32,
    pub flip: bool, pub upper: bool, pub verts: [i32; 3],
    pub vertex: i32, pub pos: [f32; 3],
}
pub fn quad_locate(d: &mut QuadData, pos: [f32; 3], recurse: bool, loaded: bool, mesh_any: bool,
                   cell_xy: (i32, i32), land_base: (f32, f32),
                   vertex_at: impl Fn(i32, i32) -> [f32; 3]) -> bool {
    let base_x = cell_xy.0 as f32 * 4096.0;
    let base_y = cell_xy.1 as f32 * 4096.0;
    if !loaded || !mesh_any { return false; }
    if pos[0] < base_x || pos[0] > base_x + 4096.0 || pos[1] < base_y || pos[1] > base_y + 4096.0 { return false; }
    d.fx = pos[0] - base_x;
    d.fy = pos[1] - base_y;
    d.grid_x = (d.fx / 2048.0) as i32;
    if (d.fx as i32) % 2048 == 0 && (d.fx as i32) != 0 { d.grid_x -= 1; }
    d.grid_y = (d.fy / 2048.0) as i32;
    if (d.fy as i32) % 2048 == 0 && (d.fy as i32) != 0 { d.grid_y -= 1; }
    d.cell = d.grid_y * 2 + d.grid_x;
    let corner_x = d.grid_x * 16 * 128 + base_x as i32;
    let corner_y = d.grid_y * 16 * 128 + base_y as i32;
    d.cell_x = pos[0] - corner_x as f32;
    d.cell_y = pos[1] - corner_y as f32;
    d.quad_x = (d.cell_x / 128.0) as i32;
    if (d.cell_x as i32) % 128 == 0 && (d.cell_x as i32) != 0 { d.quad_x -= 1; }
    d.quad_y = (d.cell_y / 128.0) as i32;
    if (d.cell_y as i32) % 128 == 0 && (d.cell_y as i32) != 0 { d.quad_y -= 1; }
    let quad_corner_x = d.quad_x * 128 + corner_x;
    let quad_corner_y = d.quad_y * 128 + corner_y;
    d.fquad_x = pos[0] - quad_corner_x as f32;
    d.fquad_y = pos[1] - quad_corner_y as f32;
    d.quad = d.cell;
    if (d.quad_x + d.quad_y) % 2 == 0 {
        d.flip = false;
        d.verts[1] = d.quad_y * 17 + d.quad_x;
        d.verts[2] = (d.quad_y + 1) * 17 + d.quad_x + 1;
        if d.fquad_x > d.fquad_y {
            d.verts[0] = d.quad_y * 17 + d.quad_x + 1;
            d.upper = false;
        } else {
            d.verts[0] = (d.quad_y + 1) * 17 + d.quad_x;
            d.upper = true;
        }
    } else {
        d.flip = true;
        d.verts[1] = d.quad_y * 17 + d.quad_x + 1;
        d.verts[2] = (d.quad_y + 1) * 17 + d.quad_x;
        if d.fquad_x + d.fquad_y > 128.0 {
            d.verts[0] = (d.quad_y + 1) * 17 + d.quad_x + 1;
            d.upper = true;
        } else {
            d.verts[0] = d.quad_y * 17 + d.quad_x;
            d.upper = false;
        }
    }
    if (pos[0] as i32) % 128 == 0 && (pos[1] as i32) % 128 == 0 {
        d.vertex = ((d.cell_y as i32 / 128) * 17 + (d.cell_x as i32 / 128)) as i32;
    } else {
        let mut best = 0.0f32;
        let mut ibest = 0usize;
        for i in 0..3 {
            let v = vertex_at(d.cell, d.verts[i]);
            let dx = (land_base.0 + v[0]) - pos[0];
            let dy = (land_base.1 + v[1]) - pos[1];
            let dist = (dx * dx + dy * dy).sqrt();
            if i == 0 || dist < best { best = dist; ibest = i; }
        }
        d.vertex = d.verts[ibest];
    }
    let v = vertex_at(d.cell, d.vertex);
    d.pos = [land_base.0 + v[0], land_base.1 + v[1], v[2]];
    if recurse {
        let p = d.pos;
        return quad_locate(d, p, false, loaded, mesh_any, cell_xy, land_base, vertex_at);
    }
    true
}

/// 0x004cc450: terrain normal/tangent. When the sampled position
/// equals the vertex centre (z flattened), the vertex normal is
/// copied to both outputs. Otherwise the blend factors are
/// fract(position/128) per axis (the 0x004b1520 seam modelled as
/// f32::rem_euclid by the caller-supplied values), the normal is
/// the bilinear blend of (edgeA, u, c) selected by the two flip
/// flags in the body's four cases, unitised; the tangent is the
/// unit cross of the two position edges, order swapped when
/// exactly one flip is set.
pub struct TerrainSample {
    pub at_vertex: bool,
    pub frac_x: f32, pub frac_y: f32,
    pub vertex_normal: [f32; 3],
    pub n_edge_a: [f32; 3], pub n_u: [f32; 3], pub n_c: [f32; 3],
    pub p_edge_a: [f32; 3], pub p_u: [f32; 3], pub p_c: [f32; 3],
    pub flip_a: bool, pub flip_b: bool,
    pub default_normal: [f32; 3],
}
fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn mul(a: [f32; 3], s: f32) -> [f32; 3] { [a[0] * s, a[1] * s, a[2] * s] }
fn unit(a: [f32; 3]) -> [f32; 3] { let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt(); if l == 0.0 { a } else { mul(a, 1.0 / l) } }
fn unit_cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { unit([a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]) }
pub fn terrain_normal_tangent(s: &TerrainSample) -> ([f32; 3], [f32; 3]) {
    if s.at_vertex { return (s.vertex_normal, s.vertex_normal); }
    let blended = s.frac_x;
    let point_b = s.frac_y;
    let (ea, u, c) = (s.n_edge_a, s.n_u, s.n_c);
    let mut v = s.default_normal;
    if !s.flip_a && !s.flip_b { v = add(mul(add(mul(u, 1.0 - blended), mul(ea, blended)), 1.0 - point_b), mul(c, point_b)); }
    if !s.flip_a && s.flip_b { v = add(mul(add(mul(ea, 1.0 - blended), mul(c, blended)), point_b), mul(u, 1.0 - point_b)); }
    if s.flip_a && !s.flip_b { v = add(mul(add(mul(ea, 1.0 - blended), mul(u, blended)), 1.0 - point_b), mul(c, point_b)); }
    if s.flip_a && s.flip_b { v = add(mul(add(mul(c, 1.0 - blended), mul(ea, blended)), point_b), mul(u, 1.0 - point_b)); }
    let normal = unit(v);
    let a = sub(s.p_edge_a, s.p_u);
    let edge_b = sub(s.p_edge_a, s.p_c);
    let tangent = if (s.flip_a && !s.flip_b) || (!s.flip_a && s.flip_b) { unit_cross(a, edge_b) } else { unit_cross(edge_b, a) };
    (normal, tangent)
}

/// Colour channel helpers for 0x004cd700: scale(c, k) multiplies
/// rgb by k (alpha untouched in the scale helper used by the body),
/// and combine follows scale-then-add chains; the body builds
/// out = ((1-fy or fy applied) ...) — modelled directly in
/// `blend_vertex_colours`.
pub fn scale_colour(c: [f32; 4], k: f32) -> [f32; 4] { [c[0] * k, c[1] * k, c[2] * k, c[3]] }
pub fn add_colour(a: [f32; 4], b: [f32; 4]) -> [f32; 4] { [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]] }

/// 0x004cd700: samples the three triangle vertex colours and blends
/// them by the position fractions fx = fract(x/128), fy =
/// fract(y/128) (fmod then * 0.0078125) with the term order chosen
/// by (flag4C, flag4D). The chain semantics of the body are
/// scale/add sequences; the four cases are reproduced term by
/// term: each case is add(add(scale(t1), scale(t2)) scaled, ...)
/// following the nested calls: outer = scale(1-f, A).add(scale(f,
/// B)) then .scale2(1-g).add(scale(g, C)) where scale2 multiplies
/// all four channels (the 0x004c37e0 helper). Returns None when the
/// quad locate seam fails.
pub fn blend_vertex_colours(locate_ok: bool, colours: [[f32; 4]; 3], pos: (f32, f32), flag_c: bool, flag_d: bool) -> Option<[f32; 4]> {
    if !locate_ok { return None; }
    let fx = (pos.0 % 128.0) * 0.0078125;
    let fy = (pos.1 % 128.0) * 0.0078125;
    let (c0, c1, c2) = (colours[0], colours[1], colours[2]);
    fn chain(a: [f32; 4], b: [f32; 4], c: [f32; 4], fa: f32, fb: f32, g_outer: f32, g_c: f32) -> [f32; 4] {
        let inner = add_colour(scale_colour(a, fa), scale_colour(b, fb));
        let scaled = [inner[0] * g_outer, inner[1] * g_outer, inner[2] * g_outer, inner[3] * g_outer];
        add_colour(scaled, scale_colour(c, g_c))
    }
    let out = match (flag_c, flag_d) {
        (false, false) => chain(c1, c0, c2, 1.0 - fx, fx, 1.0 - fy, fy),
        (false, true) => chain(c0, c2, c1, 1.0 - fx, fx, fy, 1.0 - fy),
        (true, false) => chain(c0, c1, c2, 1.0 - fx, fx, 1.0 - fy, fy),
        (true, true) => chain(c2, c0, c1, 1.0 - fx, fx, fy, 1.0 - fy),
    };
    Some(out)
}

/// 0x004cdb00: per quadrant (4): skip when nodes or the manager are
/// missing; take child 0's property of kind 3; keep it only when
/// its field is in 7..=0xb; when either texture slot is empty, set
/// both textures from the manager at the cell centre point
/// ((gx+0.5)*4096, (gy+0.5)*4096), pick the quadrant offset, and
/// when the manager hit test succeeds compute the wrapped
/// (gx - vx + off.x) / vw, (gy - vy + off.y) / vw colour.
/// Returns the ordered events.
pub struct QuadProp { pub kind_field: i32, pub tex_a_empty: bool, pub tex_b_empty: bool }
pub struct LandTextureSetup { pub grid: (i32, i32), pub quads: Vec<Option<QuadProp>>, pub has_nodes: bool, pub has_manager: bool, pub hit: Option<(i32, i32, i32)> }
pub fn setup_land_textures(s: &LandTextureSetup) -> Vec<String> {
    let mut ev = Vec::new();
    if !s.has_manager { ev.push("manager:none".into()); }
    let offsets = [(0.0f32, 0.0f32), (0.5, 0.0), (0.0, 0.5), (0.5, 0.5)];
    for quad in 0..4usize {
        if !s.has_nodes || !s.has_manager { continue; }
        let prop = match &s.quads[quad] { Some(p) => p, None => continue };
        if !(7..=0xb).contains(&prop.kind_field) { continue; }
        if prop.tex_a_empty || prop.tex_b_empty {
            ev.push(format!("set-tex:{}", quad));
            let (ox, oy) = offsets[quad];
            if let Some((vw, vx, vy)) = s.hit {
                let mut r = (s.grid.0 as f32 - vx as f32 + ox) / vw as f32;
                let mut g = (s.grid.1 as f32 - vy as f32 + oy) / vw as f32;
                while r > 1.0 { r -= 1.0; }
                while r < 0.0 { r += 1.0; }
                while g > 1.0 { g -= 1.0; }
                while g < 0.0 { g += 1.0; }
                ev.push(format!("colour:{}:{}:{}", quad, r, g));
            }
        }
    }
    ev
}

/// 0x004cfbe0: teardown. Clears flag bit 3, runs the sub-teardown
/// seam, then per slot (4): frees the embedded pair, the three
/// single arrays and the map contents (each node's 16 pointers are
/// zeroed then freed, then the node), clears each map; finally
/// frees the four arrays in body order (arr4, arr1, arr3, arr2),
/// releases the reference-counted pointer (decrement; on zero the
/// deleting destructor runs), deletes the data block and nulls it.
/// Returns the ordered free events.
pub fn teardown_land_data(has_data: bool, slots: usize, map_nodes: &[usize], ref_count: Option<i32>) -> Vec<String> {
    let mut ev = vec!["clear-flag:8".to_string(), "sub-teardown".to_string()];
    if has_data {
        for i in 0..slots {
            ev.push(format!("free-emb:{}:inner", i));
            ev.push(format!("free-emb:{}", i));
            ev.push(format!("free-arr1:{}", i));
            ev.push(format!("free-arr2:{}", i));
            ev.push(format!("free-arr3:{}", i));
            ev.push(format!("free-arr4:{}", i));
            for _ in 0..map_nodes.get(i).copied().unwrap_or(0) {
                ev.push("zero-ptrs:16".into());
                ev.push("free-node".into());
            }
            ev.push(format!("clear-map:{}", i));
        }
        ev.push("free:arr4".into());
        ev.push("free:arr1".into());
        ev.push("free:arr3".into());
        ev.push("free:arr2".into());
        if let Some(rc) = ref_count {
            if rc != 0 {
                if rc - 1 == 0 { ev.push("ref-destruct".into()); }
            }
            ev.push("clear-ref".into());
        }
    }
    ev.push("delete-data".into());
    ev
}

/// 0x004d04b0: creates the default loaded land data. When data and
/// its vertices already exist it returns false untouched. Otherwise
/// it allocates the data with the cell grid coordinates, the four
/// quadrant pointer arrays, and per quadrant: 0x121 vertices copied
/// from the template seam (0xd8c bytes) with every z replaced by
/// the land height when it differs from -2048.0, 0x121 colours
/// (0x1210 bytes), normals (0xd8c), texture indices (0x121 bytes),
/// the weight pointer array over one zeroed 0x2420-byte block of
/// 8-float strides, the base texture token, and a zeroed 6-int
/// layer array. Returns (created, events).
pub fn create_default_land_data(has_data: bool, has_vertices: bool, height: f32) -> (bool, Vec<String>) {
    if has_data && has_vertices { return (false, Vec::new()); }
    let mut ev = vec!["alloc-data".to_string(), "grid".to_string(), "alloc-arrays:4".to_string()];
    for i in 0..4 {
        ev.push(format!("verts:{}:copy:3468", i));
        if height != -2048.0 { ev.push(format!("verts:{}:set-z", i)); }
        ev.push(format!("colours:{}:copy:4624", i));
        ev.push(format!("normals:{}:copy:3468", i));
        ev.push(format!("texidx:{}:copy:289", i));
        ev.push(format!("weights:{}:block:9248", i));
        ev.push(format!("basetex:{}", i));
        ev.push(format!("layers:{}:zero:24", i));
    }
    (true, ev)
}
