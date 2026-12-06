// Band C drafts.
// 0057d5c0 fog phase selection (pure core, see MAPPING).
pub fn fog_phase_0057d5c0(fog: f32, val: f32, tb: f32, y: f32, pct3: f32) -> (i32, u32, f32, bool) {
    let mut tmp = 1.0f32; let mut which: u32 = 0; let dval: i32; let mut p = false;
    if val < fog && fog < tb {
        p = true; dval = 0;
        let half = (tb - val) * 0.5; let mid = val + half;
        if fog < mid { tmp = 1.0 - (mid - fog) / half; which = 3; }
        else { tmp = 1.0 - (fog - mid) / half; which = 1; }
    } else if fog >= tb && fog <= y { dval = 1; }
    else if fog > y && fog < pct3 {
        p = true; dval = 2;
        let half = (pct3 - y) * 0.5; let mid = y + half;
        if fog < mid { tmp = 1.0 - (mid - fog) / half; which = 1; }
        else { tmp = 1.0 - (fog - mid) / half; which = 3; }
    } else if fog >= pct3 || fog <= val { dval = 3; } else { dval = 1; }
    (dval, which, tmp, p)
}
// 0057d5c0 driver: lazy-create 4 holders (register order 124,11c,128,120 in
// canon creation block; set-flag + f08=1 on all), mode 0/1 -> zero all four;
// else apply region (blend,tmp), optional second phase (1-tmp, blend),
// previous when present and blend<1 (1-blend,tmp) / (1-blend,1-tmp), else
// zero the previous pair. Phase pointers fall back to default seam.
pub fn apply_fog_0057d5c0(mode: u8, fog: f32, vals: [f32; 4], blend: f32,
    has_previous: bool, region_phases: &[Option<u32>; 4], prev_phases: &[Option<u32>; 4],
    log: &mut Vec<String>) -> [f32; 4] {
    let mut weights = [0.0f32; 4]; // [11c, 120, 124, 128] scaled-weight products recorded separately in log
    if mode == 1 || mode == 0 {
        log.push("zero_all".into()); return weights;
    }
    let (dval, which, tmp, p) = fog_phase_0057d5c0(fog, vals[0], vals[1], vals[2], vals[3]);
    let rp = region_phases[dval as usize].unwrap_or(0);
    log.push(format!("region_phase_{rp}_w_{blend}_{tmp}"));
    weights[0] = blend * tmp;
    if p {
        let rp2 = region_phases[which as usize].unwrap_or(0);
        log.push(format!("region_phase2_{rp2}_w_{}_{blend}", 1.0 - tmp));
        weights[1] = (1.0 - tmp) * blend;
    } else { log.push("zero_120".into()); }
    if has_previous && blend < 1.0 {
        let pp = prev_phases[dval as usize].unwrap_or(0);
        log.push(format!("prev_phase_{pp}_w_{}_{tmp}", 1.0 - blend));
        weights[2] = (1.0 - blend) * tmp;
        if p {
            let pp2 = prev_phases[which as usize].unwrap_or(0);
            log.push(format!("prev_phase2_{pp2}_w_{}_{}", 1.0 - blend, 1.0 - tmp));
            weights[3] = (1.0 - blend) * (1.0 - tmp);
        } else { log.push("zero_128".into()); }
    } else { log.push("zero_124_128".into()); }
    weights
}
// Quad geometry shared by 0057f4c0 / 00577490.
pub fn quad_geometry(extent: f32) -> ([[f32; 3]; 4], [[f32; 2]; 4], [u16; 6]) {
    let s = extent;
    ([[-s, s, 0.0], [-s, -s, 0.0], [s, s, 0.0], [s, -s, 0.0]],
     [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]],
     [0, 1, 2, 2, 1, 3])
}
// 0057f4c0: pre-init seam, two quads (extents seam a/b), colours (1,0,0,1)x4
// each, billboard nodes with flags |=2 and (bits & !5)|2, scale seam on the
// second, attach order, light (dimmer 1, both colours = global seam),
// controller fields 1/1/bytes 1,1, shell property passes (kind 6 then 7
// marker via unk90 0->1 in canon; recorded).
pub fn build_quad_0057f4c0(extent_a: f32, extent_b: f32, scale: f32, log: &mut Vec<String>) -> ([[f32; 3]; 4], [[f32; 3]; 4]) {
    log.push("pre_init".into());
    let (v1, _, idx) = quad_geometry(extent_a);
    let (v2, _, _) = quad_geometry(extent_b);
    log.push(format!("indices_{idx:?}"));
    log.push("billboard_a_flags".into()); log.push("attach_shape_a".into());
    log.push(format!("billboard_b_scale_{scale}")); log.push("attach_shape_b".into());
    log.push("attach_a_to_parent".into()); log.push("light_dimmer_1".into()); log.push("attach_light".into());
    log.push("controller_1_1_1_1".into());
    log.push("shell_pass_shape_a_k6".into()); log.push("shell_pass_shape_b_k7".into());
    (v1, v2)
}
// 0057c6b0: only when flags & 0x40: stars refresh seam if stars and mode in
// {3,2}; sun textures (two slots, second uses alt-path seam when the seam
// flag is false and name matches seam constant); moons created/deleted by
// moonFlags bits 7 and 6 (create only when absent, delete+null when bit
// clear — note canon deletes unconditionally on clear); root update seams;
// clear 0x40 at the end.
pub fn refresh_sky_0057c6b0(flags: &mut u32, mode: u8, has_stars: bool, has_sun: bool,
    moon_flags: u8, masser: &mut bool, secunda: &mut bool,
    sun_tex: [Option<u32>; 2], alt_match: bool, alt_flag: bool, log: &mut Vec<String>) {
    if *flags & 0x40 == 0 { return; }
    if has_stars && (mode == 3 || mode == 2) { log.push("stars_refresh".into()); }
    if has_sun && (mode == 3 || mode == 2) {
        for slot in 0..2 {
            let mut used_alt = false;
            if slot == 1 && !alt_flag && alt_match { used_alt = true; }
            log.push(format!("sun_slot_{slot}_alt_{used_alt}"));
            log.push(format!("sun_visible_{slot}_{}", sun_tex[slot].is_some()));
        }
    }
    if (moon_flags >> 7) != 0 && !*masser { *masser = true; log.push("masser_create".into()); }
    else if (moon_flags >> 7) == 0 { *masser = false; log.push("masser_delete".into()); }
    if ((moon_flags >> 6) & 1) != 0 && !*secunda { *secunda = true; log.push("secunda_create".into()); }
    else if ((moon_flags >> 6) & 1) == 0 { *secunda = false; log.push("secunda_delete".into()); }
    log.push("root_update".into()); log.push("root_quad_update_zero".into());
    *flags &= !0x40u32;
}
// 00579dc0 particle alpha core.
pub fn rain_alpha_current(blend: f32, thr_a: f32) -> f32 { if blend > thr_a { (blend - thr_a) / (1.0 - thr_a) } else { 0.0 } }
pub fn rain_alpha_previous(blend: f32, thr_b: f32) -> f32 { if blend < thr_b { 1.0 - blend / thr_b } else { 0.0 } }
pub fn rain_particles(count: u16, alpha: f32, max_vertices: u16) -> (u16, u16) {
    let per = if count == 0 { 0 } else { max_vertices / count };
    let particles = (count as f32 * alpha) as u16;
    (particles, per * particles)
}
// 00579dc0 driver (state machine over seams): hide = mode 1|0; thresholds
// A = weatherA data(6,0.999,0) or 0, B = weatherB previous-precip or 0.001.
// Global-flag branch: remove+release previous then current, rebuild both
// weathers' precip seams. Else cached path comparisons. blend>=1 releases
// previous. total accumulation and hide-flag application at end.
pub fn rain_update_00579dc0(mode: u8, blend: f32, has_current: bool, has_previous: bool,
    global_flag: bool, hide_extra: bool, log: &mut Vec<String>) -> bool {
    let mut hide = mode == 1 || mode == 0;
    if global_flag {
        log.push("remove_release_previous".into()); log.push("remove_release_current".into());
        log.push("rebuild_prev".into()); log.push("rebuild_cur".into());
    }
    if blend >= 1.0 && has_previous { log.push("release_previous_blend_full".into()); }
    if has_current || has_previous {
        log.push("accumulate_elapsed".into());
        if hide_extra { hide = true; }
        if has_current { log.push("apply_current_alpha".into()); }
        if has_previous { log.push("apply_previous_alpha".into()); }
    }
    if has_current { log.push(format!("current_hide_{hide}")); }
    if has_previous { log.push(format!("previous_hide_{hide}")); }
    hide
}
