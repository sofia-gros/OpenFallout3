//! Module D: 006c2ed0, 006de180, 006df2a0, 006d4e80, 006dae50, 006cf2b0,
//! 006c69d0, 006c3210, 006cc0c0, 006c8440.
use crate::Rec;

// ---- 0x006c2ed0: load dialogue globals ----
pub struct LoadedGlobals { pub records: Vec<(u32, [u8; 4])>, pub states: Vec<u32>, pub cur1: u32, pub cur2: u32, pub refs: Vec<u32> }
pub trait SeamC2ed0 {
    fn read_u32(&mut self, rec: &mut Rec) -> u32;
    fn read_byte(&mut self, rec: &mut Rec) -> u8;
    fn read_str(&mut self, rec: &mut Rec);
    fn read_count(&mut self, rec: &mut Rec) -> u32;
    fn read_id(&mut self, rec: &mut Rec) -> u32;
    fn load_state(&mut self, rec: &mut Rec, id: u32);
    fn lookup(&mut self, rec: &mut Rec, id: u32) -> u32;
    fn version(&mut self, rec: &mut Rec) -> u8;
}
pub fn load_dialogue_globals<S: SeamC2ed0>(s: &mut S, rec: &mut Rec) -> LoadedGlobals {
    let mut out = LoadedGlobals { records: vec![], states: vec![], cur1: 0, cur2: 0, refs: vec![] };
    let _g1 = s.read_u32(rec);
    let _g2 = s.read_byte(rec);
    s.read_str(rec);
    let n1 = s.read_count(rec);
    for _ in 0..n1 {
        let id = s.read_id(rec);
        let mut flags = [0u8; 4];
        for f in flags.iter_mut() { *f = s.read_byte(rec); }
        out.records.insert(0, (id, flags)); // prepend
    }
    let n2 = s.read_count(rec);
    for _ in 0..n2 {
        let id = s.read_id(rec);
        s.load_state(rec, id);
        out.states.insert(0, id);
    }
    let id1 = s.read_id(rec); out.cur1 = s.lookup(rec, id1);
    let id2 = s.read_id(rec); out.cur2 = s.lookup(rec, id2);
    if s.version(rec) >= 10 {
        let n3 = s.read_count(rec);
        for _ in 0..n3 {
            let id = s.read_id(rec);
            if id != 0 { out.refs.insert(0, id); }
        }
    }
    out
}

// ---- 0x006de180: build a save file name ----
pub struct PlayerDe180 { pub name: String, pub location: Option<String>, pub cell_name: Option<String>, pub level: u16, pub save_id: i32, pub elapsed_ms: u32 }
pub trait SeamDe180 {
    fn exists(&mut self, rec: &mut Rec, path: &str) -> bool;
}
pub fn build_save_name<S: SeamDe180>(s: &mut S, rec: &mut Rec, p: &PlayerDe180, dir: &str, extra: &str) -> Option<String> {
    let location: &str = match &p.location { Some(l) => l, None => p.cell_name.as_deref().unwrap_or("") };
    let mut counter: u32 = 0;
    loop {
        let suffix = if counter == 0 { String::new() } else { format!(" #{}", counter + 1) };
        let mut elapsed = p.elapsed_ms;
        let hours = elapsed / 3600000; elapsed -= hours * 3600000;
        let minutes = elapsed / 60000; elapsed -= minutes * 60000;
        let seconds = elapsed / 1000;
        // canon passes suffix as an extra sprintf argument that the format does not consume
        let _ = &suffix;
        let mut filename = format!("Save {} - {} - {}, Level {}, Playing Time {:02}.{:02}.{:02}",
            p.save_id, p.name, location, p.level, hours, minutes, seconds);
        filename = filename.chars().map(|c| if c == '"' { '\'' } else if "\\/:*<>?|".contains(c) { ' ' } else { c }).collect();
        let full = format!("{dir}{extra}{filename}.ess");
        if !s.exists(rec, &full) { return Some(filename); }
        counter += 1;
    }
}

// ---- 0x006df2a0: write global save sections ----
pub trait SeamDf2a0 {
    fn write(&mut self, rec: &mut Rec, bytes: &[u8]);
    fn log_section(&mut self, rec: &mut Rec, size: u16, label: &str);
    fn fill_section(&mut self, rec: &mut Rec, label: &str);
    fn save_special(&mut self, rec: &mut Rec); // enchanted/bound forms section
    fn section_size(&mut self, rec: &mut Rec, label: &str) -> u16;
}
fn write_sized<S: SeamDf2a0>(s: &mut S, rec: &mut Rec, label: &str, has_log: bool, fill: bool) {
    let w = s.section_size(rec, label);
    s.write(rec, &w.to_le_bytes());
    if w != 0 {
        if has_log { s.log_section(rec, w, label); }
        if fill { s.fill_section(rec, label); }
        rec.push(format!("write_buffer {label} len={w}"));
        rec.push(format!("free_buffer {label}"));
    }
}
pub fn write_global_sections<S: SeamDf2a0>(s: &mut S, rec: &mut Rec,
    world_field: u32, current_world: u32, grid_x: u32, grid_y: u32, loc_id: u32, pos: [u8; 12], has_log: bool) {
    s.write(rec, &world_field.to_le_bytes());
    s.write(rec, &current_world.to_le_bytes());
    s.write(rec, &grid_x.to_le_bytes());
    s.write(rec, &grid_y.to_le_bytes());
    s.write(rec, &loc_id.to_le_bytes());
    s.write(rec, &pos);
    rec.push("call_a".to_string());
    write_sized(s, rec, "TES Class", has_log, true);
    write_sized(s, rec, "Process Lists Class", has_log, true);
    write_sized(s, rec, "Sky/Weather", has_log, true);
    s.write(rec, &0u32.to_le_bytes());
    s.save_special(rec);
    write_sized(s, rec, "HUD Reticle", has_log, false);
    write_sized(s, rec, "Interface", has_log, true);
    write_sized(s, rec, "Regions", has_log, true);
}

// ---- 0x006d4e80: convert Xbox saves ----
#[derive(Clone)]
pub struct FoundFile { pub name: String, pub size: u32 }
pub trait SeamD4e80 {
    fn save_dir(&mut self, rec: &mut Rec) -> String;
    fn find_first(&mut self, rec: &mut Rec, pattern: &str) -> Option<FoundFile>;
    fn find_next(&mut self, rec: &mut Rec) -> Option<FoundFile>;
    fn find_close(&mut self, rec: &mut Rec);
    fn open_in(&mut self, rec: &mut Rec, path: &str);
    fn open_out(&mut self, rec: &mut Rec, path: &str);
    fn read(&mut self, rec: &mut Rec, n: u32) -> u32;
    fn write(&mut self, rec: &mut Rec, n: u32);
    fn seek(&mut self, rec: &mut Rec, off: i32, origin: u8);
    fn release(&mut self, rec: &mut Rec, which: u8);
    fn alloc(&mut self, rec: &mut Rec, n: u32);
    fn free(&mut self, rec: &mut Rec);
    fn delete(&mut self, rec: &mut Rec, path: &str);
}
pub fn convert_xbox_saves<S: SeamD4e80>(s: &mut S, rec: &mut Rec) {
    let dir = s.save_dir(rec);
    let pattern = "XBoxSaves\\*.fxs".to_string();
    let mut cur = match s.find_first(rec, &pattern) { None => return, Some(f) => f };
    loop {
        let f = cur;
        if f.size != 0 {
            let src = format!("XBoxSaves\\{}", f.name);
            s.open_in(rec, &src);
            let mut dst = format!("{dir}{}", f.name);
            let len = dst.len();
            dst.replace_range(len - 4.., ".fos");
            s.open_out(rec, &dst);
            s.alloc(rec, 0xaa000);
            let mut remaining: i64 = f.size as i64 - 0xd000;
            s.seek(rec, 0xd000, 0);
            let mut first = true;
            while remaining > 0 {
                let chunk: u32 = if first { 0xa9000 } else { 0xaa000 };
                let n = s.read(rec, chunk);
                if n != 0 { s.write(rec, n); }
                let skip: i64 = if first { 0x4000 } else { 0x2000 };
                s.seek(rec, skip as i32, 1);
                remaining -= n as i64 + skip;
                first = false;
            }
            s.release(rec, 1); // out
            s.release(rec, 0); // in
            s.free(rec);
            s.delete(rec, &src);
        }
        match s.find_next(rec) { None => break, Some(nf) => cur = nf }
    }
    s.find_close(rec);
}

// ---- 0x006dae50: write change report ----
#[derive(Clone)]
pub struct ReportRecord { pub id: u32, pub size: u16, pub flags: u32, pub version: i32, pub form: Option<(bool, Option<String>, String)> } // (is_ref, name, editor_id)
pub struct ReportGroup { pub ty: u8, pub records: Vec<ReportRecord> }
pub struct Totals { pub count: i32, pub size: i32, pub min: u16, pub max: u16 }
pub trait SeamDae50 {
    fn archive_exists(&mut self, rec: &mut Rec, path: &str) -> bool;
    fn open_external(&mut self, rec: &mut Rec, path: &str);
    fn open_report(&mut self, rec: &mut Rec, path: &str) -> bool; // true = failed (canon returns on status)
    fn print(&mut self, rec: &mut Rec, line: &str);
    fn describe(&mut self, rec: &mut Rec, r: &ReportRecord) -> String;
    fn type_name(&mut self, rec: &mut Rec, ty: u8) -> String;
}
pub fn write_report<S: SeamDae50>(s: &mut S, rec: &mut Rec, filename: &str,
    groups: &[ReportGroup], extras: &[(i32, String)]) -> Option<Totals> {
    let path = format!("{filename}.txt");
    if s.archive_exists(rec, &path) { s.open_external(rec, &path); }
    if s.open_report(rec, &path) { return None; }
    s.print(rec, "header");
    let mut totals = Totals { count: 0, size: 0, min: 0xffff, max: 0 };
    for g in groups {
        let label = if g.ty == 0 { "Form".to_string() } else if g.ty == b'g' { "Buffer".to_string() } else { s.type_name(rec, g.ty) };
        s.print(rec, &format!("{label}s:"));
        let mut gs = Totals { count: 0, size: 0, min: 0xffff, max: 0 };
        for r in &g.records {
            if r.size > gs.max { gs.max = r.size; }
            if r.size < gs.min { gs.min = r.size; }
            gs.count += 1;
            gs.size += r.size as i32;
            let desc = s.describe(rec, r);
            let name = match &r.form {
                None => "NOT LOADED".to_string(),
                Some((is_ref, nm, ed)) => {
                    let chosen = if *is_ref { nm.clone() } else { nm.clone() };
                    match chosen { Some(n) if !n.is_empty() => n, _ => ed.clone() }
                }
            };
            s.print(rec, &format!("  {:08X} {:5} {:08X} {:2} {:<40}- {}", r.id, r.size, r.flags, r.version, name, desc));
        }
        let avg = gs.size as f64 / gs.count as f64;
        s.print(rec, &format!("Total {label} Num: {}  Total {label} Size: {}  Min {label} Size: {}  Max {label} Size: {}  Average {label} Size: {avg:.2}", gs.count, gs.size, gs.min, gs.max));
        if gs.max > totals.max { totals.max = gs.max; }
        if gs.min < totals.min { totals.min = gs.min; }
        totals.size += gs.size;
        totals.count += gs.count;
    }
    s.print(rec, "Extra Stats:");
    for (amount, name) in extras {
        s.print(rec, &format!("  {amount:8}      {name}"));
        totals.size += amount;
    }
    let avg = totals.size as f64 / totals.count as f64;
    s.print(rec, &format!("Total Num: {}  Total Size: {}  Min Size: {}  Max Size: {}  Average Size: {avg:.2}", totals.count, totals.size, totals.min, totals.max));
    Some(totals)
}

// ---- 0x006cf2b0: unload all forms ----
pub struct ItemCf { pub res: bool, pub res3: bool, pub flag_bit: bool, pub rv64: bool, pub has60: bool, pub has3c: bool }
pub trait SeamCf2b0 {
    fn resolve(&mut self, rec: &mut Rec, i: usize, which: u8) -> Option<ItemCf>;
    fn notify25(&mut self, rec: &mut Rec, i: usize);
    fn notify33(&mut self, rec: &mut Rec, i: usize);
    fn set_global5(&mut self, rec: &mut Rec);
    fn ui_call(&mut self, rec: &mut Rec, which: u8);
    fn render_call(&mut self, rec: &mut Rec, arg: Option<i32>);
    fn player_chain(&mut self, rec: &mut Rec) -> Option<bool>; // unk3C present -> bit0?
    fn global_obj(&mut self, rec: &mut Rec) -> bool;
    fn chain_call(&mut self, rec: &mut Rec);
    fn mark(&mut self, rec: &mut Rec, i: usize, flags: u32);
    fn call145(&mut self, rec: &mut Rec, i: usize);
    fn unload_call(&mut self, rec: &mut Rec, i: usize);
    fn detach_call(&mut self, rec: &mut Rec, i: usize);
    fn free_res(&mut self, rec: &mut Rec, i: usize);
    fn dispose_item(&mut self, rec: &mut Rec, i: usize);
    fn free_item(&mut self, rec: &mut Rec, i: usize);
    fn clear_flags_bit(&mut self, rec: &mut Rec, i: usize);
    fn unk14_call(&mut self, rec: &mut Rec);
    fn array_free(&mut self, rec: &mut Rec);
    fn unk18_call(&mut self, rec: &mut Rec);
}
pub fn unload_all<S: SeamCf2b0>(s: &mut S, rec: &mut Rec, count: usize, present: &[bool], flag: bool) -> u32 {
    let mut unk244: u32 = 8;
    if flag { s.set_global5(rec); }
    for i in 0..count {
        if present[i] {
            if s.resolve(rec, i, 1).is_some() { s.notify25(rec, i); }
        }
    }
    if flag {
        s.ui_call(rec, 0);
        s.render_call(rec, None);
        s.render_call(rec, Some(5));
        if let Some(bit0) = s.player_chain(rec) {
            let x = if bit0 { true } else { s.global_obj(rec) };
            if x { s.chain_call(rec); }
        }
        s.ui_call(rec, 1);
    }
    s.unk14_call(rec);
    for i in 0..count {
        if present[i] {
            if let Some(r) = s.resolve(rec, i, 1) {
                s.notify33(rec, i);
                if r.flag_bit {
                    let r3 = s.resolve(rec, i, 2);
                    if let Some(r3) = r3 {
                        s.mark(rec, i, 8);
                        if r3.rv64 && r3.has60 { s.call145(rec, i); }
                        s.unload_call(rec, i);
                        if r3.has3c { s.detach_call(rec, i); }
                        s.free_res(rec, i);
                    }
                }
                s.clear_flags_bit(rec, i);
            }
            s.dispose_item(rec, i);
            s.free_item(rec, i);
        }
    }
    s.array_free(rec);
    s.unk18_call(rec);
    unk244 &= !8;
    unk244
}

