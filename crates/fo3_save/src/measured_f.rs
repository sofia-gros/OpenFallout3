//! Module F: 006d1490, 006d5230, 006c1a30, 006cebf0, 006dfdf0, 006c45f0,
//! 006cf4b0, 006d36e0, 006d7120, 006d3bf0.
use crate::Rec;

// ---- 0x006d1490: restore player position ----
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct P3 { pub x: f32, pub y: f32, pub z: f32 }
pub struct RestoreIn {
    pub world_form: Option<u32>, pub dest: Option<(u8, u32)>, // (type, id)
    pub player_cell: Option<u32>, pub grid_y: i32, pub grid_x: i32, pub pos: P3,
    pub world_contains: bool, pub global_flag: bool,
    pub cell_lookup: Option<u32>, pub cell_ready: bool, pub player_in_cell: bool,
    pub default_ref: Option<(P3, P3, Option<u32>, Option<u32>)>, // (pos, rot, cell, world)
    pub fallback_world: Option<Option<u32>>, // world -> cell at 0,0 chain result
    pub default_id_str: String,
}
pub trait SeamD1490 {
    fn read_u32(&mut self, rec: &mut Rec) -> u32;
    fn read_pos(&mut self, rec: &mut Rec) -> P3;
    fn lookup(&mut self, rec: &mut Rec, id: u32) -> Option<u32>;
    fn call_a(&mut self, rec: &mut Rec);
    fn teleport(&mut self, rec: &mut Rec, pos: P3, cell: u32, ext: i32);
    fn teleport_world(&mut self, rec: &mut Rec, pos: P3, world: u32, ext: i32);
    fn teleport2(&mut self, rec: &mut Rec, cell: u32);
    fn set_world(&mut self, rec: &mut Rec, w: u32);
    fn set_origin(&mut self, rec: &mut Rec, origin: P3, which: u8);
    fn set_grid(&mut self, rec: &mut Rec, gx: i32, gy: i32);
    fn detach_player(&mut self, rec: &mut Rec);
    fn flags_add(&mut self, rec: &mut Rec, bits: u32);
    fn flags_remove(&mut self, rec: &mut Rec, bits: u32);
    fn complete(&mut self, rec: &mut Rec);
}
pub fn restore_position<S: SeamD1490>(s: &mut S, rec: &mut Rec, inp: &RestoreIn) {
    let _w = s.read_u32(rec);
    let _world_form = inp.world_form;
    let grid_y = inp.grid_y;
    let grid_x = inp.grid_x;
    let _dest_form = inp.dest;
    let _pos = inp.pos;
    s.call_a(rec);
    if let Some((ty, dest_id)) = inp.dest {
        let _ = dest_id;
        if ty == 0x39 {
            let cell = dest_id;
            if inp.player_cell != Some(cell) { s.teleport(rec, inp.pos, cell, 0); }
            if let Some(w) = inp.world_form { s.set_world(rec, w); }
            s.set_grid(rec, grid_y, grid_x); // canon stores gridX=gridY, gridY=gridX
            s.complete(rec);
            return;
        }
        if ty == 0x41 {
            let world = dest_id;
            if let Some(w) = inp.world_form { s.set_world(rec, w); }
            // canon condition structure: (world load-check predicate set)
            // && (global manager flag set) && !(world contains position)
            // -> jump to fallback. Modelled by the world_contains /
            // global_flag seam inputs in the fallback check below.
            if inp.global_flag && !inp.world_contains {
                // fall through to fallback
            } else {
                let origin = P3 { x: (grid_y << 12) as f32, y: (grid_x << 12) as f32, z: 0.0 };
                s.set_origin(rec, origin, 0);
                let x = (inp.pos.x as i32) >> 12;
                let y = (inp.pos.y as i32) >> 12;
                let _ = (x, y);
                let mut cell = inp.cell_lookup;
                if cell.is_none() || !inp.cell_ready {
                    if inp.player_in_cell { s.detach_player(rec); }
                    s.set_origin(rec, origin, 1);
                    cell = inp.cell_lookup;
                }
                if let Some(c) = cell {
                    s.flags_add(rec, 0x20);
                    s.teleport(rec, inp.pos, c, 0);
                    s.flags_remove(rec, 0x20);
                    s.complete(rec);
                    return;
                }
                // no cell: fall to fallback
            }
        }
    }
    // fallback
    s.flags_add(rec, 0x40);
    let default_id = u32::from_str_radix(inp.default_id_str.trim(), 16).unwrap_or(0);
    let _ = default_id;
    if let Some((pos, _rot, cell, world)) = inp.default_ref {
        if let Some(w) = world { s.teleport_world(rec, pos, w, 1); s.complete(rec); return; }
        if let Some(c) = cell { s.teleport(rec, pos, c, 1); s.complete(rec); return; }
    }
    if let Some(Some(c)) = inp.fallback_world { s.teleport2(rec, c); }
    s.complete(rec);
}

// ---- 0x006d5230: enumerate save files for the load menu ----
#[derive(Clone)]
pub struct FoundSave { pub name: String, pub is_file: i32 }
pub trait SeamD5230 {
    fn setting_get(&mut self, rec: &mut Rec) -> u8;
    fn setting_set(&mut self, rec: &mut Rec, v: u8);
    fn finder_next(&mut self, rec: &mut Rec) -> u8; // writes flag; loop while flag == 0
    fn finder_current(&mut self, rec: &mut Rec) -> Option<FoundSave>;
    fn open_handle(&mut self, rec: &mut Rec, path: &str) -> bool; // true = no error
    fn query_size(&mut self, rec: &mut Rec) -> u64;
    fn read_handle(&mut self, rec: &mut Rec) -> bool; // true = no error
    fn print_msg(&mut self, rec: &mut Rec, msg: &str);
    fn parse_header(&mut self, rec: &mut Rec, path: &str) -> (Option<String>, String, i32, Option<String>, Option<String>, i32, i32, usize);
    fn set_entry_meta(&mut self, rec: &mut Rec, path: &str);
    fn add_entry(&mut self, rec: &mut Rec);
    fn is_busy(&mut self, rec: &mut Rec) -> i32;
    fn error_msg(&mut self, rec: &mut Rec, kind: u8, path: &str);
}
pub fn enumerate_saves<S: SeamD5230>(s: &mut S, rec: &mut Rec, base_path: &str) {
    let saved = s.setting_get(rec);
    s.setting_set(rec, 0);
    let mut flag = s.finder_next(rec);
    while flag == 0 {
        if let Some(f) = s.finder_current(rec) {
            if f.is_file == 1 {
                let name = &f.name;
                if name.len() >= 4 && &name[name.len() - 4..] == ".fos" {
                    let path = format!("{base_path}{name}");
                    if s.open_handle(rec, &path) {
                        let _size = s.query_size(rec);
                        if s.read_handle(rec) {
                            s.print_msg(rec, &path);
                            let _meta = s.parse_header(rec, &path);
                            s.set_entry_meta(rec, &path);
                            s.add_entry(rec);
                            while s.is_busy(rec) == 1 { rec.push("sleep(10)".to_string()); }
                        } else { s.error_msg(rec, 0, &path); }
                    } else { s.error_msg(rec, 1, &path); }
                }
            }
        }
        flag = s.finder_next(rec);
    }
    s.setting_set(rec, saved);
}

// ---- 0x006c1a30: radio playback tick ----
pub struct RadioStateF {
    pub power: i32, // unk14 (signal power 0..100)
    pub flags18: u32, pub unk10: i32, pub unk0c: u32, pub has_payload: bool,
}
#[derive(Clone)]
pub struct PayloadInfo { pub has_inner: bool, pub inner_file: Option<String>, pub inner_name: Option<String>, pub inner_len: usize, pub inner_flag: bool, pub model: Option<String> }
pub trait SeamC1a30 {
    fn static_playing(&mut self, rec: &mut Rec) -> bool;
    fn static_stop(&mut self, rec: &mut Rec);
    fn static_reset(&mut self, rec: &mut Rec);
    fn static_create(&mut self, rec: &mut Rec, kind: u8);
    fn static_set_vol(&mut self, rec: &mut Rec, v: f32);
    fn static_set0(&mut self, rec: &mut Rec);
    fn lost_sequence(&mut self, rec: &mut Rec, name: &str);
    fn sound_playing(&mut self, rec: &mut Rec) -> bool;
    fn sound_pos(&mut self, rec: &mut Rec) -> i32;
    fn sound_stop(&mut self, rec: &mut Rec);
    fn sound_reset(&mut self, rec: &mut Rec);
    fn sound_create_file(&mut self, rec: &mut Rec, path: &str, is_file: bool);
    fn sound_set_callback(&mut self, rec: &mut Rec, unk0c: u32);
    fn sound_set_vol(&mut self, rec: &mut Rec, v: f32);
    fn sound_set0(&mut self, rec: &mut Rec);
    fn sound_looping(&mut self, rec: &mut Rec) -> bool;
    fn announce(&mut self, rec: &mut Rec, name: &str);
    fn file_event(&mut self, rec: &mut Rec, elapsed: u32, model: &str);
    fn timer_value(&mut self, rec: &mut Rec) -> i32;
    fn payload(&mut self, rec: &mut Rec) -> Option<PayloadInfo>;
    fn start_payload(&mut self, rec: &mut Rec);
    fn audio_clock(&mut self, rec: &mut Rec) -> u32;
    fn audio_level(&mut self, rec: &mut Rec) -> f32;
    fn alt_volume_mode(&mut self, rec: &mut Rec) -> bool;
    fn global_bit1(&mut self, rec: &mut Rec) -> bool;
    fn station_name(&mut self, rec: &mut Rec) -> String;
}
pub fn radio_tick_playback<S: SeamC1a30>(s: &mut S, rec: &mut Rec, mut st: Option<&mut RadioStateF>, update: bool) {
    let volume: f32 = match &st { Some(r) => (r.power as f64 / 100.0) as f32, None => 0.0 };
    let mut started = false;
    if let Some(r) = &st {
        if (r.flags18 >> 2) & 1 == 1 {
            let nm = s.station_name(rec);
            s.lost_sequence(rec, &nm);
            return;
        }
        if r.power < 100 {
            if !s.static_playing(rec) {
                s.static_stop(rec); s.static_reset(rec); s.static_create(rec, 0); s.static_set0(rec);
            }
            let strength = (100 - r.power) as f32 / 100.0;
            let power = ((strength as f64).powf(0.75)) as f32;
            s.static_set_vol(rec, power);
        } else if r.power == 100 && s.static_playing(rec) {
            s.static_stop(rec); s.static_reset(rec);
        }
    }
    if let Some(r) = st.as_deref_mut() {
        if r.unk10 <= 0 && s.sound_playing(rec) {
            let p = s.sound_pos(rec);
            if p > 0 { r.unk10 = p; }
        }
    }
    let main_taken = match &st {
        Some(r) => r.has_payload && ((!s.global_bit1(rec) && !s.sound_playing(rec)) || update),
        None => false,
    };
    if main_taken {
        let r = st.as_mut().unwrap();
        let info = match s.payload(rec) { None => return, Some(i) => i };
        if !info.has_inner { s.start_payload(rec); }
        let mut file = false;
        if info.has_inner && info.inner_file.is_some() {
            file = true;
            r.flags18 |= 8;
        } else { r.flags18 &= !8; }
        let mut valid = false;
        if info.has_inner {
            if info.inner_len > 1 && info.inner_flag { valid = true; }
            else if info.inner_file.is_some() {
                let model = info.model.clone().unwrap_or_default();
                if model.contains("Radio") { valid = true; }
            }
        }
        let now = s.audio_clock(rec);
        let elapsed = now.wrapping_sub(r.unk0c);
        if valid {
            let has_file = info.inner_file.is_some();
            s.sound_stop(rec); s.sound_reset(rec);
            if has_file { s.sound_create_file(rec, info.model.as_deref().unwrap_or(""), true); }
            else { s.sound_create_file(rec, info.inner_name.as_deref().unwrap_or(""), false); }
            s.sound_set_callback(rec, r.unk0c);
            let v = if s.alt_volume_mode(rec) { volume * 0.10000000149011612f32 } else { s.audio_level(rec) * volume };
            s.sound_set_vol(rec, v);
            started = true;
            s.sound_set0(rec);
            if !s.sound_playing(rec) { s.announce(rec, info.inner_name.as_deref().unwrap_or("")); }
        }
        if file {
            s.file_event(rec, elapsed, info.model.as_deref().unwrap_or(""));
            r.flags18 |= 8;
            if r.unk10 <= 0 { let t = s.timer_value(rec); if t > 0 { r.unk10 = t; } }
        } else {
            r.flags18 &= !8;
            if !valid { r.unk10 = 1; }
        }
    } else if let Some(r) = st.as_deref_mut() {
        // canon derefs current here; null-current is UB in canon (modelled in MAPPING)
        if (r.flags18 >> 5) & 1 == 0 && (r.flags18 >> 7) & 1 == 0 && (r.flags18 >> 4) & 1 == 0 && !s.sound_looping(rec) {
            s.sound_stop(rec); s.sound_reset(rec); s.static_create(rec, 1); s.sound_set0(rec);
            r.flags18 |= 0x40; r.flags18 &= !8;
        }
    }
    if !started {
        let v = if s.alt_volume_mode(rec) { volume * 0.10000000149011612f32 } else { s.audio_level(rec) * volume };
        s.sound_set_vol(rec, v);
    }
}

