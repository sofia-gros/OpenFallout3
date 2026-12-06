//! Module A: 006c7080, 006c66e0, 006df7b0, 006c7fc0, 006c10e0, 006c13c0, 006da780.
use crate::Rec;

// ---- 0x006c7080: save one dialogue record list ----
pub struct NodeA { pub has_value: bool, pub next: Option<Box<NodeA>> }
pub struct OwnerA {
    pub first: Option<Box<NodeA>>,
    pub slot08: Option<u32>, // *(void**)m_08 : key pointer token
    pub slot0c: Option<u32>, pub slot10: Option<u32>,
    pub slot14: Option<u32>, pub slot18: Option<u32>, // value at +0xc modelled directly
}
pub trait SeamA7080 {
    fn save_byte(&mut self, rec: &mut Rec, v: u8);
    fn save_u32(&mut self, rec: &mut Rec, v: u32);
    fn save_record(&mut self, rec: &mut Rec); // per-node record save call
    fn key_of(&mut self, rec: &mut Rec, key: u32) -> u16;
}
pub fn save_record_list<S: SeamA7080>(s: &mut S, rec: &mut Rec, o: &OwnerA) -> u8 {
    let mut count: u8 = 0;
    s.save_byte(rec, count); // placeholder, backpatched below
    let mut n = o.first.as_deref();
    while let Some(node) = n {
        if node.next.is_none() && !node.has_value { break; }
        s.save_record(rec);
        count = count.wrapping_add(1);
        n = node.next.as_deref();
    }
    // canon writes *pOut = count through the pointer captured before the loop
    rec.push(format!("backpatch_count={count}"));
    let b: u8 = match o.slot08 { None => 0xff, Some(k) => s.key_of(rec, k) as u8 };
    s.save_byte(rec, b);
    for slot in [o.slot0c, o.slot10, o.slot14, o.slot18] {
        s.save_u32(rec, slot.unwrap_or(0));
    }
    count
}

// ---- 0x006c66e0: save a record list with BLOK framing ----
pub struct NodeB { pub has_data: bool, pub next: Option<Box<NodeB>> }
pub struct OwnerB { pub first: Option<Box<NodeB>>, pub cached: Option<u32> }
pub trait SeamB66e0 {
    fn framed(&mut self, rec: &mut Rec) -> bool; // block-framing predicate
    fn write(&mut self, rec: &mut Rec, bytes: &[u8]);
    fn pos(&mut self, rec: &mut Rec) -> i64;
    fn save_item(&mut self, rec: &mut Rec);
    fn key_of(&mut self, rec: &mut Rec, key: u32) -> i32;
    fn debug_log(&mut self, rec: &mut Rec, size: i64);
}
pub fn save_list_framed<S: SeamB66e0>(s: &mut S, rec: &mut Rec, o: &OwnerB, debug: bool, ent: Option<(i32, i32, i32)>) {
    let start = s.pos(rec);
    let mut pos_slot: Option<i64> = None;
    if s.framed(rec) {
        s.write(rec, &0x424c4f4bu32.to_le_bytes()); // 'BLOK' as stored i32
        pos_slot = Some(s.pos(rec));
        s.write(rec, &0u16.to_le_bytes());
    }
    let mut count: i32 = 0;
    let count_pos = s.pos(rec);
    s.write(rec, &0u16.to_le_bytes());
    let mut n = o.first.as_deref();
    while let Some(node) = n {
        if node.next.is_none() && !node.has_data { break; }
        s.save_item(rec);
        count += 1;
        n = node.next.as_deref();
    }
    rec.push(format!("backpatch_at={count_pos} count={}", count as u16));
    let mut result: i32 = -1;
    if let Some(k) = o.cached { result = s.key_of(rec, k); }
    s.write(rec, &(result as i16).to_le_bytes());
    if debug {
        if let Some((form, id, flags)) = ent {
            let now = s.pos(rec);
            s.debug_log(rec, now - start);
            rec.push(format!("log form={form} id={id} flags={flags} line=225"));
        }
    }
    if s.framed(rec) {
        if let Some(p) = pos_slot {
            let now = s.pos(rec);
            rec.push(format!("backpatch_size_at={p} size={}", (now as u16).wrapping_sub(p as u16)));
        }
    }
}

// ---- 0x006df7b0: recompute max pending value over a list ----
pub struct NodeC { pub key: u32, pub has_item: bool, pub next: Option<Box<NodeC>> }
pub struct OwnerC {
    pub first: Option<Box<NodeC>>, pub f74: u8, pub f75: u8, pub f80: u8, pub f8c: u32,
}
pub trait SeamC7b0 {
    fn create_list(&mut self, rec: &mut Rec);
    fn destroy_list(&mut self, rec: &mut Rec);
    fn lookup(&mut self, rec: &mut Rec, key: u32) -> Option<u32>;
    fn create_item(&mut self, rec: &mut Rec, key: u32) -> Option<(bool, i32)>; // (has_flag2c, resolve result)
    fn fill(&mut self, rec: &mut Rec, key: u32, res: i32) -> u32;
    fn notify(&mut self, rec: &mut Rec);
    fn release_item(&mut self, rec: &mut Rec, key: u32);
}
pub fn recompute_max<S: SeamC7b0>(s: &mut S, rec: &mut Rec, o: &mut OwnerC) {
    let mut created = false;
    if o.first.is_none() { s.create_list(rec); created = true; }
    let mut max_value: u32 = 0;
    let mut n = o.first.as_deref();
    while let Some(node) = n {
        if node.next.is_none() && !node.has_item { break; } // sentinel node
        let key = node.key;
        if let Some(v) = s.lookup(rec, key) {
            if v > max_value { max_value = v; }
        } else {
            match s.create_item(rec, key) {
                None => { /* value stays 0, no release (item null) */ }
                Some((flag, raw_res)) => {
                    let res = if flag { raw_res } else { 0 };
                    if res == 0 {
                        s.release_item(rec, key);
                    } else {
                        let v = s.fill(rec, key, res);
                        s.notify(rec);
                        s.release_item(rec, key);
                        if v > max_value { max_value = v; }
                    }
                }
            }
        }
        n = node.next.as_deref();
    }
    if created { s.destroy_list(rec); }
    o.f75 = 0x7d; o.f80 = 0x7d; o.f74 = 0;
    o.f8c = max_value + 1;
}
// ---- 0x006c7fc0: save a menu topic ----
pub struct TopicD { pub text: String, pub f08: u8, pub f24: u8, pub f25: u8,
    pub f14: Option<u32>, pub f28: Option<u32>, pub f18: Option<u32> }
pub trait SeamD7fc0 {
    fn framed(&mut self, rec: &mut Rec) -> bool;
    fn write(&mut self, rec: &mut Rec, bytes: &[u8]);
    fn write_id(&mut self, rec: &mut Rec, v: u32);
    fn pos(&mut self, rec: &mut Rec) -> i64;
    fn debug_log(&mut self, rec: &mut Rec, size: i64);
}
pub fn save_menu_topic<S: SeamD7fc0>(s: &mut S, rec: &mut Rec, t: &TopicD, debug: bool, ent: Option<(i32, i32, i32)>) {
    let start = s.pos(rec);
    let mut size_pos: Option<i64> = None;
    if s.framed(rec) {
        s.write(rec, &0x424c4f4bu32.to_le_bytes());
        size_pos = Some(s.pos(rec));
        s.write(rec, &0u16.to_le_bytes());
    }
    let len = t.text.len() as u8; // canon truncates strlen to unsigned char
    s.write(rec, &[len]);
    if len != 0 { s.write(rec, t.text.as_bytes()); }
    s.write(rec, &[t.f08]); s.write(rec, &[t.f24]); s.write(rec, &[t.f25]);
    s.write_id(rec, t.f14.unwrap_or(0));
    s.write_id(rec, t.f28.unwrap_or(0));
    s.write_id(rec, t.f18.unwrap_or(0));
    if debug {
        if let Some((form, id, flags)) = ent {
            let end = s.pos(rec);
            s.debug_log(rec, end - start);
            rec.push(format!("log form={form} id={id} flags={flags} line=734"));
        }
    }
    if s.framed(rec) {
        if let Some(p) = size_pos {
            let cur = s.pos(rec);
            rec.push(format!("backpatch_size_at={p} size={}", (cur - p) as u16));
        }
    }
}

// ---- 0x006c10e0: set conversation broadcast state ----
pub struct RecE { pub flags: u32, pub has_payload: bool, pub receivers: Vec<bool> } // bool = sound playing
pub trait SeamE10e0 {
    fn enter_cs(&mut self, rec: &mut Rec);
    fn leave_cs(&mut self, rec: &mut Rec);
    fn set_enabled(&mut self, rec: &mut Rec, enabled: bool);
    fn sound_stop(&mut self, rec: &mut Rec, who: &str);
    fn sound_reset(&mut self, rec: &mut Rec, who: &str);
    fn payload_release(&mut self, rec: &mut Rec);
    fn payload_free(&mut self, rec: &mut Rec);
    fn global_stop(&mut self, rec: &mut Rec);
    fn global_reset(&mut self, rec: &mut Rec);
    fn ui_clear(&mut self, rec: &mut Rec);
    fn ui_event(&mut self, rec: &mut Rec, a: i32, b: i32, c: i32);
}
pub fn set_broadcast<S: SeamE10e0>(s: &mut S, rec: &mut Rec, disabled: bool,
    record: Option<&mut RecE>, is_current: bool, global_flag: bool, enabled: bool) {
    if disabled { return; }
    s.enter_cs(rec);
    s.set_enabled(rec, enabled);
    if let Some(r) = record {
        let flag20 = (r.flags >> 5) & 1 == 1;
        if flag20 && !enabled {
            for (i, playing) in r.receivers.iter().enumerate() {
                if *playing {
                    s.sound_stop(rec, &format!("recv{i}"));
                    s.sound_reset(rec, &format!("recv{i}"));
                }
            }
            if is_current && global_flag {
                s.global_stop(rec); s.global_reset(rec); s.ui_clear(rec); s.ui_event(rec, 9, 0, 0);
            }
            r.flags &= !0x10;
            if r.has_payload { s.payload_release(rec); s.payload_free(rec); r.has_payload = false; }
        }
        if enabled { r.flags |= 0x20; } else { r.flags &= !0x20; }
    }
    s.leave_cs(rec);
}

// ---- 0x006c13c0: save dialogue globals ----
pub struct EntryF1 { pub form: u32, pub bytes: [u8; 4] }
pub struct EntryF2 { pub form: u32 }
pub trait SeamF13c0 {
    fn write(&mut self, rec: &mut Rec, bytes: &[u8], flags: i32);
    fn write_str(&mut self, rec: &mut Rec, flags: i32);
    fn write_form(&mut self, rec: &mut Rec, form: Option<u32>, flags: i32);
    fn tell(&mut self, rec: &mut Rec) -> i32;
    fn set_count(&mut self, rec: &mut Rec, count: i32, pos: i32);
    fn save_sub(&mut self, rec: &mut Rec, form: u32);
}
pub fn save_dialogue_globals<S: SeamF13c0>(s: &mut S, rec: &mut Rec,
    g_count: i32, g_flag: u8, list1: &[Option<EntryF1>], list2: &[Option<EntryF2>],
    list3: &[Option<u32>], holder1: Option<u32>, holder2: Option<u32>) {
    s.write(rec, &g_count.to_le_bytes(), 0);
    s.write(rec, &[g_flag], 0);
    s.write_str(rec, 0);
    let mut count = 0i32;
    let mut pos = s.tell(rec);
    for e in list1 { if let Some(e) = e {
        s.write_form(rec, Some(e.form), 0);
        for b in e.bytes { s.write(rec, &[b], 0); }
        count += 1;
    } }
    s.set_count(rec, count, pos);
    count = 0; pos = s.tell(rec);
    for e in list2 { if let Some(e) = e {
        s.write_form(rec, Some(e.form), 0);
        s.save_sub(rec, e.form);
        count += 1;
    } }
    s.set_count(rec, count, pos);
    s.write_form(rec, holder1, 0);
    s.write_form(rec, holder2, 0);
    count = 0; pos = s.tell(rec);
    for e in list3 { if let Some(f) = e {
        s.write_form(rec, Some(*f), 0);
        count += 1;
    } }
    s.set_count(rec, count, pos);
}

// ---- 0x006da780: parse a save file name ----
pub struct ParsedName { pub number: Option<i32>, pub location: Option<String>, pub playing_time: Option<String> }
pub fn parse_save_name(path: &str, prefix: &str) -> Option<ParsedName> {
    let filename = match path.rfind('\\') { Some(i) => &path[i + 1..], None => path };
    let time_at = filename.find("Playing Time")?;
    let sep_at = filename.find('-')?;
    if !filename.starts_with("Save ") { return None; }
    let _ = time_at;
    let mut out = ParsedName { number: None, location: None, playing_time: None };
    out.number = Some(filename[5..sep_at].trim().parse::<i32>().unwrap_or_else(|_| atoi_like(&filename[5..sep_at])));
    // commas: last two
    let commas: Vec<usize> = filename.match_indices(',').map(|(i, _)| i).collect();
    if commas.len() >= 2 {
        let prev = commas[commas.len() - 2];
        let last = commas[commas.len() - 1];
        let mut p = prev + 2;
        let bytes = filename.as_bytes();
        while p < filename.len() && bytes[p] != b' ' { p += 1; }
        // canon: advance while *p != ' ' and p < filename+strlen; then length = last - p (may include the space)
        let loc = &filename[p..last];
        out.location = Some(format!("{prefix}{loc}"));
    } else if out.number.is_some() {
        return None; // canon returns false when location/time requested; here modelled: caller asks both
    }
    let t = &filename[time_at + 13..];
    let mut t = t.to_string();
    if let Some(e) = t.find(".ess") { t.truncate(e); }
    out.playing_time = Some(t.replace('.', ":"));
    Some(out)
}
fn atoi_like(s: &str) -> i32 {
    let mut v: i32 = 0; let mut neg = false; let mut started = false;
    for c in s.chars() {
        if !started && (c == '-' || c == '+') { neg = c == '-'; started = true; continue; }
        if c.is_ascii_digit() { started = true; v = v * 10 + (c as i32 - '0' as i32); } else { break; }
    }
    if neg { -v } else { v }
}
