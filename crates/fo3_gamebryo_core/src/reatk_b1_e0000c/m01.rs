//! Group 1 drafts: stage effects, owner walk, water creation, chain value,
//! refcount assignment, mode forwarding, change application.

#[derive(Default, Clone, Copy)]
pub struct DataState {
    pub f00: i32,
    pub f04: i32,
    pub value08: f32,
}

#[derive(Clone)]
pub struct KeyEntry {
    pub owners: Vec<Option<i32>>,
    pub key10: i32,
    pub val18: f32,
}

#[derive(Clone, Copy)]
pub struct StageState2 {
    pub holder: bool,
}

#[derive(Clone, Copy)]
pub struct EntryState {
    pub flags: u8,
    pub from_source: Option<StageState2>,
    pub global_stage: Option<StageState2>,
}

#[derive(Default)]
pub struct StageState {
    pub extra_present: bool,
    pub map: Option<Vec<KeyEntry>>,
    pub entry: Option<EntryState>,
    pub is_actor: bool,
    pub proc_present: bool,
    pub proc_field: f32,
    pub data: Option<DataState>,
    pub default_value: f32,
    pub factor: f64,
    pub mgr_final_present: bool,
}

/// 0x004f3e40: flag-dependent stage/map processing followed by fixed tail steps.
/// Unidentified callees and globals are seams; call order follows the canon trace.
pub fn apply_stage_effects(
    s: &mut StageState,
    flag: bool,
    self_id: i32,
    log: &mut Vec<String>,
) {
    let mgr_final_present = s.mgr_final_present;
    log.push("get_extra:126".to_string());
    let extra = s.extra_present;
    if !flag {
        if extra {
            if let Some(map) = &s.map {
                log.push("get_map".to_string());
                for k in map {
                    log.push("next".to_string());
                    // Find: walk the node list from the head, first owner match wins.
                    let mut found: i32 = -1;
                    for (i, o) in k.owners.iter().enumerate() {
                        if *o == Some(self_id) {
                            found = i as i32;
                            break;
                        }
                    }
                    log.push(format!("apply_item:{}", found));
                    log.push(format!("mgr_set:{}:{}", k.key10, k.val18));
                }
            }
        }
    } else if let Some(entry) = &s.entry {
        let stage = if entry.flags & 1 != 0 {
            entry.from_source
        } else {
            entry.global_stage
        };
        if let Some(stage) = stage {
            if stage.holder {
                log.push("sub_call".to_string());
                log.push("holder_call:0:1".to_string());
            }
        }
    }
    if extra {
        log.push("release_extra:true".to_string());
    }
    let get_value = |s: &StageState| -> f32 {
        match &s.data {
            Some(d) => d.value08,
            None => s.default_value,
        }
    };
    if let Some(entry) = &s.entry {
        if entry.flags & 2 != 0 {
            let v = get_value(s);
            log.push(format!("mgr_set:0:{}", v));
        }
    }
    if mgr_final_present {
        log.push("mgr_notify".to_string());
    }
    if s.is_actor && s.proc_present {
        let v = get_value(s);
        s.proc_field = (v as f64 * s.factor) as f32;
    }
    if let Some(d) = &mut s.data {
        let (old04, old00) = (d.f04, d.f00);
        d.f04 = 0;
        d.f00 = 0;
        log.push(format!("data:{}:{}", old04, old00));
    }
}

#[derive(Clone, Copy)]
pub struct WalkNode {
    pub parent: Option<usize>,
    pub owner_ref: Option<usize>,
}

#[derive(Clone, Copy)]
pub struct RefForm {
    pub base_type: Option<u8>,
}

/// 0x004e7b90: walk parents; at the player stop node return the player ref;
/// a type-0x29 ref recurses from the parent and overrides when it finds a ref.
pub fn walk_to_owner(
    nodes: &[WalkNode],
    refs: &[RefForm],
    start: Option<usize>,
    player: Option<usize>,
    stop: Option<usize>,
    get_player_node: impl Fn(i32) -> Option<usize>,
) -> Option<usize> {
    let stop = match player {
        Some(_) => get_player_node(1).or(stop),
        None => stop,
    };
    walk_inner(nodes, refs, start, player, stop)
}

fn walk_inner(
    nodes: &[WalkNode],
    refs: &[RefForm],
    start: Option<usize>,
    player: Option<usize>,
    stop: Option<usize>,
) -> Option<usize> {
    let mut node = start;
    let mut result: Option<usize> = None;
    while let Some(n) = node {
        if Some(n) == stop {
            return player;
        }
        if let Some(r) = nodes[n].owner_ref {
            result = Some(r);
            if let Some(bt) = refs[r].base_type {
                if bt == 0x29 {
                    let parent = nodes[n].parent;
                    if let Some(outer) = walk_inner(nodes, refs, parent, player, stop) {
                        result = Some(outer);
                    }
                }
            }
            return result;
        }
        node = nodes[n].parent;
    }
    result
}

#[derive(Default)]
pub struct WaterState {
    pub present: bool,
}

/// 0x004fe380: lazily create the water object and apply the fixed flag sequence.
pub fn ensure_water(w: &mut WaterState, log: &mut Vec<String>) -> bool {
    if !w.present {
        w.present = true;
        log.push("create".to_string());
        log.push("init".to_string());
        let seq: [(u32, bool); 11] = [
            (0x8000000, true),
            (1, true),
            (0x200, false),
            (2, false),
            (4, false),
            (8, true),
            (0x10, true),
            (0x20, false),
            (0x40, true),
            (0x80, false),
            (0x100, false),
        ];
        for (flag, on) in seq {
            log.push(format!("set:{}:{}", flag, on));
        }
        log.push("name:PlaceableLODWater".to_string());
        log.push("set_owner".to_string());
    }
    w.present
}

pub struct ChainTarget2 {
    pub d0: i32,
}

pub struct ChainTarget<'a> {
    pub a_value: i32,
    pub next: Option<&'a ChainTarget2>,
}

/// 0x004ebfc0: sub result wins, then the member target's value, then the
/// chain end's field at 0xd0 (re-resolved from member-or-embedded).
pub fn chain_value(sub_result: i32, member: Option<&ChainTarget>, embedded: Option<&ChainTarget>) -> i32 {
    let mut result = sub_result;
    if result != 0 {
        return result;
    }
    if let Some(t) = member {
        result = t.a_value;
        if result != 0 {
            return result;
        }
    }
    let target = member.or(embedded);
    if let Some(t) = target {
        if let Some(n) = t.next {
            let _ = n;
            let t2 = member.or(embedded);
            if let Some(t2) = t2 {
                if let Some(last) = t2.next {
                    return last.d0;
                }
            }
        }
    }
    result
}

/// 0x004fec70: refcounted pointer assignment; decrement-then-delete on release,
/// increment after storing the new pointer.
pub fn assign_ref(
    current: &mut Option<usize>,
    counts: &mut [i32],
    new: Option<usize>,
    log: &mut Vec<String>,
) {
    let old = *current;
    if old != new {
        if let Some(o) = old {
            counts[o] -= 1;
            if counts[o] == 0 {
                log.push(format!("delete:{}", o));
            }
        }
        *current = new;
        if let Some(p) = new {
            counts[p] += 1;
        }
    }
}

/// 0x004e8db0: forward the virtual-slot item and the mode to the seam callee.
pub fn forward_mode(item: i32, mode: i32, seam: impl Fn(i32, i32) -> i32) -> i32 {
    seam(item, mode)
}

#[derive(Default)]
pub struct ChangeState {
    pub flags: u32,
    pub scale: f32,
    pub scale_from_changes: f32,
    pub extra_bit8: bool,
    pub flag24: bool,
    pub owner_present: bool,
    pub owner_field14: i32,
    pub extra_value: f32,
    pub base_check: bool,
}

/// 0x004f4f40: apply a change record; every callee is a seam event and the
/// player predicate is re-queried exactly where the canon trace queries it.
pub fn apply_changes(
    st: &mut ChangeState,
    is_player: &mut dyn FnMut() -> bool,
    log: &mut Vec<String>,
) {
    log.push("base_apply".to_string());
    let changed = |mask: u32| (st.flags & mask) != 0;
    let b_is_player = is_player();
    if !b_is_player && changed(0x200000) {
        log.push("set_flag:1".to_string());
    }
    if changed(0x10) {
        log.push("read_scale".to_string());
        st.scale = st.scale_from_changes;
        log.push(format!("apply_scale:{}", st.scale));
    }
    let mask: u32 = if b_is_player { 0xa4061840 } else { 0xa4021c40 };
    if changed(mask) {
        log.push("extra_apply".to_string());
    }
    if changed(0x8000020) {
        log.push("extra_reset".to_string());
        log.push("inv_apply".to_string());
    }
    if changed(0x10000000) && !is_player() {
        log.push("mgr_call:0:0".to_string());
    }
    if !is_player() && changed(0x400000) {
        if st.extra_bit8 {
            log.push("extra_clear:8".to_string());
        } else {
            log.push("extra_set:8".to_string());
        }
    }
    if st.flag24
        && st.owner_present
        && st.owner_field14 != 0
        && st.extra_value != -1.0f32
        && st.base_check
    {
        log.push("refresh:0".to_string());
    }
}
