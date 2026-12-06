//! Module F3: 006cf4b0, 006d36e0, 006d7120, 006d3bf0.
use crate::Rec;

// ---- 0x006cf4b0: load one form ----
pub struct LoadFormIn {
    pub ty: i32, pub old_ty: i32, pub form: Option<bool>, // Some(is_ref)
    pub base_mismatch: bool, pub cell: Option<u32>, pub world: Option<u32>,
    pub cell_loaded: bool, pub ref_flags: u32, pub unrevertible: bool,
    pub created: bool, pub unloaded_valid: bool, pub persistent: bool,
    pub start_pos_ok: bool, pub space_ty: u8, pub space_cell: Option<u32>,
    pub initial_size: u32,
}
pub struct LoadBuf { pub form: Option<bool>, pub flags: u32, pub failed: bool, pub reconstructed: bool, pub combined: bool }
pub trait SeamCf4b0 {
    fn read_initial(&mut self, rec: &mut Rec, ty: i32) -> u32;
    fn clear_form(&mut self, rec: &mut Rec);
    fn delete_form(&mut self, rec: &mut Rec);
    fn create_form(&mut self, rec: &mut Rec) -> bool;
    fn reconstruct_cell(&mut self, rec: &mut Rec, cell: u32);
    fn reconstruct_world(&mut self, rec: &mut Rec, world: u32);
    fn forward_cell(&mut self, rec: &mut Rec);
    fn forward_world(&mut self, rec: &mut Rec);
    fn set_at_key(&mut self, rec: &mut Rec);
    fn detach(&mut self, rec: &mut Rec);
    fn log_skip(&mut self, rec: &mut Rec, created: bool);
    fn unload_call(&mut self, rec: &mut Rec);
    fn parent_cell(&mut self, rec: &mut Rec) -> bool;
    fn interior(&mut self, rec: &mut Rec, cell: u32) -> bool;
}
pub fn load_one_form<S: SeamCf4b0>(s: &mut S, rec: &mut Rec, i: &LoadFormIn, buf: &mut LoadBuf, is_player: bool) -> u32 {
    let mut loaded: u32 = 0;
    if i.ty == 5 || i.ty == 6 {
        loaded = s.read_initial(rec, i.ty);
        let mut form = i.form;
        let mut pref = false;
        if let Some(is_ref) = form {
            if !is_ref { if i.ty == 5 { s.clear_form(rec); buf.form = None; buf.flags = 0; form = None; } }
            else {
                pref = true;
                if i.ty == 5 && i.base_mismatch { s.clear_form(rec); buf.form = None; buf.flags = 0; form = None; pref = false; }
            }
        }
        if (i.cell.is_some() && i.cell_loaded) || (i.ref_flags & 2 != 0) {
            if i.ty == 5 {
                if form.is_some() && i.unrevertible {
                    s.delete_form(rec);
                    buf.flags = 0;
                    form = None;
                }
                if s.create_form(rec) { buf.form = Some(true); form = Some(true); }
                else { buf.failed = true; }
            } else if form.is_none() {
                if let Some(c) = i.cell { s.reconstruct_cell(rec, c); }
                else if let Some(w) = i.world { s.reconstruct_world(rec, w); }
                buf.combined = true; buf.reconstructed = true;
            }
        } else if !pref || (!i.persistent && !is_player) {
            if let Some(c) = i.cell {
                if s.interior(rec, c) {
                    s.forward_cell(rec);
                    if i.ty == 6 { s.set_at_key(rec); }
                } else if i.world.is_some() {
                    s.forward_world(rec);
                    if i.ty == 6 { s.set_at_key(rec); }
                } else {
                    s.log_skip(rec, i.ty == 5);
                    buf.failed = true;
                }
            } else if i.world.is_some() {
                s.forward_world(rec);
                if i.ty == 6 { s.set_at_key(rec); }
            } else {
                s.log_skip(rec, i.ty == 5);
                buf.failed = true;
            }
            if pref {
                if s.parent_cell(rec) { s.detach(rec); }
                s.delete_form(rec);
                buf.form = None;
            }
        }
    } else if i.old_ty == 6 {
        match i.form {
            None => {
                if i.unloaded_valid {
                    if let Some(c) = i.cell {
                        if i.cell_loaded {
                            s.reconstruct_cell(rec, c);
                            buf.combined = true; buf.reconstructed = true;
                        }
                    }
                }
            }
            Some(true) => {
                if !i.persistent {
                    let mut delete = false;
                    if !i.start_pos_ok { delete = true; }
                    else {
                        let cell_ok = match i.space_ty { 0x41 => i.space_cell, _ => i.cell };
                        if cell_ok.is_none() || !i.cell_loaded { delete = true; }
                    }
                    if delete { s.unload_call(rec); buf.form = None; buf.flags = 0; }
                }
            }
            _ => {}
        }
    }
    loaded
}

// ---- 0x006d36e0: write initial data for a form ----
pub struct FormD36 { pub id: u32, pub ty: u8, pub is_ref: bool, pub is_actor: bool, pub is_mobile: bool, pub mobile_byte: bool,
    pub world_id: Option<u32>, pub parent_id: Option<u32>, pub cell_x: i32, pub cell_y: i32, pub detach: u32,
    pub pos: [f32; 3], pub rot: [f32; 3], pub base_id: u32, pub leveled: Option<u32>, pub persistent: bool,
    pub editor: Option<(u32, f32, f32)>, pub temporary: bool, pub has_extra_data: bool }
pub trait SeamD36e0 {
    fn classify(&mut self, rec: &mut Rec, id: u32, ty: u8, flags: u32) -> i32;
    fn remap_world(&mut self, rec: &mut Rec, id: u32) -> u32;
    fn write(&mut self, rec: &mut Rec, bytes: &[u8]);
    fn write_id_block(&mut self, rec: &mut Rec, id: u32);
    fn log_editor(&mut self, rec: &mut Rec, id: u32, base: u32);
    fn tell(&mut self, rec: &mut Rec) -> u32;
    fn offset(&mut self, rec: &mut Rec) -> u32;
    fn write_changes(&mut self, rec: &mut Rec);
    fn set_count(&mut self, rec: &mut Rec, n: u32, bookmark: u32);
    fn write_extra(&mut self, rec: &mut Rec);
}
pub fn write_initial_data<S: SeamD36e0>(s: &mut S, rec: &mut Rec, f: &FormD36, flags: u32) -> i32 {
    let ty = s.classify(rec, f.id, f.ty, flags);
    let loc = f.world_id.or(f.parent_id);
    match ty {
        1 | 2 => {
            let w = s.remap_world(rec, f.world_id.unwrap_or(0));
            let mut out = Vec::new();
            out.extend_from_slice(&w.to_le_bytes());
            out.extend_from_slice(&f.cell_x.to_le_bytes());
            out.extend_from_slice(&f.cell_y.to_le_bytes());
            out.extend_from_slice(&f.detach.to_le_bytes());
            s.write(rec, &out);
        }
        3 => { s.write(rec, &f.detach.to_le_bytes()); }
        4 => {
            let _ = loc;
            s.write_id_block(rec, loc.unwrap_or(0));
            rec.push(format!("write_refdata pos={:?} rot={:?} len=0x1b", f.pos, f.rot));
        }
        5 => {
            s.write_id_block(rec, loc.unwrap_or(0));
            let mut base = f.base_id;
            if f.is_actor && (flags >> 18) & 1 == 1 {
                if let Some(l) = f.leveled { base = l; }
            }
            s.write_id_block(rec, base);
            let mut fl: u32 = 1;
            if f.persistent { fl |= 2; }
            if f.is_mobile && f.mobile_byte { fl |= 4; }
            rec.push(format!("write_created flags={fl} len=0x1f"));
        }
        6 => {
            s.write_id_block(rec, loc.unwrap_or(0));
            match f.editor {
                Some((cell, ex, ey)) => {
                    s.write_id_block(rec, cell);
                    let cx = ((ex as i32) >> 12) as i16;
                    let cy = ((ey as i32) >> 12) as i16;
                    rec.push(format!("write_moved orig=({cx},{cy}) len=0x22"));
                }
                None => {
                    rec.push("write_moved orig=(0,0) len=0x22".to_string());
                    s.log_editor(rec, f.id, f.base_id);
                }
            }
        }
        _ => {}
    }
    if f.is_ref && (flags >> 2) & 1 == 1 {
        if f.temporary || !f.has_extra_data {
            let bookmark = s.tell(rec);
            let before = s.offset(rec);
            s.write_changes(rec);
            let after = s.offset(rec);
            s.set_count(rec, after - before, bookmark);
        } else { s.write_extra(rec); }
    }
    ty
}

// ---- 0x006d7120: stats dump ----
#[derive(Default, Clone, Copy)]
pub struct Stats { pub count: u32, pub total: i64, pub data: i64, pub overhead: i64, pub alloc: i64, pub min: i64, pub max: i64 }
impl Stats {
    pub fn add(&mut self, a: i64, b: i64, c: i64) { self.count += 1; self.data += a; self.overhead += b; self.alloc += c; if self.count == 1 || a < self.min { self.min = a; } if self.count == 1 || a > self.max { self.max = a; } self.total = self.data + self.overhead + self.alloc; }
    pub fn average(&self) -> f64 { if self.count == 0 { 0.0 } else { self.total as f64 / self.count as f64 } }
}
pub struct ChangeNode { pub form: Option<(bool, Option<i32>)>, pub flags: u32, pub size: i32, pub ver: u8, pub add: (i64, i64, i64) }
pub trait SeamD7120 {
    fn write(&mut self, rec: &mut Rec, line: &str);
    fn measure(&mut self, rec: &mut Rec, flag: u32) -> i32;
    fn flag_name(&mut self, rec: &mut Rec, flag: u32, ty: u32) -> String;
    fn describe(&mut self, rec: &mut Rec) -> String;
    fn type_name(&mut self, rec: &mut Rec, ty: u32) -> String;
}
pub fn stats_dump<S: SeamD7120>(s: &mut S, rec: &mut Rec, groups: &[(u32, Vec<ChangeNode>)],
    misc: &[(i64, i64)], history: &[String]) {
    s.write(rec, "header");
    let mut total = Stats::default();
    for (ty, nodes) in groups {
        let tn = s.type_name(rec, *ty);
        s.write(rec, &format!("group {tn}"));
        let mut gs = Stats::default();
        for n in nodes {
            if let Some((is_ref, level)) = n.form {
                let base = s.measure(rec, 0);
                let mut label = "Base".to_string();
                if is_ref {
                    if let Some(l) = level {
                        label = match l { -1 => "None".to_string(), 3 => "L3".to_string(), 2 => "L2".to_string(), 1 => "L1".to_string(), 0 => "L0".to_string(), _ => label };
                    }
                }
                if base != 0 { rec.push(format!("base_line {label} {base}")); }
                for bit in 0..32u32 {
                    let flag = 1u32 << bit;
                    if n.flags & flag != 0 {
                        let name = s.flag_name(rec, flag, *ty);
                        let delta = s.measure(rec, flag) - base;
                        rec.push(format!("flag_line {name} {delta}"));
                    }
                }
            } else {
                for bit in 0..32u32 {
                    let flag = 1u32 << bit;
                    if n.flags & flag != 0 { let _name = s.flag_name(rec, flag, *ty); }
                }
            }
            let _desc = s.describe(rec);
            s.write(rec, &format!("row id size={} flags={:08x} ver={}", n.size, n.flags, n.ver));
            gs.add(n.add.0, n.add.1, n.add.2);
            total.add(n.add.0, n.add.1, n.add.2);
        }
        s.write(rec, &format!("group_summary count={} total={} avg={:.2}", gs.count, gs.total, gs.average()));
    }
    s.write(rec, &format!("total_summary count={} total={} avg={:.2}", total.count, total.total, total.average()));
    s.write(rec, "misc_header");
    let mut ms = Stats::default();
    for (a, c) in misc {
        s.write(rec, "misc_line");
        ms.add(*a, 0, *c);
    }
    s.write(rec, &format!("misc_summary count={} total={}", ms.count, ms.total));
    if !history.is_empty() {
        s.write(rec, "history_header");
        let mut depth: i32 = 0;
        for entry in history {
            let mut val = 0i32;
            if entry.len() >= 3 && entry[..3].eq_ignore_ascii_case(">> ") { val = 1; }
            else if entry.len() >= 3 && entry[..3].eq_ignore_ascii_case("<< ") { val = -1; depth -= 1; }
            for _ in 0..depth { s.write(rec, "  "); }
            let text = if val != 0 { &entry[3..] } else { entry };
            s.write(rec, text);
            if val == 1 { depth += 1; }
        }
    }
}

// ---- 0x006d3bf0: apply one loaded change ----
pub struct RefD3bf0 { pub id: u32, pub ty: i32, pub is_player: bool, pub parent_cell: Option<u32>, pub persistent: bool, pub is_actor: bool, pub special: bool, pub needs_notify: bool }
pub struct MoveData { pub pos: [f32; 3], pub rot: [f32; 3], pub cell: Option<(u32, bool)>, pub world: Option<u32>, pub object: u32, pub data_flags: u32, pub pending: u32, pub data_id: u32 }
pub trait SeamD3bf0 {
    fn classify(&mut self, rec: &mut Rec, id: u32, ty: i32, flags: u32) -> i32;
    fn table_parent(&mut self, rec: &mut Rec, op: i32) -> bool;
    fn table_movement(&mut self, rec: &mut Rec, op: i32) -> bool;
    fn parent_data(&mut self, rec: &mut Rec, op: i32) -> u32;
    fn set_parent(&mut self, rec: &mut Rec, parent: u32);
    fn move_data(&mut self, rec: &mut Rec, op: i32) -> MoveData;
    fn skip_move(&mut self, rec: &mut Rec) -> bool;
    fn set_rot(&mut self, rec: &mut Rec);
    fn set_pos(&mut self, rec: &mut Rec);
    fn update_lists(&mut self, rec: &mut Rec);
    fn cell_loaded(&mut self, rec: &mut Rec, cell: u32) -> bool;
    fn move_ref(&mut self, rec: &mut Rec, cell: Option<u32>, world: Option<u32>);
    fn log(&mut self, rec: &mut Rec, kind: u8);
    fn notify(&mut self, rec: &mut Rec);
    fn register_actor(&mut self, rec: &mut Rec);
    fn lookup(&mut self, rec: &mut Rec, id: u32) -> u32;
    fn set_cell(&mut self, rec: &mut Rec, cell: u32);
    fn extra_world(&mut self, rec: &mut Rec, world: u32);
    fn place(&mut self, rec: &mut Rec);
    fn remove_ref(&mut self, rec: &mut Rec);
    fn update(&mut self, rec: &mut Rec);
    fn has_update(&mut self, rec: &mut Rec, flags: u32) -> bool;
}
pub fn apply_loaded_change<S: SeamD3bf0>(s: &mut S, rec: &mut Rec, rf: &mut RefD3bf0, flags: u32, ctx_flags: &mut u32, ctx_unk24: &mut i32) -> i32 {
    let op = s.classify(rec, rf.id, rf.ty, flags);
    if s.table_parent(rec, op) {
        let p = s.parent_data(rec, op);
        s.set_parent(rec, p);
        return op;
    }
    if s.table_movement(rec, op) {
        let data = s.move_data(rec, op);
        match op {
            4 | 6 => {
                if rf.is_player {
                    if !s.skip_move(rec) { s.set_rot(rec); s.set_pos(rec); }
                } else { s.set_rot(rec); s.set_pos(rec); }
                s.update_lists(rec);
                if !rf.is_player {
                    match data.cell {
                        Some((c, flag0)) if flag0 => {
                            if Some(c) != rf.parent_cell { s.move_ref(rec, Some(c), None); }
                        }
                        _ => {
                            if let Some(w) = data.world {
                                let cond = (data.cell.is_some() && (data.cell.map(|(c, _)| Some(c)) == rf.parent_cell.map(Some).map(|x| x) || data.cell.map(|(c, _)| s.cell_loaded(rec, c)).unwrap_or(false))) || rf.persistent;
                                if cond {
                                    if data.cell.map(|(c, _)| c) != rf.parent_cell { s.move_ref(rec, None, Some(w)); }
                                } else { s.log(rec, 0); *ctx_flags |= 0x10; }
                            }
                        }
                    }
                }
                if rf.is_player { s.log(rec, 1); }
                if rf.needs_notify && (data.cell.is_none() || !s.cell_loaded(rec, data.cell.unwrap().0)) { s.notify(rec); }
                if rf.is_actor {
                    s.register_actor(rec);
                    if op == 6 && !rf.special { let pv = s.lookup(rec, data.pending); rec.push(format!("set_pending={pv}")); }
                }
            }
            5 => {
                if data.data_flags & 4 != 0 {
                    s.set_pos(rec); s.set_rot(rec);
                    if let Some((c, _)) = data.cell { s.set_cell(rec, c); }
                    else if let Some(w) = data.world { s.extra_world(rec, w); }
                } else { s.place(rec); }
                if data.cell.is_none() && data.world.is_none() {
                    s.log(rec, 2);
                    rec.push("clear_flag_0x200000".to_string());
                    s.remove_ref(rec);
                    *ctx_unk24 = 0;
                    return 5;
                }
                s.update_lists(rec);
                if rf.is_actor { s.register_actor(rec); }
            }
            _ => {}
        }
        if s.has_update(rec, flags) { s.update(rec); }
        return op;
    }
    if op != 0 { s.log(rec, 3); }
    op
}
