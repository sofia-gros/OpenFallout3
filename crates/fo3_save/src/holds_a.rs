//! 006cc5d0: reconstruct forms from a file stream against interior/exterior maps.
use crate::Rec;

#[derive(Clone, Copy, Default)]
pub struct Header { pub ty: u32, pub label: u32, pub group: u32, pub form_id: u32, pub size: u32, pub offset: u32 }
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct MapRec { pub id: u32, pub flags: u32, pub world_flag: bool, pub ptr: u32 }

pub const MAP_INTERIOR: u32 = 1;
pub const MAP_EXTERIOR: u32 = 2;
pub const MAP_SELF: u32 = 3;

pub trait SeamCc5 {
    fn cached(&mut self, rec: &mut Rec) -> bool;
    fn interior_map(&mut self, rec: &mut Rec) -> Option<MapRec>;
    fn exterior_present(&mut self, rec: &mut Rec) -> bool;
    fn lookup(&mut self, rec: &mut Rec, map: u32, key: u32) -> Option<MapRec>;
    fn record_lookup(&mut self, rec: &mut Rec, record: u32, key: u32) -> Option<u32>;
    fn lookup_form(&mut self, rec: &mut Rec, id: u32) -> Option<u32>;
    fn global_form(&mut self, rec: &mut Rec) -> Option<u32>;
    fn set_global_form(&mut self, rec: &mut Rec, id: Option<u32>);
    fn next_sub_type(&mut self, rec: &mut Rec) -> u32;
    fn advance_sub(&mut self, rec: &mut Rec) -> bool;
    fn read_coords(&mut self, rec: &mut Rec) -> (i32, i32);
    fn endian_required(&mut self, rec: &mut Rec) -> bool;
    fn pack_coords(&mut self, rec: &mut Rec, x: u16, y: u16) -> u32;
    fn form_type_byte(&mut self, rec: &mut Rec, ty: u32) -> u8;
}

pub struct Tags { pub tes: u32, pub grup: u32, pub world: u32, pub cell: u32, pub queue_end: u32 }

// 0x006cc5d0
pub fn reconstruct_forms<S: SeamCc5>(s: &mut S, rec: &mut Rec, tags: &Tags, headers: &[Header], i_count: u32,
                                     interior_present: bool) {
    if i_count == 0 { return; }
    rec.push("file_set_load_flag(true)".into());
    let mut idx = 0usize;
    let cur = |headers: &[Header], idx: usize| -> Header { headers.get(idx).copied().unwrap_or_default() };
    while cur(headers, idx).ty == tags.tes { rec.push("read_next".into()); idx += 1; }
    let mut world: Option<MapRec> = None;
    let mut block: Option<MapRec> = None;
    let mut sub_block: Option<MapRec> = None;
    let mut record: Option<MapRec> = None;
    let mut id_a: u32 = 0;
    let mut form_id: u32 = 0;
    s.set_global_form(rec, None);
    let cached = s.cached(rec);
    let mut restored: u32 = 0;
    let mut queue: Vec<(u32, Option<MapRec>)> = Vec::new();
    let mut next_q: usize = 0;
    let mut group_end: u32 = 0;
    let mut _pending = false;
    loop {
        let h = cur(headers, idx);
        if h.ty == 0 || restored >= i_count { break; }
        let mut result: Option<(u32, MapRec)> = None;
        if h.ty == tags.grup {
            if h.label == tags.cell || h.label == tags.world {
                world = None;
                let is_world = h.label == tags.world;
                if is_world {
                    if s.exterior_present(rec) { rec.push("read_next".into()); } else { rec.push("skip_next".into()); }
                    idx += 1;
                } else if interior_present {
                    world = s.interior_map(rec);
                    rec.push("read_next".into()); idx += 1;
                } else { rec.push("skip_next".into()); idx += 1; }
                block = None; sub_block = None; record = None;
            } else if h.group != 0 {
                match h.group {
                    1 => {
                        rec.push(format!("id_byteswap({})", h.label));
                        match s.lookup(rec, MAP_EXTERIOR, h.label) {
                            Some(w) => {
                                world = Some(w);
                                if cached && w.flags & 5 != 0 { queue.push((h.form_id, None)); rec.push(format!("queue_push({},none)", h.form_id)); }
                                rec.push("read_next".into()); idx += 1;
                            }
                            None => { rec.push("skip_next".into()); idx += 1; }
                        }
                        block = None; sub_block = None; record = None;
                    }
                    2 | 4 => {
                        let hit = world.and_then(|w| s.lookup(rec, w.id, h.label));
                        match hit { Some(b) => { block = Some(b); rec.push("read_next".into()); idx += 1; } None => { rec.push("skip_next".into()); idx += 1; } }
                        sub_block = None; record = None;
                    }
                    3 | 5 => {
                        let hit = block.and_then(|b| s.lookup(rec, b.id, h.label));
                        match hit { Some(sb) => { sub_block = Some(sb); rec.push("read_next".into()); idx += 1; } None => { rec.push("skip_next".into()); idx += 1; } }
                        record = None;
                    }
                    6 => {
                        match record {
                            Some(r) => {
                                let persistent = r.flags & 2 != 0;
                                let mut temp = r.flags & 4 != 0;
                                if cached && id_a == 0 && temp { queue.push((h.form_id, Some(r))); rec.push(format!("queue_push({},rec)", h.form_id)); temp = false; }
                                if persistent || temp { rec.push("read_next".into()); idx += 1; } else { rec.push("skip_next".into()); idx += 1; }
                            }
                            None => { rec.push("skip_next".into()); idx += 1; }
                        }
                    }
                    8 => {
                        if record.map(|r| r.flags & 2 != 0).unwrap_or(false) { rec.push("read_next".into()); idx += 1; } else { rec.push("skip_next".into()); idx += 1; }
                    }
                    9 => {
                        if record.map(|r| r.flags & 4 != 0).unwrap_or(false) { rec.push("read_next".into()); idx += 1; } else { rec.push("skip_next".into()); idx += 1; }
                    }
                    _ => { rec.push("skip_next".into()); idx += 1; }
                }
            } else {
                record = s.lookup(rec, MAP_SELF, h.label);
                if record.is_some() { rec.push("read_next".into()); idx += 1; } else { rec.push("skip_next".into()); idx += 1; }
            }
        } else if h.ty == tags.world {
            id_a = h.group;
            rec.push("read_next".into()); idx += 1;
        } else if h.ty == tags.cell {
            if sub_block.is_some() {
                form_id = h.group;
                let mut key = form_id;
                if world.map(|w| w.world_flag).unwrap_or(false) {
                    let mut coords = (0i32, 0i32);
                    let mut t = s.next_sub_type(rec);
                    while t != 0 {
                        if t == 0x434c_4358 {
                            coords = s.read_coords(rec);
                            if s.endian_required(rec) { coords = (coords.0.swap_bytes(), coords.1.swap_bytes()); }
                            break;
                        }
                        t = if s.advance_sub(rec) { s.next_sub_type(rec) } else { 0 };
                    }
                    rec.push("restore_pos".into());
                    key = s.pack_coords(rec, coords.0 as u16, coords.1 as u16);
                }
                s.set_global_form(rec, None);
                let sb = sub_block.unwrap();
                match s.lookup(rec, sb.id, key) {
                    Some(r) => {
                        record = Some(r);
                        if r.flags & 1 != 0 {
                            rec.push("data_load(form=0,persist=false)".into());
                            rec.push("read_next".into()); idx += 1;
                            match s.lookup_form(rec, form_id) {
                                Some(f) => { rec.push(format!("emit(form={},rec_ptr={})", f, r.ptr)); }
                                None => { rec.push(format!("error_cell({})", form_id)); }
                            }
                            restored += 1;
                        } else { rec.push("read_next".into()); idx += 1; }
                    }
                    None => { rec.push("read_next".into()); idx += 1; }
                }
            } else {
                record = world.map(|w| MapRec { id: 0, flags: 0, world_flag: false, ptr: w.ptr });
                form_id = h.group;
                s.set_global_form(rec, None);
                rec.push("read_next".into()); idx += 1;
            }
        } else if h.ty == tags.queue_end {
            let id = h.group;
            if id == u32::MAX || id == u32::MAX - 1 {
                if next_q < queue.len() {
                    let (fid, r) = queue[next_q]; next_q += 1;
                    result = Some((fid, r.unwrap_or_default()));
                    _pending = true;
                } else {
                    idx = headers.len();
                }
            } else { rec.push("read_next".into()); idx += 1; }
        } else {
            let id = h.group;
            match record {
                Some(mut r) => {
                    r.flags |= 0x1_0000;
                    record = Some(r);
                    match s.record_lookup(rec, r.id, id) {
                        Some(item_form) => {
                            if form_id != 0 {
                                let g = s.global_form(rec);
                                if g.is_none() || g.unwrap() != form_id {
                                    let f = s.lookup_form(rec, form_id);
                                    s.set_global_form(rec, f);
                                }
                            }
                            rec.push(format!("data_load(form={},persist=true)", item_form));
                            rec.push("read_next".into()); idx += 1;
                            let f = if item_form != 0 { Some(item_form) } else { s.lookup_form(rec, id) };
                            match f {
                                Some(fv) => { rec.push(format!("emit(form={},rec_ptr={})", fv, r.ptr)); }
                                None => { let b = s.form_type_byte(rec, h.ty); rec.push(format!("error_generic(id={},tybyte={})", id, b)); }
                            }
                            restored += 1;
                        }
                        None => { rec.push("read_next".into()); idx += 1; }
                    }
                }
                None => { rec.push("read_next".into()); idx += 1; } // canon: null record deref (UB); modelled as read_next
            }
        }
        let offset_now = cur(headers, idx).offset;
        if group_end != 0 && group_end <= offset_now {
            if queue.len() > next_q {
                let (fid, r) = queue[next_q]; next_q += 1;
                result = Some((fid, r.unwrap_or_default()));
            } else {
                idx = headers.len();
            }
        }
        if let Some((rform, rrec)) = result {
            rec.push(format!("seek_result({})", rform));
            let h2 = cur(headers, idx);
            let mut key17 = 0u32;
            let size_xa = h2.size;
            if h2.group == 1 {
                key17 = h2.label;
                rec.push("read_next".into()); idx += 1;
            }
            world = None; block = None; sub_block = None; record = None; form_id = 0; id_a = 0;
            group_end = cur(headers, idx).offset + size_xa;
            if key17 != 0 {
                id_a = key17;
                world = s.lookup(rec, MAP_EXTERIOR, id_a);
            } else {
                record = Some(rrec);
                form_id = h2.label;
            }
            if id_a != 0 && h2.group == 9 { rec.push("skip_next".into()); idx += 1; }
        }
    }
    s.set_global_form(rec, None);
}
