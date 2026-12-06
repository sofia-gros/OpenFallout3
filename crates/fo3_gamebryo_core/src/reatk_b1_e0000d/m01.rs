//! Group 1: cell ref loading (0x004e0890), manager teardown (0x004e0b30),
//! cell bounds computation (0x004e25e0).

#[derive(Default, Clone, Copy)]
pub struct RefInfo {
    pub id: i32,
    pub deleted: bool,
    pub marker: bool,
    pub is_actor: bool,
    pub pred_be0: bool,
    pub pred_78c0: bool,
    pub linked: Option<usize>,
}

#[derive(Default)]
pub struct CellLoadState {
    pub loaded_present: bool,
    pub refs: Vec<RefInfo>,
    pub node_ids: Vec<i32>,
    pub flag24: u8,
    pub world_list: Option<Vec<i32>>,
    pub list4c: Vec<i32>,
    pub list54: Vec<i32>,
}

/// 0x004e0890: create loaded-data if absent, then under the cell lock walk
/// the ref list: deleted refs are skipped, markers are processed and their
/// linked refs collected head-first, other refs go to the two loaded lists.
/// After unlocking, collected markers attach their scene nodes, and the
/// world list is processed when flag24 bit0 is clear.
pub fn load_cell_refs(s: &mut CellLoadState, log: &mut Vec<String>) {
    if !s.loaded_present {
        s.loaded_present = true;
        log.push("create_loaded".to_string());
    }
    log.push("lock".to_string());
    let mut local: Vec<usize> = Vec::new();
    for (i, r) in s.refs.iter().enumerate() {
        if r.deleted {
            continue;
        }
        if r.marker {
            log.push(format!("proc:{}", r.id));
            if r.linked.is_some() {
                local.insert(0, i);
            }
        } else {
            if !r.is_actor && r.pred_be0 {
                s.list4c.insert(0, r.id);
            }
            if r.pred_78c0 {
                s.list54.insert(0, r.id);
            }
        }
    }
    log.push("unlock".to_string());
    while !local.is_empty() {
        let i = local.remove(0);
        let linked = s.refs[i].linked.unwrap();
        let child = s.node_ids[i];
        let parent = s.node_ids[linked];
        if child != parent {
            log.push(format!("attach:{}:{}", child, parent));
        }
    }
    if s.flag24 & 1 == 0 {
        if let Some(world) = &s.world_list {
            for id in world {
                log.push(format!("proc:{}", id));
            }
        }
    }
}

#[derive(Default, Clone, Copy)]
pub struct MapEntry {
    pub key_present: bool,
    pub value_present: bool,
    pub file_type: i32,
    pub key_id: i32,
}

#[derive(Default)]
pub struct MgrState {
    pub mgr_present: bool,
    pub map_entries: Vec<MapEntry>,
    pub obj00_present: bool,
    pub target_present: bool,
}

/// 0x004e0b30: tear down the manager at +0xc4: clear both lists, walk the
/// map calling back keys whose value file type is 2, run the owner/target
/// call pair when the owner object exists, then delete the manager.
pub fn teardown_mgr(s: &mut MgrState, log: &mut Vec<String>) {
    if !s.mgr_present {
        return;
    }
    log.push("clear4c".to_string());
    log.push("clear54".to_string());
    for e in &s.map_entries {
        if e.key_present && e.value_present && e.file_type == 2 {
            log.push(format!("key_call:{}", e.key_id));
        }
    }
    if s.obj00_present {
        log.push("self_call".to_string());
        if s.target_present {
            log.push("target_call".to_string());
        }
    }
    log.push("delete_mgr".to_string());
    s.mgr_present = false;
}

#[derive(Default, Clone, Copy)]
pub struct BoundRef {
    pub present: bool,
    pub base_present: bool,
    pub base_type: u8,
    pub pos: [f32; 3],
    pub extra_f: bool,
    pub id: i32,
    pub fixed_pos: [f32; 3],
    pub safe_pos: [f32; 3],
}

#[derive(Default)]
pub struct BoundsState {
    pub default_out: [f32; 3],
    pub limit_xy: f32,
    pub limit_mid: f32,
    pub high_init: f32,
    pub refs: Vec<BoundRef>,
}

/// 0x004e25e0: compute the cell centre from ref positions under the lock.
/// Types 0x1e/0x2a..=0x2d are skipped. A ref far from the running centre or
/// beyond the xy limit is repaired through its extra data when present,
/// otherwise it falls back to a safe position and is excluded. Global
/// limit/default values are seams.
pub fn compute_cell_bounds(s: &mut BoundsState, log: &mut Vec<String>) -> [f32; 3] {
    let mut out = s.default_out;
    log.push("lock".to_string());
    let mut low = [f32::MAX; 3];
    let mut high = [s.high_init; 3];
    let mut count = 0i32;
    for r in &mut s.refs {
        if !r.present || !r.base_present {
            continue;
        }
        match r.base_type {
            0x1e | 0x2a | 0x2b | 0x2c | 0x2d => continue,
            _ => {}
        }
        let mut bad = false;
        if count > 0 {
            let mid = [
                (high[0] + low[0]) * 0.5 - r.pos[0],
                (high[1] + low[1]) * 0.5 - r.pos[1],
                (high[2] + low[2]) * 0.5 - r.pos[2],
            ];
            bad = mid[0].abs() > s.limit_mid || mid[1].abs() > s.limit_mid || mid[2].abs() > s.limit_mid;
        }
        let mut use_ref = true;
        if r.pos[0].abs() > s.limit_xy || r.pos[1].abs() > s.limit_xy || bad {
            let mut fallback = false;
            if r.extra_f {
                log.push(format!("warn1:{}", r.id));
                log.push(format!("fix:{}", r.id));
                r.pos = r.fixed_pos;
                if bad {
                    let mid = [
                        (high[0] + low[0]) * 0.5 - r.pos[0],
                        (high[1] + low[1]) * 0.5 - r.pos[1],
                        (high[2] + low[2]) * 0.5 - r.pos[2],
                    ];
                    bad = mid[0].abs() > s.limit_mid || mid[1].abs() > s.limit_mid || mid[2].abs() > s.limit_mid;
                }
            } else {
                fallback = true;
            }
            if !fallback && !(r.pos[0].abs() < s.limit_xy && r.pos[1].abs() < s.limit_xy && !bad) {
                fallback = true;
            }
            if fallback {
                use_ref = false;
                log.push(format!("warn2:{}", r.id));
                log.push(format!("fix_safe:{}", r.id));
                r.pos = r.safe_pos;
            }
        }
        if use_ref {
            for k in 0..3 {
                if r.pos[k] < low[k] {
                    low[k] = r.pos[k];
                }
                if r.pos[k] > high[k] {
                    high[k] = r.pos[k];
                }
            }
            count += 1;
        }
    }
    if count > 0 {
        let extent = [high[0] - low[0], high[1] - low[1], high[2] - low[2]];
        if extent[0] > s.limit_mid || extent[1] > s.limit_mid || extent[2] > s.limit_mid {
            log.push(format!("warn_size:{}:{}:{}", extent[0], extent[1], extent[2]));
        }
        out = [
            (high[0] + low[0]) * 0.5,
            (high[1] + low[1]) * 0.5,
            (high[2] + low[2]) * 0.5,
        ];
    }
    log.push("leave".to_string());
    out
}
