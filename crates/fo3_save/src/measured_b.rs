//! Module B: 006ce380, 006df130, 006c3450, 006d24d0, 006d5750, 006c87d0, 006d5ee0.
use crate::Rec;

// ---- 0x006ce380: build save/load file index maps ----
pub trait SeamCe380 {
    fn file_count(&mut self, rec: &mut Rec) -> u8;
    fn read_count(&mut self, rec: &mut Rec) -> u8;
    fn read_name(&mut self, rec: &mut Rec) -> String;
    fn file_name(&mut self, rec: &mut Rec, idx: u32) -> String;
    fn warn(&mut self, rec: &mut Rec, name: &str);
}
pub fn build_index_maps<S: SeamCe380>(s: &mut S, rec: &mut Rec) -> ([u8; 255], [u8; 255], bool) {
    let file_count = s.file_count(rec);
    let mut save_to_loaded = [0xffu8; 255];
    let mut loaded_to_save = [0xffu8; 255];
    let mut result = true;
    let count = s.read_count(rec);
    for i in 0..count {
        let name = s.read_name(rec);
        let mut found = false;
        for j in 0..file_count as u32 {
            let fname = s.file_name(rec, j);
            if name.eq_ignore_ascii_case(&fname) {
                save_to_loaded[i as usize] = j as u8;
                loaded_to_save[j as usize] = i;
                found = true;
                break;
            }
        }
        if !found {
            result = false;
            save_to_loaded[i as usize] = 0xff;
            s.warn(rec, &name);
        }
    }
    (save_to_loaded, loaded_to_save, result)
}

// ---- 0x006df130: write a reference change record ----
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Vec3u { pub x: u32, pub y: u32, pub z: u32 }
pub struct RefInfo {
    pub form_id: u32, pub pos: Vec3u, pub rot: Vec3u,
    pub cell: Option<(u32, Option<u32>)>, // (cell id, world id if any)
    pub persistent: bool, pub has_extras: bool,
    pub mobile: Option<i32>, // process level
}
pub trait SeamDf130 {
    fn cast_ref(&mut self, rec: &mut Rec) -> Option<RefInfo>;
    fn cast_other(&mut self, rec: &mut Rec);
    fn remap(&mut self, rec: &mut Rec, id: u32) -> u32;
    fn warn(&mut self, rec: &mut Rec, kind: u8, id: u32);
    fn write(&mut self, rec: &mut Rec, bytes: &[u8]);
}
pub fn write_ref_record<S: SeamDf130>(s: &mut S, rec: &mut Rec, flags: u32) {
    let r = match s.cast_ref(rec) { None => { s.cast_other(rec); return; } Some(r) => r };
    let mut cell_field: u32 = 0;
    match r.cell {
        Some((cell_id, world)) => {
            let id = world.unwrap_or(cell_id);
            cell_field = s.remap(rec, id);
        }
        None => {
            if !r.persistent { s.warn(rec, 0, r.form_id); }
            if r.persistent && !r.has_extras { s.warn(rec, 1, r.form_id); }
            if let Some(level) = r.mobile {
                if level == 0 { s.warn(rec, 2, r.form_id); }
                else if level == 1 { s.warn(rec, 3, r.form_id); }
            }
        }
    }
    if flags & 6 != 0 {
        let mut out = Vec::with_capacity(36);
        out.extend_from_slice(&cell_field.to_le_bytes());
        for v in [r.pos.x, r.pos.y, r.pos.z, r.rot.x, r.rot.y, r.rot.z] { out.extend_from_slice(&v.to_le_bytes()); }
        s.write(rec, &out);
    }
}

// ---- 0x006c3450: start a conversation ----
pub struct ConvRec { pub ref_flags: u32, pub flags: u32, pub unk10: i32, pub time: i32, pub has_current: bool, pub current_next: bool }
pub trait SeamC3450 {
    fn find(&mut self, rec: &mut Rec, list: &[Option<u32>], target: u32) -> Option<usize>; // index into records
    fn create(&mut self, rec: &mut Rec, target: u32) -> Option<usize>;
    fn alloc_arg(&mut self, rec: &mut Rec) -> u32;
    fn enter_cs(&mut self, rec: &mut Rec);
    fn leave_cs(&mut self, rec: &mut Rec);
    fn restart(&mut self, rec: &mut Rec, idx: usize);
    fn attach(&mut self, rec: &mut Rec, idx: usize, arg: u32);
    fn start1(&mut self, rec: &mut Rec, idx: usize);
    fn start2(&mut self, rec: &mut Rec, idx: usize);
    fn release_current(&mut self, rec: &mut Rec, idx: usize);
    fn free_current(&mut self, rec: &mut Rec, idx: usize);
    fn special_current(&mut self, rec: &mut Rec);
    fn advance(&mut self, rec: &mut Rec, idx: usize);
    fn clock(&mut self, rec: &mut Rec) -> i32;
}
pub fn start_conversation<S: SeamC3450>(s: &mut S, rec: &mut Rec, disabled: bool,
    list: &[Option<u32>], records: &mut [ConvRec], target: u32, arg: Option<u32>,
    is_current: bool, global_flag: bool) {
    if disabled { return; }
    let idx = match s.find(rec, list, target) { Some(i) => Some(i), None => s.create(rec, target) };
    let v = match arg { Some(a) => a, None => s.alloc_arg(rec) };
    let idx = match idx { Some(i) => i, None => return };
    if (records[idx].ref_flags >> 11) & 1 == 1 { return; }
    let on = (records[idx].flags >> 5) & 1 == 1;
    s.enter_cs(rec);
    if (records[idx].flags >> 4) & 1 == 1 {
        records[idx].flags &= !0x20;
        records[idx].unk10 = 1;
        s.restart(rec, idx);
    }
    s.attach(rec, idx, v);
    s.start1(rec, idx);
    s.start2(rec, idx);
    if !records[idx].current_next {
        if records[idx].has_current { s.release_current(rec, idx); s.free_current(rec, idx); }
        records[idx].has_current = false;
        records[idx].unk10 = 1;
    } else {
        if is_current && global_flag { s.special_current(rec); }
        s.advance(rec, idx);
    }
    if records[idx].unk10 > 1 { records[idx].unk10 = 0; }
    records[idx].time = s.clock(rec) + 50;
    records[idx].flags |= 0x80;
    if on { records[idx].flags |= 0x20; } else { records[idx].flags &= !0x20; }
    s.leave_cs(rec);
}

// ---- 0x006d24d0: write save header + screenshot (partial landing: fo3_save) ----
pub struct HeaderIn {
    pub version: u32, pub res_w: i32, pub res_h: i32, pub threshold: f64,
    pub make_path: bool, pub menu_mode: bool, pub number: u32,
    pub player_name: String, pub player_title: String, pub level: u32,
    pub location: String, pub time: String, pub pixels_len: usize,
}
pub trait SeamD24d0 {
    fn write_file(&mut self, rec: &mut Rec, bytes: &[u8]);
    fn write_val(&mut self, rec: &mut Rec, v: u32);
    fn write_str(&mut self, rec: &mut Rec, v: &str);
    fn capture(&mut self, rec: &mut Rec, h: i32, w: i32) -> bool;
    fn flush_to_file(&mut self, rec: &mut Rec);
}
pub fn write_save_header<S: SeamD24d0>(s: &mut S, rec: &mut Rec, magic: &str, inp: &HeaderIn) {
    s.write_file(rec, magic.as_bytes());
    s.write_val(rec, inp.version);
    let aspect = inp.res_w as f64 / inp.res_h as f64;
    let wide = aspect < inp.threshold;
    let mut height: i32 = if wide { 512 } else { 432 };
    let mut width: i32 = if wide { 512 } else { 432 };
    if !inp.menu_mode {
        s.capture(rec, height, width);
    } else {
        let aspect3 = inp.res_w as f64 / inp.res_h as f64;
        width = (width as f32 * aspect3 as f32) as i32;
    }
    s.write_val(rec, height as u32);
    s.write_val(rec, width as u32);
    s.write_val(rec, inp.number);
    s.write_str(rec, &inp.player_name);
    s.write_str(rec, &inp.player_title);
    s.write_val(rec, inp.level);
    s.write_str(rec, &inp.location);
    s.write_str(rec, &inp.time);
    s.flush_to_file(rec);
    let n = (height * width * 3) as usize;
    if !inp.menu_mode { rec.push(format!("write_pixels len={n}")); } else { rec.push(format!("write_pixels null len={n}")); }
    let _ = &mut height;
}

// ---- 0x006d5750: load game by name ----
pub struct LoadMgr { pub member_obj: Option<u32> }
pub trait SeamD5750 {
    fn copy_name(&mut self, rec: &mut Rec, name: &str);
    fn make_path(&mut self, rec: &mut Rec, name: &str) -> String;
    fn create_obj(&mut self, rec: &mut Rec, path: &str) -> u32;
    fn obj_set_name(&mut self, rec: &mut Rec, obj: u32, name: &str);
    fn obj_loadable(&mut self, rec: &mut Rec, obj: u32) -> bool;
    fn pause_query(&mut self, rec: &mut Rec) -> bool;
    fn can_load(&mut self, rec: &mut Rec, obj: u32) -> bool;
    fn do_load(&mut self, rec: &mut Rec, obj: u32, a4: bool) -> bool;
    fn post_load(&mut self, rec: &mut Rec);
    fn store_failed(&mut self, rec: &mut Rec, name: &str, a2: i32, a3: bool);
    fn show_dialog(&mut self, rec: &mut Rec);
    fn dispose(&mut self, rec: &mut Rec, obj: u32);
    fn delete_file(&mut self, rec: &mut Rec, path: &str);
    fn resume(&mut self, rec: &mut Rec);
    fn task_call(&mut self, rec: &mut Rec);
    fn register(&mut self, rec: &mut Rec, path: &str, a2: i32);
    fn ui_refresh(&mut self, rec: &mut Rec);
}
pub fn load_by_name<S: SeamD5750>(s: &mut S, rec: &mut Rec, mgr: &LoadMgr,
    name: Option<&str>, a2: i32, a3: bool, mut a4: bool, failed_flag_byte: u8) -> bool {
    let mut path_buf = String::new();
    if let Some(n) = name { s.copy_name(rec, n); path_buf = n.to_string(); }
    let mut obj = mgr.member_obj;
    if obj.is_none() {
        let p = s.make_path(rec, name.unwrap_or(""));
        let o = s.create_obj(rec, &p);
        s.obj_set_name(rec, o, name.unwrap_or(""));
        s.obj_loadable(rec, o);
        obj = Some(o);
    }
    let mut result = false;
    if let Some(o) = obj {
        let flag = s.pause_query(rec);
        if failed_flag_byte == 0 { a4 = true; } // canon compares byte to result(false)
        if s.obj_loadable(rec, o) {
            if s.can_load(rec, o) {
                result = s.do_load(rec, o, a4);
                if result { s.post_load(rec); }
                else {
                    s.store_failed(rec, name.unwrap_or(""), a2, a3);
                    s.show_dialog(rec);
                }
            }
        }
        if Some(o) != mgr.member_obj { s.dispose(rec, o); }
        if result && a3 {
            let p = s.make_path(rec, name.unwrap_or(""));
            s.delete_file(rec, &p);
        }
        if flag { s.resume(rec); s.task_call(rec); }
        if result { s.register(rec, &path_buf, a2); }
    }
    s.ui_refresh(rec);
    result
}

// ---- 0x006c87d0: dialogue topic object construction ----
pub struct TopicInfoIn { pub unk22: u8, pub goodbye: bool, pub prompt: String, pub conditions: Option<(i32, i32)> }
pub struct BuiltTopic {
    pub no_choice: bool, pub unk09: bool, pub unk0a: bool, pub unk08: i32,
    pub text: String, pub info_replaced: bool,
}
pub trait SeamC87d0 {
    fn general_topic(&mut self, rec: &mut Rec) -> Option<u32>; // returns found info token
    fn build_responses(&mut self, rec: &mut Rec);
    fn set_text_prompt(&mut self, rec: &mut Rec, v: &str);
    fn set_text_name(&mut self, rec: &mut Rec, v: &str);
}
pub fn build_topic<S: SeamC87d0>(s: &mut S, rec: &mut Rec, info: Option<&TopicInfoIn>,
    general: bool, topic_name: Option<&str>, topic_flag: bool, topic_ref_id: u32) -> BuiltTopic {
    let mut out = BuiltTopic { no_choice: false, unk09: false, unk0a: false, unk08: 0, text: String::new(), info_replaced: false };
    if let Some(info) = info {
        out.no_choice = info.unk22 == 0;
        if general && !info.goodbye {
            if s.general_topic(rec).is_some() { out.info_replaced = true; }
            out.unk09 = true;
        } else {
            out.unk09 = info.goodbye;
        }
        if !info.prompt.is_empty() { out.text = info.prompt.clone(); s.set_text_prompt(rec, &out.text); }
        else { let n = topic_name.unwrap_or(""); out.text = n.to_string(); s.set_text_name(rec, n); }
        if !topic_flag {
            let mut any = 0;
            if let Some((c08, c0c)) = info.conditions { if c0c != 0 || c08 != 0 { any = 1; } }
            out.unk08 = any;
        }
        if topic_ref_id == 0xfd || topic_ref_id == 0x118 { out.unk0a = true; }
    }
    s.build_responses(rec);
    out
}

// ---- 0x006d5ee0: save game to file ----
pub struct SaveMgrIn {
    pub force_queued: bool, pub current_number: i32, pub member_file: Option<u32>,
    pub has_list: bool, pub ref_flags: u32,
}
pub trait SeamD5ee0 {
    fn disk_ok(&mut self, rec: &mut Rec, auto: bool) -> bool;
    fn ui_message(&mut self, rec: &mut Rec, kind: u8); // 0 failed, 1 saving
    fn init_numbers(&mut self, rec: &mut Rec);
    fn gen_name(&mut self, rec: &mut Rec) -> String;
    fn reset_game(&mut self, rec: &mut Rec);
    fn prep(&mut self, rec: &mut Rec);
    fn open_file(&mut self, rec: &mut Rec, name: &str) -> Option<u32>;
    fn finish(&mut self, rec: &mut Rec);
    fn write_header(&mut self, rec: &mut Rec, file: u32);
    fn write_body(&mut self, rec: &mut Rec, file: u32);
    fn close_file(&mut self, rec: &mut Rec, file: u32);
    fn remove_temp(&mut self, rec: &mut Rec, name: &str);
    fn delete_items(&mut self, rec: &mut Rec, flags: u32);
    fn register_list(&mut self, rec: &mut Rec, name: &str, mode: i32, number: i32);
    fn register(&mut self, rec: &mut Rec, name: &str, mode: i32);
}
pub fn save_game<S: SeamD5ee0>(s: &mut S, rec: &mut Rec, mgr: &mut SaveMgrIn,
    name_in: Option<&str>, mode: i32, remove: bool) -> bool {
    let auto = name_in.map(|n| n.len() >= 8 && n[..8].eq_ignore_ascii_case("autosave")).unwrap_or(false);
    let quick = name_in.map(|n| n.len() >= 9 && n[..9].eq_ignore_ascii_case("quicksave")).unwrap_or(false);
    let eb = auto || mgr.force_queued;
    if !s.disk_ok(rec, auto) {
        if !eb { s.ui_message(rec, 0); }
        return false;
    }
    if mgr.current_number == 0 { s.init_numbers(rec); }
    let generated;
    let name: &str = match name_in { Some(n) => n, None => { generated = s.gen_name(rec); &generated } };
    let name_copy = name.to_string();
    s.reset_game(rec);
    let h = mgr.ref_flags;
    s.prep(rec);
    let file = match mgr.member_file { Some(f) => Some(f), None => s.open_file(rec, name) };
    let file = match file { None => { s.finish(rec); return false; } Some(f) => f };
    if eb { s.ui_message(rec, 1); }
    rec.push("game_flags|=4".to_string());
    s.write_header(rec, file);
    s.write_body(rec, file);
    s.finish(rec);
    if Some(file) != mgr.member_file { s.close_file(rec, file); }
    if remove { s.remove_temp(rec, name); }
    s.delete_items(rec, h);
    if Some(file) != mgr.member_file && mgr.has_list { s.register_list(rec, &name_copy, mode, mgr.current_number); }
    if !quick && !auto { mgr.current_number += 1; }
    s.register(rec, &name_copy, mode);
    true
}
