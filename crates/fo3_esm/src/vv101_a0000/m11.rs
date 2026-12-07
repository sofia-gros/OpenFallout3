//! VV-101 batch 11: last tractable bodies (field copy, flora, combat
//! check, leveled spell lists, candidate selection). Same seam style.

pub type SeamLog = Vec<String>;

fn note(log: &mut SeamLog, s: String) {
    log.push(s);
}

// 004ac5b0: field-by-field copy with a refcounted pointer swap first
// (decrement the old, destroying it at zero; increment the new), then
// the word fields in canon order, the three byte-triple colours scaled
// by 1/255 with alphas from the float fields, and the tail fields.
// Words are modelled as an offset/4 array (source indices in comments).
pub fn copy_light_fields(
    dst: &mut [u32; 0x54],
    src: &[u32; 0x54],
    dst_ref: &mut u32,
    new_ref: u32,
    ref_counts: &mut Vec<(u32, i32)>,
    colors: &mut [[f32; 4]; 3],
    log: &mut SeamLog,
) {
    let old = *dst_ref;
    if old != new_ref {
        if old != 0 {
            note(log, format!("dec_ref({old})"));
            ref_counts.push((old, -1));
            note(log, "maybe_destroy_old".into());
        }
        *dst_ref = new_ref;
        if new_ref != 0 {
            note(log, format!("inc_ref({new_ref})"));
            ref_counts.push((new_ref, 1));
        }
    }
    // (dst_off, src_off) pairs in canon order, offsets in bytes.
    let pairs: [(usize, usize); 14] = [
        (0x7c, 0x9c), (0x80, 0xa0), (0x84, 0xa4), (0x8c, 0xa8), (0x88, 0xf8),
        (0x90, 0xac), (0x9c, 0xb8), (0xa8, 0xfc), (0xac, 0x100), (0xb0, 0x104),
        (0xb4, 0x108), (0x134, 0x12c), (0x138, 0x130), (0x148, 0x128),
    ];
    for (d, s) in pairs {
        dst[d / 4] = src[s / 4];
    }
    for i in 0..3 {
        let base = 0xd4 + i * 4;
        colors[i] = [
            (src[(base) / 4] & 0xff) as f32 / 255.0,
            ((src[base / 4] >> 8) & 0xff) as f32 / 255.0,
            ((src[base / 4] >> 16) & 0xff) as f32 / 255.0,
            f32::from_bits(src[(0xe0 + i * 4) / 4]),
        ];
    }
    let tail: [(usize, usize); 8] = [
        (0xb8, 0xec), (0xbc, 0xf0), (0xc0, 0xf4), (0xf4, 0xc4),
        (0xf8, 0xc8), (0xfc, 0xcc), (0x100, 0xd0), (0x108, 0x78),
    ];
    for (d, s) in tail {
        dst[d / 4] = src[s / 4];
    }
    let tail2: [(usize, usize); 4] = [(0x10c, 0x84), (0x110, 0x7c), (0x114, 0x80), (0x118, 0x88)];
    for (d, s) in tail2 {
        dst[d / 4] = src[s / 4];
    }
    // canon also copies f108 twice (0x78 at the tail block); the array
    // write above already landed it before f10c.
}

// 004ad710: flora activation: cast failure or a null item returns true
// immediately; the production roll may succeed; success builds the
// ingredient (scripted or direct), notifies the player on success, the
// failure message for the player otherwise; the item is always marked
// at the end and true returned.
pub struct FloraSeams {
    pub item_present: bool,
    pub actor_cast: bool,
    pub item_empty: bool,
    pub has_ingredient: bool,
    pub chance: u8,
    pub roll: u32,
    pub has_script: bool,
    pub is_player: bool,
}

pub fn flora_activate(s: &FloraSeams, log: &mut SeamLog) -> bool {
    if !s.item_present || !s.actor_cast {
        return true;
    }
    let mut success = false;
    if !s.item_empty && s.has_ingredient {
        note(log, "production_chance(time)".into());
        if s.chance > 0 && s.roll % 100 < s.chance as u32 {
            success = true;
        }
    }
    if success {
        if s.has_script {
            note(log, "alloc_extra_data".into());
            note(log, "extra_init(1)".into());
            note(log, "extra_set_script".into());
            note(log, "extra_set_owner".into());
            note(log, "alloc_temp_ref".into());
            note(log, "script_run(temp,extra)".into());
            note(log, "actor_add_scripted(ingredient,extra,1)".into());
        } else {
            note(log, "actor_add(ingredient,0,1)".into());
        }
        if s.is_player {
            note(log, "build_message(fmt,ingredient_name)".into());
            note(log, "show_message(msg,2.0)".into());
            note(log, "play_sound(0x120)".into());
        }
    } else if s.is_player {
        note(log, "show_message(fail_msg,2.0)".into());
        note(log, "call_0061a730(0x1d)".into());
    }
    note(log, "item_mark(true)".into());
    true
}

// 004ade00: combat-entry check: cast failure -> false; an idle target
// (v214 == 0) goes through the entry-index branch with its message
// outcomes; otherwise the target is engaged directly.
pub struct CombatSeams {
    pub cast_ok: bool,
    pub target_idle: bool,
    pub entry_found: bool,
    pub entry_index_e: u8,
    pub owner_present: bool,
    pub blocked_by_target: bool,
    pub target_is_player: bool,
    pub player_busy_a: bool,
    pub player_busy_b: bool,
    pub global_busy_a: bool,
    pub global_busy_b: bool,
    pub player_busy_c: bool,
}

pub fn combat_entry_check(s: &CombatSeams, log: &mut SeamLog) -> bool {
    if !s.cast_ok {
        return false;
    }
    if s.target_idle {
        note(log, "find_entry".into());
        if !s.entry_found {
            return false;
        }
        if s.entry_index_e < 10 {
            if s.owner_present && !s.blocked_by_target {
                if !s.target_is_player {
                    return true;
                }
                note(log, "show_message(msg_a)".into());
                return false;
            }
            if s.target_is_player {
                if s.player_busy_a {
                    note(log, "show_message(msg_b)".into());
                    return false;
                }
            }
            if s.player_busy_b {
                note(log, "show_message(msg_c)".into());
                return true;
            }
            if s.global_busy_a {
                note(log, "show_message(msg_d)".into());
                return true;
            }
            if s.global_busy_b {
                note(log, "show_message(msg_e)".into());
                return true;
            }
            if s.player_busy_c {
                note(log, "show_message(msg_f)".into());
                return true;
            }
            note(log, "global_engage".into());
            note(log, "call_0061b900(1)".into());
            return true;
        }
        note(log, "target_engage(1)".into());
        note(log, "target_f640=0.0".into());
        note(log, "target_follow(a1)".into());
        return true;
    }
    note(log, "target_engage(1)".into());
    note(log, "target_f640=0.0".into());
    note(log, "target_v40c".into());
    true
}

// 004b0070: leveled spell collection: with the leveled flag, walk the
// list building the result chain (direct spells replace the head item,
// pushing the old one down; sub-lists append through the add-head
// seam); without it, a single direct pick.
pub fn collect_leveled_spells(
    leveled: bool,
    items: &[Option<(Option<u32>, Option<u32>)>],
    direct_pick: Option<u32>,
    log: &mut SeamLog,
) -> Vec<u32> {
    let mut result: Vec<u32> = Vec::new();
    if leveled {
        for item in items {
            if let Some((spell, sub)) = item {
                if result.is_empty() && (spell.is_some() || sub.is_some()) {
                    note(log, "alloc_spell_node".into());
                }
                if let Some(sp) = spell {
                    if !result.is_empty() {
                        note(log, "push_head_copy".into());
                    }
                    if result.is_empty() {
                        result.push(*sp);
                    } else {
                        result[0] = *sp;
                    }
                    note(log, format!("result_item={sp}"));
                } else if let Some(sub_spell) = sub {
                    note(log, "sub_pick(a,b)".into());
                    note(log, format!("result_add_head({sub_spell})"));
                    result.insert(0, *sub_spell);
                }
            }
        }
    } else {
        note(log, "direct_pick(a,b)".into());
        if let Some(sp) = direct_pick {
            note(log, "alloc_spell_node".into());
            note(log, format!("result_add_head({sp})"));
            result.insert(0, sp);
        }
    }
    result
}

// 004b01e0: merge six leveled picks into one list, deduplicated, each
// source list destroyed afterwards.
pub fn merge_spell_picks(picks: &[Vec<u32>], log: &mut SeamLog) -> Vec<u32> {
    let mut result: Vec<u32> = Vec::new();
    for (i, pick) in picks.iter().enumerate() {
        if pick.is_empty() {
            continue;
        }
        for item in pick {
            let add = !result.contains(item);
            if add {
                result.insert(0, *item);
                note(log, format!("add_head({item})"));
            }
        }
        note(log, format!("list_clear(pick{i})"));
        note(log, format!("delete(pick{i})"));
    }
    result
}

// 004a1d00: candidate selection with the global cache: gather candidate
// items (skipping disabled, wrong-owner and valueless entries; with a
// filter, an item joins when any filter entry matches; without, it
// joins once), return the cached result when the cache list equals the
// candidates, otherwise rebuild: exclusive values suppress combination,
// the highest-priority exclusive wins, and the result is cached.
pub struct CandidateItem {
    pub disabled: bool,
    pub owner: u32,
    pub value: Option<CandidateValue>,
    pub filter_matches: Vec<bool>,
    pub in_candidates: bool,
}

#[derive(Clone, Copy)]
pub struct CandidateValue {
    pub disabled: bool,
    pub exclusive: bool,
    pub priority: u16,
    pub id: u32,
}

pub struct CandidateCache {
    pub result: Option<u32>,
    pub list: Option<Vec<u32>>,
}

pub fn select_candidate(
    items: &[CandidateItem],
    index: u32,
    has_filter: bool,
    owner_filter: u32,
    cache: &mut CandidateCache,
    cache_list_matches: bool,
    log: &mut SeamLog,
) -> Option<u32> {
    let mut candidates: Vec<u32> = Vec::new();
    for item in items {
        if item.disabled {
            continue;
        }
        if owner_filter != 0 && owner_filter != item.owner {
            continue;
        }
        let value = match &item.value {
            None => continue,
            Some(v) => {
                if v.disabled {
                    continue;
                }
                *v
            }
        };
        if has_filter {
            for m in &item.filter_matches {
                if *m {
                    note(log, "candidates_add(item)".into());
                    candidates.push(value.id);
                    break;
                }
            }
        } else if !item.in_candidates {
            note(log, "candidates_insert(item)".into());
            candidates.push(value.id);
        }
    }
    let _ = index;
    if cache.result.is_some() && cache.list.is_some() && cache_list_matches {
        note(log, "candidates_clear".into());
        note(log, "delete(candidates)".into());
        return cache.result;
    }
    if cache.result.is_some() {
        note(log, "delete(old_result)".into());
        cache.result = None;
    }
    if cache.list.is_some() {
        note(log, "delete(old_list)".into());
        cache.list = None;
    }
    let mut exclusive = false;
    let mut highest = 0u16;
    let mut preferred: Option<u32> = None;
    let mut result: Option<u32> = None;
    for item in items {
        if !candidates.contains(&item.value.map(|v| v.id).unwrap_or(u32::MAX)) {
            continue;
        }
        let value = item.value.unwrap();
        if value.exclusive {
            exclusive = true;
            if result.is_some() {
                note(log, "delete(result)".into());
                result = None;
            }
            if value.priority > highest {
                preferred = Some(value.id);
                highest = value.priority;
            }
        } else if !exclusive {
            if result.is_some() {
                note(log, format!("result_combine({})", value.id));
            } else {
                note(log, format!("result_clone({})", value.id));
                result = Some(value.id);
            }
        }
    }
    if exclusive {
        result = preferred;
        if result.is_some() {
            note(log, "result_clone(preferred)".into());
        }
    }
    if result.is_some() {
        cache.result = result;
        cache.list = Some(candidates);
    } else {
        note(log, "candidates_clear".into());
        note(log, "delete(candidates)".into());
    }
    result
}
