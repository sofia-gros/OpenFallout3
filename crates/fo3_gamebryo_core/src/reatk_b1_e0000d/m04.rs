//! Group 4: pair forwarding (0x004e94e0), ref copy with extra detach /
//! reattach (0x004e9750), animation sequence loading (0x004ea1a0).

/// 0x004e94e0: forward the value to both held items, each when present.
pub fn forward_pair(first: bool, second: bool, value: i32, log: &mut Vec<String>) {
    if first {
        log.push(format!("item_call:{}:0", value));
    }
    if second {
        log.push(format!("item_call:{}:0", value));
    }
}

#[derive(Default)]
pub struct CopyRefState {
    /// Presence of the eight detachable extras in canon lookup order
    /// (types 0x2b, 0x37, 0x3b, 0x51, 0x51, 0x57, 0x3c, 0x63).
    pub extras: [bool; 8],
    pub unk3c: i32,
    pub result_id: i32,
    pub flagged_present: bool,
    pub flagged_pred: bool,
}

/// 0x004e9750: detach the eight listed extras, save and zero the mode
/// field, create the copy, reattach the extras in the same order, restore
/// the mode, then initialise the copy (flag 0x400 cleared, helper hookup
/// when its flagged object qualifies).
pub fn copy_ref_with_extras(s: &mut CopyRefState, log: &mut Vec<String>) -> i32 {
    for i in 0..8 {
        if s.extras[i] {
            log.push(format!("detach:{}", i));
        }
    }
    let saved = s.unk3c;
    log.push("v228:0".to_string());
    let r = s.result_id;
    for i in 0..8 {
        if s.extras[i] {
            log.push(format!("attach:{}", i));
        }
    }
    log.push(format!("v228:{}", saved));
    log.push("result_v1cc:0:1".to_string());
    log.push("clear400".to_string());
    if s.flagged_present && s.flagged_pred {
        log.push("helper_call".to_string());
        log.push("result_v0c8:1".to_string());
    }
    r
}

#[derive(Default, Clone)]
pub struct Seq {
    pub name: String,
    pub state: i32,
    pub offset: f32,
}

#[derive(Default, Clone)]
pub struct SeqMgr {
    pub sequences: Vec<Seq>,
}

#[derive(Default, Clone)]
pub struct SeqEntry {
    pub group_index: i32,
    pub name: String,
}

#[derive(Default)]
pub struct SeqState {
    pub version: u32,
    pub global_time: f32,
    pub num_seq_raw: u16,
    pub entries: Vec<SeqEntry>,
    pub group_names: Vec<String>,
    pub manager: Option<SeqMgr>,
    pub node_present: bool,
    pub node_pred: bool,
}

/// 0x004ea1a0: load named animation sequences from the stream (seam) into
/// the manager. Time -1 is replaced by the global time seam. Counts over
/// 65000 reset to 0. Names come from the group table for stream versions
/// 0x15..0x17, otherwise from length-prefixed strings. Matched sequences
/// are activated when idle, time-set, and stepped into the node when the
/// node predicate holds; unmatched names are skipped via the seam call.
pub fn load_sequences(s: &mut SeqState, mut time: f32, log: &mut Vec<String>) {
    if time == -1.0 {
        time = s.global_time;
    }
    let mut num = s.num_seq_raw;
    log.push("read:2".to_string());
    if num > 65000 {
        num = 0;
    }
    let mgr_count = s.manager.as_ref().map(|m| m.sequences.len()).unwrap_or(0);
    if s.manager.is_some() && num != 0 {
        log.push("mgr_active:true".to_string());
    }
    let mut loaded_any = false;
    for i in 0..num as usize {
        let entry = &s.entries[i];
        let name: String = if s.version >= 0x15 && s.version < 0x17 {
            if entry.group_index >= 0 && (entry.group_index as usize) < 0xb7 {
                s.group_names
                    .get(entry.group_index as usize)
                    .cloned()
                    .unwrap_or_default()
            } else {
                String::new()
            }
        } else {
            entry.name.clone()
        };
        let mut found = false;
        if let Some(mgr) = &s.manager {
            for j in 0..mgr_count {
                let seq = &mgr.sequences[j];
                if seq.name == name {
                    if seq.state == 0 {
                        log.push(format!("activate:{}", name));
                    }
                    log.push(format!("seq_time:{}:{}", name, time));
                    if s.node_present && s.node_pred {
                        let total = seq.offset + time;
                        let mut start = time - total;
                        if start < 0.0 {
                            start = 0.0;
                        }
                        let mut step = total / 20.0;
                        if step < 0.0166666 {
                            step = 0.0166666;
                        }
                        let mut cur = start;
                        while cur < time {
                            log.push(format!("node_update:{}", cur));
                            cur += step;
                        }
                    }
                    found = true;
                    loaded_any = true;
                    break;
                }
            }
        }
        if !found {
            log.push("skip_seq".to_string());
        }
    }
    if loaded_any && s.node_present {
        log.push(format!("node_update_full:{}", time));
    }
}
