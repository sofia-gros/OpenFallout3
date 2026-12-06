//! Group 1H: perception sweep (0x0078c170), actor/process sweep (0x00792c80),
//! package-user search (0x007901b0), dialogue-partner search (0x00793ba0),
//! interaction trigger (0x00788130), hand/equipment refresh (0x0079a1e0).

use crate::Id;

// ---------- 0x0078c170 ----------
pub trait PercepHost {
    fn player(&self) -> Id; // global 0x0107a104
    fn set_player_field584(&mut self, v: i32);
    fn ref_v100(&mut self, r: Id) -> bool;
    fn ref_field_b4(&self, r: Id) -> Id;
    fn ref_v1d0(&mut self, r: Id) -> bool;
    fn ref_distance(&mut self, r: Id) -> f32; // 0x004edbf0(player,0,0)
    fn manager_busy(&mut self) -> bool; // manager 0x01079ca4 call 0x008257f0
    fn ref_value_x(&mut self, r: Id) -> f32; // virtual +0x2b4
    fn ref_field_fc(&self, r: Id) -> i32;
    fn ref_blocked0(&mut self, r: Id) -> bool; // virtual +0x22c(0)
    fn player_forget(&mut self, r: Id); // 0x0077a250
    fn ref_touch_b8(&mut self, r: Id); // virtual +0x2b8
    fn sense_level(&mut self) -> f32; // sense object 0x01075974 call 0x00617c50(1)
    fn random_range(&mut self, a: f32, b: f32) -> f32; // free call 0x0044a330
    fn ref_set_timer(&mut self, r: Id, t: f32); // virtual +0x2b0
    fn ref_sub_v20(&mut self, r: Id) -> bool; // sub-object +0x1C -> +0x30 virtual +0x20
    fn ref_proc_v70(&mut self, r: Id) -> bool; // process +0x60 virtual +0x70(r)
    fn ref_field_f8(&self, r: Id) -> i32;
    fn player_detect(&mut self, r: Id, b2: &mut u8, c: i32, b1: &mut u8) -> i32; // 0x007086f0(1,r,&b2,c,0,0,&b1)
    fn ref_check_a(&mut self, r: Id, out: &mut i32) -> bool; // 0x00710630(player,0,&out,0)
    fn ref_check_b(&mut self, r: Id) -> bool; // 0x00703950(player)
    fn ref_sub90_ready(&mut self, r: Id) -> bool; // sub +0x90 call 0x00450a10
    fn ref_busy6(&mut self, r: Id) -> bool; // 0x006f73e0(6)
    fn dist_threshold(&self) -> f32; // setting 0x00f5ec94 (seam)
    fn list_add(&mut self, r: Id); // global list 0x0107c0a0 call 0x0078bd90
    fn detect_threshold(&self) -> f32; // setting 0x00f62288 (seam)
    fn player_engage(&mut self, r: Id, flag: bool, mode: i32); // 0x0077a0e0
    fn player_finish(&mut self); // 0x007794b0
    fn limit_factor(&self) -> f32; // global 0x01090bac (seam)
}
/// Faithful port of 0x0078c170.
pub fn perception_sweep<H: PercepHost>(h: &mut H, refs: &[Id], begin: u32) {
    let count = refs.len() as u32;
    let mut limit = count as f32 * h.limit_factor();
    if !(limit < 5.0) {
        limit = 5.0;
    }
    let player = h.player();
    if count == 0 {
        h.set_player_field584(0);
    }
    let mut i = begin;
    while i < count {
        let r = refs[i as usize];
        i += 1;
        if r == 0 || !h.ref_v100(r) || h.ref_field_b4(r) == 0 || !h.ref_v1d0(r) {
            continue;
        }
        let distance = h.ref_distance(r);
        if r == player {
            continue;
        }
        if h.manager_busy() {
            continue;
        }
        let x = h.ref_value_x(r);
        if i - 1 == 0 {
            h.set_player_field584(0);
        }
        if x < 0.0 {
            if h.ref_field_fc(r) == 3 || h.ref_blocked0(r) {
                h.player_forget(r);
                h.ref_touch_b8(r);
                continue;
            }
            if !(h.sense_level() <= 0.0) {
                continue;
            }
            let t = h.random_range(0.0, limit);
            h.ref_set_timer(r, t);
            if h.ref_sub_v20(r) {
                continue;
            }
            if !h.ref_proc_v70(r) {
                continue;
            }
            let c = h.ref_field_f8(r);
            let mut b2 = 0u8;
            let mut b1 = 0u8;
            let v = h.player_detect(r, &mut b2, c, &mut b1);
            let mut out = 0i32;
            let mut flag = false;
            if h.ref_check_a(r, &mut out) || h.ref_check_b(r) {
                flag = true;
            } else if out == 0 || out == 1 {
                if h.ref_sub90_ready(r) && !h.ref_busy6(r) {
                    flag = true;
                }
            }
            if distance < h.dist_threshold() {
                h.list_add(r);
            }
            if (v as f32) > h.detect_threshold() {
                h.player_engage(r, flag, 0);
            } else if b1 == 0 && b2 == 0 {
                h.player_forget(r);
            } else {
                h.player_engage(r, flag, 1);
            }
            continue;
        }
        h.ref_touch_b8(r);
    }
    h.player_finish();
}

// ---------- 0x00792c80 ----------
pub trait Sweep2Host {
    fn clear_globals(&mut self); // global byte 0x0107b565 = 0; processed counter &= 0
    fn actor_kind0(&mut self, a: Id) -> i32; // 0x007650b0
    fn actor_v100(&mut self, a: Id) -> bool;
    fn actor_special_check(&mut self, a: Id) -> bool; // 0x007019e0
    fn proc_call24(&mut self, a: Id); // proc call p024(a, 0); sets proc byte +0x2BF
    fn actor_v25c(&mut self, a: Id, delta: f32);
    fn player_check(&mut self) -> bool; // player call 0x0076c8e0
    fn actor_apply_a(&mut self, a: Id); // 0x006fbd90(2.0)
    fn actor_apply_b(&mut self, a: Id); // 0x006fbe50(2.0)
    fn extra_inventory(&mut self, a: Id) -> Option<Vec<Id>>; // extra chain -> inventory list items
    fn item_package(&mut self, f: Id) -> (i32, bool); // package via 0x006f5580 / extra override; (type, present)
    fn item_proc_time_reset(&mut self, f: Id); // proc->time = now - 1.0
    fn extra_add(&mut self, a: Id, f: Id); // extra call 0x004175f0
    fn inv_list_empty_check(&mut self, a: Id) -> bool; // list call 0x00645c20
    fn extra_clear_inv(&mut self, a: Id); // extra call 0x0040dd90
    fn deferred_process(&mut self, a: Id); // free call 0x0078ec70(a) for bit11 actors
    fn final_sweep(&mut self); // free call at 0x007923d0 with global factor
    fn player_id(&self) -> Id; // global 0x0107a104
    fn processed_inc(&mut self);
}
pub struct Sweep2Actor {
    pub id: Id,
    pub flags: u32,
    pub has_proc: bool,
}
/// Faithful port of 0x00792c80.
pub fn sweep_actors2<H: Sweep2Host>(h: &mut H, actors: &[Sweep2Actor], first: u32, delta: f32) {
    h.clear_globals();
    let mut i = first;
    while (i as usize) < actors.len() {
        let a = &actors[i as usize];
        i += 1;
        if a.id == 0 || crate::g1g::bit(a.flags, 21) {
            continue;
        }
        if !crate::g1g::bit(a.flags, 5) && !crate::g1g::bit(a.flags, 11) && a.has_proc && h.actor_kind0(a.id) == 0 {
            let mut act = 0 as Id;
            let mut more = true;
            if h.actor_v100(a.id) {
                h.processed_inc();
                act = a.id;
                if h.actor_special_check(a.id) {
                    h.proc_call24(a.id);
                    more = false;
                }
            }
            if more {
                h.actor_v25c(a.id, delta);
            }
            if act != 0 && h.player_check() {
                h.actor_apply_a(act);
                h.actor_apply_b(act);
            }
            if !more {
                continue;
            }
            if let Some(items) = h.extra_inventory(a.id) {
                let mut keep: Vec<Id> = Vec::new();
                for f in &items {
                    if *f == h.player_id() {
                        continue;
                    }
                    // canon skips forms without a process; modelled in item_package presence
                    let (ty, present) = h.item_package(*f);
                    if !present {
                        continue;
                    }
                    if ty == 1 || ty == 7 {
                        if h.actor_kind0(*f) != 0 {
                            h.item_proc_time_reset(*f);
                        }
                    } else {
                        keep.push(*f);
                    }
                }
                for f in &keep {
                    h.extra_add(a.id, *f);
                }
                if h.inv_list_empty_check(a.id) {
                    h.extra_clear_inv(a.id);
                }
            }
        } else if crate::g1g::bit(a.flags, 11) {
            h.deferred_process(a.id);
        }
    }
    h.final_sweep();
}

