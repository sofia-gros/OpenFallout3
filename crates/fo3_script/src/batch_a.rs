//! Batch A: 0x00500d20, 0x0050acf0, 0x00506ef0, 0x0050b530, 0x00517660,
//! 0x005002b0, 0x005080b0, 0x005129a0. Callees/globals are named seams.

// ---- 00500d20 ----
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct WeatherData { pub weather: u32, pub chance: u32, pub global: u32 }
impl WeatherData { pub fn endian(&mut self) { self.weather = self.weather.swap_bytes(); self.chance = self.chance.swap_bytes(); self.global = self.global.swap_bytes(); } }
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct WeatherEntry { pub weather: u32, pub chance: u32, pub global: u32 }
pub struct WeatherOps<'a> {
    pub clear: &'a mut dyn FnMut(),
    pub read: &'a mut dyn FnMut(usize) -> Vec<WeatherData>,
    pub resolve_id: &'a mut dyn FnMut(&mut u32),
    pub lookup: &'a mut dyn FnMut(u32) -> u32,
    pub cast: &'a mut dyn FnMut(u32, u32) -> u32,
    pub push: &'a mut dyn FnMut(&mut Vec<WeatherEntry>, WeatherEntry),
    pub sort: &'a mut dyn FnMut(&mut Vec<WeatherEntry>),
}
pub fn load_weather_list(list_present: bool, file: Option<(u32, bool)>, form_present: bool, entries_out: &mut Vec<WeatherEntry>, ops: &mut WeatherOps) {
    let (chunk_size, endian) = match file { Some(v) => v, None => return };
    if !list_present || !form_present { return; }
    let count = (chunk_size / 12) as usize;
    if count > 0 {
        (ops.clear)();
        let mut entries = (ops.read)(count * 12);
        for i in 0..count {
            if endian { entries[i].endian(); }
            (ops.resolve_id)(&mut entries[i].weather);
            let mut entry = WeatherEntry::default();
            (ops.push)(entries_out, entry);
            let head = entries_out.last_mut().unwrap();
            head.weather = (ops.cast)((ops.lookup)(entries[i].weather), 0);
            head.chance = entries[i].chance;
            (ops.resolve_id)(&mut entries[i].global);
            let g = entries[i].global;
            let hv = (ops.cast)((ops.lookup)(g), 1);
            entries_out.last_mut().unwrap().global = hv;
            entry.weather = entry.weather; // silence: entry template unused beyond push
        }
        (ops.sort)(entries_out);
    }
}

// ---- 0050acf0 ----
pub struct FormListLoad { pub items: Vec<u32>, pub count20: i32 }
pub fn load_form_list(list: &mut FormListLoad, flag_high: bool, base_load: &mut dyn FnMut(), clear: &mut dyn FnMut(&mut FormListLoad), read_count: &mut dyn FnMut() -> i32, read_id: &mut dyn FnMut() -> u32, lookup: &mut dyn FnMut(u32) -> Option<u32>, set_flag: &mut dyn FnMut(u32)) {
    base_load();
    if !flag_high { return; }
    if list.count20 != 0 { clear(list); }
    let count = read_count();
    let mut i: u32 = 0;
    while i < (count as u32) {
        i += 1;
        let form = match lookup(read_id()) { Some(f) => f, None => continue };
        if !list.items.contains(&form) {
            list.items.insert(0, form);
            list.count20 += 1;
            set_flag(0x8000_0000);
        }
    }
}

// ---- 00506ef0 ----
#[derive(Clone, Default)]
pub struct CloneArray { pub data: Vec<Option<u32>>, pub count: usize, pub live: usize }
impl CloneArray {
    pub fn set_at(&mut self, index: usize, item: Option<u32>) {
        if index >= self.count {
            self.count = index + 1;
            if self.data.len() < self.count { self.data.resize(self.count, None); }
            if item.is_some() { self.live += 1; }
        } else if item.is_some() {
            if self.data[index].is_none() { self.live += 1; }
        } else if self.data[index].is_some() { self.live -= 1; }
        self.data[index] = item;
    }
}
pub fn clone_cam_path(form30: u32, parent34: u32, src_array: Option<&CloneArray>, base: &mut dyn FnMut() -> (u32, u32, CloneArray), map_lookup: &mut dyn FnMut(u32) -> Option<u32>, prepare: &mut dyn FnMut(), clone_elem: &mut dyn FnMut(u32) -> u32) -> (u32, u32, CloneArray) {
    let (mut f, mut p, mut dst) = base();
    if let Some(m) = map_lookup(form30) { f = m; }
    if let Some(m) = map_lookup(parent34) { p = m; }
    if let Some(arr) = src_array {
        prepare();
        let count = arr.count;
        dst.data = vec![None; count]; dst.count = 0; dst.live = 0;
        for i in 0..count {
            let child = arr.data[i].map(|e| clone_elem(e));
            dst.set_at(i, child);
        }
    }
    (f, p, dst)
}

// ---- 0050b530 ----
#[derive(Clone, Default, PartialEq, Debug)]
pub struct CopyEntry { pub text: String, pub data: [i32; 2] }
#[derive(Default)]
pub struct CopySelf { pub m2c: i32, pub flags38: u32, pub m3c: i32, pub list: Vec<CopyEntry> }
impl CopySelf {
    pub fn flag(&self, b: u32) -> bool { ((self.flags38 >> b) & 1) != 0 }
    pub fn set_flag(&mut self, mask: u32, on: bool) { if on { self.flags38 |= mask; } else { self.flags38 &= !mask; } }
}
pub fn copy_form_b530(dst: &mut CopySelf, src: &CopySelf, src_list: &[Option<CopyEntry>], v18: &mut dyn FnMut(), base_copy: &mut dyn FnMut()) {
    v18();
    dst.m2c = src.m2c;
    let f0 = src.flag(0); dst.set_flag(1, f0);
    let f1 = src.flag(1); dst.set_flag(2, f1);
    dst.m3c = src.m3c;
    // canon walks linked nodes; src_list models nodes in order, None item + no next ends walk
    let mut idx = 0;
    loop {
        if idx >= src_list.len() { break; }
        let node = &src_list[idx];
        let is_last = idx + 1 >= src_list.len();
        if is_last && node.is_none() { break; }
        idx += 1;
        if let Some(it) = node { dst.list.push(it.clone()); }
    }
    base_copy();
}

// ---- 00517660 ----
pub struct EvalObj { pub ty: u8, pub id: u32, pub value: f32, pub link: u32, pub list: Option<u32>, pub extra: bool }
pub struct EvalRef { pub object: Option<EvalObj>, pub value: i32 }
pub struct EvalCmd { pub params: Option<u32>, pub needs: bool, pub has_execute: bool }
pub struct EvalSeams<'a> {
    pub resolve: &'a mut dyn FnMut(i16) -> Option<EvalRef>,
    pub extra_lookup: &'a mut dyn FnMut(u32, u32) -> Option<EvalObj>,
    pub lookup_cmd: &'a mut dyn FnMut(i16) -> Option<EvalCmd>,
    pub parse_params: &'a mut dyn FnMut(u32, &mut usize),
    pub execute: &'a mut dyn FnMut(u32, &mut f64, &mut usize) -> bool,
    pub list_eval: &'a mut dyn FnMut(u32, i16) -> f64,
    pub free_obj: &'a mut dyn FnMut(u32),
}
fn as_ref_type(ty: u8) -> bool { (0x3a..=0x40).contains(&ty) }
#[allow(clippy::too_many_arguments)]
pub fn eval_expr(out: &mut f64, data: &[u8], pos: &mut usize, owner: Option<u32>, script: Option<u32>, resolver_flags: u8, evaluate_in: bool, seams: &mut EvalSeams) -> bool {
    let mut list: Option<u32> = script;
    if script.is_none() { return false; }
    let mut reference: Option<EvalRef> = None;
    let mut evaluate = evaluate_in;
    if evaluate && ((resolver_flags >> 3) & 1) == 1 { evaluate = false; }
    let rd16 = |data: &[u8], pos: &usize| -> i16 { i16::from_le_bytes([data[*pos], data[*pos + 1]]) };
    let mut tag = data[*pos] as char; *pos += 1;
    match tag {
        'G' | 'Z' | 'r' => {
            let index = rd16(data, pos); *pos += 2;
            reference = match (seams.resolve)(index) { Some(r) => Some(r), None => return false };
            let r = reference.as_ref().unwrap();
            if r.object.is_none() && !evaluate {
                if r.value == 0 { return false; }
                *out = 0.0; return true;
            }
            let object = r.object.as_ref().unwrap();
            if tag == 'G' { *out = object.value as f64; return true; }
            if tag == 'Z' { *out = f64::from_bits((out.to_bits() & !0xffff_ffffu64) | (object.id as u64)); return true; }
            tag = data[*pos] as char; *pos += 1;
            if tag != 'X' {
                let refowner = object;
                if refowner.ty == 0x47 { list = refowner.list; }
                else if as_ref_type(refowner.ty) {
                    if refowner.extra {
                        let id = refowner.id;
                        let linked = refowner.link;
                        if let Some(mut ro) = (seams.extra_lookup)(linked, id) {
                            list = ro.list;
                            (seams.free_obj)(ro.id);
                            ro.id = 0;
                        }
                    } else { list = refowner.list; }
                }
                if list.is_none() { return false; }
            }
        }
        'n' => { let v = i32::from_le_bytes([data[*pos], data[*pos + 1], data[*pos + 2], data[*pos + 3]]); *out = v as f64; *pos += 4; return true; }
        'z' => { let v = u64::from_le_bytes(data[*pos..*pos + 8].try_into().unwrap()); *out = f64::from_bits(v); *pos += 8; return true; }
        _ => {}
    }
    if tag == 'X' {
        let index = rd16(data, pos); *pos += 4;
        let cmd = match (seams.lookup_cmd)(index) { Some(c) => c, None => return false };
        let mut object = owner;
        if let Some(r) = &reference { if let Some(o) = &r.object { object = if as_ref_type(o.ty) { Some(o.id) } else { None }; } }
        let params = cmd.params;
        if evaluate {
            match params { None => return false, Some(p) => { (seams.parse_params)(p, pos); return false; } }
        }
        if cmd.needs && object.is_none() { return false; }
        if !cmd.has_execute { return false; }
        if !(seams.execute)(params.unwrap_or(0), out, pos) { return false; }
    } else {
        let index = rd16(data, pos); *pos += 2;
        if tag != 'f' && tag != 'l' && tag != 's' { return false; }
        *out = (seams.list_eval)(list.unwrap_or(0), index);
    }
    let _ = owner;
    true
}

// ---- 005002b0 ----
#[derive(Clone, PartialEq, Debug)]
pub struct WeatherCopy {
    pub count: i32, pub subs_copied: Vec<usize>, pub extra_copied: bool,
    pub f5c: i32, pub block60: [u8; 0x40], pub fb8: i32, pub fbc: i32, pub fc0: i32,
    pub fc4: i16, pub fc6: u8, pub block_e0: [u8; 0xa0],
    pub fc8: i32, pub fcc: i32, pub fd0: i32, pub fd4: i32, pub fd8: i32, pub fdc: i32,
    pub block_1c0: [u8; 0x130], pub list: Vec<(i32, i32)>,
}
impl Default for WeatherCopy {
    fn default() -> Self { WeatherCopy { count: 0, subs_copied: Vec::new(), extra_copied: false, f5c: 0, block60: [0; 0x40], fb8: 0, fbc: 0, fc0: 0, fc4: 0, fc6: 0, block_e0: [0; 0xa0], fc8: 0, fcc: 0, fd0: 0, fd4: 0, fd8: 0, fdc: 0, block_1c0: [0; 0x130], list: Vec::new() } }
}
pub fn copy_weather(dst: &mut WeatherCopy, src: Option<&WeatherCopy>, base_copy: &mut dyn FnMut()) {
    let src = match src { Some(s) => s, None => return };
    base_copy();
    dst.count = src.count;
    for i in 0..src.count { dst.subs_copied.push(i as usize); }
    dst.extra_copied = true;
    dst.f5c = src.f5c; dst.block60 = src.block60;
    dst.fb8 = src.fb8; dst.fbc = src.fbc; dst.fc0 = src.fc0;
    dst.fc4 = src.fc4; dst.fc6 = src.fc6; dst.block_e0 = src.block_e0;
    dst.fc8 = src.fc8; dst.fcc = src.fcc; dst.fd0 = src.fd0; dst.fd4 = src.fd4; dst.fd8 = src.fd8; dst.fdc = src.fdc;
    dst.block_1c0 = src.block_1c0;
    dst.list.clear();
    for pair in &src.list { dst.list.push(*pair); }
}

// ---- 005080b0 ----
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Node80 { pub matrix: [f32; 9], pub point: [f32; 3] }
pub struct Owner80 { pub flag44: u8, pub slot: Option<Node80>, pub source_matrix: Option<[f32; 9]> }
pub fn set_node_80b0(owner: &mut Owner80, node: Option<&Node80>, global_flag: &mut u8) {
    if owner.flag44 & 1 != 0 {
        owner.slot = node.copied();
    } else if let Some(n) = node {
        let mut fresh = Node80::default();
        if let Some(m) = owner.source_matrix { fresh.matrix = m; }
        fresh.point = n.point;
        owner.slot = Some(fresh);
    }
    *global_flag = 1;
}

// ---- 005129a0 ----
pub fn is_actor_check_29a0(reference: Option<bool>, check: &mut dyn FnMut() -> bool, result: &mut f64) -> bool {
    *result = 0.0;
    let actor = matches!(reference, Some(true));
    if actor && check() { *result = 1.0; }
    true
}
