//! VA 0x005b0ef0: skinned decal builder — computable core.
//! Geometry streams, skinning and the final attach call are seams.

/// Body-part id decoding, shared by both decal builders in the original.
pub fn decode_part_id(mut id: u16) -> u16 {
    if id > 1000 { id /= 1000; }
    else { while id > 100 { id -= 100; } }
    id
}

/// Weight loading: w[3] is the remainder after the first three weights.
pub fn load_weights(source: &[f32; 3]) -> [f32; 4] {
    let mut remaining = 1.0f32;
    let mut w = [0.0f32; 4];
    for i in 0..3 { remaining -= source[i]; w[i] = source[i]; }
    w[3] = remaining;
    w
}

pub fn nonnegative(value: f32, threshold: f32) -> f32 {
    if value < threshold { 0.0 } else { value }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct P3 { pub x: f32, pub y: f32, pub z: f32 }

/// Per-vertex decal coordinates (projection seam supplies `projected`).
/// `z_falloff` is the unidentified global multiplier seam.
pub fn decal_coord(projected: P3, position: P3, local_dir: P3, extent: f32, z_falloff: f32, nonneg_threshold: f32) -> P3 {
    let dot = position.x * local_dir.x + position.y * local_dir.y + position.z * local_dir.z;
    let factor = (1.0f64 - nonnegative(dot, nonneg_threshold) as f64).powf(10.0);
    let absolute = (projected.z as f64).abs();
    P3 {
        x: projected.x / extent + 0.5,
        y: projected.y / extent + 0.5,
        z: ((1.0 - absolute * z_falloff as f64) * factor) as f32,
    }
}

#[derive(Clone, Copy, Default)]
pub struct PartIn {
    pub enabled: bool,
    pub id: u16,
    pub triangle_count: u16,
    pub vertex_count: u16,
}

/// First pass: count triangles of selected parts. Returns (total, any, selected part indices).
pub fn select_parts(parts: &[PartIn], mask: u32) -> (u32, bool, Vec<usize>) {
    let mut total = 0u32;
    let mut selected = Vec::new();
    for (k, p) in parts.iter().enumerate() {
        let decoded = decode_part_id(p.id);
        if p.enabled && (mask & (1u32 << (decoded + 1))) != 0 {
            total += p.triangle_count as u32;
            selected.push(k);
        }
    }
    (total, !selected.is_empty(), selected)
}

/// Swap first/last of the last three indices (strip parity fix), both buffers.
pub fn parity_swap(global: &mut [u16], local: &mut [u16]) {
    let g = global.len();
    global.swap(g - 3, g - 1);
    let l = local.len();
    local.swap(l - 3, l - 1);
}

/// Dedup-append a vertex into the global map; returns the global index used.
pub fn map_global(map: &mut [i32], vertex: usize, next: &mut u16) -> u16 {
    if map[vertex] == -1 {
        map[vertex] = *next as i32;
        *next += 1;
        map[vertex] as u16
    } else {
        map[vertex] as u16
    }
}
