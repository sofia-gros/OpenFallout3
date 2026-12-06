// Group g1b: line-of-sight query, projectile pick with arc, actor distance.
use crate::common::P3;

// 007b9aa0 helpers.
pub fn los_layer(mask: i32) -> i32 {
    if mask != -1 {
        mask
    } else {
        0x25
    }
}
pub fn los_mask_word(a_filter: u32, mask: i32) -> u32 {
    (a_filter & !0x7fu32) | ((los_layer(mask) as u32) & 0x7f)
}
#[derive(Clone, Copy, Default)]
pub struct LosSeams {
    pub zoff_a: f32,
    pub zoff_b: f32,
    pub a_filter: u32,
    // Owner id of the world-query hit, if any (seam for the world query callee).
    pub world_hit_owner: Option<i32>,
    pub b_id: Option<i32>,
}
// Returns true when the line is clear (canon: no hit, or the hit belongs to b).
pub fn los_clear(has_b: bool, from: P3, to: P3, mask: i32, _scale: f64, seams: &LosSeams) -> bool {
    let mut start = from;
    start.z += seams.zoff_a;
    let mut end = to;
    if has_b {
        end.z += seams.zoff_b;
    }
    let _ = (start, end, los_mask_word(seams.a_filter, mask));
    match seams.world_hit_owner {
        None => true,
        Some(owner) => has_b && seams.b_id == Some(owner),
    }
}

// 007ba590 helpers: clamped arcsine (clamp constant is a named seam value)
// and the segmented distance-fraction formula.
pub fn asin_clamped(f: f32, clamp: f32) -> f32 {
    if f > -1.0 {
        if f < 1.0 {
            f.asin()
        } else {
            clamp
        }
    } else {
        -clamp
    }
}
pub fn distance_fraction(frac: f32, segment: u32, segments: u32) -> f32 {
    if segments == 1 {
        frac
    } else {
        frac / segments as f32 + (segment - 1) as f32 / segments as f32
    }
}
// Arc segment endpoint height (canon gravity term).
pub fn arc_height(dist: f32, tan_looking: f32, gravity: f32, speed: f32, cos_looking: f32) -> f32 {
    dist * tan_looking - gravity * dist * dist / (speed * speed * cos_looking * cos_looking * 2.0)
}

// 007b8c50: distance between two actors with the vertical-overlap rule.
#[derive(Clone, Copy, Default)]
pub struct DistIn {
    pub is_actor: bool,
    pub ignore_height: bool,
    pub pos: P3,
    pub upper_z: f32,
    pub lower_z: f32,
}
#[derive(Clone, Copy, Default)]
pub struct DistSeams {
    pub base: f32,
    pub radius_sum: f32,
    pub height_threshold: f32,
}
pub fn actor_distance(second: Option<&DistIn>, first: &DistIn, test_vertical: bool, seams: &DistSeams) -> f64 {
    let second = match second {
        None => return 0.0,
        Some(s) => s,
    };
    let mut distance = seams.base;
    if distance == f32::MAX {
        return distance as f64;
    }
    if first.is_actor && second.is_actor {
        let ignore = first.ignore_height && second.ignore_height;
        if ignore || (test_vertical && (first.pos.z - second.pos.z).abs() >= seams.height_threshold) {
            let upper_first = first.upper_z + first.pos.z;
            let lower_first = first.lower_z + first.pos.z;
            let upper_second = second.upper_z + second.pos.z;
            let lower_second = second.lower_z + second.pos.z;
            if (upper_first <= upper_second && lower_second <= upper_first)
                || (lower_first <= upper_second && lower_second <= lower_first)
            {
                let mut a = first.pos;
                let mut b = second.pos;
                a.z = 0.0;
                b.z = 0.0;
                distance = a.sub(b).len();
            }
        }
    }
    distance as f64 - seams.radius_sum as f64
}
