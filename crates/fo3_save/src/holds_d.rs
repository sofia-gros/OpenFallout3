//! 006d0200: purge expired cell changes and re-register references.
use crate::Rec;

#[derive(Clone)]
pub struct Entry {
    pub id: u32,
    pub flags: u32,
    pub flag30: bool,
    pub flag2: bool,
    pub flag1: bool,
    pub only4: bool,
    pub data: Option<DataIn>,
    pub form: Option<FormIn>,
}
#[derive(Clone, Copy)]
pub struct DataIn { pub ty: u32, pub version: u8, pub total_size: u32 }
#[derive(Clone, Copy)]
pub struct FormIn {
    pub ty: u32, pub is_ref: bool, pub stamp: u32, pub interior: bool,
    pub world_id: u32, pub grid_x: i32, pub grid_y: i32,
    pub parent: Option<ParentIn>,
}
#[derive(Clone, Copy)]
pub struct ParentIn { pub interior: bool, pub cell_id: u32, pub world_id: u32, pub pos: (f32, f32) }
#[derive(Clone, Copy, Default)]
pub struct Mini { pub stamp: u32, pub id: u32, pub x: i32, pub y: i32 }
#[derive(Clone, Copy, Default)]
pub struct RefInfo { pub cell: u32, pub x: f32, pub y: f32 }

pub trait SeamD0200 {
    fn set_allowed(&mut self, rec: &mut Rec, v: bool) -> bool;
    fn expiry(&mut self, rec: &mut Rec) -> u32;
    fn now(&mut self, rec: &mut Rec) -> u32;
    fn parse(&mut self, rec: &mut Rec, id: u32, ty: u32, flags: u32) -> i32;
    fn read_mini(&mut self, rec: &mut Rec, res: i32) -> Mini;
    fn read_refinfo(&mut self, rec: &mut Rec, res: i32) -> RefInfo;
    fn pack_coords(&mut self, rec: &mut Rec, x: i32, y: i32) -> i64;
    fn in_handler(&mut self, rec: &mut Rec, id: u32) -> bool;
    fn lookup_form(&mut self, rec: &mut Rec, id: u32) -> Option<FormIn>;
    fn lookup_form_ty(&mut self, rec: &mut Rec, id: u32) -> Option<u32>;
    fn version_len(&mut self, rec: &mut Rec, res: i32) -> u32;
    fn decode_varint(&mut self, rec: &mut Rec) -> (u32, u32); // (am, as)
}

pub fn float_to_int(f: f32) -> i32 { f as i32 } // canon float-to-int conversion helper seam value

// 0x006d0200 — returns (countA, countB, countC)
pub fn purge_expired<S: SeamD0200>(s: &mut S, rec: &mut Rec, entries: &[Entry]) -> (i32, i32, i32) {
    let allow_old = s.set_allowed(rec, false);
    let mut map: Vec<(u64, u32)> = Vec::new();
    let start = s.now(rec);
    let mut count1 = 0i32;
    // pass 1
    for e in entries {
        if !e.flag30 { continue; }
        let mut size: u32 = 0;
        let mut mx: i32 = i32::MAX;
        let mut my: i32 = i32::MAX;
        let mut id_copy = e.id;
        if let Some(d) = &e.data {
            if d.ty == 0x39 {
                let res = s.parse(rec, e.id, 0x39, e.flags);
                if res != 0 {
                    let mini = s.read_mini(rec, res);
                    size = mini.stamp;
                    if res != 3 { id_copy = mini.id; mx = mini.x; my = mini.y; }
                }
            }
        } else if let Some(f) = &e.form {
            if f.ty == 0x39 {
                size = f.stamp;
                if !f.interior { id_copy = f.world_id; mx = f.grid_x; my = f.grid_y; }
            }
        }
        if size != 0 && start.wrapping_sub(size) > s.expiry(rec) {
            let mut key = id_copy as u64;
            if mx != i32::MAX {
                let t = s.pack_coords(rec, mx, my);
                key |= (t as u64) << 32;
            }
            map.push((key, size));
            rec.push(format!("map_insert(key={:#x},stamp={})", key, size));
            count1 += 1;
        }
    }
    let mut counts = (0i32, 0i32, 0i32);
    if count1 != 0 {
        // pass 2
        for e in entries {
            if s.in_handler(rec, e.id) { continue; }
            let mut eg: u32 = 0;
            let mut es: i32 = 0;
            let mut ej: i32 = 0;
            let mut ft: Option<FormIn> = None; // ref form if the form path produced one
            let mut ek: i32 = 0;
            if let Some(d) = &e.data {
                ek = d.ty as i32;
            } else {
                match s.lookup_form(rec, e.id) {
                    Some(f) => { ek = f.ty as i32; if f.is_ref { ft = Some(f); } }
                    None => { rec.push(format!("error_missing_form(id={},flags={})", e.id, e.flags)); }
                }
            }
            if ek == 0x3a {
                if e.data.is_some() {
                    let res = s.parse(rec, e.id, ek as u32, e.flags);
                    if res != 0 {
                        let info = s.read_refinfo(rec, res);
                        eg = info.cell;
                        es = float_to_int(info.x) >> 12;
                        ej = float_to_int(info.y) >> 12;
                    }
                } else if let Some(f) = &ft {
                    if let Some(p) = f.parent {
                        if p.interior { eg = p.cell_id; }
                        else {
                            eg = p.world_id;
                            es = float_to_int(p.pos.0) >> 12;
                            ej = float_to_int(p.pos.1) >> 12;
                        }
                    }
                }
            }
            if eg != 0 {
                let mut key2 = eg as u64;
                if es != i32::MAX {
                    let t = s.pack_coords(rec, es, ej);
                    key2 |= (t as u64) << 32;
                }
                let hit = map.iter().any(|(k, _)| *k == key2);
                if hit && e.flag2 && !e.flag1 {
                    counts.0 += 1;
                    let id = e.id;
                    let res100 = s.parse(rec, id, ek as u32, e.flags);
                    if e.data.is_some() && res100 == 6 {
                        let info2 = s.read_refinfo(rec, res100);
                        rec.push(format!("ref_remove({})", id));
                        let ty = s.lookup_form_ty(rec, info2.cell);
                        if ty == Some(0x41) {
                            rec.push(format!("ref_add_with_pos(cell={},id={})", info2.cell, id));
                        } else {
                            rec.push(format!("ref_add(cell={},id={})", info2.cell, id));
                        }
                    }
                    if e.only4 {
                        rec.push(format!("erase_change({})", id));
                        counts.1 += 1;
                    } else {
                        if e.data.is_some() && res100 != 0 {
                            let d = e.data.unwrap();
                            let len = s.version_len(rec, res100);
                            let (am, as_) = s.decode_varint(rec);
                            let bo = d.total_size.wrapping_sub(len).wrapping_sub(am).wrapping_sub(as_);
                            rec.push(format!("buffer_rebuild(id={},off={},len={},ty={},ver={})", id, len + am + as_, bo, ek, d.version));
                            counts.2 += 1;
                        }
                        rec.push(format!("clear_flags({:#x})", 0xc));
                    }
                    if ft.is_some() { rec.push(format!("form_clear_call({})", id)); }
                }
            }
        }
        if counts.0 != 0 {
            rec.push(format!("note_log(countA={},countB={},countC={})", counts.0, counts.1, counts.2));
        }
    }
    rec.push("map_destroy".into());
    s.set_allowed(rec, allow_old);
    counts
}
