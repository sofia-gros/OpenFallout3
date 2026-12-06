//! Module E: 006d8330, 006cfef0, 006df8d0, 006ce8a0, 006db9b0, 006c9510,
//! 006c9f40, 006c4ed0, 006c3dd0, 006c8990.
use crate::Rec;

// ---- 0x006d8330: adjust change flags for a form ----
pub struct FormProbeE {
    pub is_cell: bool, pub cell_no_save: bool, pub interior: bool,
    pub is_ref: bool, pub extra_ok: bool,
    pub actor: Option<(bool, i32, bool, bool)>, // (has process, v228 result, check(flags), v22c)
    pub persistent: bool, pub is_player: bool,
    pub movable: bool, pub editor_cell: Option<u32>, pub world: Option<u32>,
    pub parent_cell: Option<u32>, pub parent_interior: bool, pub ref_world: Option<u32>,
    pub grid_cell: Option<u32>, pub pos: (f32, f32),
}
pub trait SeamD8330 {
    fn adjust(&mut self, rec: &mut Rec, flags: u32) -> u32;
    fn convert(&mut self, rec: &mut Rec, v: i32) -> u32;
}
pub fn adjust_flags<S: SeamD8330>(s: &mut S, rec: &mut Rec, p: &FormProbeE, flags_in: u32) -> u32 {
    let mut flags = s.adjust(rec, flags_in);
    if p.is_cell {
        if flags & 0x80000000 != 0 && p.cell_no_save { flags &= 0x7fffffff; }
        // exterior grid coords are read in canon but unused
    } else if p.is_ref {
        if flags & 0x20 != 0 && !p.extra_ok { flags &= !0x20; }
        if let Some((has_proc, v228, check, v22c)) = p.actor {
            if has_proc { flags |= 0; } // canon: flags |= FUN result of v208 check is 0
            if has_proc && v228 != 0 { flags |= s.convert(rec, v228); }
            if check { flags |= 4; } else if !v22c { flags &= !4; }
        }
        if flags & 6 != 0 && !p.persistent && !p.is_player {
            let movable = p.movable;
            let editor_cell = if movable { p.editor_cell } else { None };
            let world = if movable { p.world } else { None };
            if world.is_some() || editor_cell.is_some() {
                if let Some(ec) = editor_cell {
                    if Some(ec) != p.parent_cell { flags |= 0; }
                } else if let Some(w) = world {
                    if Some(w) != p.ref_world { flags |= 0; }
                    else {
                        let col = (p.pos.0 as i32) >> 12;
                        let row = (p.pos.1 as i32) >> 12;
                        let _ = (col, row);
                        if p.grid_cell != p.parent_cell { flags |= 0; }
                    }
                }
            } else if p.parent_cell.is_some() && !p.parent_interior {
                if p.grid_cell != p.parent_cell { flags |= 0; }
            }
        }
    }
    flags
}

// ---- 0x006cfef0: rebuild form changes ----
pub struct MapEntry { pub form: u32, pub key_flags: u32, pub key_unk00: u32, pub key_name: Option<String>, pub key_type: u8 }
pub trait SeamCfef0 {
    fn create_ctx(&mut self, rec: &mut Rec) -> u32;
    fn lookup(&mut self, rec: &mut Rec, form: u32) -> bool;
    fn check_existing(&mut self, rec: &mut Rec, form: u32) -> bool;
    fn add_form(&mut self, rec: &mut Rec, form: u32);
    fn ctx_do(&mut self, rec: &mut Rec, form: u32);
    fn fill_buffer(&mut self, rec: &mut Rec, form: u32, flags: u32);
    fn name_of(&mut self, rec: &mut Rec, flags: u32) -> Option<u32>;
    fn try_load(&mut self, rec: &mut Rec, form: u32) -> bool;
    fn add_current(&mut self, rec: &mut Rec, form: u32);
    fn key_test(&mut self, rec: &mut Rec, form: u32) -> bool;
    fn ctx_op(&mut self, rec: &mut Rec, form: u32, unk: u32);
    fn classify(&mut self, rec: &mut Rec, form: u32, ty: u8, unk: u32) -> i32;
    fn get_aux(&mut self, rec: &mut Rec, form: u32) -> u32;
    fn reconstruct(&mut self, rec: &mut Rec, aux: u32) -> Option<u32>;
    fn check_recon(&mut self, rec: &mut Rec, v: u32) -> bool;
    fn add2(&mut self, rec: &mut Rec, v: u32, form: u32);
    fn fin(&mut self, rec: &mut Rec, which: u8);
    fn destroy_map(&mut self, rec: &mut Rec);
}
pub fn rebuild_changes<S: SeamCfef0>(s: &mut S, rec: &mut Rec, ctx: Option<u32>, entries: &[MapEntry], flag: i32) -> u32 {
    let ctx = match ctx { Some(c) => c, None => s.create_ctx(rec) };
    for e in entries {
        if s.lookup(rec, e.form) {
            if s.check_existing(rec, e.form) {
                s.add_form(rec, e.form);
                s.ctx_do(rec, e.form);
                continue;
            }
            s.fill_buffer(rec, e.form, e.key_flags);
            if let Some(_name) = s.name_of(rec, e.key_flags) {
                if !s.try_load(rec, e.form) { s.add_current(rec, e.form); }
            }
            if s.key_test(rec, e.form) { s.ctx_op(rec, e.form, e.key_unk00); }
        } else if flag != 0 {
            if e.key_name.is_some() {
                let ty = s.classify(rec, e.form, e.key_type, e.key_unk00);
                if ty == 6 {
                    let aux = s.get_aux(rec, e.form);
                    if let Some(v) = s.reconstruct(rec, aux) {
                        if s.check_recon(rec, v) { s.add2(rec, v, e.form); }
                    }
                }
            }
        }
    }
    s.fin(rec, 1);
    s.fin(rec, 2);
    s.destroy_map(rec);
    ctx
}

// ---- 0x006df8d0: write save header (stream version) ----
pub struct HeaderArgs {
    pub magic: String, pub player_name: String, pub level: u16,
    pub location: Option<String>, pub cell_name: Option<String>,
    pub elapsed_a: f64, pub elapsed_b: u32, pub divisor: f64, pub ticks: u32,
    pub image: Option<(u32, u32, usize)>, // (w, h, data size)
    pub filename: Option<String>, pub quick_a: String, pub quick_b: String,
    pub next_save: u32, pub has_log: bool,
}
pub struct HeaderState { pub version: u8, pub revision: u8, pub unk80: u8, pub unka8: u32, pub unk8c: u32 }
pub trait SeamDf8d0 {
    fn write(&mut self, rec: &mut Rec, bytes: &[u8]);
    fn system_time(&mut self, rec: &mut Rec) -> [u8; 16];
    fn local_time(&mut self, rec: &mut Rec) -> [u8; 16];
    fn capture(&mut self, rec: &mut Rec);
    fn unlock(&mut self, rec: &mut Rec);
    fn write_image(&mut self, rec: &mut Rec, w: u32, h: u32, size: usize);
    fn delete_image(&mut self, rec: &mut Rec);
    fn log(&mut self, rec: &mut Rec, len: u32);
}
pub fn write_header_stream<S: SeamDf8d0>(s: &mut S, rec: &mut Rec, st: &mut HeaderState, a: &HeaderArgs) {
    st.version = 0; st.revision = 125; st.unk80 = 125;
    s.write(rec, a.magic.as_bytes());
    s.write(rec, &[st.version]);
    s.write(rec, &[st.revision]);
    let mut systime = [0u8; 16];
    if st.unka8 == 0 { systime = s.system_time(rec); st.unka8 = st.revision as u32; }
    s.write(rec, &systime);
    s.write(rec, &st.unka8.to_le_bytes());
    let name_len = (a.player_name.len() + 1) as u8;
    let place: Option<&str> = match &a.location { Some(l) => Some(l), None => a.cell_name.as_deref() };
    let place_len: u8 = match place { Some(p) => (p.len() + 1) as u8, None => 0 };
    let elapsed = (a.elapsed_b as f64 + a.elapsed_a / a.divisor) as f32;
    let local = s.local_time(rec);
    s.capture(rec);
    s.unlock(rec);
    let (image_size, data_size) = match a.image { Some((_, _, d)) => (d as u32 + 8, d), None => (0, 0) };
    let length = name_len as u32 + place_len as u32 + image_size + 36;
    s.write(rec, &length.to_le_bytes());
    let is_quick = a.filename.as_ref().map(|f| f.contains(&a.quick_a) || f.contains(&a.quick_b)).unwrap_or(false);
    if !is_quick {
        s.write(rec, &a.next_save.to_le_bytes());
        st.unk8c += 1;
    } else {
        s.write(rec, &0u32.to_le_bytes());
    }
    s.write(rec, &[name_len]);
    let mut nb = a.player_name.as_bytes().to_vec(); nb.push(0);
    s.write(rec, &nb[..name_len as usize]);
    s.write(rec, &a.level.to_le_bytes());
    s.write(rec, &[place_len]);
    if let Some(p) = place {
        let mut pb = p.as_bytes().to_vec(); pb.push(0);
        s.write(rec, &pb[..place_len as usize]);
    }
    s.write(rec, &elapsed.to_le_bytes());
    s.write(rec, &a.ticks.to_le_bytes());
    s.write(rec, &local);
    s.write(rec, &image_size.to_le_bytes());
    if let Some((w, h, _)) = a.image {
        s.write_image(rec, w, h, data_size);
        s.delete_image(rec);
    }
    if a.has_log { s.log(rec, length); }
}

// ---- 0x006ce8a0: save game body (partial landing: fo3_save) ----
pub struct ChangeEntry { pub form: u32, pub has_data: bool, pub flags: u32, pub form_found: bool, pub buffer_flags: u32 }
pub trait SeamCe8a0 {
    fn get_names(&mut self, rec: &mut Rec);
    fn log(&mut self, rec: &mut Rec, kind: u8);
    fn write_version(&mut self, rec: &mut Rec);
    fn call_a(&mut self, rec: &mut Rec);
    fn tell(&mut self, rec: &mut Rec) -> u32;
    fn write_header_placeholder(&mut self, rec: &mut Rec);
    fn section(&mut self, rec: &mut Rec, a: i32, b: i32) -> u32;
    fn write_change(&mut self, rec: &mut Rec, form: u32, flags: u32);
    fn buffer_header(&mut self, rec: &mut Rec, form: u32, flags: u32);
    fn find_changes(&mut self, rec: &mut Rec, form: u32);
    fn add_flags(&mut self, rec: &mut Rec, form: u32, added: u32);
    fn remove_flags(&mut self, rec: &mut Rec, form: u32, removed: u32) -> bool;
    fn save_initial(&mut self, rec: &mut Rec, form: u32, flags: u32);
    fn form_save(&mut self, rec: &mut Rec, form: u32);
    fn flush_buffer(&mut self, rec: &mut Rec);
    fn sub_save(&mut self, rec: &mut Rec, which: u8);
    fn seek(&mut self, rec: &mut Rec, pos: u32);
    fn write_header(&mut self, rec: &mut Rec);
}
pub struct SaveHeader { pub count: u32, pub u00: u32, pub u04: u32, pub u08: u32, pub u0c: u32, pub u10: u32, pub u14: u32, pub u18: u32 }
pub fn save_game_body<S: SeamCe8a0>(s: &mut S, rec: &mut Rec, entries: &[ChangeEntry]) -> SaveHeader {
    let mut flags: u32 = 4;
    s.get_names(rec);
    s.log(rec, 0);
    s.write_version(rec);
    s.call_a(rec);
    let header_pos = s.tell(rec);
    s.write_header_placeholder(rec);
    let mut h = SaveHeader { count: 0, u00: 0, u04: 0, u08: 0, u0c: 0, u10: 0, u14: 0, u18: 0 };
    h.u08 = s.tell(rec);
    h.u14 = s.section(rec, 0, 12);
    h.u0c = s.tell(rec);
    for e in entries {
        if e.has_data {
            s.write_change(rec, e.form, e.flags);
            h.count += 1;
        } else if e.form_found {
            s.buffer_header(rec, e.form, e.flags);
            s.find_changes(rec, e.form);
            let added = !e.flags & e.buffer_flags;
            if added != 0 { s.add_flags(rec, e.form, added); }
            let removed = !e.buffer_flags & e.flags;
            if removed == 0 || !s.remove_flags(rec, e.form, removed) {
                s.save_initial(rec, e.form, e.flags);
                s.form_save(rec, e.form);
                s.flush_buffer(rec);
                h.count += 1;
            }
        } else {
            s.log(rec, 2);
        }
    }
    h.u10 = s.tell(rec);
    h.u18 = s.section(rec, 1000, 1001);
    h.u00 = s.tell(rec);
    s.sub_save(rec, 0);
    s.sub_save(rec, 1);
    h.u04 = s.tell(rec);
    s.log(rec, 1);
    s.seek(rec, header_pos);
    s.write_header(rec);
    flags &= !4;
    let _ = flags;
    h
}

// ---- 0x006db9b0: load a save header block from a buffer ----
pub struct LoadOut { pub a3: Option<i32>, pub a4: Option<Vec<u8>>, pub a5: Option<i16>, pub a6: Option<Vec<u8>>, pub a7: Option<f32>, pub a9: Option<i32>, pub stamp: [u8; 16], pub image: bool }
pub struct Cursor<'a> { pub data: &'a [u8], pub pos: usize }
impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> &[u8] { let r = &self.data[self.pos..self.pos + n]; self.pos += n; r }
    fn i32(&mut self) -> i32 { i32::from_le_bytes(self.take(4).try_into().unwrap()) }
}
pub trait SeamDb9b0 {
    fn stream_stamp(&mut self, rec: &mut Rec) -> [u8; 16];
    fn default_string(&mut self, rec: &mut Rec) -> Vec<u8>;
    fn make_image(&mut self, rec: &mut Rec, w: u32, h: u32, bytes: usize);
}
pub fn load_header_block<S: SeamDb9b0>(s: &mut S, rec: &mut Rec, cur: &mut Cursor, version: u8,
    want: (bool, bool, bool, bool, bool, bool, bool)) -> LoadOut {
    let (w3, w4, w5, w6, w7, w9, w10) = want;
    let mut out = LoadOut { a3: None, a4: None, a5: None, a6: None, a7: None, a9: None, stamp: [0; 16], image: false };
    if version >= 0x38 { let v = cur.i32(); if w3 { out.a3 = Some(v); } }
    if version < 0x38 && w3 { out.a3 = Some(0); }
    let len = cur.take(1)[0] as usize;
    if w4 { out.a4 = Some(cur.take(len).to_vec()); } else { cur.pos += len; }
    let mut sv: i16 = 0;
    if version >= 0x34 { sv = i16::from_le_bytes(cur.take(2).try_into().unwrap()); }
    if w5 { out.a5 = Some(sv); }
    let len2 = cur.take(1)[0] as usize;
    if w6 {
        if len2 != 0 { out.a6 = Some(cur.take(len2).to_vec()); } else { out.a6 = Some(s.default_string(rec)); }
    } else if len2 != 0 { cur.pos += len2; }
    let f = f32::from_le_bytes(cur.take(4).try_into().unwrap());
    if w7 { out.a7 = Some(f); }
    let mut n: i32 = 0;
    if version >= 0x1d { n = cur.i32(); }
    if w9 { out.a9 = Some(n); }
    if version >= 0x38 { out.stamp.copy_from_slice(cur.take(16)); }
    if version < 0x38 { out.stamp = s.stream_stamp(rec); }
    let data_size = cur.i32();
    if data_size != 0 {
        if w10 {
            let w = u32::from_le_bytes(cur.take(4).try_into().unwrap());
            let h = u32::from_le_bytes(cur.take(4).try_into().unwrap());
            // canon writes height to the separate a10 out-param
            rec.push(format!("a10_height={h}"));
            if version < 0x2e { cur.pos += 0x24; }
            let bytes = (h * w * 3) as usize;
            s.make_image(rec, w, h, bytes);
            cur.pos += bytes;
            out.image = true;
        } else { cur.pos += data_size as usize; }
    }
    out
}

