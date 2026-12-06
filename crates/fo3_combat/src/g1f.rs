// Group g1f: target choice, ally scan gates, sector assignment, strafe-point
// slots, explosion impulse/gates, overhead check, weapon/segment search headers.
use crate::common::P3;

// 007a51f0: final target choice (chosen, else secondary, else last seen).
pub fn final_choice<T: Copy>(chosen: Option<T>, secondary: Option<T>, last: Option<T>) -> Option<T> {
    chosen.or(secondary).or(last)
}
pub fn score_better(score: f32, best: f32) -> bool {
    score > best
}
pub fn capped_distance(distance: f32, different_world: bool, is_current: bool, far_sq: f32, cap_at: f32, cap_to: f32) -> f32 {
    let mut d = if different_world {
        if is_current {
            0.0
        } else {
            far_sq
        }
    } else {
        distance
    };
    if d > cap_at {
        d = cap_to;
    }
    d
}

// 007b02f0: closest-ally scan gate (canon: distance >= best is skipped).
pub fn dist_rejected(distance: f32, best: f32) -> bool {
    distance >= best
}
pub const ALLY_BEST_INIT: f32 = 67108864.0;

// 007b97b0: early decision for the slot target.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PickEarly {
    ReturnSlot,
    ReturnNone,
    Scan,
}
pub fn pick_target_early(has_slot_target: bool, passes: bool) -> PickEarly {
    if has_slot_target {
        if passes {
            PickEarly::ReturnSlot
        } else {
            PickEarly::ReturnNone
        }
    } else {
        PickEarly::Scan
    }
}
pub fn best_updates(angle: f32, best_angle: f32) -> bool {
    angle <= best_angle
}

// 007ba040: entry cap and sector computation.
pub fn entry_limit(count: u32) -> u32 {
    count.min(0x40)
}
pub fn sector_of(heading_deg: f32, sector_count: i32) -> i32 {
    (heading_deg / 360.0 * sector_count as f32) as i32
}
pub fn heading_deg(heading_rad: f64) -> f32 {
    (heading_rad * 57.2957763671875) as f32
}

// 007b28c0: strafe slot offsets and last-slot reuse.
pub fn slot_offset(bit: u32, side: P3, dir: P3) -> P3 {
    match bit {
        1 => side,
        2 => side.scale(-1.0),
        4 => dir.scale(-1.0),
        _ => dir, // bit 8
    }
}
pub fn reuse_last(timer: f32, slot_of_last: i32) -> bool {
    slot_of_last != -1 && timer < 10.0
}

// 007bc740: explosion impulse on one target.
pub fn explosion_impulse(
    force_in: f32,
    dir_in: P3,
    biped: bool,
    matched: bool,
    match_scale: f32,
    cap: f32,
    impulse_scale: f32,
    biped_z: f32,
) -> Option<P3> {
    if force_in <= 0.0 {
        return None;
    }
    let mut dir = dir_in;
    let mut force = force_in;
    if biped {
        dir.z += biped_z;
    }
    if matched {
        force *= match_scale;
    }
    // Canon adjust callee is a seam treated as identity here (FIN item).
    if !matched {
        force = force.min(cap);
    }
    Some(dir.scale(force * impulse_scale))
}

// 007bcff0: per-overlap apply gate (motion type below keyframed, or layer 0x14).
pub const MOTION_KEYFRAMED: i32 = 1;
pub fn explosion_applies(motion_type: i32, layer: i32, _source_only: bool) -> bool {
    motion_type < MOTION_KEYFRAMED || layer == 0x14
}
pub fn explosion_process_gate(source_only: bool, layer: i32) -> bool {
    source_only || layer == 0x1d
}

// 007be5c0: overhead height comparison (canon compares in f64).
pub fn above_threshold(ref_z: f32, pos_z: f32, height: f32, k: f32) -> bool {
    let d = pos_z as f64 + height as f64 * k as f64;
    (ref_z as f64) > d
}

// 007b0540: weapon-search header computation.
pub fn weapon_threshold(base_damage: f32, setting: f32) -> f32 {
    base_damage * (1.0 + setting)
}
pub fn target_close_enough(dist_sq: f32) -> bool {
    dist_sq < 589824.0
}

// 007b2080: segment-search reason codes in canon order.
pub fn segment_reason_special_gate(is_special: bool, force: bool, b4f: bool, b50: bool) -> Option<i32> {
    if is_special && !force && !b4f && !b50 {
        Some(2)
    } else {
        None
    }
}
pub fn segment_iterations(is_special: bool, force: bool) -> u32 {
    if is_special && !force {
        2
    } else {
        1
    }
}

// 007b3c70 / 007aec10 / 007bdea0: ordered seam-event traces (see MAPPING.md FIN items).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ev {
    Call(&'static str),
    Set(&'static str),
    TimerReset(&'static str),
}
pub fn state_tick_trace(count_gt_1: bool, active: bool, has_task: bool, flags_low: bool) -> Vec<Ev> {
    let mut v = Vec::new();
    if count_gt_1 {
        v.push(Ev::Call("maybe_switch_target"));
    }
    if active {
        v.push(Ev::Call("check_active_path"));
    }
    v.push(Ev::Call("weapon_search_tick"));
    v.push(Ev::Call("radius_tick"));
    v.push(Ev::Call("sub_tick"));
    if has_task {
        v.push(Ev::Call("poll_task"));
    } else if flags_low {
        v.push(Ev::Call("maybe_start_task"));
    }
    v.push(Ev::Call("post_tick"));
    v.push(Ev::Call("marked_update"));
    v
}
pub fn explosion_blocked_trace(has_target3d: bool, world_present: bool, flag4: bool) -> Option<Vec<Ev>> {
    if flag4 {
        return Some(vec![]); // canon returns true immediately
    }
    if !has_target3d || !world_present {
        return None; // canon returns false
    }
    Some(vec![
        Ev::Call("register_pick_layer_39"),
        Ev::Set("filter_layer_39"),
        Ev::Call("world_pick_all_hits"),
        Ev::Call("scan_hits_for_block"),
    ])
}
