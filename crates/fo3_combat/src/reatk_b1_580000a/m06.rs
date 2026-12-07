//! Owner updates, construction and teardown (addresses in MAPPING.md).

/// 005995f0: when the actor value is in (0, 1], load on first use (seam)
/// and invoke the helper (seam) with (3, 0, keyword, value).
pub fn gated_helper(keyword: i32, loaded: &mut bool, mut get_av: impl FnMut(i32) -> f32, mut load: impl FnMut(), mut helper: impl FnMut(i32, i32, i32, f32)) {
    let value = get_av(0);
    if !(value > 0.0 && value <= 1.0) {
        return;
    }
    if !*loaded {
        load();
        *loaded = true;
    }
    helper(3, 0, keyword, value);
}

/// 00599670: proximity toggle. The distance constant 10.0 is the annotated
/// value of the shared double constant in the canon bodies; the threshold
/// is a seam parameter. The state call is a seam closure.
pub fn proximity_toggle(pos: [f32; 3], origin: [f32; 3], threshold: f64, flagged: bool, param: i32, mut set: impl FnMut(i32)) {
    let delta = [pos[0] - origin[0], pos[1] - origin[1], pos[2] - origin[2]];
    let dist = ((delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]) as f64).sqrt() as f32;
    if ((dist as f64) > threshold + 10.0 && !flagged) || param == 0 {
        set(0);
    } else if (threshold - 10.0 > (dist as f64) && flagged) || param == 1 {
        set(1);
    }
}

/// 00599780: construction result, fields in body assignment order.
pub struct NodeInit {
    pub f_dc: f32, pub b_d5: bool, pub b_d4: bool, pub b_d6: bool,
    pub b_d7: bool, pub b_d8: bool, pub b_e0: bool, pub b_e1: bool,
    pub child_none: bool, pub matrix_identity: bool, pub b_e2: bool,
    pub dw_e8: i32, pub b_ec: bool,
}
/// 00599780
pub fn node_init() -> NodeInit {
    NodeInit {
        f_dc: -1.0, b_d5: false, b_d4: false, b_d6: true, b_d7: true,
        b_d8: false, b_e0: false, b_e1: false, child_none: true,
        matrix_identity: true, b_e2: false, dw_e8: 0, b_ec: false,
    }
}

/// 0059aa00 persistent state: `previous` is initialised from the magnitude
/// on the first call, as with the canon function-local static.
pub struct WaveState { pub magnitude: f32, pub previous: f32, pub started: bool }
/// 0059aa00 settings seam.
pub struct WaveSettings {
    pub period: f32, pub blend4_c: f32, pub fourth_c: f32, pub blend3_c: f32,
    pub third_c: f32, pub blend2_c: f32, pub blend1_c: f32,
}
fn wave_blend(coefficient: f32, sum: f32) -> f32 {
    // Canon: (float)((1.0f - coefficient) + coefficient * sum * 0.5) — the
    // complement and the product are each evaluated in float, then the
    // sum is formed in double.
    ((1.0f32 - coefficient) as f64 + (coefficient * sum) as f64 * 0.5) as f32
}
/// 0059aa00: per-channel phase advance and table emission (seams), then the
/// four blended outputs (seam).
#[allow(clippy::too_many_arguments)]
pub fn wave_update(st: &mut WaveState, phases: &mut [f32; 4], freqs: &[[f32; 2]; 4], table_x: &[f32; 512], table_y: &[f32; 512], step: f32, s: &WaveSettings, mut emit_wave: impl FnMut(i32, f32, f32), mut emit_final: impl FnMut(f32, f32, f32, f32)) {
    if !st.started {
        st.previous = st.magnitude;
        st.started = true;
    }
    let magnitude = st.magnitude;
    let previous = st.previous;
    let wave_scale = (magnitude as f64 * 0.61000001430511474609375) as f32;
    let mut sum = 0.0f32;
    for i in 0..4 {
        phases[i] += step;
        if magnitude != 0.0 {
            phases[i] = phases[i] * previous / magnitude;
        }
        let elapsed = (magnitude as f64 * 20.0) as f32;
        let table_scale = 512.0f64 / s.period as f64;
        let phase_x = freqs[i][0] * elapsed * phases[i];
        let first = table_x[((phase_x as f64 * table_scale) as i32 & 0x1ff) as usize];
        let phase_y = elapsed * freqs[i][1] * phases[i];
        let second = table_y[(table_scale * phase_y as f64) as i32 as usize & 0x1ff];
        if i == 2 {
            sum += first.abs();
            sum += second.abs();
        }
        emit_wave(i as i32, first * wave_scale, second * wave_scale);
    }
    let fourth = step * s.fourth_c * wave_blend(s.blend4_c, sum);
    let third = s.third_c * step * wave_blend(s.blend3_c, sum);
    let second_out = wave_blend(s.blend2_c, sum) * magnitude;
    let first_out = wave_blend(s.blend1_c, sum) * magnitude;
    emit_final(first_out, second_out, third, fourth);
    st.previous = magnitude;
}

/// 0059ac70: query (seam) -> notify (seam) -> free a returned token (seam).
pub fn interface_dispatch(value: i32, mut query: impl FnMut(i32) -> (bool, Option<i32>), mut notify: impl FnMut(i32), mut free: impl FnMut(i32)) {
    let (ok, result) = query(value);
    if ok {
        notify(value);
        if let Some(token) = result {
            free(token);
        }
    }
}

/// 0059b000: teardown sequence as an event seam. Global refcounts are
/// decremented; reaching zero emits the delete event.
pub fn self_destroy(g1: &mut Option<i32>, g2: &mut Option<i32>, flag: &mut bool, member_present: bool, mut event: impl FnMut(String)) {
    event("reset:0".to_string());
    if let Some(count) = g1 {
        event("release:g1".to_string());
        *count -= 1;
        if *count == 0 {
            event("delete:g1".to_string());
        }
        *g1 = None;
    }
    if let Some(count) = g2 {
        event("release:g2".to_string());
        *count -= 1;
        if *count == 0 {
            event("delete:g2".to_string());
        }
        *g2 = None;
    }
    *flag = true;
    event("flag:true".to_string());
    event("cleanup".to_string());
    if member_present {
        event("delete:member".to_string());
    }
}

/// 005897e0: lazily build the colour palette from the source pixels. A
/// non-empty cache or an absent source returns the cache unchanged; the
/// cast and pixel fetch are a single seam returning the pixel array.
pub fn palette_colors(cached: &[[f32; 4]], source_present: bool, mut fetch_pixels: impl FnMut() -> Option<Vec<[u8; 4]>>) -> Vec<[f32; 4]> {
    if !cached.is_empty() || !source_present {
        return cached.to_vec();
    }
    match fetch_pixels() {
        None => cached.to_vec(),
        Some(pixels) => pixels.iter().map(|p| [p[0] as f32, p[1] as f32, p[2] as f32, p[3] as f32]).collect(),
    }
}

/// 0059ff80: guarded indexed read; absent header or data yields None.
pub fn indexed_ptr(header_count: Option<u16>, data: Option<&[i32]>, index: u16) -> Option<i32> {
    if let (Some(count), Some(data)) = (header_count, data) {
        if index < count {
            return Some(data[index as usize]);
        }
    }
    None
}
