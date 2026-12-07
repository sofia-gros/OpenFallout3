//! VV-101 batch 12: the last two tractable bodies. Same seam style.

pub type SeamLog = Vec<String>;

fn note(log: &mut SeamLog, s: String) {
    log.push(s);
}

// 004a6ba0: save: four part saves, then seven pointer-to-id
// conversions in the order 70, 74, 84, 88, 98, 9C, A0 (each field takes
// its node's id word, or 0); with endian conversion the data block is
// pre-processed before the raw write and post-processed after; the
// seven pointers are restored in the order 70, 74, 9C, A0, 84, 88, 98;
// the name block writes the MAN1 text tag when the name is empty, else
// the sub-save; the VNAM tag carries the value word; the finish call's
// result is returned.
pub fn save_record_a6ba0(
    big_endian: bool,
    ptrs: &mut [u32; 7],
    ids: [Option<u32>; 7],
    name_len: usize,
    vn_value: u32,
    finish_result: bool,
    log: &mut SeamLog,
) -> bool {
    note(log, "save_begin".into());
    note(log, "sub30_init".into());
    note(log, "sub3c_save(0x4c444f4d,0x54444f4d)".into());
    note(log, "sub58_init".into());
    let saved = *ptrs;
    let order = [0usize, 1, 2, 3, 4, 5, 6]; // fields 70,74,84,88,98,9C,A0
    for i in order {
        ptrs[i] = ids[i].unwrap_or(0);
        note(log, format!("to_id(field{i})"));
    }
    if big_endian {
        note(log, "data_preprocess".into());
    }
    note(log, "write_raw(data,0x44)".into());
    if big_endian {
        note(log, "data_postprocess".into());
    }
    // restore order: 70, 74, 9C, A0, 84, 88, 98
    let restore = [0usize, 1, 5, 6, 2, 3, 4];
    for i in restore {
        ptrs[i] = saved[i];
        note(log, format!("restore(field{i})"));
    }
    if name_len == 0 {
        note(log, format!("save_tag_text(0x314d414e,name,{})", name_len + 1));
    } else {
        note(log, "name_save(0x314d414e,0x324d414e)".into());
    }
    note(log, format!("save_tag(0x4d414e56,{vn_value})"));
    note(log, "save_finish".into());
    finish_result
}

// 004aaba0: arrow-node stripping: build the model root through the
// 004b2df0 seam; the start index is the reference extra query, or 1
// without a reference; below the global arrow count, start == 1 removes
// the single arrow node and runs the post-call, otherwise each
// "Arrow<i>" node from start upward is removed when present. The root
// is returned either way. The arrow count is a global seam input.
pub fn strip_arrow_nodes(
    root: Option<u32>,
    ref_present: bool,
    extra_start: i32,
    arrow_count: i32,
    arrow_node: Option<u32>,
    numbered_nodes: &[Option<u32>],
    log: &mut SeamLog,
) -> Option<u32> {
    note(log, "call_004b2df0(ref,flag)".into());
    let start = if ref_present {
        note(log, "extra_query".into());
        extra_start
    } else {
        1
    };
    if root.is_some() && start < arrow_count {
        if start == 1 {
            note(log, "find_node(arrow_name)".into());
            if arrow_node.is_some() {
                note(log, "parent_remove_child(arrow)".into());
            }
            note(log, "call_00900500(root)".into());
        } else {
            let mut i = start;
            while i < arrow_count {
                note(log, format!("build_name(Arrow{i})"));
                note(log, format!("find_node(Arrow{i})"));
                if numbered_nodes.get((i - start) as usize).copied().flatten().is_some() {
                    note(log, format!("parent_remove_child(Arrow{i})"));
                }
                i += 1;
            }
        }
    }
    root
}

// 004abf50: oscillation value: with a positive amplitude field the
// result is sin(K * t * frequency) * amplitude, where K is the float
// constant stored at 0x00f4da68 — its value is not present in the canon
// text or the unit map, so it is supplied as a seam input rather than
// invented. Without a positive amplitude the result is exactly 1.0.
pub fn oscillation_value(t: f32, amplitude: f32, frequency: f32, constant_k: f32) -> f32 {
    if amplitude > 0.0 {
        let v = (constant_k * t * frequency).sin();
        return v * amplitude;
    }
    1.0
}

// 004b3aa0: activation with an optional effect: the guarded block sets
// the global activation state, computes the mode from the source
// height against the target's top, queries permission, tears the state
// down, and may bail out through the callback; the player special case
// records the callback globally and zeroes both aim values; the
// settings block builds the effect at the source position (offset
// through the node seam when available); the callback and the final
// forwarding call always run when reached; the f80 branch reports the
// kind flag.
pub struct ActivationEffectSeams {
    pub dst_present: bool,
    pub dst_v100: bool,
    pub src_z: f32,
    pub dst_z: f32,
    pub dst_height: f32,
    pub dst_top_offset: f32,
    pub src_v218: bool,
    pub permitted: bool,
    pub has_callback: bool,
    pub dst_is_player: bool,
    pub can_activate: bool,
    pub follow_arg: u32,
    pub has_settings: bool,
    pub position_from_node: bool,
    pub effect_flags: u32,
    pub has_f80: bool,
    pub kind: i32,
}

pub fn activate_with_effect(s: &ActivationEffectSeams, log: &mut SeamLog) -> bool {
    let mut special = false;
    if s.dst_present && s.dst_v100 {
        note(log, "set_activation_this(this)".into());
        note(log, "set_activation_flag(1)".into());
        let z = s.dst_z + s.dst_height - s.dst_top_offset;
        let sz = s.src_z;
        let mode = if s.src_v218 { 1 } else if sz > z { 1 } else { 0 };
        note(log, format!("set_activation_mode({mode})"));
        note(log, "can_activate(dst,0,3,1,0,1)".into());
        note(log, "set_activation_this(0)".into());
        note(log, "set_activation_flag(0)".into());
        note(log, "set_activation_mode(-1)".into());
        if !s.permitted && s.has_callback {
            return false;
        }
        if s.dst_is_player && s.permitted {
            note(log, "global_callback=callback".into());
            note(log, "player_flag6e6=1".into());
            special = true;
            note(log, "player_aim(1,1)=0.0".into());
            note(log, "player_aim(0,1)=0.0".into());
        }
        if !s.can_activate {
            note(log, format!("dst_follow(src,{})", s.follow_arg));
        }
    }
    if s.has_settings {
        note(log, if s.position_from_node { "position_from_node(+0x8c)".into() } else { "position_from_src".into() });
        let mut flags = 0u32;
        if special {
            note(log, "effect_copy(settings)".into());
            flags = s.effect_flags;
            note(log, format!("effect_flags_query({flags})"));
        }
        note(log, format!("effect_create(flags={:#x})", flags | 0x40000102));
        if special {
            note(log, "player_transform_apply(effect)".into());
        }
        note(log, "effect_set_position(pos)".into());
        note(log, "effect_set_source(src_node)".into());
        note(log, "effect_finalize(0)".into());
    }
    if s.has_callback {
        note(log, "callback_v124(src,dst,a,b,c)".into());
    }
    note(log, "call_0044e120(src,dst)".into());
    if s.has_f80 {
        let flag = s.kind == 1 || s.kind == 2;
        note(log, format!("call_006c3bb0(src,{flag})"));
    }
    true
}

// 004b75b0: lock/key activation: a non-actor target fails. The locked
// branch queries the global key (result unused) and then the lock's own
// key; a player with the key unlocks through the global one-shot state;
// without a key the player gets the padlock message or the follow-up
// call, while a non-player goes through the guarded activation; the
// unlocked flow plays the effect sound for non-players, dispatches
// player targets by kind, then the action and crime follow-ups.
pub struct LockpickSeams {
    pub actor_present: bool,
    pub target_is_player: bool,
    pub authorized: bool,
    pub lock_present: bool,
    pub lock_flagged: bool,
    pub has_key: bool,
    pub key_found: bool,
    pub global_busy: bool,
    pub state_present: bool,
    pub level_check_five: bool,
    pub level_other: bool,
    pub has_effect: bool,
    pub source_present: bool,
    pub source_has_node: bool,
    pub kind_is_one: bool,
    pub has_action: bool,
    pub actor_active: bool,
    pub can_activate: bool,
    pub source_flag: bool,
    pub has_unlockable: bool,
}

pub fn lockpick_activate(s: &LockpickSeams, log: &mut SeamLog) -> bool {
    if !s.actor_present {
        return false;
    }
    let mut authorized = false;
    if !s.target_is_player {
        authorized = s.authorized;
        note(log, "can_activate(actor,1)".into());
    }
    if s.lock_present && s.lock_flagged && !authorized {
        note(log, "lock_query".into());
        note(log, "inventory_query(global_key)".into());
        if s.has_key {
            note(log, "inventory_query(lock_key)".into());
        }
        if s.has_key && s.key_found {
            if !s.global_busy && s.target_is_player {
                note(log, "global_lockpick_source=source".into());
                if s.state_present {
                    note(log, "state_level_reset(0)".into());
                    note(log, "source_refresh".into());
                }
                note(log, "play_sound(UILockpickingUnlock,0x121)".into());
                note(log, "build_message(fmt,key_name)".into());
                note(log, "show_message(msg,glow_message_key,2.0)".into());
                note(log, "source_unlock_call(player,0,0,1)".into());
                note(log, "global_lockpick_source=0".into());
                return true;
            }
        } else if !s.global_busy {
            if s.target_is_player {
                if s.state_present {
                    note(log, "actor_value_query(0x20,player)".into());
                }
                if s.state_present && (s.level_check_five || s.level_other) {
                    note(log, "show_message(padlock_msg,glow_message_padlock,2.0)".into());
                    return false;
                }
                note(log, "call_00619dd0(source,0,0)".into());
                return false;
            }
            if s.has_unlockable {
                note(log, "unlockable_call(1,0)".into());
            }
            note(log, "set_activation_this(global_key_form)".into());
            note(log, "set_activation_flag(1)".into());
            note(log, "set_activation_mode(1)".into());
            note(log, "actor_activate(actor,0,2,1,0,1)".into());
            note(log, "set_activation_this(0)".into());
            note(log, "set_activation_flag(0)".into());
            note(log, "set_activation_mode(-1)".into());
            if s.state_present {
                note(log, "state_level_reset(0)".into());
                note(log, "source_refresh".into());
            }
        }
        return false;
    }
    if !s.target_is_player && s.has_effect && s.source_present && s.source_has_node {
        note(log, "play_effect_sound_at_source(0x102)".into());
    }
    if s.target_is_player {
        if s.kind_is_one {
            note(log, "callback_activate(source,actor)".into());
        } else {
            note(log, "call_0044e120(source,actor)".into());
        }
        return true;
    }
    if s.has_action {
        note(log, "source_action(action,0,extra,0,0,actor,0,0,1,0)".into());
    }
    if s.actor_active && !s.can_activate && s.source_flag {
        note(log, "can_activate(actor,1)".into());
        note(log, "actor_follow(source,action,extra,1,0)".into());
    }
    true
}

// 004b8e70: randomized selection: resolve the target (extra seam, else
// the interior parent cell); count the list items; repeatedly roll an
// index with the RNG seam, re-rolling while the visited set marks it,
// walk the list to that index, and run the selection seam; an item
// matching the previous index is deferred (kept as selected, result
// cleared); the last rolled index is stored back at the end.
pub struct SelectionSeams {
    pub ref_present: bool,
    pub extra_target: Option<u32>,
    pub parent_cell: Option<bool>,
    pub items: Vec<Option<u32>>,
    pub rng: Vec<u32>,
    pub previous_index: i32,
    pub select_results: Vec<(Option<u32>, bool)>,
}

pub fn select_random_target(s: &SelectionSeams, log: &mut SeamLog) -> (Option<u32>, Option<i32>) {
    let mut selected: Option<u32> = None;
    let mut sel_index: i32 = -1;
    let mut result: Option<u32> = None;
    if !s.ref_present {
        return (None, None);
    }
    let target = match s.extra_target {
        Some(t) => Some(t),
        None => match s.parent_cell {
            Some(true) => {
                note(log, "target=parent_cell".into());
                Some(u32::MAX)
            }
            _ => None,
        },
    };
    if target.is_none() {
        return (None, None);
    }
    note(log, "visited_init(0x25)".into());
    let count = s.items.iter().filter(|i| i.is_some()).count() as u32;
    let mut attempts = 0u32;
    let mut index: i32 = -1;
    let mut visited: Vec<i32> = Vec::new();
    let mut rng_iter = s.rng.iter();
    let mut sel_iter = s.select_results.iter();
    let previous = s.previous_index;
    note(log, format!("previous_index_query({previous})"));
    while attempts < count {
        if result.is_some() {
            break;
        }
        attempts += 1;
        let mut idx = (rng_iter.next().copied().unwrap_or(0) % count) as i32;
        note(log, format!("rng_roll({idx})"));
        while visited.contains(&idx) {
            idx = (rng_iter.next().copied().unwrap_or(0) % count) as i32;
            note(log, format!("rng_roll({idx})"));
        }
        index = idx;
        // walk the list to the index
        let mut value: Option<u32> = None;
        let mut at = 0u32;
        let n = s.items.len();
        for (pos, item) in s.items.iter().enumerate() {
            if pos == n - 1 && item.is_none() {
                break;
            }
            if at == idx as u32 {
                value = *item;
                break;
            }
            at += 1;
        }
        let (res, sel) = sel_iter.next().copied().unwrap_or((None, false));
        note(log, format!("select_call({value:?})"));
        result = res;
        if sel && sel_index == -1 {
            selected = value;
            sel_index = idx;
        }
        if result.is_some() && idx == previous {
            selected = result;
            sel_index = idx;
            result = None;
        }
        visited.push(at as i32);
        note(log, format!("visited_insert({at})"));
    }
    let stored = if index != -1 {
        note(log, format!("previous_index_store({index})"));
        Some(index)
    } else {
        None
    };
    let _ = selected;
    (result, stored)
}
