// Band D models: next seven functions of the <=250-line band.
// Hex addresses in comments are evidence anchors, not identifiers.

// 0x00571d90: tiered splash sound selection by depth.
pub struct SplashOutcome {
    pub sound_stage: Option<usize>,
    pub scale: f32,
    pub positioned: bool,
    pub ripple_spawned: bool,
    pub tail: char, // 'a' or 'b'
}
pub fn splash_sound(
    depth: f32,
    thresholds: [f32; 3],
    scales: [f32; 3],
    acquire_valid: [bool; 3], // whether the handle from stage k reports valid
    cell_chain: (bool, bool, bool), // cell present, cell pred, inner pred
    gate: bool,
) -> SplashOutcome {
    let mut scale = 1.0f32;
    let mut valid = false;
    let mut stage = None;
    for k in 0..3 {
        if !valid && depth > thresholds[k] {
            valid = acquire_valid[k];
            scale = scales[k];
            stage = Some(k);
        }
    }
    let mut positioned = false;
    let mut ripple_spawned = false;
    if valid {
        positioned = true;
        if scale > 0.0 && cell_chain.0 && cell_chain.1 && !cell_chain.2 {
            ripple_spawned = true;
        }
    }
    SplashOutcome {
        sound_stage: stage,
        scale,
        positioned,
        ripple_spawned,
        tail: if !gate { 'a' } else { 'b' },
    }
}
