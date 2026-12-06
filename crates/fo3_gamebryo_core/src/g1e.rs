// Group g1e: geometry builders.
// Evidence: 0x00ba9fe0, 0x00ba9c60, 0x00bb4cb0, 0x00bb36a0, 0x00bbed60, 0x00bb4860.

pub trait VertexHost {
    fn vertex(&self, index: i32) -> [f32; 3]; // seam: vertex fetch
    fn append_normal(&mut self, n: [f32; 3]); // seam: normal append
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let sum = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    let inv = 1.0f32 / sum.sqrt();
    [v[0] * inv, v[1] * inv, v[2] * inv]
}

fn cross(a: [f32; 3], p: [f32; 3]) -> [f32; 3] {
    [
        a[1] * p[2] - p[1] * a[2],
        a[2] * p[0] - p[2] * a[0],
        a[0] * p[1] - p[0] * a[1],
    ]
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

// 0x00ba9fe0: branch ring normals. Returns the new vertex counter.
pub fn branch_normals_9fe0<H: VertexHost>(host: &mut H, entry_count: i32, sides: u16, first_vertex: i32, vertices: u16) -> u16 {
    let mut vertices = vertices;
    for i in 0..entry_count {
        let ring = i * (sides as i32 + 1);
        for j in 0..=(sides as i32) {
            let prev_around = if j == 0 { ring + sides as i32 - 1 } else { ring + j - 1 };
            let next_around = if j == sides as i32 { ring + 1 } else { ring + j + 1 };
            let p_prev = host.vertex(prev_around + first_vertex);
            let p_next = host.vertex(next_around + first_vertex);
            let tan1 = normalize(sub(p_next, p_prev));
            let prev_along = if i == 0 { ring + j } else { (i - 1) * (sides as i32 + 1) + j };
            let next_along = if i == entry_count - 1 { ring + j } else { (i + 1) * (sides as i32 + 1) + j };
            let p_prev_a = host.vertex(prev_along + first_vertex);
            let p_next_a = host.vertex(next_along + first_vertex);
            let tan2 = normalize(sub(p_next_a, p_prev_a));
            host.append_normal(cross(tan1, tan2));
            vertices += 1;
        }
    }
    vertices
}

pub trait StripHost {
    fn submit_strip(&mut self, indices: &[u16]); // seam: strip submission (indices buffer, canon heap array)
    fn bump_counter(&mut self); // seam: strip counter increment (unk26++)
}

// 0x00ba9c60: grid strip index generation. Returns the filled buffer (canon
// hands the buffer to the strip object first, then fills it in place).
pub fn grid_strip_9c60<H: StripHost>(host: &mut H, rows: i32, cols: u16, base: u16) -> Vec<u16> {
    if cols < 2 {
        return Vec::new();
    }
    let cols_i = cols as i32;
    let step = if cols_i == 0 { 1.0f32 } else { cols as f32 / cols_i as f32 };
    let count = ((cols_i + 2) + (cols_i + 2)) * (rows - 1);
    let mut indices = vec![0u16; count.max(0) as usize];
    host.submit_strip(&indices); // canon submits the (unwritten) buffer first
    let mut v = 0.0f32;
    let mut i = 0usize;
    for _r in 0..rows - 1 {
        let start = v as i32;
        indices[i] = base + v as u16 + cols + 1;
        i += 1;
        indices[i] = base + v as u16;
        i += 1;
        v += step;
        for _c in 1..cols_i {
            indices[i] = base + v as u16 + cols + 1;
            i += 1;
            indices[i] = base + v as u16;
            i += 1;
            v += step;
        }
        indices[i] = (cols_i + cols_i + start) as u16 + base + 1;
        i += 1;
        indices[i] = base + start as u16 + cols;
        i += 1;
        let next = cols_i + start + 1;
        indices[i] = (cols_i + start) as u16 + base + 1;
        i += 1;
        indices[i] = base + start as u16 + cols + 1;
        i += 1;
        v = next as f32;
    }
    host.bump_counter();
    indices
}

pub trait LodGridHost {
    fn grid_len(&self) -> usize; // seam: grid size helper
    fn submit_indices(&mut self, level: u32, indices: &[u16], count: usize); // seam: resource submit
    fn bump_counter(&mut self); // seam: resource counter++
}

// 0x00bb4cb0: LOD strip builder.
#[allow(clippy::too_many_arguments)]
pub fn lod_strip_4cb0<H: LodGridHost>(
    host: &mut H,
    has_resource: bool,
    levels: u32,
    level: u32,
    base: u32,
    grid_size: usize,
    grid_columns: u32,
    min_rows: u32,
    half_columns: u32,
) {
    if !has_resource {
        return;
    }
    let t = if levels == 1 { 1.0f32 } else { 1.0f32 - level as f32 / (levels as f32 - 1.0) };
    let nr = grid_size as f32;
    let min_r = (min_rows + 1) as f32;
    let row_count = min_r + (nr - min_r) * t;
    let rows = row_count as i32;
    let num_rows = grid_size as f32;
    let row_intervals = rows - 1;
    let row_step = num_rows / row_intervals as f32;
    let min_c = (half_columns * 2 + 1) as f32;
    let max_c = grid_columns as f32;
    let column_count = min_c + (max_c - min_c) * t;
    let cols = column_count as i32;
    let col_step = max_c / (cols - 1) as f32;
    let count = ((cols * 2 + 1) * row_intervals - 1) as usize;
    let mut indices = vec![0u16; count];
    let mut out = 0usize;
    for row in 0..row_intervals {
        let first = (row_step * row as f32) as i32;
        let mut last = (row_step * (row + 1) as f32) as i32;
        if row == rows - 2 || last > (host.grid_len() - 1) as i32 {
            last = (host.grid_len() - 1) as i32;
        }
        let delta = last - first;
        if row % 2 == 0 {
            let row_base = grid_columns * first as u32;
            for col in 0..cols {
                let mut c = (col_step * col as f32) as u32;
                if col == cols - 1 { c = grid_columns - 1; }
                if c > grid_columns - 1 { c = grid_columns - 1; }
                indices[out] = (base + row_base + c) as u16;
                out += 1;
                indices[out] = (base + row_base + grid_columns * delta as u32 + c) as u16;
                out += 1;
            }
            if row < rows - 2 {
                indices[out] = indices[out - 1];
                out += 1;
            }
        } else {
            let row_base = grid_columns * first as u32;
            let mut col = cols - 1;
            while col >= 0 {
                let mut c = (col_step * col as f32) as u32;
                if col == cols - 1 { c = grid_columns - 1; }
                if c > grid_columns - 1 { c = grid_columns - 1; }
                indices[out] = (base + row_base + c) as u16;
                out += 1;
                indices[out] = (base + row_base + grid_columns * delta as u32 + c) as u16;
                out += 1;
                col -= 1;
            }
            if row < rows - 2 {
                indices[out] = indices[out - 1];
                out += 1;
            }
        }
    }
    host.submit_indices(level, &indices, count);
    host.bump_counter();
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GroupPoint {
    pub position: [f32; 3],
    pub index: u8,
    pub value: u32,
    pub normal: [f32; 3],
    pub tangent: [f32; 3],
    pub bitangent: [f32; 3],
    pub kind: u8,
    pub weight: f32,
    pub selector: u8,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BuiltGroup {
    pub count: u16,
    pub transforms: Vec<usize>, // float-element offsets into the matrix arena
    pub original_positions: Vec<f32>,
    pub weights: Vec<f32>,
    pub selectors: Vec<u8>,
    pub positions: Vec<f32>,
    pub kinds: Vec<u8>,
    pub indices: Vec<u8>,
    pub auxiliary: Vec<usize>, // element offsets into the auxiliary arena
    pub values: Vec<u32>,
    pub normals: Vec<f32>,
    pub tangents: Vec<f32>,
    pub bitangents: Vec<f32>,
}

