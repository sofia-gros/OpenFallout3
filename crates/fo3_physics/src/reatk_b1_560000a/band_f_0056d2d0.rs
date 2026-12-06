// 0x0056d2d0: accumulate scene bounds.
pub fn accumulate_bounds(
    root_present: bool,
    scene_present: bool,
    boxes: &[([f32; 4], [f32; 4])],
    seed_hi: f32,
    seed_lo: f32,
    found_hi: f32,
    found_lo: f32,
    output: &mut ([f32; 4], [f32; 4]),
) -> bool {
    if !root_present || !scene_present {
        return false;
    }
    let mut lower = [seed_lo; 4];
    let mut upper = [seed_hi; 4];
    // canon seeds upper/lower from two distinct global vectors; modelled as
    // per-component min/max accumulation from those seeds.
    for (lo, hi) in boxes {
        for i in 0..4 {
            if lo[i] < lower[i] {
                lower[i] = lo[i];
            }
            if hi[i] > upper[i] {
                upper[i] = hi[i];
            }
        }
    }
    *output = (lower, upper);
    upper[0] != found_hi && lower[0] != found_lo
}
