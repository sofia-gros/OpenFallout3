// ---- 0x005b5b50: finalize geometry arrays ----------------------------------------------
// Trace: for each of positions/normals (3 floats), texcoords (2 floats),
// colors (4 floats): allocate count elements, memcpy from the source
// (byte count = count * element size: 12, 12, 8, 16 bytes), free the source
// through the old heap, null the source. Triangles use the other allocator
// with element size from the canon struct (seam parameter).
pub trait GeometrySeams {
    fn alloc_f32s(&mut self, n: usize) -> Vec<f32>;
    fn free_source(&mut self, which: u32);
    fn alloc_bytes(&mut self, n: usize) -> Vec<u8>;
}

pub struct GeometryArrays {
    pub vertex_count: usize,
    pub triangle_count: usize,
    pub source_positions: Vec<f32>,
    pub source_normals: Vec<f32>,
    pub source_texcoords: Vec<f32>,
    pub source_colors: Vec<f32>,
    pub source_triangles: Vec<u8>,
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub texcoords: Vec<f32>,
    pub colors: Vec<f32>,
    pub triangles: Vec<u8>,
}

// 0x005b5b50
pub fn finalize_geometry<S: GeometrySeams>(g: &mut GeometryArrays, triangle_elem_size: usize, seams: &mut S) {
    let n = g.vertex_count;
    g.positions = seams.alloc_f32s(n * 3);
    g.positions.copy_from_slice(&g.source_positions[..n * 3]);
    seams.free_source(0);
    g.source_positions = Vec::new();
    g.normals = seams.alloc_f32s(n * 3);
    g.normals.copy_from_slice(&g.source_normals[..n * 3]);
    seams.free_source(1);
    g.source_normals = Vec::new();
    g.texcoords = seams.alloc_f32s(n * 2);
    g.texcoords.copy_from_slice(&g.source_texcoords[..n * 2]);
    seams.free_source(2);
    g.source_texcoords = Vec::new();
    g.colors = seams.alloc_f32s(n * 4);
    g.colors.copy_from_slice(&g.source_colors[..n * 4]);
    seams.free_source(3);
    g.source_colors = Vec::new();
    let bytes = g.triangle_count * triangle_elem_size;
    g.triangles = seams.alloc_bytes(bytes);
    g.triangles.copy_from_slice(&g.source_triangles[..bytes]);
    seams.free_source(4);
    g.source_triangles = Vec::new();
}
