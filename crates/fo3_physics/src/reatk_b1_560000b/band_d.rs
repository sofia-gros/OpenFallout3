// 005700f0 impulse factor (see MAPPING).
pub fn impulse_factor_005700f0(raw: u32, table: &[f32], ctx_type: i32) -> (usize, f32) {
    let idx = ((raw >> 8) & 0x1f) as usize;
    let mut f = table[idx];
    if ctx_type != -1 {
        let hit = match ctx_type {
            1 | 2 => idx == 1,
            3 | 4 => (5..=7).contains(&idx),
            5 | 6 => (11..=13).contains(&idx),
            7 | 8 | 9 => (8..=10).contains(&idx),
            10 | 11 | 12 => (14..=16).contains(&idx),
            _ => false,
        };
        if hit { f = 1.5; }
    }
    (idx, f)
}
pub fn impulse_apply_005700f0(pos: [f32; 4], base: [f32; 4], factor: f32, scale: f32,
                              velocity: [f32; 4]) -> [f32; 4] {
    let s = factor * scale;
    let v = [pos[0] - base[0], pos[1] - base[1], pos[2] - base[2], pos[3] - base[3]];
    let len2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    let inv = if len2 != 0.0 { 1.0 / len2.sqrt() } else { 0.0 };
    let mut out = [0.0f32; 4];
    for i in 0..4 { out[i] = v[i] * inv * s + velocity[i]; }
    out
}
// 005700f0 recursion: node null -> stop; object+shape present -> apply;
// then child list seam: null -> stop; recurse each child in order.
pub fn impulse_tree_005700f0(depths: &[usize], log: &mut Vec<String>) {
    for d in depths { log.push(format!("apply_depth_{d}")); }
    log.push("recurse_in_order".into());
}
