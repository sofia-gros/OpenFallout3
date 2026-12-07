//! Batch AF drafts (250-600-line bodies).
use super::Log;

// 0x007d1ae0: targeted procedure update: if ref null: message =
// "Targeted reference is NULL for some reason" (canon text); state =
// 1; return. actor = getter; idle = actor anim data; if actor process
// level == 0 and idle: if status == 0: if !idle check A return; if
// idle check B (0) return; if the F4 helper (ref, ref id, actor,
// process): status = 1; return; status = -1. Else if status == 1 or
// 3: if !idle check A or idle check C: if status == 1: entry = idle
// entry helper; if entry: str = entry sub name (virtual); if str:
// val = 0; b = last '_' in str; if b: val = atof (b + 1); sequence =
// idle sequence helper; if sequence: t = idle timer; if sequence
// value (t) > val: status = 2; else status = 2. If status != 2
// return. If status != 3: tile = controller tile; if ref id != base
// object: collect up to 5 tile actions whose first field equals
// (int)ref into arr (with counts); tile remove (ref); for each
// collected: c = ref count query (arr[j]); if c: if c < 0: c = -c;
// ref apply (actor, 1, arr[j] as pointer, c). Else: tile remove (ref);
// ref apply (actor, 1, null, 1). If !actor in combat: return. tile
// refresh. If status == 2: status = 3; return. state = 2.
pub struct TargetedState {
    pub status: i32,
    pub state: i32,
    pub message: Option<&'static str>,
}
#[allow(clippy::too_many_arguments)]
pub fn targeted_update(
    s: &mut TargetedState,
    has_ref: bool,
    process_level: i32,
    has_idle: bool,
    idle_a: bool,
    idle_b: bool,
    idle_c: bool,
    f4_ok: bool,
    entry_name: Option<Option<f32>>,
    sequence_value: Option<f32>,
    ref_id_matches: bool,
    tile_actions: &[Option<(i32, i32)>],
    ref_is_self: i32,
    counts: &[i32],
    actor_in_combat: bool,
    log: &mut Log,
) {
    if !has_ref {
        s.message = Some("Targeted reference is NULL for some reason");
        s.state = 1;
        return;
    }
    if process_level == 0 && has_idle {
        if s.status == 0 {
            if !idle_a {
                return;
            }
            if idle_b {
                return;
            }
            if f4_ok {
                log.rec("f4_helper(ref,ref_id,actor,process)");
                s.status = 1;
                return;
            }
            s.status = -1;
        } else if s.status == 1 || s.status == 3 {
            if !idle_a || idle_c {
                if s.status == 1 {
                    log.rec("idle_entry()");
                    if let Some(parsed) = entry_name {
                        let val = parsed.unwrap_or(0.0);
                        match sequence_value {
                            Some(v) => {
                                if v > val {
                                    s.status = 2;
                                }
                            }
                            None => s.status = 2,
                        }
                    }
                }
                if s.status != 2 {
                    return;
                }
            }
        }
    }
    if s.status != 3 {
        if !ref_id_matches {
            let mut collected = Vec::new();
            for action in tile_actions.iter().take(5) {
                if let Some((first, second)) = action {
                    if *first == ref_is_self {
                        collected.push(*second);
                    }
                }
            }
            log.rec("tile_remove(ref)");
            for (j, _) in collected.iter().enumerate() {
                let c = counts.get(j).copied().unwrap_or(0);
                if c != 0 {
                    let _c = if c < 0 { -c } else { c };
                    log.rec("ref_apply(actor,1,action,c_abs)");
                }
            }
        } else {
            log.rec("tile_remove(ref)");
            log.rec("ref_apply(actor,1,null,1)");
        }
        if !actor_in_combat {
            return;
        }
        log.rec("tile_refresh()");
    }
    if s.status == 2 {
        s.status = 3;
        return;
    }
    s.state = 2;
}

// 0x007d2750: random shot procedure: actor = getter A; target =
// getter B; data = owner data. If !target or target space != actor
// space: message = "Target is in different space"; field08 = 1;
// return. If stage == 0: weapon = data current weapon helper; f =
// data table [weapon ? weapon index : 5]; field14 = f; if weapon:
// entry = actor entry query (weapon, 0); if !entry: data flag = true;
// return; field18 = entry value (1); entry clear; heap free entry.
// stage = 1. idx = weapon ? weapon index : 5; if weapon and weapon !=
// data weapon table [idx]: data flag = true; stage = 0; return.
// chance = target check ? const A : const B; if random (0, 1) <
// chance: create shot; call hit-data setup (shot, actor, target,
// field14); target add shot. If weapon and weapon ammo and actor
// check (weapon): ammo = weapon ammo; count = actor count (ammo); n =
// (int) count helper (actor values, weapon, field18); if n <= 1: n =
// 1; if n >= count: n = count; actor remove item (ammo, 0, n, 0, 0,
// 0, 0, 0, 1, 0); if n == count: data flag = true; stage = 0.
pub struct ShotState {
    pub stage: i32,
    pub field08: i32,
    pub field14: f32,
    pub field18: f32,
    pub message: Option<&'static str>,
    pub data_flag: bool,
}
#[allow(clippy::too_many_arguments)]
pub fn random_shot(
    s: &mut ShotState,
    has_target: bool,
    same_space: bool,
    has_weapon: bool,
    weapon_index: i32,
    table: &[f32; 6],
    has_entry: bool,
    entry_value: f32,
    weapon_still_current: bool,
    target_check: bool,
    const_a: f32,
    const_b: f32,
    random_unit: f32,
    has_ammo: bool,
    actor_check: bool,
    ammo_count: i32,
    computed_n: f32,
    log: &mut Log,
) {
    if !has_target || !same_space {
        s.message = Some("Target is in different space");
        s.field08 = 1;
        return;
    }
    if s.stage == 0 {
        log.rec("data_current_weapon()");
        let idx = if has_weapon { weapon_index } else { 5 };
        s.field14 = table[idx as usize];
        if has_weapon {
            log.rec("actor_entry_query(weapon,0)");
            if !has_entry {
                s.data_flag = true;
                return;
            }
            s.field18 = entry_value;
            log.rec("entry_clear_free()");
        }
        s.stage = 1;
    }
    if has_weapon && !weapon_still_current {
        s.data_flag = true;
        s.stage = 0;
        return;
    }
    let chance = if target_check { const_a } else { const_b };
    if random_unit < chance {
        log.rec("shot_create()");
        log.rec("hit_setup(shot,actor,target,f14)");
        log.rec("target_add_shot()");
    }
    if has_weapon && has_ammo && actor_check {
        let count = ammo_count;
        let mut n = computed_n as i32;
        if n <= 1 {
            n = 1;
        }
        if n >= count {
            n = count;
        }
        log.rec("actor_remove_item(ammo,0,n,0,0,0,0,0,1,0)");
        if n == count {
            s.data_flag = true;
            s.stage = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targeted_null_ref() {
        let mut log = Log::default();
        let mut s = TargetedState { status: 0, state: 0, message: None };
        targeted_update(&mut s, false, 0, false, false, false, false, false, None, None, false, &[], 0, &[], false, &mut log);
        assert_eq!(s.state, 1);
        assert!(s.message.is_some());
    }

    #[test]
    fn shot_space_fail() {
        let mut log = Log::default();
        let mut s = ShotState { stage: 0, field08: 0, field14: 0.0, field18: 0.0, message: None, data_flag: false };
        random_shot(&mut s, true, false, false, 0, &[0.0; 6], false, 0.0, true, false, 0.5, 0.5, 0.0, false, false, 0, 0.0, &mut log);
        assert_eq!(s.field08, 1);
    }

    #[test]
    fn shot_ammo_clamp() {
        let mut log = Log::default();
        let mut s = ShotState { stage: 1, field08: 0, field14: 1.0, field18: 1.0, message: None, data_flag: false };
        random_shot(&mut s, true, true, true, 0, &[0.0; 6], true, 1.0, true, false, 0.0, 0.0, 2.0, true, true, 3, 99.0, &mut log);
        assert!(s.data_flag);
        assert_eq!(s.stage, 0);
    }
}
