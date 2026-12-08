// Weapon reload and player teleport. Evidence: bodies 006ffc60, 006e80e0.

/// Inputs for 0x006ffc60. All callee results arrive as seams so the call
/// order and counts match the original.
pub struct ReloadEnv {
    pub weapon_type: i32,
    pub ammo_type_id: Option<u32>,
    pub clip_size: i32,
    pub reload_group: i32,
    pub weapon_flags100: u32,
    pub entry_total: Option<i32>,
    pub loaded_total: Option<i32>,
    pub anim_group_arg: i32,
    /// Result of the reload-action lookup for a group.
    pub action_for_group: u32,
    /// Result of mapping an action back to its group.
    pub group_of_action: i32,
    pub anim_field: i32,
    pub equipment_present: bool,
    pub loaded_check: bool,
    pub alt_check: bool,
}

/// The reload-action helper embedded in 006ffc60's body: stance from the
/// flag word (0x800 -> 2, else 0x2000 -> 3, else 0x400 -> 1, else 0); kind
/// computed only under the original compound condition; then the code
/// lookup and the anim query with (code, 0).
pub fn reload_action(
    flags: u32,
    mounted: bool,
    mover_check: bool,
    self_flag_f8: bool,
    process_busy: bool,
    is_player: bool,
    player_flag_5fc: bool,
    weapon_entry_type: Option<i32>,
    group: i32,
    type_table: &[i32],
    sneaking: bool,
    code_lookup: impl Fn(i32, i32, i32, bool) -> u16,
    anim_query: impl Fn(u16, i32) -> u32,
    anim_present: bool,
) -> u32 {
    if !anim_present {
        return 0xff;
    }
    let mut stance = 0i32;
    let mut kind = 0i32;
    if flags & 0x800 != 0 {
        stance = 2;
    } else if flags & 0x2000 != 0 {
        stance = 3;
    } else if flags & 0x400 != 0 {
        stance = 1;
    }
    let weapon_entry = weapon_entry_type;
    if (!mounted && (mover_check || self_flag_f8))
        || process_busy
        || (is_player && player_flag_5fc)
        || (weapon_entry.is_some()
            && (process_busy || (mover_check && group != 0x8b)))
    {
        kind = match weapon_entry {
            Some(t) => type_table[t as usize],
            None => 1,
        };
    }
    let code = code_lookup(stance, kind, group, sneaking);
    anim_query(code, 0)
}

/// 0x006ffc60: reload / load logic. Returns the success flag; every side
/// effect is appended to `log` in original order. The entry object is
/// deleted on both exits (logged as entry_delete).
pub fn reload_weapon(weapon_present: bool, mode: i32, env: &ReloadEnv, log: &mut Vec<String>) -> bool {
    if !weapon_present {
        return true;
    }
    // target = ammo form when it exists and its type is 0x29; otherwise the
    // weapon itself, but only for weapon types 10 and 11.
    let use_ammo = matches!(env.ammo_type_id, Some(0x29));
    if !use_ammo {
        if env.weapon_type != 10 && env.weapon_type != 11 {
            return false;
        }
    }
    let total = env.entry_total.unwrap_or(0);
    let entry_present = env.entry_total.is_some();
    let mut loaded_total = env.loaded_total;
    if loaded_total.is_none() && entry_present {
        log.push(format!("loaded_create:{total}"));
        log.push("process_set_loaded".to_string());
        loaded_total = Some(total);
    }
    if mode == 2 {
        if let Some(lt) = loaded_total {
            let clip = env.clip_size;
            if clip != lt && total != lt {
                let group = env.reload_group + 0x8e;
                let action = env.action_for_group;
                if env.group_of_action == group {
                    log.push(format!("anim_play:{action}:1:-1:-1"));
                    log.push(format!("post_event:9:{}", env.anim_field));
                }
            }
        }
    }
    if mode > 0 {
        if env.equipment_present {
            log.push(format!("equipment_notify:{}", mode == 2));
        }
    }
    if total != 0 && entry_present && loaded_total.is_some() {
        let amount = if (env.loaded_check || env.alt_check) && env.clip_size >= total {
            total
        } else {
            env.clip_size
        };
        log.push(format!("loaded_set_count:{amount}"));
        if mode == 1 {
            let group = env.reload_group + 0x8e;
            let action = env.action_for_group;
            if env.group_of_action == group {
                if env.weapon_flags100 & 2 != 0 {
                    log.push("anim_set:5:0".to_string());
                    log.push("anim_set:6:0".to_string());
                    log.push(format!("anim_play:{action}:1:-1:-1"));
                    log.push(format!("post_event:9:{}", env.anim_field));
                } else {
                    log.push(format!("anim_queue:{action}"));
                }
            }
        }
        log.push("entry_delete".to_string());
        return true;
    }
    log.push("entry_delete".to_string());
    false
}

/// 0x006e80e0: place the player. Cell resolution: use the world cell if
/// set, else look up the grid cell at (key>>1, key>>1); when a cell was
/// obtained, run its placement seam with (pos, rot) where rot starts as
/// the zero constant. Set angle and position unconditionally (in order).
/// With a cell: attach seam, audio seam 5, heap-scope 0x34 around the node
/// refresh, and the manager seam called with a second node fetch. Then the
/// final refresh, camera position assignment, camera rotation from the
/// player's matrix seam, and a camera update with a zeroed update record.
pub struct TeleportEnv {
    pub world_cell: bool,
    pub grid_cell: bool,
    pub grid_key: u32,
    pub global_rot: [f32; 3],
}

pub fn teleport_player(mut pos: [f32; 3], env: &TeleportEnv, log: &mut Vec<String>) -> [f32; 3] {
    let has_world = env.world_cell;
    let mut cell = has_world;
    if !cell {
        log.push(format!("grid_lookup:{}:{}", env.grid_key >> 1, env.grid_key >> 1));
        cell = env.grid_cell;
    }
    let rot = env.global_rot;
    if cell {
        log.push(format!("cell_place:{pos:?}:{rot:?}"));
    }
    log.push(format!("set_angle_z:{}", rot[2]));
    log.push(format!("set_pos:{pos:?}"));
    if cell {
        log.push("cell_attach_player:0".to_string());
        log.push("audio:5".to_string());
        log.push("heap_scope:52".to_string());
        log.push("node_refresh".to_string());
        log.push("node_fetch".to_string());
        log.push("manager_attach".to_string());
        log.push("heap_scope_end".to_string());
    }
    log.push("player_refresh".to_string());
    log.push(format!("camera_pos:{pos:?}"));
    log.push("camera_rotate_from_player".to_string());
    log.push("camera_update:zeroed".to_string());
    pos = pos;
    pos
}