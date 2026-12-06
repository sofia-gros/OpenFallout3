// Group g1c: facing check, combat-group search bookkeeping, target-point search gates.
use crate::common::P3;

// 007b7890: is b within a's facing cone?
#[derive(Clone, Copy, Default)]
pub struct FacingSeams {
    pub diff: P3,
    pub heading_of_diff: f32,
    pub actor_heading: f32,
    pub is_player: bool,
    // Pitch offset, already gated by the canon player/held-object checks (seam).
    pub pitch_offset: f32,
    pub b_check0: bool,
    pub b_check1: bool,
}
pub fn facing_ok(_a: f32, _b: bool, limit: f32, wide_scale: f32, seams: &FacingSeams, out: Option<&mut f32>) -> bool {
    let _ = seams.diff;
    let offset = if seams.is_player { seams.pitch_offset } else { 0.0 };
    let mut angle = (seams.actor_heading + offset - seams.heading_of_diff).abs();
    angle *= 57.2957763671875;
    if angle > 180.0 {
        angle = (angle - 360.0).abs();
    }
    let mut result = false;
    if angle <= limit {
        result = true;
    } else if seams.b_check0 && seams.b_check1 {
        let wider = wide_scale * limit;
        if angle <= wider {
            result = true;
        }
    }
    if let Some(o) = out {
        *o = angle;
    }
    result
}

// 007a2ea0: prune expired search locations, then weight senses.
// Canon RemoveFast: copies min(tail, count) elements from the tail into the gap.
#[derive(Clone, Copy)]
pub struct SearchLoc {
    pub start: f32,
    pub duration: f32,
    pub target_id: u32,
    pub cell: i32,
    pub pos: P3,
}
pub fn prune_searches(searches: &mut Vec<SearchLoc>, now: f32) {
    let mut i = 0usize;
    while i < searches.len() {
        let s = searches[i];
        let elapsed = now - s.start;
        let remaining = s.duration - elapsed;
        if remaining < 0.0 || s.target_id != 0 {
            // RemoveFast(i, 1)
            let size = searches.len();
            let tail = size - i - 1;
            let mv = tail.min(1);
            if mv == 1 {
                let last = searches[size - 1];
                searches[i] = last;
            }
            searches.truncate(size - 1);
            continue; // canon --i then ++i: same index re-examined
        }
        i += 1;
    }
}
pub fn sense_weights(now: f32, seen_time: f32, detected_time: f32, heard_time: f32, seen_bonus: f32) -> (f32, f32, f32) {
    let seen = 70.0 - (now - seen_time) + seen_bonus;
    let detected = 30.0 - (now - detected_time);
    let heard = 70.0 - (now - heard_time);
    (seen, detected, heard)
}
// Which sense location a target contributes (canon branch order).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SenseChoice {
    None,
    Seen,
    Heard,
    Detected,
    Blended,
}
pub fn sense_choice(seen_w: f32, det_w: f32, heard_w: f32, same_cell: bool) -> SenseChoice {
    if !(seen_w > 0.0 || det_w > 0.0 || heard_w > 0.0) {
        return SenseChoice::None;
    }
    if det_w < seen_w || det_w < heard_w {
        if seen_w >= heard_w {
            SenseChoice::Seen
        } else {
            SenseChoice::Heard
        }
    } else if det_w > 0.0 {
        let other = seen_w.max(heard_w);
        if other > 0.0 && same_cell {
            SenseChoice::Blended
        } else {
            SenseChoice::Detected
        }
    } else {
        SenseChoice::None
    }
}
pub fn blended_pos(loc_pos: P3, other_w: f32, det_pos: P3, det_w: f32) -> P3 {
    let mut p = loc_pos.scale(other_w);
    let d = det_pos.scale(det_w);
    p = p.add(d);
    let div = det_w + other_w;
    P3::new(p.x / div, p.y / div, p.z / div)
}

// 007abe80 gates.
pub fn lsq_rejected(lsq: f32, range: f32) -> bool {
    lsq > range * range || lsq < 65536.0
}
pub fn age_rejected(age: f32) -> bool {
    age > 10.0
}
