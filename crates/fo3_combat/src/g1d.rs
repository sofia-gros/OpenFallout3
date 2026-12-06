// Group g1d: nearby-actor counting, flee-point distance gates, cover-search
// candidate classification, type-6 search radius.
use crate::common::P3;

// 007a7760: count actors inside a radius, classified against the reference actor.
#[derive(Clone, Copy)]
pub struct NearbyEntry {
    pub id: i32,
    pub dead: bool,
    pub flag11: bool,
    pub flag5: bool,
    pub pos: P3,
    pub group: Option<u32>,
    pub bits: u64,
}
pub fn count_nearby(
    center: P3,
    radius: f32,
    entries: &[NearbyEntry],
    reference_id: i32,
    reference_group: Option<u32>,
) -> (i32, i32, i32, i32, i32) {
    let (mut c0, mut c1, mut c2, mut c3, mut c4) = (0i32, 0i32, 0i32, 0i32, 0i32);
    let r2 = radius * radius;
    let mask: u64 = match reference_group {
        Some(g) => 1u64 << g,
        None => 0,
    };
    for e in entries {
        if e.dead {
            continue;
        }
        if e.flag11 {
            continue;
        }
        if e.flag5 {
            continue;
        }
        let delta = P3::new(center.x - e.pos.x, center.y - e.pos.y, center.z - e.pos.z);
        // Canon addition order: (dy*dy + dx*dx) + dz*dz.
        let d2 = (delta.y * delta.y + delta.x * delta.x) + delta.z * delta.z;
        if d2 < r2 {
            c0 += 1;
            if e.id == reference_id {
                c1 += 1;
            } else if e.group == reference_group {
                c2 += 1;
            } else if e.bits & mask != 0 {
                c3 += 1;
            } else {
                c4 += 1;
            }
        }
    }
    (c0, c1, c2, c3, c4)
}

// 007ac3a0: squared-distance window gate (strict comparisons in canon).
pub fn dist_in_range(dist_sq: f32, min_dist: f32, max_dist: f32) -> bool {
    !(dist_sq < min_dist * min_dist || dist_sq > max_dist * max_dist)
}

// 007af7b0: per-candidate rejection codes, in canon evaluation order.
#[derive(Clone, Copy)]
pub struct CandIn {
    pub ignored: bool,
    pub lookup_ok: bool,
    pub valid: bool,
    pub dist_to_end_sq: f32,
    pub lo: f32,
    pub dist_to_start_sq: f32,
    pub r2: f64,
    pub alt: bool,
    pub alt_dist_sq: f32,
    pub hazard: f32,
    pub bad_path: bool,
    pub hit_any: bool,
    pub fwd_ok: bool,
    pub z1: f32,
    pub back_ok: bool,
    pub z2: f32,
    pub hi: f32,
}
impl Default for CandIn {
    fn default() -> Self {
        Self {
            ignored: false,
            lookup_ok: true,
            valid: true,
            dist_to_end_sq: 0.0,
            lo: 10.0,
            dist_to_start_sq: 1.0e9,
            r2: 25.0,
            alt: false,
            alt_dist_sq: 0.0,
            hazard: 0.0,
            bad_path: false,
            hit_any: false,
            fwd_ok: true,
            z1: 0.0,
            back_ok: true,
            z2: 0.0,
            hi: 10.0,
        }
    }
}
pub fn classify_candidate(c: &CandIn) -> Option<i32> {
    if c.ignored {
        return Some(3);
    }
    if !c.lookup_ok {
        return Some(9);
    }
    if !c.valid {
        return Some(4);
    }
    if c.dist_to_end_sq > c.lo * c.lo {
        return Some(7);
    }
    if (c.dist_to_start_sq as f64) < c.r2 {
        return Some(8);
    }
    if c.alt && c.alt_dist_sq < 16384.0 {
        return Some(0xa);
    }
    if c.hazard > 0.0 {
        return Some(0xb);
    }
    if c.bad_path {
        return Some(0xd);
    }
    if (c.hit_any && !c.fwd_ok) || c.z1 > c.lo {
        return Some(0x11);
    }
    if (c.hit_any && !c.back_ok) || c.z1 + c.z2 > c.hi {
        return Some(0x12);
    }
    None
}
pub fn search_rejected_len(len2: f32, r: f32) -> bool {
    (len2 as f64) < (r * r) as f64
}
pub fn search_lo_hi(z0: f32, r: f32, mode: i32) -> (f32, f32) {
    let fac = if mode == 6 { 3.0 } else { 1.0 };
    (z0 - r * 0.5, r * fac + z0)
}
pub fn search_lim(z0: f32, len: f32) -> f32 {
    let mut lim = 2048.0f32;
    if z0 < lim {
        lim = z0;
    }
    let half = len * 0.5;
    if half < lim {
        lim = half;
    }
    lim
}

// 007b49e0: type-6 (skill-scaled) search radius.
pub fn type6_radius(skill: f32, lo: f32, hi: f32) -> f32 {
    (1.0 - skill / 100.0) * (hi - lo) + lo
}
