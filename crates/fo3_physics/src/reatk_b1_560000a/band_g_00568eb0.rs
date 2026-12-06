// 0x00568eb0: proximity / overlap check for a reference.
pub const OVERLAP_SCALE: f64 = 0.1428767293691635;
pub fn overlap_check(
    flag800: bool,
    chain_target: Option<[f32; 3]>,
    pos: [f32; 3],
    threshold: f32,
    is_player: bool,
    src_z: f32,
    z_offset: f32,
    query: &dyn Fn([f32; 3], bool) -> bool,
) -> bool {
    if flag800 {
        if let Some(tp) = chain_target {
            let dx = pos[0] - tp[0];
            let dy = pos[1] - tp[1];
            let dz = pos[2] - tp[2];
            return (dx * dx + dy * dy + dz * dz).sqrt() < threshold;
        }
    }
    let mut scaled = [
        (pos[0] as f64 * OVERLAP_SCALE) as f32,
        (pos[1] as f64 * OVERLAP_SCALE) as f32,
        (pos[2] as f64 * OVERLAP_SCALE) as f32,
    ];
    if is_player && scaled[2] > src_z {
        scaled[2] -= (z_offset as f64 * OVERLAP_SCALE) as f32;
    }
    query(scaled, is_player)
}
