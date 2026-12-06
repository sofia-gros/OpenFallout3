// 0x00783900 resolve-after-load; 0x00782bd0 fast travel.
use crate::Id;
pub trait Host3900 {
    fn pre_resolve(&mut self);
    fn resolve(&mut self, stored: Id) -> Id; // 0 = null
    fn version(&self) -> u32;
    fn change_flags(&self) -> (u32, u32); // (flags, old_flags)
    fn actor_entry(&self, idx: usize) -> Option<Option<Id>>; // None=end, Some(None)=null entry
    fn actor_entry_count(&self) -> usize;
    fn set_entry_actor(&mut self, idx: usize, v: Id);
    fn delete_entry(&mut self, idx: usize);
    fn ref_entry(&self, idx: usize) -> Option<Option<Id>>;
    fn ref_entry_count(&self) -> usize;
    fn set_ref(&mut self, idx: usize, v: Id);
    fn mark_ref(&mut self, id: Id);
    fn controls_resolve(&mut self);
    fn effects_resolve(&mut self);
    fn perk_entries(&self) -> Vec<(Id, u8)>; // includes head node entry first
    fn apply_perk(&mut self, perk: Id, rank: u8);
    fn camera_present(&self) -> bool;
    fn copy_camera_matrix(&mut self);
    fn actor_value(&self, which: u32) -> f32; // 0=current,1=permanent for attr 0x10
    fn health_thresholds(&self) -> (f32, f32); // seam (hi, lo)
    fn play_sound(&mut self, which: u8); // 0=A,1=B; sound id 0x31 in canon
    fn node_present(&self) -> bool;
    fn base_update(&mut self);
    fn process_ready(&self) -> bool;
    fn process_update(&mut self);
}
#[derive(Default)]
pub struct State3900 {
    pub dialogue: Id, pub dialogue2: Id, pub saved598: Id, pub saved588: Id,
    pub actor8e4: Id, pub actor8fc: Id, pub controls: Id,
}
pub fn resolve_after_load<H: Host3900>(h: &mut H, s: &mut State3900) {
    h.pre_resolve();
    let id = h.resolve(s.dialogue);
    s.dialogue = id;
    if h.version() >= 0x12 {
        s.dialogue2 = h.resolve(s.dialogue2);
    }
    if s.saved598 != 0 { s.saved598 = h.resolve(s.saved598); }
    if s.saved588 != 0 { s.saved588 = h.resolve(s.saved588); }
    if s.actor8e4 != 0 { s.actor8e4 = h.resolve(s.actor8e4); }
    if s.actor8fc != 0 { s.actor8fc = h.resolve(s.actor8fc); }
    // actor list: indices shift on delete; walk with explicit prev tracking over live list
    let mut idx = 0usize;
    let mut guard = h.actor_entry_count() * 2 + 4; // FIN: verify against live-list unlink semantics
    loop {
        if guard == 0 { break; } guard -= 1;
        let Some(entry) = h.actor_entry(idx) else { break };
        let mut remove = false;
        match entry {
            Some(a) => {
                let r = if a != 0 { h.resolve(a) } else { 0 };
                h.set_entry_actor(idx, r);
                if r == 0 { h.delete_entry(idx); remove = true; }
            }
            None => { remove = true; }
        }
        if remove {
            // canon: head -> RemoveHead (next index stays 0); else node=prev->next (same idx)
            // both cases: do not advance idx
            if h.actor_entry(idx).is_none() && idx >= h.actor_entry_count() { break; }
        } else { idx += 1; }
        if idx > h.actor_entry_count() { break; }
    }
    for i in 0..h.ref_entry_count() {
        if let Some(Some(r)) = h.ref_entry(i) {
            let v = if r != 0 { h.resolve(r) } else { 0 };
            h.set_ref(i, v);
            if v != 0 { h.mark_ref(v); }
        }
    }
    h.controls_resolve();
    h.effects_resolve();
    for (p, rank) in h.perk_entries() { if p != 0 { h.apply_perk(p, rank); } }
    if h.camera_present() { h.copy_camera_matrix(); }
    let health = h.actor_value(0) / h.actor_value(1);
    let (hi, lo) = h.health_thresholds();
    if health <= hi && health > lo { h.play_sound(0); }
    else if health <= lo { h.play_sound(1); }
    let (flags, old) = h.change_flags();
    if h.node_present() && (flags & 0x8000020) == 0 && (old & 0x8000020) != 0 {
        h.base_update();
        if h.process_ready() { h.process_update(); }
    }
}

pub trait Host2bd0 {
    fn cannot_travel(&self) -> bool;
    fn global_flag_a(&self) -> bool;
    fn pause_call(&mut self);
    fn set_travel_flag(&mut self, v: bool);
    fn set_state_800(&mut self);
    fn reset_meter(&mut self);
    fn misc_prep(&mut self);
    fn player_pos(&self) -> (f32, f32, f32);
    fn path_distance(&mut self, target: Id) -> f32;
    fn travel_speed(&self) -> f32;
    fn timescale(&self) -> f32; // form 0x3a value via host
    fn clock_rate(&self) -> f32;
    fn clock_now(&self) -> f32;
    fn clock_set(&mut self, v: f32);
    fn clock_advance(&mut self, step: f32);
    fn hour_call(&mut self, which: u8); // 0..5 in canon order
    fn weather_advance(&mut self);
    fn target_cell_name(&self, target: Id) -> Option<String>;
    fn show_message(&mut self, msg: &str);
    fn pre_arrive(&mut self, target: Id);
    fn global_flag_b(&self) -> bool;
    fn ui_call(&mut self, which: u8, arg: i32); // 0=on(0),1=off(1) style seam calls in order
    fn arrive(&mut self, target: Id);
    fn post_calls(&mut self);
    fn finish(&mut self);
    fn end(&mut self);
    fn set_arrived_flag(&mut self, v: bool);
}
pub struct State2bd0 { pub hours: i32, pub flag5b8: bool }
pub fn fast_travel<H: Host2bd0>(h: &mut H, s: &mut State2bd0, target: Id) {
    if h.cannot_travel() { return; }
    if h.global_flag_a() { h.pause_call(); }
    h.set_travel_flag(true);
    h.set_state_800();
    h.reset_meter();
    h.misc_prep();
    let _pos = h.player_pos();
    let mut distance = h.path_distance(target);
    if distance == f32::MAX {
        let mut msg = String::from("travel-failed"); // canon: formatted into 1024 buffer
        if let Some(n) = h.target_cell_name(target) { msg.push_str(&n); }
        distance = 0.0;
        h.show_message(&msg);
    }
    let mut duration = distance / h.travel_speed();
    duration /= 3600.0;
    duration *= h.timescale();
    s.hours = duration as i32;
    s.flag5b8 = false;
    h.pre_arrive(target);
    if s.hours != 0 {
        while s.hours > 0 {
            let step = 3600.0 / h.clock_rate();
            let now = h.clock_now();
            h.clock_set(now + step);
            h.clock_advance(step);
            for w in 0..6u8 { h.hour_call(w); }
            s.hours -= 1;
            h.weather_advance();
        }
    } else {
        let step = duration * 3600.0 / h.clock_rate();
        let now = h.clock_now();
        h.clock_set(now + step);
        h.clock_advance(step);
    }
    h.post_calls();
    if h.global_flag_b() { h.ui_call(0, 0); }
    h.set_arrived_flag(true);
    h.arrive(target);
    h.set_arrived_flag(false);
    s.hours = 0;
    if h.global_flag_b() { h.ui_call(1, 1); }
    h.finish();
    h.end();
    h.set_travel_flag(false);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct M3900 { log: Vec<String>, version: u32, entries: Vec<Option<Id>>, resolve_map: std::collections::HashMap<Id, Id>, cur: f32, perm: f32 }
    impl Host3900 for M3900 {
        fn pre_resolve(&mut self) { self.log.push("pre".into()); }
        fn resolve(&mut self, v: Id) -> Id { self.log.push(format!("res{v}")); *self.resolve_map.get(&v).unwrap_or(&v) }
        fn version(&self) -> u32 { self.version }
        fn change_flags(&self) -> (u32, u32) { (0, 0) }
        fn actor_entry(&self, i: usize) -> Option<Option<Id>> { self.entries.get(i).copied() }
        fn actor_entry_count(&self) -> usize { self.entries.len() }
        fn set_entry_actor(&mut self, i: usize, v: Id) { self.entries[i] = Some(v); }
        fn delete_entry(&mut self, i: usize) { self.entries[i] = Some(0); self.log.push("del".into()); }
        fn ref_entry(&self, _i: usize) -> Option<Option<Id>> { None }
        fn ref_entry_count(&self) -> usize { 0 }
        fn set_ref(&mut self, _i: usize, _v: Id) {}
        fn mark_ref(&mut self, _id: Id) {}
        fn controls_resolve(&mut self) {}
        fn effects_resolve(&mut self) {}
        fn perk_entries(&self) -> Vec<(Id, u8)> { vec![] }
        fn apply_perk(&mut self, _p: Id, _r: u8) {}
        fn camera_present(&self) -> bool { false }
        fn copy_camera_matrix(&mut self) {}
        fn actor_value(&self, w: u32) -> f32 { if w == 0 { self.cur } else { self.perm } }
        fn health_thresholds(&self) -> (f32, f32) { (0.75, 0.25) }
        fn play_sound(&mut self, w: u8) { self.log.push(format!("snd{w}")); }
        fn node_present(&self) -> bool { false }
        fn base_update(&mut self) {}
        fn process_ready(&self) -> bool { false }
        fn process_update(&mut self) {}
    }
    #[test]
    fn health_mid_plays_a_and_old_version_skips_dialogue2() {
        let mut m = M3900 { version: 0x11, cur: 5.0, perm: 10.0, ..Default::default() };
        let mut s = State3900 { dialogue: 1, dialogue2: 2, ..Default::default() };
        resolve_after_load(&mut m, &mut s);
        assert!(m.log.contains(&"snd0".to_string()));
        assert!(!m.log.contains(&"res2".to_string())); // version < 0x12
    }
    #[test]
    fn health_low_plays_b() {
        let mut m = M3900 { version: 0x12, cur: 1.0, perm: 10.0, ..Default::default() };
        let mut s = State3900::default();
        resolve_after_load(&mut m, &mut s);
        assert!(m.log.contains(&"snd1".to_string()));
    }
    #[derive(Default)]
    struct M2 { log: Vec<String>, dist: f32, speed: f32, ts: f32, rate: f32, now: f32 }
    impl Host2bd0 for M2 {
        fn cannot_travel(&self) -> bool { false }
        fn global_flag_a(&self) -> bool { false }
        fn pause_call(&mut self) {}
        fn set_travel_flag(&mut self, _v: bool) {}
        fn set_state_800(&mut self) {}
        fn reset_meter(&mut self) {}
        fn misc_prep(&mut self) {}
        fn player_pos(&self) -> (f32, f32, f32) { (0.0, 0.0, 0.0) }
        fn path_distance(&mut self, _t: Id) -> f32 { self.dist }
        fn travel_speed(&self) -> f32 { self.speed }
        fn timescale(&self) -> f32 { self.ts }
        fn clock_rate(&self) -> f32 { self.rate }
        fn clock_now(&self) -> f32 { self.now }
        fn clock_set(&mut self, v: f32) { self.now = v; self.log.push("set".into()); }
        fn clock_advance(&mut self, _s: f32) {}
        fn hour_call(&mut self, w: u8) { self.log.push(format!("h{w}")); }
        fn weather_advance(&mut self) { self.log.push("wx".into()); }
        fn target_cell_name(&self, _t: Id) -> Option<String> { None }
        fn show_message(&mut self, _m: &str) { self.log.push("msg".into()); }
        fn pre_arrive(&mut self, _t: Id) {}
        fn global_flag_b(&self) -> bool { false }
        fn ui_call(&mut self, _w: u8, _a: i32) {}
        fn arrive(&mut self, _t: Id) { self.log.push("arr".into()); }
        fn post_calls(&mut self) {}
        fn finish(&mut self) {}
        fn end(&mut self) {}
        fn set_arrived_flag(&mut self, _v: bool) {}
    }
    #[test]
    fn two_hours_loop() {
        // duration = 9720/1/3600*1 = 2.7 -> hours 2
        let mut m = M2 { dist: 9720.0, speed: 1.0, ts: 1.0, rate: 3600.0, ..Default::default() };
        let mut s = State2bd0 { hours: 0, flag5b8: true };
        fast_travel(&mut m, &mut s, 9);
        assert_eq!(m.log.iter().filter(|x| *x == "wx").count(), 2);
        assert_eq!(m.log.iter().filter(|x| *x == "h0").count(), 2);
        assert_eq!(s.hours, 0);
    }
    #[test]
    fn sentinel_message() {
        let mut m = M2 { dist: f32::MAX, speed: 1.0, ts: 1.0, rate: 3600.0, ..Default::default() };
        let mut s = State2bd0 { hours: 0, flag5b8: true };
        fast_travel(&mut m, &mut s, 9);
        assert!(m.log.contains(&"msg".to_string()));
        assert_eq!(m.log.iter().filter(|x| *x == "wx").count(), 0);
    }
}
