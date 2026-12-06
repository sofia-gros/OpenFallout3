//! Rows 0x006b70e0, 0x006b8190, 0x006b8470, 0x006bac10.
//! Unidentified callees and globals are received as seams.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FxItem {
    pub id: i32,
    pub type_: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FxEntry {
    pub item: Option<FxItem>,
}

/// 0x006b70e0: for type 1, repeatedly find the actor's first type-1
/// effect and remove it (the original loop re-searches the same
/// actor's list after each removal; a missing effect or the list
/// sentinel ends the function). For other types, walk the item list
/// with sentinel rules and dispel every item whose magic type
/// equals the type, or which is food when the type is 5. (Item
/// activity is resolved by the caller seam: entries carry only
/// active items, matching the original's inactive skip.)
pub fn remove_effects_by_type(
    kind: i32,
    effects: Option<&mut Vec<FxEntry>>,
    items: &[FxEntry],
    is_food: impl Fn(i32) -> bool,
    mut event: impl FnMut(String),
) {
    if kind == 1 {
        if let Some(list) = effects {
            loop {
                let mut found: Option<usize> = None;
                for (i, node) in list.iter().enumerate() {
                    let has_next = i + 1 < list.len();
                    if !has_next && node.item.is_none() {
                        return;
                    }
                    if let Some(item) = &node.item {
                        if item.type_ == 1 {
                            found = Some(i);
                            break;
                        }
                    }
                }
                match found {
                    Some(index) => {
                        let item = list[index].item.unwrap();
                        event(format!("remove_effect:{}", item.id));
                        list.remove(index);
                    }
                    None => return,
                }
            }
        }
    } else {
        for (i, node) in items.iter().enumerate() {
            let has_next = i + 1 < items.len();
            if !has_next && node.item.is_none() {
                break;
            }
            if let Some(item) = &node.item {
                let food = is_food(item.id);
                if item.type_ == kind || (food && kind == 5) {
                    event(format!("dispel:{}", item.id));
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FxState {
    pub id: i32,
    pub removed: bool,
    pub removed_after: bool,
    pub mode: i32,
    pub ctx_enabled: bool,
    pub started: bool,
    pub has_conditions: bool,
    pub unk44: bool,
    pub finished: bool,
    pub target_is_player: bool,
    pub item_type: i32,
    pub item_name: String,
    pub wear_check: bool,
    pub msg_ok: bool,
    pub potion_unmask: bool,
    pub modifier_ok: bool,
}

/// 0x006b8190: when the gate slot applies, run the pre-call and
/// return early when the surrounding actor or its process is
/// missing. Set the updating flag; for each effect (sentinel rules):
/// update it when not removed and (for modes 1/4/10 with an enabled
/// context and started flag) when it has conditions or the unk44
/// flag; when it finished while alive, set the high flag and run the
/// wear-off message path for player targets with item type 7 that
/// pass the check (skipping the message when the player value 0x48
/// is set); when it reports removed, unlink and remove it, then
/// notify through the global path or destroy it. Clear the updating
/// flag and run the finalizer.
#[allow(clippy::too_many_arguments)]
pub fn update_effects(
    effects: &[FxState],
    gate: bool,
    actor_present: bool,
    actor_process: bool,
    dt: f32,
    global_count: u32,
    global_flag: bool,
    player_value48: i32,
    mut event: impl FnMut(String),
) {
    if gate {
        event("pre_call".to_string());
        if !actor_present || !actor_process {
            return;
        }
    }
    event("updating_on".to_string());
    let _ = dt;
    for fx in effects.iter() {
        let bdead = fx.removed;
        let mut should = !bdead;
        if should && (fx.mode == 1 || fx.mode == 4 || fx.mode == 10) && fx.ctx_enabled && fx.started {
            should = fx.has_conditions || fx.unk44;
        }
        if should {
            event(format!("update_effect:{}", fx.id));
        }
        if !bdead && fx.finished {
            event(format!("set_high_flag:{}", fx.id));
            if fx.target_is_player && fx.item_type == 7 && fx.wear_check {
                let mut skip_message = false;
                if fx.msg_ok {
                    if player_value48 != 0 {
                        skip_message = true;
                    } else {
                        event(format!("show_msg_a:{}", fx.item_name));
                    }
                } else {
                    event(format!("show_msg_b:{}", fx.item_name));
                }
                if !skip_message {
                    event("hud_msg".to_string());
                    if fx.potion_unmask && fx.modifier_ok {
                        event("apply_modifier".to_string());
                    }
                }
            }
        }
        if fx.removed_after {
            event(format!("remove_from_list:{}", fx.id));
            event(format!("remove_effect:{}", fx.id));
            if global_count > 1 && global_flag {
                event(format!("notify_remove:{}", fx.id));
            } else {
                event(format!("destroy:{}", fx.id));
            }
        }
    }
    event("updating_off".to_string());
    event("finalize".to_string());
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchItem {
    pub id: i32,
    pub key: u32,
    pub started: bool,
    pub marked: bool,
    pub flags: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchEntry {
    pub item: Option<TouchItem>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchGate {
    pub owner_present_flag: bool,
    pub target_ready: bool,
    pub component: Option<bool>,
}

/// 0x006b8470: when a check is needed, return early when the owner
/// is absent, the target is not ready, there is no component, or the
/// component check fails. Then walk the list (sentinel rules): items
/// whose key matches are started with a 0.1 step when not started,
/// and marked items get the high flag set.
pub fn touch_effects_by_key(
    key: u32,
    needs_check: bool,
    gate: TouchGate,
    items: &mut [TouchEntry],
    mut event: impl FnMut(String),
) {
    if needs_check {
        if !gate.owner_present_flag {
            return;
        }
        if !gate.target_ready {
            return;
        }
        match gate.component {
            None => return,
            Some(false) => return,
            Some(true) => {}
        }
    }
    let len = items.len();
    for i in 0..len {
        let has_next = i + 1 < len;
        if !has_next && items[i].item.is_none() {
            break;
        }
        if let Some(item) = &mut items[i].item {
            if item.key == key {
                if !item.started {
                    event(format!("start_item:{}", item.id));
                    item.started = true;
                }
                if item.marked {
                    item.flags |= 0x8000_0000;
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BestItem {
    pub id: i32,
    pub type_: usize,
    pub enabled: bool,
    pub score: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BestEntry {
    pub item: Option<BestItem>,
}

/// 0x006bac10: walk the container list (sentinel rules); count items
/// whose type flags share bits with 0x7c and whose definition is
/// enabled, keeping the highest score above the initial maximum
/// seam. When a best item exists and the count exceeds the threshold
/// seam, use it. Returns the best item id or none.
pub fn find_best_item(
    items: &[BestEntry],
    type_flags: &[u32],
    init_max: f32,
    threshold: f32,
    mut event: impl FnMut(String),
) -> Option<i32> {
    let mut maximum = init_max;
    let mut best: Option<i32> = None;
    let mut count: i32 = 0;
    for (i, node) in items.iter().enumerate() {
        let has_next = i + 1 < items.len();
        if !has_next && node.item.is_none() {
            break;
        }
        if let Some(item) = &node.item {
            let flags = type_flags.get(item.type_).copied().unwrap_or(0);
            if flags & 0x7c != 0 && item.enabled {
                count += 1;
                if item.score > maximum {
                    best = Some(item.id);
                    maximum = item.score;
                }
            }
        }
    }
    if let Some(id) = best {
        if (count as f32) > threshold {
            event(format!("use_item:{id}"));
        }
    }
    best
}
