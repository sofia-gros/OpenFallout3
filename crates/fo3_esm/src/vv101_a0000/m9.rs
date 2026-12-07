//! VV-101 batch 9: the remaining tractable bodies. Same seam style.

pub type SeamLog = Vec<String>;

fn note(log: &mut SeamLog, s: String) {
    log.push(s);
}

// 004b8da0: global cleanup call; with a reference: the player-cell
// interior call and the effect sound; afterwards (regardless) the
// exterior cell call and the conditional global update.
pub fn global_ref_cleanup(ref_present: bool, cell: Option<bool>, effect_sound: bool, global_flag: bool, log: &mut SeamLog) {
    if ref_present {
        note(log, "call_004b8970".into());
        if let Some(true) = cell {
            note(log, "cell_interior_call".into());
        }
        if effect_sound {
            note(log, "play_effect_sound(0x121)".into());
            note(log, "sound_set_flag(false)".into());
        }
    }
    if let Some(interior) = cell {
        if !interior {
            note(log, "cell_exterior_call".into());
        }
    }
    if global_flag && cell.is_some() {
        note(log, "global_update".into());
    }
}

// 004b8970: registry purge: build a copy list of the group items; items
// failing the player check go to the removed list (others get the
// activate call and a refreshed timestamp); remove each removed item
// from the registry; destroy both temp lists; clear an emptied group.
pub fn purge_registry(items: &[bool], now: f32, group_empty_after: bool, log: &mut SeamLog) -> Vec<f32> {
    note(log, "registry_group".into());
    let mut times = vec![0.0f32; items.len()];
    let mut removed: Vec<usize> = Vec::new();
    for (i, ok) in items.iter().enumerate() {
        if !ok {
            removed.push(i);
            note(log, format!("removed_add_head({i})"));
        } else {
            note(log, format!("item_activate({i})"));
            times[i] = now - 1.0;
        }
    }
    for i in &removed {
        note(log, format!("registry_remove({i})"));
    }
    note(log, "list_clear(removed)".into());
    note(log, "delete(removed)".into());
    if group_empty_after {
        note(log, "registry_clear_group".into());
    }
    times
}

// 004b91c0: queue a teleport task: only for a reference whose base is
// this and which has extras; the task takes position/rotation from the
// extras, is disabled, carries the 004b8da0 callback, and goes to the
// cell (interior) or the world; the global interior flag is refreshed.
pub fn queue_teleport_task(
    ref_base_matches: bool,
    has_extra: bool,
    cell: Option<bool>,
    global_flag: &mut bool,
    log: &mut SeamLog,
) {
    if ref_base_matches {
        if has_extra {
            note(log, "extra_cell".into());
            note(log, "extra_world".into());
            note(log, "alloc_task".into());
            note(log, "task_position=extra_pos".into());
            note(log, "task_rotation=extra_rot".into());
            note(log, "task_enabled=false".into());
            note(log, "task_callback=004b8da0".into());
            note(log, "task_reference=ref".into());
            match cell {
                Some(true) => note(log, "task_cell=cell".into()),
                _ => note(log, "task_world=world".into()),
            }
            note(log, "player_queue_task".into());
            *global_flag = matches!(cell, Some(true));
            note(log, format!("global_interior={}", *global_flag));
        }
    }
}

// 004a9800: hacking response: only for a player actor and a present
// reference; the difficulty switch dispatches 3/2 or builds the angry
// message; the follow-up call always runs inside the gate.
pub fn hack_response(ref_present: bool, is_player: bool, difficulty: i32, log: &mut SeamLog) {
    if ref_present && is_player {
        match difficulty {
            0 | 1 => note(log, "call_0061d5a0(3,ref,0,0,1)".into()),
            2 | 3 => note(log, "call_0061d5a0(2,ref,0,0,1)".into()),
            4 => {
                note(log, "build_message(fmt)".into());
                note(log, "show_message(sad_icon,2.0)".into());
            }
            _ => {}
        }
        note(log, "call_0044e120(ref,actor)".into());
    }
}

// 004a95e0: terminal activation: the global busy check returns false;
// a kind-1 target runs the activation; a player user with difficulty 4
// shows the angry message; a player user passing the second check shows
// the other message and returns false; otherwise the crime evaluation
// and the follow-up call run, returning true.
pub struct TerminalActivateSeams {
    pub busy: bool,
    pub target_kind: i32,
    pub is_player: bool,
    pub difficulty: i32,
    pub second_check: bool,
    pub has_owner: bool,
    pub not_blocked: bool,
    pub flags99: u8,
    pub owner_is_faction: bool,
    pub faction_test: bool,
    pub owner_rank: u32,
}

pub fn terminal_activate(s: &TerminalActivateSeams, log: &mut SeamLog) -> bool {
    if s.busy {
        return false;
    }
    if s.target_kind == 1 {
        note(log, "activation_run(target,user)".into());
    } else if s.is_player && s.difficulty == 4 {
        note(log, "build_message(fmt)".into());
        note(log, "show_message(angry_icon,2.0)".into());
        note(log, "play_sound(UIPopUpMessageGeneral,0x121)".into());
    } else if s.is_player && s.second_check {
        note(log, "show_message(other,2.0)".into());
        return false;
    } else {
        if s.has_owner && s.not_blocked && (s.flags99 & 2) == 0 {
            let mut crime = false;
            if s.owner_is_faction {
                if !s.faction_test {
                    crime = true;
                }
            } else {
                if s.owner_rank != 2 && s.owner_rank != 4 {
                    crime = true;
                }
            }
            if crime {
                note(log, "player_report_crime".into());
            }
        }
        note(log, "call_0044e120(target,user)".into());
    }
    true
}

// 004b6290: skill book use: cast failure would dereference in canon
// (actor is used unchecked); the usable check, the combat check with
// its message, then the skill-index range and actor-value gate.
pub fn use_skill_book(
    can_use: bool,
    in_combat: bool,
    combat_allowed_global: bool,
    skill_raw: u32,
    converted_index: i32,
    actor_value_base: i32,
    amount: f32,
    log: &mut SeamLog,
) -> bool {
    let mut applied = false;
    if !can_use {
        return applied;
    }
    if in_combat && !combat_allowed_global {
        note(log, "show_message(combat_msg,2.0)".into());
        return applied;
    }
    if (skill_raw as u8) != 255 {
        note(log, format!("convert_skill({skill_raw})"));
        if (converted_index - 32) as u32 <= 13 {
            if actor_value_base < 200 {
                note(log, "actor_value_query(11,player,&amount)".into());
                note(log, format!("mod_actor_value({converted_index},{amount},0)"));
                note(log, "call_0048c3a0(15,1)".into());
                note(log, "build_message(fmt)".into());
                note(log, "show_message(msg,1,2.0)".into());
                applied = true;
            }
        }
    }
    applied
}

// 004b0ce0: scaled-amount application over the global settings: the
// RTTI gate, the base increments, and the two mode switches. Note the
// second block's switch differs from the first (case 1 uses the amount
// directly, the default uses w*w).
#[derive(Default, Clone, PartialEq, Debug)]
pub struct ScaleGlobals {
    pub mode_ec: u32,
    pub scale_fc: f32,
    pub scale_a8: f32,
    pub mode_90: u32,
    pub mode_b8: u32,
    pub value_0c: u32,
    pub other34: u32,
    pub base_48: f32,
    pub base_80: f32,
    pub base_c8: f32,
}

#[derive(Default, Clone, PartialEq, Debug)]
pub struct ScaledObject {
    pub field_f0: f32,
    pub field_a8: u32,
    pub field_f4: f32,
    pub field_f8: f32,
}

pub fn apply_scaled_amount(is_target_type: bool, amount: u32, g: &ScaleGlobals, obj: &mut ScaledObject) {
    if !is_target_type {
        return;
    }
    obj.field_f0 = if (g.mode_ec & 1) != 0 { g.base_48 } else { 0.0 };
    obj.field_a8 += 3;
    obj.field_f4 = 0.0;
    obj.field_f8 = 0.0;
    if (g.mode_ec & 2) != 0 || (g.other34 != 0 && g.value_0c == 1) {
        let v = amount as f32 * g.scale_fc;
        match g.mode_90 {
            0 => {
                obj.field_f4 = g.base_c8;
                obj.field_a8 += 1;
            }
            2 => {
                obj.field_f4 = if v != 0.0 { g.base_c8 / (v * v) } else { 0.01 };
                obj.field_a8 += 1;
            }
            _ => {
                obj.field_f4 = if v != 0.0 { 1.0 / v * g.base_c8 } else { 0.01 };
                obj.field_a8 += 1;
            }
        }
    }
    if (g.mode_ec & 4) != 0 || (g.other34 == 0 && g.value_0c == 1) {
        let w = amount as f32 * g.scale_a8;
        match g.mode_b8 {
            0 => {
                obj.field_f8 = g.base_80;
            }
            1 => {
                obj.field_f8 = if w != 0.0 { 1.0 / amount as f32 * g.base_80 } else { 0.01 };
            }
            _ => {
                obj.field_f8 = if w != 0.0 { g.base_80 / (w * w) } else { 0.01 };
            }
        }
        obj.field_a8 += 1;
    }
}

// 004acd90: shader-clear walk: a leaf object (vf18) checks its type-3
// property: shader types 7..=11 with a matching key are cleared; a
// group object recurses over its children.
pub struct ShaderNode {
    pub is_leaf: bool,
    pub property: Option<(i32, i32)>,
    pub children: Vec<ShaderNode>,
}

pub fn clear_matching_shaders(node: &ShaderNode, key: i32, log: &mut SeamLog) {
    if node.is_leaf {
        if let Some((shader_type, shader_key)) = node.property {
            let ok = shader_type >= 7 && shader_type <= 11;
            if ok && shader_key == key {
                note(log, "shader_clear(0)".into());
            }
        }
    } else {
        for child in &node.children {
            clear_matching_shaders(child, key, log);
        }
    }
}

// 004accc0: like 004acd90 but the leaf record's type field must be in
// 7..=0xb, and with flag bit 5 a second record's pointer must match the
// global string before Apply runs.
pub struct ApplyNode {
    pub is_leaf: bool,
    pub record: Option<i32>,
    pub second_ptr_matches: Option<bool>,
    pub children: Vec<ApplyNode>,
}

pub fn apply_to_matching(node: &ApplyNode, arg: i32, owner_flags: u32, log: &mut SeamLog) {
    if node.is_leaf {
        let m = matches!(node.record, Some(t) if t >= 7 && t <= 0xb);
        if !m {
            return;
        }
        if (owner_flags & 0x20) != 0 {
            match node.second_ptr_matches {
                Some(true) => {}
                _ => return,
            }
        }
        note(log, format!("record_apply({arg})"));
    } else {
        for child in &node.children {
            apply_to_matching(child, arg, owner_flags, log);
        }
    }
}

// 004bd2d0: weapon origin point: start from the reference position,
// raise by the actor height; weapon bones for weapon types 10-12 with
// a process, the magic node with only a process, else the projectile
// node lookup (004bd280); a found node overrides the position.
pub struct WeaponPointSeams {
    pub ref_pos: [f32; 3],
    pub is_actor: bool,
    pub is_player: bool,
    pub has_process: bool,
    pub weapon_type: i32,
    pub actor_height: f32,
    pub node_world: Option<[f32; 3]>,
}

pub fn weapon_origin(s: &WeaponPointSeams, log: &mut SeamLog) -> [f32; 3] {
    let mut pos = s.ref_pos;
    if s.is_actor {
        pos[2] += s.actor_height;
    }
    if s.is_actor && s.has_process && (s.weapon_type == 10 || s.weapon_type == 11 || s.weapon_type == 12) {
        if s.is_player {
            note(log, "player_weapon_bone(hand)".into());
        } else {
            note(log, "actor_weapon_bone".into());
        }
        note(log, "process_weapon_node(bone)".into());
    } else if s.has_process {
        note(log, "ref_magic_node".into());
    } else {
        note(log, "call_004bd280(root)".into());
    }
    if let Some(w) = s.node_world {
        pos = w;
    }
    pos
}

// 004a5e40: activation gate: no activation form -> false; for an actor
// target, set up the global activation state, compute the mode from
// the forced flag and heights, query permission, tear the state down;
// a non-permitted result returns false; player targets record the
// form and clear both aim values; finally the form's Activate result.
pub struct ActivationSeams {
    pub has_form: bool,
    pub target_is_actor: bool,
    pub is_player_target: bool,
    pub source_forced: bool,
    pub source_z: f32,
    pub actor_height_sum: f32,
    pub permitted: bool,
    pub activate_result: bool,
}

pub fn activation_gate(s: &ActivationSeams, log: &mut SeamLog) -> bool {
    if !s.has_form {
        return false;
    }
    if s.target_is_actor {
        note(log, "set_activation_this(this)".into());
        note(log, "set_activation_flag(1)".into());
        let mode = if !s.source_forced {
            if s.source_z > s.actor_height_sum { 1 } else { 0 }
        } else {
            1
        };
        note(log, format!("set_activation_mode({mode})"));
        note(log, "can_activate(actor,0,3,1,0,1)".into());
        note(log, "set_activation_this(0)".into());
        note(log, "set_activation_flag(0)".into());
        note(log, "set_activation_mode(-1)".into());
        if !s.permitted {
            return false;
        }
        if s.is_player_target {
            note(log, "global_activation_form=form".into());
            note(log, "player_flag6e6=true".into());
            note(log, "player_aim(1,1)=0.0".into());
            note(log, "player_aim(0,1)=0.0".into());
        }
    }
    note(log, "form_activate(source,target,allow,a,b)".into());
    s.activate_result
}

// 004afea0: leveled-list pick: the none-chance roll can return early;
// walk entries in order, stopping at the first null data, an entry
// above the level, or a form whose id query mismatches; track the best
// (highest level) node with the reroll gate; then a uniform pick among
// the counted candidates starting at the best node; recurse into a
// sub-list when requested, scaling the count.
pub struct LevEntry {
    pub level: i32,
    pub form: u32,
    pub count: u16,
    pub id_matches: bool,
    pub sub_pick: Option<(u32, u32)>,
}

pub fn pick_leveled(
    chance_none: u8,
    rng_rolls: &[u32],
    level: u16,
    entries: &[Option<LevEntry>],
    recurse: bool,
    reroll_gate: &[bool],
    out: &mut (u32, u16),
    log: &mut SeamLog,
) {
    out.0 = 0;
    out.1 = 0;
    let mut roll_iter = rng_rolls.iter();
    if chance_none > 0 {
        let roll = roll_iter.next().copied().unwrap_or(0);
        note(log, format!("rng_roll({roll})"));
        if ((roll % 100) as i32) < chance_none as i32 {
            return;
        }
    }
    let mut max_level = 0i32;
    let mut num = 1u32;
    let mut best: Option<usize> = None;
    let mut gate_iter = reroll_gate.iter();
    for (i, e) in entries.iter().enumerate() {
        let e = match e {
            None => break,
            Some(v) => v,
        };
        if e.level > level as i32 {
            break;
        }
        if !e.id_matches {
            break;
        }
        if e.level > max_level && (max_level == 0 || !gate_iter.next().copied().unwrap_or(false)) {
            num = 1;
            best = Some(i);
            max_level = e.level;
        } else {
            num += 1;
        }
    }
    let best = match best {
        None => return,
        Some(b) => b,
    };
    let mut r = roll_iter.next().copied().unwrap_or(0) % num;
    note(log, format!("rng_roll_pick({r})"));
    let mut idx = best;
    while r != 0 {
        idx += 1;
        if idx >= entries.len() || entries[idx].is_none() {
            return;
        }
        r -= 1;
    }
    let entry = entries[idx].as_ref().unwrap();
    let mut form = entry.form;
    let mut count = entry.count as u32;
    if recurse {
        if let Some((sub_form, sub_count)) = entry.sub_pick {
            note(log, "recurse_sub_list".into());
            form = sub_form;
            count = sub_count * count;
        }
    }
    out.0 = form;
    out.1 = count as u16;
}
