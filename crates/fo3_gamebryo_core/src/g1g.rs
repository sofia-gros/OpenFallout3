//! g1g: 0055b110 (NPC change load), 0055b750 (facegen change load).
use crate::common::*;

#[derive(Default)]
pub struct NpcLoadIn2 {
    pub change_flags: u32,
    pub stream_changed: bool,
    pub height_eq_race: bool,
    pub race_height: f32,
    pub height: f32,
    pub cur_race: u32,
    pub new_race: u32,
    pub version: u32,
    /// face coordinate reads in canon loop order (set, group, row, col)
    pub face_dims: [[(u32, u32); 2]; 2],
    pub face_stored: Vec<f32>,
    pub face_reads: Vec<f32>,
    pub alternate: bool,
    pub hair_old: u32,
    pub hair_new: u32,
    pub eyes_old: u32,
    pub eyes_new: u32,
    pub hair_len_old: f32,
    pub hair_len_new: f32,
    pub hair_col_old: u32,
    pub hair_col_new: u32,
    pub head_parts_old: Vec<u32>,
    pub head_parts_new: Vec<u32>,
    pub female_current: bool,
    pub female_stream: bool,
}

pub fn npc_load2(inp: &NpcLoadIn2) -> (u8, Trace) {
    let mut t = Vec::new();
    ev(&mut t, "base-load".into());
    let cf = inp.change_flags;
    let has = |n: u32| cf >> n & 1 == 1;
    if has(9) {
        ev(&mut t, "skills:28".into());
    }
    if has(10) {
        ev(&mut t, "class:lookup".into());
    }
    let mut changed: u8 = 0;
    if inp.stream_changed {
        changed = 0x1b;
    }
    let update_height = inp.height == inp.race_height;
    let _ = update_height;
    let mut height = inp.height;
    if has(25) {
        ev(&mut t, "race:lookup".into());
        if inp.new_race != inp.cur_race {
            changed |= 0x1b;
        }
        ev(&mut t, "race:original-lookup".into());
    }
    if inp.height_eq_race {
        height = inp.race_height;
        ev(&mut t, format!("height:{}", height));
    }
    if has(11) {
        ev(&mut t, format!("face:target:{}", if inp.alternate { "alt" } else { "base" }));
        let mut cursor = 0usize;
        for set in 0..2 {
            for group in 0..2 {
                let (rows, cols) = inp.face_dims[set][group];
                for _r in 0..rows {
                    for _c in 0..cols {
                        let v = inp.face_reads.get(cursor).copied().unwrap_or(0.0);
                        let stored = inp.face_stored.get(cursor).copied().unwrap_or(0.0);
                        cursor += 1;
                        if stored != v {
                            changed |= 8;
                        }
                    }
                }
            }
        }
        ev(&mut t, "hair-eyes:lookup".into());
        let mut parts_changed = false;
        if inp.version >= 0xe {
            ev(&mut t, "headparts:snapshot".into());
            let mut old = inp.head_parts_old.clone();
            for p in &inp.head_parts_new {
                if *p == 0 {
                    continue;
                }
                ev(&mut t, format!("headpart:add:{}", p));
                match old.iter().position(|x| x == p) {
                    Some(pos) => {
                        old.remove(pos);
                    }
                    None => {
                        parts_changed = true;
                        break;
                    }
                }
            }
            if !old.is_empty() {
                parts_changed = true;
            }
            ev(&mut t, format!("headparts:changed:{}", parts_changed));
        }
        if parts_changed
            || inp.hair_old != inp.hair_new
            || inp.eyes_old != inp.eyes_new
            || inp.hair_len_old != inp.hair_len_new
            // Canon converts the old colour word to float and compares in
            // float: words >= 2^24 differing only below f32 precision count
            // as unchanged.
            || (inp.hair_col_old as f32) != (inp.hair_col_new as f32)
        {
            changed |= 8;
        }
    }
    if has(24) {
        if inp.female_current != inp.female_stream {
            ev(&mut t, format!("female:{}", inp.female_stream));
            changed |= 0x1b;
        }
    }
    if changed & 8 != 0 {
        ev(&mut t, "regen".into());
    }
    if changed != 0 {
        ev(&mut t, format!("notify:{}", changed));
    }
    (changed, t)
}

// ---------------- 0055b750 ----------------

#[derive(Default)]
pub struct FaceGenIn {
    /// (rows, cols) for [o][i] flattened in canon loop order
    pub dims: [(u32, u32); 4],
    pub stored: Vec<f32>,
    pub reads: Vec<f32>,
    /// (stream id, found id (0 = lookup result null), current id)
    pub race: (u32, Option<u32>, Option<u32>),
    pub hair: (u32, Option<u32>, Option<u32>),
    pub eyes: (u32, Option<u32>, Option<u32>),
    pub hair_len_old: f32,
    pub hair_len_new: f32,
    pub iv_old: u32,
    pub iv_new: u32,
    pub sex_byte: u8,
    pub flags_bit1: bool,
    pub actor_is_player_proc: bool,
    pub proc_present: bool,
    pub proc_gate: bool,
    pub skel_value: i32,
    pub bones: [bool; 2],
    pub eyes_field_present: bool,
    pub both_bones_present: bool,
}

pub fn facegen_load(inp: &FaceGenIn) -> (bool, Trace) {
    let mut t = Vec::new();
    let mut changed = false;
    let mut cursor = 0usize;
    for (rows, cols) in inp.dims {
        for _r in 0..rows {
            for _c in 0..cols {
                let v = inp.reads.get(cursor).copied().unwrap_or(0.0);
                let stored = inp.stored.get(cursor).copied().unwrap_or(0.0);
                cursor += 1;
                if stored != v {
                    changed = true;
                }
            }
        }
    }
    ev(&mut t, "face:matrices".into());
    for (name, (id, found, current)) in [
        ("race", &inp.race),
        ("hair", &inp.hair),
        ("eyes", &inp.eyes),
    ] {
        if name == "race" && current.is_none() {
            ev(&mut t, "warn:bad-current-race".into());
        }
        if *id != 0 && found.is_none() {
            ev(&mut t, format!("warn:find-{}:{}", name, id));
        }
        if current != found {
            changed = true;
        }
        if name == "race" && found.is_none() {
            ev(&mut t, "warn:bad-new-race".into());
        }
    }
    if inp.hair_len_old != inp.hair_len_new || inp.iv_old != inp.iv_new {
        changed = true;
    }
    ev(&mut t, "read:hairlen-iv".into());
    // Canon compares integers: (flags & 1) != (unsigned char)sex byte, so a
    // stream byte >= 2 differs from a set flag bit. No bool normalisation.
    if (inp.flags_bit1 as u32) != (inp.sex_byte as u32) {
        changed = true;
    }
    ev(&mut t, format!("setflag:sex:{}", inp.sex_byte));
    if changed {
        if inp.proc_present && inp.proc_gate {
            for (i, b) in inp.bones.iter().enumerate() {
                if *b {
                    ev(&mut t, format!("bone:apply:{}:{}", i, inp.skel_value));
                }
            }
        }
        ev(&mut t, "regen".into());
        if inp.eyes_field_present {
            ev(&mut t, "eye-swap".into());
        }
        if inp.both_bones_present {
            ev(&mut t, "race:morph".into());
            ev(&mut t, "packet:apply:0".into());
            ev(&mut t, "packet:apply:1".into());
        }
    }
    (changed, t)
}
