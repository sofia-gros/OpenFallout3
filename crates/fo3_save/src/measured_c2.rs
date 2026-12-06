//! Module C2: 006c35e0, 006c8e30, 006c3bb0.
use crate::measured_c::{purge_list_impl, PurgeItem, PurgeSeam};
use crate::Rec;

// ---- 0x006c35e0: resolve loaded dialogue records ----
pub struct OwnerRec { pub id: u32, pub resolved: bool }
pub trait SeamC35e0 {
    fn resolve(&mut self, rec: &mut Rec, id: u32) -> bool;
    fn values_load(&mut self, rec: &mut Rec, id: u32);
    fn values_clear(&mut self, rec: &mut Rec, id: u32);
    fn free(&mut self, rec: &mut Rec, id: u32);
    fn find_owner(&mut self, rec: &mut Rec, key: u32) -> u32;
    fn version(&mut self, rec: &mut Rec) -> u8;
}
pub fn resolve_records<S: SeamC35e0>(s: &mut S, rec: &mut Rec,
    records: &mut Vec<Option<OwnerRec>>, owners: &mut Vec<Option<OwnerRec>>,
    refs: &mut Vec<Option<u32>>, holder1: Option<u32>, holder2: Option<u32>) -> (Option<u32>, Option<u32>) {
    for r in records.iter_mut() {
        if let Some(x) = r { x.resolved = s.resolve(rec, x.id); }
    }
    // owner list: unlink invalid (prev-remove / head-remove modelled by retain with seam calls)
    let mut i = 0;
    while i < owners.len() {
        let valid = match &owners[i] {
            None => break, // empty sentinel stops the loop
            Some(o) => {
                let res = if o.id != 0 { s.resolve(rec, o.id) } else { false };
                s.values_load(rec, o.id);
                if res { true } else { s.values_clear(rec, o.id); s.free(rec, o.id); false }
            }
        };
        if valid { i += 1; } else { owners.remove(i); }
    }
    let mut i = 0;
    while i < records.len() {
        let valid = match &records[i] { None => break, Some(o) => o.resolved };
        if valid { i += 1; } else {
            if let Some(o) = &records[i] { s.free(rec, o.id); }
            records.remove(i);
        }
    }
    let h1 = holder1.map(|k| s.find_owner(rec, k));
    let h2 = holder2.map(|k| s.find_owner(rec, k));
    if s.version(rec) < 10 { return (h1, h2); }
    let mut i = 0;
    while i < refs.len() {
        let valid = match refs[i] { None => break, Some(id) => s.resolve(rec, id) };
        if valid { i += 1; } else { refs.remove(i); }
    }
    (h1, h2)
}

// ---- 0x006c8e30: build topic list ----
pub struct TopicSrc { pub id: u32, pub flags: u8, pub info: Option<u32> }
pub trait SeamC8e30 {
    fn actor_check(&mut self, rec: &mut Rec) -> bool;
    fn saved_topic(&mut self, rec: &mut Rec) -> Option<u32>;
    fn select_first(&mut self, rec: &mut Rec, t: u32) -> bool;
    fn list_contains(&mut self, rec: &mut Rec, t: u32) -> bool;
    fn list_append(&mut self, rec: &mut Rec, t: u32);
    fn pick_info(&mut self, rec: &mut Rec, topic: u32) -> Option<u32>;
    fn quest_of(&mut self, rec: &mut Rec, info: u32) -> u32;
    fn new_topic(&mut self, rec: &mut Rec, quest: u32, topic: u32, info: u32) -> u32;
    fn release_topic(&mut self, rec: &mut Rec, t: u32);
    fn topic_flag2(&mut self, rec: &mut Rec, t: u32) -> bool;
    fn store_saved(&mut self, rec: &mut Rec, t: u32);
    fn mark_changed(&mut self, rec: &mut Rec, flags: u32);
    fn sort_list(&mut self, rec: &mut Rec);
}
pub fn build_topic_list<S: SeamC8e30>(s: &mut S, rec: &mut Rec, topics: &[TopicSrc], greetings: bool, is_choice: bool) {
    let mut added = false;
    for t in topics {
        let is_greeting = t.id == 0xfd || t.id == 0x118;
        if greetings { if !is_greeting { continue; } } else if is_greeting { continue; }
        if t.flags & 1 != 0 && !s.actor_check(rec) {
            if let Some(saved) = s.saved_topic(rec) {
                if !added {
                    if s.select_first(rec, saved) {
                        if !s.list_contains(rec, saved) { s.list_append(rec, saved); }
                    }
                    added = true;
                }
            }
        }
        let info = match s.pick_info(rec, t.id) { None => continue, Some(i) => i };
        let quest = s.quest_of(rec, info);
        let mut save_topic = false;
        let mut create = true;
        if t.flags & 1 != 0 {
            if !added && !s.actor_check(rec) { save_topic = true; } else { create = false; }
        }
        let mut menu_topic: Option<u32> = None;
        if create { menu_topic = Some(s.new_topic(rec, quest, t.id, info)); }
        if create && menu_topic.map(|m| s.select_first(rec, m)).unwrap_or(false) && !s.list_contains(rec, menu_topic.unwrap()) {
            s.list_append(rec, menu_topic.unwrap());
        } else if let Some(m) = menu_topic { s.release_topic(rec, m); menu_topic = None; }
        if save_topic {
            if let Some(m) = menu_topic {
                if !s.topic_flag2(rec, m) { s.store_saved(rec, m); s.mark_changed(rec, 0x80000000); }
            }
        }
    }
    if !is_choice { s.sort_list(rec); }
}

// ---- 0x006c3bb0: enable/disable a radio station listener ----
pub struct Station { pub id: u32, pub flags: u32, pub unk0c: i32 }
pub trait SeamC3bb0: PurgeSeam {
    fn find_entry(&mut self, rec: &mut Rec, rf: u32) -> Option<usize>;
    fn find_station(&mut self, rec: &mut Rec, key: u32) -> Option<usize>;
    fn create_station(&mut self, rec: &mut Rec, rf: u32) -> Option<usize>;
    fn create_entry(&mut self, rec: &mut Rec) -> usize;
    fn prepend_main(&mut self, rec: &mut Rec, entry: usize);
    fn prepend_station(&mut self, rec: &mut Rec, station: usize, entry: usize);
    fn timer_stop(&mut self, rec: &mut Rec, entry: usize, which: u8);
    fn timer_reset(&mut self, rec: &mut Rec, entry: usize, which: u8);
    fn clock(&mut self, rec: &mut Rec) -> i32;
}
pub struct EntryState { pub active: bool, pub owner: u32 }
pub fn set_listener<S: SeamC3bb0>(s: &mut S, rec: &mut Rec, disabled: bool,
    rf: Option<(u8, Option<u32>)>, entries: &mut Vec<EntryState>, stations: &mut Vec<Station>,
    main_items: &[PurgeItem], station_lists: &[Vec<u32>], enable: bool) {
    if disabled { return; }
    let mut entry = rf.and_then(|_| s.find_entry(rec, 0));
    if let Some(e) = entry {
        if enable == entries[e].active { return; }
    }
    let (ty, key) = match rf { None => return, Some(v) => v };
    if ty != 0x15 { return; }
    let key = match key { None => return, Some(k) => k };
    let station = s.find_station(rec, key);
    if enable {
        let station = match station { Some(x) => x, None => match s.create_station(rec, 0) { None => return, Some(x) => x } };
        let (e, added) = match entry { Some(e) => (e, false), None => (s.create_entry(rec), true) };
        entries[e].active = true;
        if added { s.prepend_main(rec, e); }
        s.prepend_station(rec, station, e);
        stations[station].flags |= 1;
        if (stations[station].flags >> 8) & 1 == 1 {
            stations[station].unk0c = s.clock(rec) + 50;
            stations[station].flags &= !0x100;
        }
        return;
    }
    let e = match entry { None => return, Some(e) => e };
    s.timer_stop(rec, e, 0); s.timer_reset(rec, e, 0);
    s.timer_stop(rec, e, 1); s.timer_reset(rec, e, 1);
    entries[e].active = false;
    let mut mi: Vec<PurgeItem> = main_items.to_vec();
    let mut sl: Vec<Vec<u32>> = station_lists.to_vec();
    purge_list_impl(s, rec, &mut mi, &mut sl, true);
}
