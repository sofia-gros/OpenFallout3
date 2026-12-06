//! Module C: 006d7e00, 006dd2e0, 006c73c0, 006c6250, 006c41f0, 006dbd30,
//! 006c35e0, 006c8e30, 006c3bb0.
use crate::Rec;

// ---- shared list-purge trace (006c41f0 / 006c3bb0 pattern) ----
#[derive(Clone, Copy)]
pub struct PurgeItem { pub id: u32, pub skip_flag: bool, pub active: bool }
pub trait PurgeSeam {
    fn remove_from_main(&mut self, rec: &mut Rec, id: u32);
    fn sound_stop(&mut self, rec: &mut Rec, id: u32);
    fn sound_reset(&mut self, rec: &mut Rec, id: u32);
    fn remove_from_sub(&mut self, rec: &mut Rec, sub: usize, id: u32) -> bool; // true if present (stops inner scan of that sublist until removed once per pass)
    fn free_item(&mut self, rec: &mut Rec, id: u32);
}
/// Canon purge: walk main list; skip flagged (41f0) or active (3bb0) items;
/// for each victim: remove from main, then for each sublist repeatedly scan
/// from its head: on match, stop/reset sounds and remove from that sublist,
/// then rescan that sublist from the head; finally free the item.
/// `use_active` selects the skip predicate variant. Victims are removed from
/// `items`/`sublists` so a second purge pass sees the mutated lists (canon).
pub fn purge_list_impl<S: PurgeSeam>(s: &mut S, rec: &mut Rec, items: &mut Vec<PurgeItem>,
    sublists: &mut Vec<Vec<u32>>, use_active: bool) {
    let mut i = 0usize;
    while i < items.len() {
        let it = &items[i];
        let skip = if use_active { it.active } else { it.skip_flag };
        if skip { i += 1; continue; }
        let victim = it.id;
        s.remove_from_main(rec, victim);
        items.remove(i);
        for si in 0..sublists.len() {
            loop {
                if sublists[si].contains(&victim) {
                    s.sound_stop(rec, victim);
                    s.sound_reset(rec, victim);
                    if s.remove_from_sub(rec, si, victim) { sublists[si].retain(|x| *x != victim); }
                } else { break; }
            }
        }
        s.free_item(rec, victim);
        i = 0; // canon restarts the walk from the head after a removal
    }
}

// ---- 0x006d7e00: save all changed forms + fixed sections ----
pub struct MapItem { pub key: u32, pub owner: i32, pub data: Option<(u8, u8, i32, i32)>, pub form: Option<(u8, u32)> }
pub trait SeamD7e00 {
    fn emit(&mut self, rec: &mut Rec, key: u32, form: u32, ty: u32, owner: i32, len: i32, data: i32, off: u32, flags: u8);
    fn type_of_index(&mut self, rec: &mut Rec, idx: u8) -> u32;
    fn lookup_form(&mut self, rec: &mut Rec, key: u32) -> Option<(u8, u32)>;
    fn stream_header(&mut self, rec: &mut Rec, ref_id: u32, owner: i32, ty: u8);
    fn stream_save_changes(&mut self, rec: &mut Rec);
    fn stream_form_save(&mut self, rec: &mut Rec);
    fn stream_sizes(&mut self, rec: &mut Rec) -> (u32, u32, i32, u8); // (size, position, data word, flags)
    fn section(&mut self, rec: &mut Rec, i: u32) -> Option<(u32, u32)>; // (size, position)
    fn section_name(&mut self, rec: &mut Rec, i: u32) -> String;
    fn append_entry(&mut self, rec: &mut Rec, name: &str, size: u32, pos: u32);
}
pub fn save_all_changes<S: SeamD7e00>(s: &mut S, rec: &mut Rec, items: &[MapItem]) {
    for it in items {
        match it.data {
            Some((b0, flags, len0, len1)) => {
                let ty = s.type_of_index(rec, b0 & 0x3f);
                s.emit(rec, it.key, 0, ty, it.owner, len0, len1, 0, flags);
            }
            None => {
                if let Some((type_id, ref_id)) = s.lookup_form(rec, it.key) {
                    s.stream_header(rec, ref_id, it.owner, type_id);
                    s.stream_save_changes(rec);
                    s.stream_form_save(rec);
                    let (size, pos, data, flags) = s.stream_sizes(rec);
                    s.emit(rec, it.key, ref_id, type_id as u32, it.owner, (size - pos) as i32, data, pos, flags);
                }
            }
        }
    }
    for i in (0..12u32).chain([1000]) {
        if let Some((size, pos)) = s.section(rec, i) {
            let name = s.section_name(rec, i);
            s.append_entry(rec, &name, size - pos, pos);
        }
    }
}

// ---- 0x006dd2e0: save enchanted/bound forms ----
#[derive(Clone)]
pub struct FormProbe { pub bound: bool, pub spell: bool, pub enchantable: Option<Option<u32>>, pub created: bool }
pub trait SeamDd2e0 {
    fn lookup(&mut self, rec: &mut Rec, id: u32) -> Option<FormProbe>;
    fn write(&mut self, rec: &mut Rec, bytes: &[u8]);
    fn save_form(&mut self, rec: &mut Rec, id: u32);
    fn save_buffer(&mut self, rec: &mut Rec, id: u32) -> u32; // returns length
    fn header_log(&mut self, rec: &mut Rec, ty: u8, id: u32, size: u16);
    fn form_type(&mut self, rec: &mut Rec, id: u32) -> u8;
    fn clear_form(&mut self, rec: &mut Rec, id: u32);
    fn warn_no_enchant(&mut self, rec: &mut Rec, id: u32);
}
pub fn save_special_forms<S: SeamDd2e0>(s: &mut S, rec: &mut Rec, ids: &[u32], has_log: bool) {
    let mut count: u32 = 0;
    for &id in ids {
        if let Some(p) = s.lookup(rec, id) {
            if let Some(None) = p.enchantable { continue; }
            if let Some(Some(eid)) = p.enchantable { if p.created { count += 1; } let _ = eid; }
            if p.bound || p.spell { count += 1; }
        }
    }
    s.write(rec, &count.to_le_bytes());
    if count == 0 { return; }
    for &id in ids {
        if let Some(p) = s.lookup(rec, id) {
            if p.bound || p.spell {
                if let Some(ench) = p.enchantable {
                    match ench {
                        None => { s.warn_no_enchant(rec, id); continue; }
                        Some(eid) => {
                            if p.created {
                                s.save_form(rec, eid);
                                let len = s.save_buffer(rec, eid);
                                s.write(rec, &len.to_le_bytes());
                                if has_log { let t = s.form_type(rec, eid); s.header_log(rec, t, eid, len as u16); }
                                s.clear_form(rec, eid);
                            }
                        }
                    }
                }
                s.save_form(rec, id);
                let len = s.save_buffer(rec, id);
                s.write(rec, &len.to_le_bytes());
                if has_log { let t = s.form_type(rec, id); s.header_log(rec, t, id, len as u16); }
                s.clear_form(rec, id);
            }
        }
    }
}

// ---- 0x006c73c0: load a dialogue response list ----
pub struct LoadedList { pub items: Vec<u32>, pub selected: Option<usize>, pub info: u32, pub topic: u32, pub quest: u32, pub state: u32 }
pub trait SeamC73c0 {
    fn read_byte(&mut self, rec: &mut Rec) -> u8;
    fn read_i8(&mut self, rec: &mut Rec) -> i8;
    fn read_id(&mut self, rec: &mut Rec) -> u32;
    fn read_u32(&mut self, rec: &mut Rec) -> u32;
    fn new_response(&mut self, rec: &mut Rec) -> u32;
    fn load_response(&mut self, rec: &mut Rec, r: u32);
    fn lookup(&mut self, rec: &mut Rec, id: u32) -> u32;
}
pub fn load_response_list<S: SeamC73c0>(s: &mut S, rec: &mut Rec) -> LoadedList {
    let mut out = LoadedList { items: vec![], selected: None, info: 0, topic: 0, quest: 0, state: 0 };
    let count = s.read_byte(rec);
    for _ in 0..count {
        let r = s.new_response(rec);
        s.load_response(rec, r);
        out.items.push(r);
    }
    let idx = s.read_i8(rec);
    if idx != -1 {
        // GetAt walks with the sentinel rule; items model real nodes only.
        if let Some(&resp) = out.items.get(idx as usize) {
            if let Some(pos) = out.items.iter().position(|x| *x == resp) { out.selected = Some(pos); }
        }
    } else { out.selected = None; }
    let info_id = s.read_id(rec); if info_id != 0 { out.info = s.lookup(rec, info_id); }
    let topic_id = s.read_id(rec); if topic_id != 0 { out.topic = s.lookup(rec, topic_id); }
    let quest_id = s.read_id(rec); if quest_id != 0 { out.quest = s.lookup(rec, quest_id); }
    out.state = s.read_u32(rec);
    out
}

// ---- 0x006c6250: play a sound on a node ----
#[derive(Clone, Copy, Default)]
pub struct IVec { pub x: i32, pub y: i32, pub z: i32 }
pub struct Node6250 { pub info: Option<IVec>, pub unk34: Option<u32> }
pub trait SeamC6250 {
    fn get_info(&mut self, rec: &mut Rec, which: u8) -> Option<IVec>;
    fn validate(&mut self, rec: &mut Rec, node: u8, v: IVec) -> bool;
    fn create_sound(&mut self, rec: &mut Rec, t: u32, mode: i32, node: u8) -> (i32, u8, i32);
    fn set_info(&mut self, rec: &mut Rec, info: IVec);
    fn set_vol(&mut self, rec: &mut Rec, v: i32);
    fn set_pos(&mut self, rec: &mut Rec, x: f32, y: f32, z: f32);
    fn set_scale(&mut self, rec: &mut Rec, v: f32);
    fn set_zero(&mut self, rec: &mut Rec, v: i32);
}
pub fn play_node_sound<S: SeamC6250>(s: &mut S, rec: &mut Rec,
    a1: Option<(i32, Option<u8>)>, a2_info: Option<IVec>, a3: Option<IVec>, a4: bool,
    player_byte_zero: bool, default_pos: IVec, a1_node: &Node6250, dc_node: &Node6250, a2_node: &Node6250) {
    let mut v = default_pos;
    let mut loc = (0i32, 0u8, 0i32);
    let mut b12 = false;
    let b13 = player_byte_zero;
    let mut mode: i32 = 0;
    if let Some((unk1d8, unk1dc)) = a1 {
        if a4 && unk1dc.is_some() { b12 = true; mode = 0x20181; }
        else if a4 && b13 { mode = 0x60182; }
        else { mode = 0x20182; }
        let mut skip_vcall = false;
        if !a4 {
            if let Some(info) = a3 { v = info; skip_vcall = true; }
        }
        if !skip_vcall {
            if let Some(r) = s.get_info(rec, 2) { let r2 = s.get_info(rec, 2); v = r2.unwrap_or(r); }
        }
        if unk1d8 != 0 {
            let node_sel: u8 = if b12 { 3 } else { 1 };
            let node_ref = if b12 { dc_node } else { a1_node };
            if !s.validate(rec, node_sel, v) { return; }
            let t = node_ref.unk34.unwrap_or(0);
            loc = s.create_sound(rec, t, mode, node_sel);
        }
    }
    let _ = loc; let _ = a2_node;
    // tail
    let mut r_opt: Option<IVec> = None;
    if !a4 && a3.is_some() { r_opt = a3; }
    else {
        let r = s.get_info(rec, 2);
        if r.is_some() && !(a4 && b13) { r_opt = s.get_info(rec, 2); }
    }
    if let Some(r) = r_opt { s.set_info(rec, r); }
    let _ = a2_info;
    s.set_vol(rec, 1);
    s.set_pos(rec, f32::from_bits(v.x as u32), f32::from_bits(v.y as u32), f32::from_bits(v.z as u32));
    s.set_scale(rec, 1.0);
    s.set_zero(rec, 0);
}

// ---- 0x006c41f0: radio station tick ----
pub struct RadioTick { pub last: u32, pub now: u32, pub limit: u32, pub disabled: bool, pub d0: u32, pub d4: u32, pub d8: u32 }
pub trait SeamC41f0: PurgeSeam {
    fn check_active(&mut self, rec: &mut Rec) -> bool;
    fn player_flag(&mut self, rec: &mut Rec) -> Option<bool>; // (flags & 1) of player sub-object
    fn lookup_sound(&mut self, rec: &mut Rec, name: &str) -> u32;
    fn update_signals(&mut self, rec: &mut Rec, flag: bool);
}
pub fn radio_tick<S: SeamC41f0>(s: &mut S, rec: &mut Rec, st: &mut RadioTick, force: bool,
    items: &[PurgeItem], sublists: &[Vec<u32>]) -> bool {
    let mut items_v: Vec<PurgeItem> = items.to_vec();
    let mut subs_v: Vec<Vec<u32>> = sublists.to_vec();
    let mut flag = false;
    if st.last == 0 { st.last = st.now; }
    if st.now.wrapping_sub(st.last) > st.limit {
        if !s.check_active(rec) { flag = true; st.last = st.now; }
    }
    if let Some(f) = s.player_flag(rec) {
        if f { flag = !st.disabled; st.disabled = true; }
    }
    if force { flag = true; }
    if st.d0 & 1 != 0 { st.d4 = (st.d4 & !2) | 1; }
    else if st.d0 & 2 != 0 { st.d4 = (st.d4 & !1) | 2; }
    st.d0 = 0;
    purge_list_impl(s, rec, &mut items_v, &mut subs_v, false);
    if st.d8 == 0 { st.d8 = s.lookup_sound(rec, "AMLRadio"); }
    s.update_signals(rec, flag);
    purge_list_impl(s, rec, &mut items_v, &mut subs_v, false);
    st.d4 = 0;
    true
}

// ---- 0x006dbd30: read save header ----
pub struct HeaderRead { pub file_offset: u32, pub major: u8, pub minor: u8, pub loaded_minor: u8, pub id: [u8; 16], pub id_tail: i32 }
pub trait SeamDbd30 {
    fn read(&mut self, rec: &mut Rec, n: usize) -> Vec<u8>; // empty/short = 0 bytes read modelled by len
    fn seek(&mut self, rec: &mut Rec, off: i32, origin: u8);
    fn read_id_block(&mut self, rec: &mut Rec, n: usize) -> Vec<u8>;
    fn confirm(&mut self, rec: &mut Rec, msg: &str) -> i32;
}
pub fn read_save_header<S: SeamDbd30>(s: &mut S, rec: &mut Rec, magic: &str, state_version: u8, full: bool) -> (i32, HeaderRead) {
    let mut out = HeaderRead { file_offset: 0, major: 0, minor: 0, loaded_minor: 0, id: [0; 16], id_tail: 0 };
    let first = s.read(rec, magic.len());
    if first.is_empty() { return (0, out); }
    let mut header = first;
    if header[0] != 0 {
        if &header[..4.min(header.len())] == b"CON " {
            s.seek(rec, 0xd000, 0);
            out.file_offset = 0xd000;
            header = s.read(rec, magic.len());
        }
        if header.len() < magic.len() || &header[..magic.len()] != magic.as_bytes() { return (0, out); }
    } else {
        s.seek(rec, 0, 0);
    }
    out.major = s.read(rec, 1)[0];
    out.minor = s.read(rec, 1)[0];
    out.loaded_minor = out.minor;
    if state_version >= 0x52 {
        if full {
            let id = s.read_id_block(rec, 0x10); out.id.copy_from_slice(&id[..16]);
            let t = s.read_id_block(rec, 4); out.id_tail = i32::from_le_bytes([t[0], t[1], t[2], t[3]]);
        } else { s.seek(rec, 0x14, 1); }
    }
    if state_version < 0x52 && full { out.id = [0xff; 16]; out.id_tail = -1; }
    let sz = s.read(rec, 4);
    let size = i32::from_le_bytes([sz[0], sz[1], sz[2], sz[3]]);
    if out.major != 0 || (full && out.minor != 0x7d && out.minor < 0x13) {
        let msg = format!("Save game version is {}.{:02} and current version is 0.125", out.major, out.minor);
        if s.confirm(rec, &msg) == 2 { return (-1, out); }
    }
    (size, out)
}

