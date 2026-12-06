//! g1e: 0055cd10 (quest change write), 0055cfa0 (quest change read),
//! 0054b3a0 (actor-base change load).
use crate::common::*;

pub struct ItemIn {
    pub index: u8,
    pub date: Option<[u8; 4]>,
}
pub struct StageIn {
    pub index: u8,
    pub completed: bool,
    pub items: Vec<Option<ItemIn>>,
}
pub struct QuestWriteIn {
    pub blocked: bool,
    pub debug: bool,
    pub flags: u32,
    pub quest_flags: u8,
    pub stages: Vec<Option<StageIn>>,
    pub script: bool,
}

pub fn quest_write(inp: &QuestWriteIn) -> (Vec<u8>, Trace) {
    let mut t = Vec::new();
    let mut bytes: Vec<u8> = Vec::new();
    ev(&mut t, format!("base-write:{}", inp.flags));
    let _start = bytes.len();
    if inp.debug {
        ev(&mut t, "debug:cursor".into());
    }
    let mut size_pos: Option<usize> = None;
    if inp.blocked {
        bytes.extend_from_slice(&0x424c4f4bu32.to_le_bytes());
        size_pos = Some(bytes.len());
        bytes.extend_from_slice(&0u16.to_le_bytes());
    }
    if inp.flags & 2 != 0 {
        bytes.push(inp.quest_flags);
    }
    if inp.flags & 0x8000_0000 != 0 {
        let count_pos = bytes.len();
        bytes.push(0);
        let mut p2: u8 = 0;
        for stage in &inp.stages {
            if let Some(stage) = stage {
                bytes.push(stage.index);
                bytes.push(stage.completed as u8);
                let item_count_pos = bytes.len();
                bytes.push(0);
                let mut q: u8 = 0;
                for item in &stage.items {
                    if let Some(item) = item {
                        bytes.push(item.index);
                        bytes.extend_from_slice(&item.date.unwrap_or([0; 4]));
                        q = q.wrapping_add(1);
                    }
                }
                bytes[item_count_pos] = q;
                p2 = p2.wrapping_add(1);
            }
        }
        bytes[count_pos] = p2;
    }
    if inp.flags & 0x4000_0000 != 0 {
        ev(&mut t, "script:write".into());
        let _ = inp.script;
    }
    if inp.debug {
        ev(&mut t, "debug:size-report".into());
    }
    if let Some(p) = size_pos {
        let v = (bytes.len() - p) as u16;
        bytes[p..p + 2].copy_from_slice(&v.to_le_bytes());
    }
    (bytes, t)
}

// ---------------- 0055cfa0 ----------------

#[derive(Clone)]
pub struct ReadEntry {
    pub index: i32,
    pub has_value: bool,
}
#[derive(Clone)]
pub struct ReadStage {
    pub index: u8,
    pub completed: u8,
    pub entries: Vec<ReadEntry>,
}

pub struct QuestReadIn {
    pub blocked: bool,
    pub header_ok: bool,
    pub size_val: u16,
    pub flags: u32,
    pub quest_flag_byte: u8,
    pub script_present: bool,
    /// (stage index, completed, [(item index, date bits, test1, test2)])
    pub read_stages: Vec<(u8, u8, Vec<(u8, u32, bool, bool)>)>,
    pub existing: Vec<ReadStage>,
    pub pos_after: u32,
}

pub fn quest_read(inp: QuestReadIn) -> (Trace, Vec<ReadStage>) {
    let mut t = Vec::new();
    let mut stages = inp.existing;
    let mut pos: u32 = 0;
    ev(&mut t, "base-read".into());
    let mut base: u32 = 0;
    if inp.blocked {
        pos += 4;
        if !inp.header_ok {
            ev(&mut t, "warn:block-header".into());
        }
        base = pos;
        pos += 2;
    }
    if inp.flags & 2 != 0 {
        pos += 1;
        ev(&mut t, format!("flags-byte:{}", inp.quest_flag_byte));
    }
    if inp.flags & 0x8000_0000 != 0 {
        pos += 1; // stage count byte
        for (idx, completed, items) in &inp.read_stages {
            pos += 2;
            let mut cur: Option<usize> = None;
            for (i, s) in stages.iter_mut().enumerate() {
                if s.index == *idx {
                    s.completed = *completed;
                    cur = Some(i);
                    break;
                }
            }
            if cur.is_none() {
                ev(&mut t, format!("warn:stage-missing:{}", idx));
            }
            pos += 1; // item count byte
            for (item_idx, _date, test1, test2) in items {
                pos += 1 + 4;
                if let Some(ci) = cur {
                    let entry_pos = stages[ci].entries.iter().position(|e| e.index == *item_idx as i32);
                    if let Some(ep) = entry_pos {
                        if *test1 || *test2 {
                            stages[ci].entries[ep].has_value = true;
                            ev(&mut t, format!("entry:assign:{}", item_idx));
                        } else {
                            stages[ci].entries[ep].has_value = false;
                            ev(&mut t, format!("entry:clear:{}", item_idx));
                        }
                    }
                }
            }
        }
        ev(&mut t, "quest:relink".into());
    }
    if inp.flags & 0x4000_0000 != 0 {
        if !inp.script_present {
            ev(&mut t, "script:temp-run".into());
            ev(&mut t, "stream-flag:1073741824".into());
        } else {
            ev(&mut t, "script:run".into());
        }
    }
    if inp.blocked {
        if let Some((over, diff)) = blok_verdict(pos, base, inp.size_val) {
            if over {
                ev(&mut t, format!("warn:overrun:{}", diff));
            } else {
                ev(&mut t, format!("warn:underrun:{}", diff));
            }
        }
    }
    (t, stages)
}

// ---------------- 0054b3a0 ----------------

#[derive(Clone)]
pub struct ActorBaseLoadIn {
    pub blocked: bool,
    pub header_ok: bool,
    pub size_val: u16,
    pub version: u32,
    pub flags: u32,
    pub name_flag: u8,
    pub pos_after: u32,
}

pub fn actorbase_load(inp: &ActorBaseLoadIn) -> (Trace, Option<(bool, u32)>) {
    let mut t = Vec::new();
    let mut base: u32 = 0;
    let mut verdict = None;
    if inp.blocked {
        ev(&mut t, "read:header".into());
        if !inp.header_ok {
            ev(&mut t, "warn:block-header".into());
        }
        base = 4;
        ev(&mut t, "read:size".into());
    }
    if inp.version >= 0x6d {
        ev(&mut t, "base-load".into());
    }
    for name in ["b8", "30", "7c", "90"] {
        ev(&mut t, format!("load:{}", name));
    }
    // canon `if (flags & 0)` is a dead branch: the script section never runs.
    if inp.flags & 0x20 != 0 {
        ev(&mut t, format!("name:{}", inp.name_flag));
    }
    if inp.blocked {
        verdict = blok_verdict(inp.pos_after, base, inp.size_val);
        if let Some((over, diff)) = verdict {
            if over {
                ev(&mut t, format!("warn:overrun:{}", diff));
            } else {
                ev(&mut t, format!("warn:underrun:{}", diff));
            }
        }
    }
    (t, verdict)
}
