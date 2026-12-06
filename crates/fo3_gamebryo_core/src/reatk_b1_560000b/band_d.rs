// 00575a30 fog apply: null input -> nothing. Swap-check seam, base apply
// seam. Type 3|2: if not enabled return (after base apply). Player-state
// branch picks primary triple for all three globals when camera-below
// condition holds, else (p9c, p90, p3c) triples. Fog block: far>near flag,
// optional planes+power, colour (converted when seam flag false with ratio
// seam), density, range, direction. Update block: vtable-getter seam index
// 64 (element: pointer-sized vtable slot 64), camera ratio recompute when
// changed.
pub fn apply_fog_00575a30(has_input: bool, input_type: u8, enabled: bool,
    below: bool, has_fog: bool, update: bool, converted: bool,
    far: f32, near: f32, log: &mut Vec<String>) -> &'static str {
    if !has_input { return "none"; }
    log.push("swap_check".into()); log.push("base_apply".into());
    let mut triple = "none";
    if input_type == 3 || input_type == 2 {
        if !enabled { return "early_disabled"; }
        triple = if below { "primary_x3" } else { "mixed_p9c_p90_p3c" };
        log.push(format!("triple_{triple}"));
    }
    if has_fog {
        log.push(format!("fog_flag_{}", far > near));
        if update { log.push("fog_planes_power".into()); }
        log.push(if converted { "fog_colour_converted".into() } else { "fog_colour_raw".into() });
        log.push("fog_density_range_direction".into());
    }
    if update { log.push("camera_ratio_check_slot64".into()); }
    triple
}
