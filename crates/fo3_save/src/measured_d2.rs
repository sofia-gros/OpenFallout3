//! Module D2: 006c69d0, 006c3210, 006cc0c0, 006c8440.
use crate::Rec;

// ---- 0x006c69d0: load a dialogue topic list ----
pub trait SeamC69d0 {
    fn framed(&mut self, rec: &mut Rec) -> bool;
    fn read(&mut self, rec: &mut Rec, n: usize) -> Vec<u8>;
    fn pos(&mut self, rec: &mut Rec) -> u32;
    fn record_info(&mut self, rec: &mut Rec) -> Option<(u32, String, u8, u32)>; // (id, name, data09, flags)
    fn version(&mut self, rec: &mut Rec) -> u32;
    fn log(&mut self, rec: &mut Rec, kind: u8, amount: u32);
    fn new_value(&mut self, rec: &mut Rec) -> u32;
    fn load_value(&mut self, rec: &mut Rec, v: u32);
    fn append(&mut self, rec: &mut Rec, v: u32);
    fn at(&mut self, rec: &mut Rec, idx: i16) -> u32;
    fn find(&mut self, rec: &mut Rec, v: u32);
}
pub fn load_topic_list<S: SeamC69d0>(s: &mut S, rec: &mut Rec) -> Option<u32> {
    let mut size: u16 = 0;
    let mut start: u32 = 0;
    if s.framed(rec) {
        let tag = s.read(rec, 4);
        let tag = u32::from_le_bytes([tag[0], tag[1], tag[2], tag[3]]);
        if tag != 0x424c4f4b {
            if let Some((id, _n, _d, _f)) = s.record_info(rec) { s.log(rec, 0, id); }
        }
        start = s.pos(rec);
        let b = s.read(rec, 2);
        size = u16::from_le_bytes([b[0], b[1]]);
    }
    let b = s.read(rec, 2);
    let count = u16::from_le_bytes([b[0], b[1]]);
    for _ in 0..count {
        let v = s.new_value(rec);
        s.load_value(rec, v);
        s.append(rec, v);
    }
    let b = s.read(rec, 2);
    let index = i16::from_le_bytes([b[0], b[1]]);
    let mut current = None;
    if index != -1 { let v = s.at(rec, index); s.find(rec, v); current = Some(v); }
    if s.framed(rec) {
        let now = s.pos(rec);
        let end = start + size as u32;
        if s.record_info(rec).is_some() {
            if now > end { s.log(rec, 1, now - size as u32 - start); }
            else if now < end { s.log(rec, 2, size as u32 - now + start); }
        } else {
            if now > end { s.log(rec, 3, now - size as u32 - start); }
            else if now < end { s.log(rec, 4, size as u32 - now + start); }
        }
    }
    current
}

// ---- 0x006c3210: create a conversation record ----
pub struct CreatedRec { pub found: u32, pub time: i32, pub flags: u32, pub percent: [u8; 2] }
pub trait SeamC3210 {
    fn alloc_rec(&mut self, rec: &mut Rec);
    fn vcall40(&mut self, rec: &mut Rec, call_no: u8) -> bool;
    fn find_form(&mut self, rec: &mut Rec, key: u32, rf: u32) -> Option<u32>;
    fn values_clear(&mut self, rec: &mut Rec);
    fn free_rec(&mut self, rec: &mut Rec);
    fn clock(&mut self, rec: &mut Rec) -> i32;
    fn rand(&mut self, rec: &mut Rec, bound: i32) -> i32;
    fn base_flag(&mut self, rec: &mut Rec) -> bool;
    fn prepend(&mut self, rec: &mut Rec);
}
pub fn create_record<S: SeamC3210>(s: &mut S, rec: &mut Rec, rf: Option<(u8, Option<u32>, u32)>, source: Option<Option<u32>>) -> Option<CreatedRec> {
    let (ty, base_key, ref_id) = rf?;
    s.alloc_rec(rec);
    let ok = matches!(ty, 0x15 | 0x2a | 0x2b | 0x2c | 0x2d);
    let special = ty == 0x16;
    let mut found: Option<u32> = None;
    if ok {
        let key: Option<u32>;
        if !s.vcall40(rec, 1) {
            key = base_key;
            if key.is_none() { s.values_clear(rec); s.free_rec(rec); return None; }
        } else {
            if !s.vcall40(rec, 2) || source.is_none() {
                // rescue path
                if !special { s.values_clear(rec); s.free_rec(rec); return None; }
                found = Some(ref_id);
                return finish_create(s, rec, found.unwrap());
            }
            key = source.unwrap();
            if key.is_none() { s.values_clear(rec); s.free_rec(rec); return None; }
        }
        match s.find_form(rec, key.unwrap(), ref_id) {
            None => { s.values_clear(rec); s.free_rec(rec); return None; }
            Some(f) => found = Some(f),
        }
    }
    if found.is_none() {
        if !special { s.values_clear(rec); s.free_rec(rec); return None; }
        found = Some(ref_id);
    }
    finish_create(s, rec, found.unwrap())
}
fn finish_create<S: SeamC3210>(s: &mut S, rec: &mut Rec, found: u32) -> Option<CreatedRec> {
    let mut flags: u32 = 0;
    let time = s.clock(rec) - s.rand(rec, 30000);
    if s.base_flag(rec) { flags |= 0x20; }
    if (flags >> 5) & 1 == 1 { flags |= 0x10; } else { flags &= !0x10; }
    flags |= 2;
    s.prepend(rec);
    Some(CreatedRec { found, time, flags, percent: [100, 100] })
}

// ---- 0x006cc0c0: place a form into the world ----
#[derive(Clone, Copy, Default)]
pub struct FVec { pub x: f32, pub y: f32 }
pub trait SeamCc0c0 {
    fn details(&mut self, rec: &mut Rec) -> Option<(FVec, bool)>; // (pos, has base cell out)
    fn resolve_cells(&mut self, rec: &mut Rec);
    fn world_of(&mut self, rec: &mut Rec) -> Option<u32>;
    fn pos_of(&mut self, rec: &mut Rec) -> FVec;
    fn parent_cell(&mut self, rec: &mut Rec) -> Option<u32>;
    fn grid_call(&mut self, rec: &mut Rec, world: u32, x: i32, y: i32, arg: u32);
    fn cell_call(&mut self, rec: &mut Rec, cell: u32, arg: u32);
    fn cell_of_ref(&mut self, rec: &mut Rec) -> Option<(u32, Option<u32>, i32, i32)>; // (cell, world, cellx, celly)
    fn table_key(&mut self, rec: &mut Rec, ty: u8) -> u32;
    fn map_find(&mut self, rec: &mut Rec, key: u32) -> bool;
    fn map_add(&mut self, rec: &mut Rec, key: u32);
    fn entry_call(&mut self, rec: &mut Rec, arg: u32);
}
pub fn place_form<S: SeamCc0c0>(s: &mut S, rec: &mut Rec, ty: u8, is_ref: bool, arg: u32, count: &mut u32) {
    if is_ref {
        let mut cell: Option<u32> = None;
        let mut world: Option<u32> = None;
        let mut pos = FVec::default();
        match s.details(rec) {
            Some((p, _)) => { pos = p; s.resolve_cells(rec); cell = s.parent_cell(rec); world = s.world_of(rec); }
            None => {
                world = s.world_of(rec);
                if world.is_some() { pos = s.pos_of(rec); } else { cell = s.parent_cell(rec); }
            }
        }
        if let Some(w) = world {
            let x = pos.x as i32 >> 12; // canon: FloatToInt then >>12
            let y = pos.y as i32 >> 12;
            s.grid_call(rec, w, x, y, arg);
        } else if let Some(c) = cell { s.cell_call(rec, c, arg); }
    } else if ty == 0x43 {
        if let Some((cell, world, cx, cy)) = s.cell_of_ref(rec) {
            if let Some(w) = world { s.grid_call(rec, w, cx, cy, arg); }
            else { s.cell_call(rec, cell, arg); }
        }
    } else if ty == 0x39 {
        s.cell_call(rec, 0, arg); // ref itself as cell (token 0 = self)
    } else if ty != 0x41 {
        let key = s.table_key(rec, ty);
        if !s.map_find(rec, key) { s.map_add(rec, key); }
        s.entry_call(rec, arg);
        *count += 1;
    }
}

// ---- 0x006c8440: load a menu topic ----
pub trait SeamC8440 {
    fn framed(&mut self, rec: &mut Rec) -> bool;
    fn read(&mut self, rec: &mut Rec, n: usize) -> Vec<u8>;
    fn offset(&mut self, rec: &mut Rec) -> u32;
    fn header_info(&mut self, rec: &mut Rec) -> Option<(u32, String, i32, u32)>;
    fn version(&mut self, rec: &mut Rec) -> u32;
    fn log(&mut self, rec: &mut Rec, kind: u8, amount: u32, line: u32);
    fn set_name(&mut self, rec: &mut Rec, text: &str);
    fn read_id(&mut self, rec: &mut Rec) -> u32;
    fn lookup(&mut self, rec: &mut Rec, id: u32) -> u32;
}
pub struct LoadedTopic { pub name_set: bool, pub b08: u8, pub b24: u8, pub b25: u8, pub quest: u32, pub topic: u32, pub info: u32 }
pub fn load_menu_topic<S: SeamC8440>(s: &mut S, rec: &mut Rec) -> LoadedTopic {
    let mut out = LoadedTopic { name_set: false, b08: 0, b24: 0, b25: 0, quest: 0, topic: 0, info: 0 };
    let mut block_len: u32 = 0;
    let mut block_start: u32 = 0;
    if s.framed(rec) {
        let tag = s.read(rec, 4);
        let tag = u32::from_le_bytes([tag[0], tag[1], tag[2], tag[3]]);
        if tag != 0x424c4f4b && s.header_info(rec).is_some() { s.log(rec, 0, 0, 0x2e4); }
        block_start = s.offset(rec);
        let b = s.read(rec, 2);
        block_len = u16::from_le_bytes([b[0], b[1]]) as u32;
    }
    let lb = s.read(rec, 1);
    let name_len = lb[0];
    if name_len != 0 {
        let bytes = s.read(rec, name_len as usize);
        s.set_name(rec, &String::from_utf8_lossy(&bytes));
        out.name_set = true;
    }
    out.b08 = s.read(rec, 1)[0];
    out.b24 = s.read(rec, 1)[0];
    out.b25 = s.read(rec, 1)[0];
    let q = s.read_id(rec); out.quest = s.lookup(rec, q);
    let t = s.read_id(rec); out.topic = s.lookup(rec, t);
    let i = s.read_id(rec); out.info = s.lookup(rec, i);
    if s.framed(rec) {
        let offset = s.offset(rec);
        let end = block_start + block_len;
        if s.header_info(rec).is_some() {
            if offset > end { s.log(rec, 1, offset - block_len - block_start, 0x308); }
            else if offset < end { s.log(rec, 2, block_len - offset + block_start, 0x308); }
        } else {
            if offset > end { s.log(rec, 3, offset - block_len - block_start, 0x308); }
            else if offset < end { s.log(rec, 4, block_len - offset + block_start, 0x308); }
        }
    }
    out
}
