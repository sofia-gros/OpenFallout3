//! 006db4f0 (move/reset one reference) and 006de4e0 (expire stale cell changes).
use crate::Rec;
use std::collections::HashMap;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct P3 { pub x: f32, pub y: f32, pub z: f32 }

// ---------- 006db4f0 ----------
pub struct RefIn {
    pub persistent: bool,
    pub has_cell: bool,
    pub cell: Option<u32>,
    pub world: Option<u32>,
    pub extra_has_type_f: bool,
    pub extra_base: Option<(Option<u32>, Option<u32>)>, // (as cell, as world)
    pub is_cached_ref: bool,
    pub owner_proc: Option<u32>,
    pub cached_proc: Option<u32>,
    pub mobile_mounted_state: Option<i32>, // mounted? -> rider state
    pub pos: P3,
    pub rot_z: f32,
    pub rot_full: P3,
}
pub trait SeamB4f0 {
    fn place(&mut self, rec: &mut Rec, cell: Option<u32>, world: Option<u32>);
    fn mounted_move(&mut self, rec: &mut Rec, pos: P3);
}

// 0x006db4f0 — returns (result, restored flag value)
pub fn move_ref<S: SeamB4f0>(s: &mut S, rec: &mut Rec, flag_in: bool, r: &RefIn) -> (bool, bool) {
    let saved = flag_in;
    rec.push("flag_save".into());
    let mut result = false;
    if r.persistent && r.has_cell {
        if r.cell.is_some() || r.world.is_some() {
            rec.push(format!("set_pos_out({},{},{})", r.pos.x, r.pos.y, r.pos.z));
            rec.push(format!("set_rot_z({})", r.rot_z));
            s.place(rec, r.cell, r.world);
            result = true;
        }
    } else {
        if r.extra_has_type_f {
            rec.push(format!("set_pos_out({},{},{})", r.pos.x, r.pos.y, r.pos.z));
            rec.push(format!("set_rot_full({},{},{})", r.rot_full.x, r.rot_full.y, r.rot_full.z));
            result = true;
        }
        if let Some((c, w)) = r.extra_base {
            if c.is_some() || w.is_some() {
                s.place(rec, c, w);
                result = true;
            }
        }
    }
    if result {
        let proc = if r.is_cached_ref { r.cached_proc } else { r.owner_proc };
        if let Some(p) = proc {
            if let Some(state) = r.mobile_mounted_state {
                if state != 4 { s.mounted_move(rec, r.pos); }
            }
            rec.push(format!("proc_pos({},{},{},{})", p, r.pos.x, r.pos.y, r.pos.z));
            rec.push(format!("proc_rot({})", p));
            rec.push(format!("proc_activate({},1)", p));
            rec.push(format!("proc_update({})", p));
        }
    }
    rec.push("flag_restore".into());
    (result, saved)
}

// ---------- 006de4e0 ----------
#[derive(Clone)]
pub struct ChangeIn {
    pub key: u32,
    pub flags: u32,
    pub data: Option<ChunkIn>,
    pub form: Option<FormIn>,
}
#[derive(Clone)]
pub struct ChunkIn {
    pub ty: u32,
    pub version: u32,
    pub stamp: u32,
    pub size: u32,
    pub refdata: Option<(u32, i32, i32)>, // cell, x, y (pre-shift)
}
#[derive(Clone)]
pub struct FormIn {
    pub ty: u32,
    pub stamp: u32,
    pub interior: bool,
    pub world_id: u32,
    pub grid_x: i32,
    pub grid_y: i32,
    pub parent: Option<ParentIn>,
    pub is_ref_type: bool,
}
#[derive(Clone, Copy)]
pub struct ParentIn { pub interior: bool, pub id: u32, pub world_id: u32, pub grid_x: i32, pub grid_y: i32 }

pub trait SeamE4e0 {
    fn is_ref_type(&mut self, rec: &mut Rec, ty: i32) -> bool;
    fn remap(&mut self, rec: &mut Rec, id: u32) -> u32;
    fn erase_change(&mut self, rec: &mut Rec, key: u32);
    fn clear_flag4(&mut self, rec: &mut Rec, key: u32);
    fn reset_ref(&mut self, rec: &mut Rec, key: u32); // canon callee is 006db4f0 (drafted above)
    fn form_disable(&mut self, rec: &mut Rec, key: u32);
    fn in_handler(&mut self, rec: &mut Rec, key: u32) -> bool;
}

// 0x006de4e0 — returns (restored flag, map entries remaining at cleanup: (key, list len or None))
pub fn expire_cells<S: SeamE4e0>(s: &mut S, rec: &mut Rec, flag_in: bool, now: u32, threshold: u32, changes: &[ChangeIn]) -> (bool, Vec<(u32, Option<usize>)>) {
    let saved = flag_in;
    rec.push("flag_save".into());
    let mut map: Vec<(u32, Option<Vec<(i32, i32)>>)> = Vec::new();
    // pass 1
    for ch in changes {
        let flags = ch.flags;
        if flags & 0x4000_0000 == 0 { continue; }
        let mut stamp: u32 = 0;
        let mut cell_id = ch.key;
        let mut cell_pos = (i32::MAX, i32::MAX);
        if let Some(d) = &ch.data {
            if d.ty == 0x39 && d.version >= 0x5b { stamp = d.stamp; }
        } else {
            let f = match &ch.form { Some(f) => f, None => continue };
            if f.ty != 0x39 { continue; }
            stamp = f.stamp;
            if !f.interior {
                cell_id = f.world_id;
                cell_pos = (f.grid_x, f.grid_y);
            }
        }
        if stamp != 0 && now.wrapping_sub(stamp) > threshold {
            if cell_pos.0 != i32::MAX {
                match map.iter_mut().find(|e| e.0 == cell_id) {
                    Some(e) => { match &mut e.1 { Some(l) => l.push(cell_pos), None => {} } }
                    None => map.push((cell_id, Some(vec![cell_pos]))),
                }
                // canon: lookup hit with a None list leaves the None in place and appends nowhere;
                // the Some(l) push above matches; a None entry stays None (pos dropped) — see note
                if let Some(e) = map.iter_mut().find(|e| e.0 == cell_id) {
                    if e.1.is_none() { /* pos dropped, as in canon when the stored list pointer is null */ }
                }
            } else {
                match map.iter_mut().find(|e| e.0 == cell_id) {
                    Some(e) => { e.1 = None; }
                    None => map.push((cell_id, None)),
                }
            }
        }
    }
    // pass 2
    for ch in changes {
        let mut flags = ch.flags;
        let mut x = i32::MAX;
        let mut y = i32::MAX;
        let mut cell_id: u32 = 0;
        let mut ref_key: Option<u32> = None;
        let mut ty: i32 = -1;
        let mut chunk_size: u32 = 0;
        if let Some(d) = &ch.data {
            ty = d.ty as i32;
            chunk_size = d.size;
            if s.is_ref_type(rec, ty) {
                if flags & 6 != 0 {
                    if let Some((c, rx, ry)) = d.refdata {
                        cell_id = c;
                        x = rx >> 12;
                        y = ry >> 12;
                    }
                }
                cell_id = s.remap(rec, cell_id);
            }
        } else {
            let f = match &ch.form { Some(f) => f, None => continue };
            ty = f.ty as i32;
            if !f.is_ref_type { continue; }
            let p = match f.parent { Some(p) => p, None => continue };
            ref_key = Some(ch.key);
            if p.interior { cell_id = p.id; x = 0; y = 0; }
            else { cell_id = p.world_id; x = p.grid_x; y = p.grid_y; }
        }
        if cell_id == 0 { continue; }
        if x == i32::MAX { continue; }
        if y == i32::MAX { continue; }
        let list = match map.iter().find(|e| e.0 == cell_id) { Some(e) => e.1.clone(), None => continue };
        let reset = match &list {
            None => true,
            Some(l) => l.iter().any(|&(px, py)| px == x && py == y),
        };
        if !reset { continue; }
        if flags & 4 != 0 && flags & 2 == 0 {
            if flags == 4 {
                s.erase_change(rec, ch.key);
            } else if ch.data.is_some() {
                flags &= !4;
                let new_size = chunk_size.wrapping_sub(0x1c);
                rec.push(format!("trim_rebuild(key={},size={},flags={})", ch.key, new_size, flags));
            } else if ref_key.is_some() {
                s.clear_flag4(rec, ch.key);
            }
            if ref_key.is_some() { s.reset_ref(rec, ch.key); }
        }
        if ty == 0x3b || ty == 0x3c {
            if s.in_handler(rec, ch.key) {
                s.erase_change(rec, ch.key);
                if ref_key.is_some() { s.form_disable(rec, ch.key); }
            }
        }
    }
    let remaining: Vec<(u32, Option<usize>)> = map.iter().map(|e| (e.0, e.1.as_ref().map(|l| l.len()))).collect();
    let mut counts: HashMap<u32, usize> = HashMap::new();
    for (k, l) in &remaining { counts.insert(*k, l.unwrap_or(0)); }
    rec.push("map_destroy".into());
    rec.push("flag_restore".into());
    (saved, remaining)
}
