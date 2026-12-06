//! Rows 0x006ade30, 0x006ae070, 0x006ae670, 0x006b0900.
//! Unidentified callees and globals are received as seams.

use crate::reatk_b1_6a0000c::ListEntry;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Candidate {
    pub id: i32,
    pub dead: bool,
    pub has_3d: bool,
}

/// 0x006ade30: reach = caster reach * caster scale (or the default
/// reach seam when there is no caster actor). The player candidate is
/// evaluated first: within reach, line-of-sight (skipped when there is
/// no caster actor) yields a distance that must be <= the limit seam.
/// Then every object candidate that is an actor, is not the caster
/// object, is alive and has a 3D node is evaluated the same way and
/// replaces the best when its distance is <= the best distance. The
/// chain-advance code of the original starts from an empty node and
/// therefore never advances past the first actor per object; that
/// shape is preserved. Returns the best actor id or none.
#[allow(clippy::too_many_arguments)]
pub fn find_best_target(
    caster: Option<(f32, f32)>,
    caster_obj: i32,
    default_reach: f32,
    sentinel_dist: f32,
    limit_dist: f32,
    player: Candidate,
    candidates: &[Candidate],
    dist3d: &impl Fn(i32, i32) -> f32,
    los: &mut impl FnMut(i32) -> Option<f32>,
) -> Option<i32> {
    let reach = match caster {
        Some((base, scale)) => base * scale,
        None => default_reach,
    };
    let mut best: Option<i32> = None;
    let mut best_dist = sentinel_dist;
    if dist3d(caster_obj, player.id) <= reach {
        let mut dist = sentinel_dist;
        let mut ok = true;
        if caster.is_some() {
            match los(player.id) {
                Some(value) => dist = value,
                None => ok = false,
            }
        }
        if ok && dist <= limit_dist {
            best_dist = dist;
            best = Some(player.id);
        }
    }
    for cand in candidates {
        if cand.id != caster_obj && !cand.dead && cand.has_3d {
            if dist3d(caster_obj, cand.id) <= reach {
                let mut dist = sentinel_dist;
                let mut ok = true;
                if caster.is_some() {
                    match los(cand.id) {
                        Some(value) => dist = value,
                        None => ok = false,
                    }
                }
                if ok && dist <= best_dist {
                    best_dist = dist;
                    best = Some(cand.id);
                }
            }
        }
    }
    best
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ItemSum {
    pub owner_is_target: bool,
    pub type_: i32,
    pub type_resolved: i32,
    pub flags: u32,
    pub f1c: f32,
    pub f20: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProcInfo {
    pub valid: bool,
    pub ref_present: bool,
    pub base_value: f32,
    pub items: Vec<ListEntry<ItemSum>>,
}

/// 0x006ae070: false when either side is missing, the proc chain is
/// invalid or has no reference, or the target counter check fails.
/// Sum, over list items owned by the target whose resolved type is 16
/// with flag bit2 set and bit1 clear, the item value (scaled by the
/// random seam when f20 > 0). True when -transform(-sum, handle) is
/// >= the actor base value.
pub fn check_effect_sum(
    proc: Option<&ProcInfo>,
    counter_ok: Option<bool>,
    handle: i32,
    random_scale: impl Fn(f32, f32) -> f32,
    transform: impl Fn(f32, i32) -> f32,
) -> bool {
    let proc = match proc {
        Some(p) => p,
        None => return false,
    };
    if !proc.valid {
        return false;
    }
    if !proc.ref_present {
        return false;
    }
    match counter_ok {
        Some(true) => {}
        _ => return false,
    }
    let mut sum = 0.0f32;
    for (i, node) in proc.items.iter().enumerate() {
        let has_next = i + 1 < proc.items.len();
        if !has_next && node.item.is_none() {
            break;
        }
        if let Some(item) = &node.item {
            if item.owner_is_target {
                let mut kind = item.type_;
                if kind == -1 {
                    kind = item.type_resolved;
                }
                if kind == 16 {
                    let bit2 = (item.flags >> 2) & 1 == 1;
                    let bit1 = (item.flags >> 1) & 1 == 1;
                    if bit2 && !bit1 {
                        let mut val = item.f1c;
                        if item.f20 > 0.0 {
                            val = random_scale(4.0, item.f20) * val;
                        }
                        sum += val;
                    }
                }
            }
        }
    }
    -transform(-sum, handle) >= proc.base_value
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MobEntry {
    pub id: i32,
    pub valid: bool,
    pub actor: Option<i32>,
    pub has_node: bool,
    pub pos: [f32; 3],
    pub actor_hidden: Option<bool>,
}

fn mob_dist(mob: &MobEntry, pos: [f32; 3]) -> f32 {
    let dx = mob.pos[0] - pos[0];
    let dy = mob.pos[1] - pos[1];
    let dz = mob.pos[2] - pos[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// 0x006ae670: returns immediately when there is no target list. The
/// maximum area among spell items whose type equals the effect code
/// is found (list sentinel rules apply); zero means return. Radius =
/// max area * multiplier seam. Each mobile (first per bucket; the
/// original chain starts from an empty node and never advances) that
/// is a valid target, is not the caster instance, has a node, is
/// within radius, is not hidden, and passes the targeting check (or
/// the no-check spell flag) is appended. Finally the player is
/// evaluated the same way when it is not the caster instance.
#[allow(clippy::too_many_arguments)]
pub fn collect_area_targets(
    targets_present: bool,
    spell_items: &[ListEntry<(i32, i32)>],
    effect_code: i32,
    spell_flags: Option<u32>,
    radius_mul: f32,
    caster_instance: Option<i32>,
    pos: [f32; 3],
    mobs: &[MobEntry],
    player: MobEntry,
    can_target: impl Fn([f32; 3], Option<i32>) -> bool,
) -> Vec<Option<i32>> {
    let mut appended: Vec<Option<i32>> = Vec::new();
    if !targets_present {
        return appended;
    }
    let mut max_area: i32 = 0;
    for (i, node) in spell_items.iter().enumerate() {
        let has_next = i + 1 < spell_items.len();
        if !has_next && node.item.is_none() {
            break;
        }
        if let Some((kind, area)) = node.item {
            if kind == effect_code && area > max_area {
                max_area = area;
            }
        }
    }
    if max_area == 0 {
        return appended;
    }
    let no_check = match spell_flags {
        Some(flags) => flags & 0x10 != 0,
        None => false,
    };
    let radius = max_area as f32 * radius_mul;
    for mob in mobs {
        let is_caster = match caster_instance {
            Some(instance) => mob.actor == Some(instance),
            None => false,
        };
        if mob.valid && !is_caster && mob.has_node {
            let dist = mob_dist(mob, pos);
            let hidden = mob.actor_hidden.unwrap_or(false);
            if dist <= radius && !hidden && (no_check || can_target(pos, mob.actor)) {
                appended.push(mob.actor);
            }
        }
    }
    if Some(player.id) != caster_instance && player.has_node {
        let dist = mob_dist(&player, pos);
        let hidden = player.actor_hidden.unwrap_or(false);
        if dist <= radius && !hidden && (no_check || can_target(pos, Some(player.id))) {
            appended.push(Some(player.id));
        }
    }
    appended
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResetStateB {
    pub field00: i32,
    pub field18: i32,
    pub owner_present: bool,
}

/// 0x006b0900: replace the two name fields with the global seams;
/// when the target result differs from the player id, subtract the
/// value seam from the global counter (the value is 0 when the float
/// seam is below the double threshold seam); run the inner reset;
/// when the helper is active run its two-step reset; when an owner
/// exists, reset and free it and clear the field; the scope guard's
/// cleanup runs last.
#[allow(clippy::too_many_arguments)]
pub fn reset_state_b(
    state: &mut ResetStateB,
    name00: i32,
    name18: i32,
    target_result: Option<i32>,
    player_id: i32,
    counter: &mut f32,
    value_seam: f32,
    threshold: f64,
    helper_active: bool,
    mut event: impl FnMut(String),
) {
    state.field00 = name00;
    state.field18 = name18;
    let result = target_result.unwrap_or(0);
    if result != player_id {
        let value = if (value_seam as f64) < threshold { 0.0 } else { value_seam };
        *counter -= value;
    }
    event("reset_inner".to_string());
    if helper_active {
        event("helper_reset".to_string());
        event("helper_clear".to_string());
    }
    if state.owner_present {
        event("owner_reset".to_string());
        event("owner_free".to_string());
    }
    state.owner_present = false;
    event("guard_cleanup".to_string());
}
