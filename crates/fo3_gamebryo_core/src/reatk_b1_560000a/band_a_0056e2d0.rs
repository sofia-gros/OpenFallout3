// 0x0056e2d0: rebuild six wall shapes around a box.
pub struct WallBox {
    pub low: [f32; 3],
    pub high: [f32; 3],
}
pub struct WallResult {
    pub low: [f32; 4],
    pub high: [f32; 4],
    pub filter: u32,
    pub system_is_part: bool,
}

pub fn build_walls(
    flags: u32,
    radius: f32,
    padding: f32,
    height: f32,
    bx: &WallBox,
    counter: &mut u32,
) -> Vec<WallResult> {
    let system_is_part = flags & 1 != 0;
    let mut out = Vec::new();
    for i in 0..6 {
        let elevation = if flags & 1 != 0 { 0.0 } else { height };
        let (lo, hi) = match i {
            0 => (
                [0.0, bx.low[2] - padding, bx.low[1] - padding, bx.low[0] - padding],
                [0.0, bx.low[2] - radius, bx.high[1] + padding, bx.high[0] + padding],
            ),
            1 => (
                [0.0, bx.high[2] + elevation + radius, bx.low[1] - padding, bx.low[0] - padding],
                [0.0, bx.high[2] + padding + elevation, bx.high[1] + padding, bx.high[0] + padding],
            ),
            2 => (
                [0.0, bx.low[2] - radius, bx.low[1] - padding, bx.low[0] - radius],
                [0.0, bx.high[2] + elevation + radius, bx.low[1] - radius, bx.high[0] + radius],
            ),
            3 => (
                [0.0, bx.low[2] - radius, bx.low[1] - padding, bx.low[0] - padding],
                [0.0, bx.high[2] + elevation + radius, bx.high[1] + padding, bx.low[0] - radius],
            ),
            4 => (
                [0.0, bx.low[2] - radius, bx.low[1] - padding, radius + bx.high[0]],
                [0.0, bx.high[2] + elevation + radius, bx.high[1] + padding, padding + bx.high[0]],
            ),
            _ => (
                [0.0, bx.low[2] - radius, bx.high[1] + radius, bx.low[0] - radius],
                [0.0, bx.high[2] + elevation + radius, padding + bx.high[1], bx.high[0] + radius],
            ),
        };
        let mut group = (*counter + 1) & 0xffff;
        *counter = group;
        if group == 0 {
            *counter = 10;
            group = 10;
        }
        out.push(WallResult { low: lo, high: hi, filter: group << 16, system_is_part });
    }
    out
}
