//! 0x007932d0 core detect / update tick.
use crate::Id;

#[derive(Default)]
pub struct CoreState {
    pub timer154: f32,
    pub timer158: f32,
    pub actors: Vec<Id>,
    pub accumulator: f32,
    pub field24: i32,
    pub field10354: i32,
    pub flag1034d: bool,
    pub flag1034f: bool,
    pub flag1034e: bool,
    pub timer10358: f32,
    pub global_b6ac: i32,
    pub global_b6b0: i32,
    pub global_f6e8e4: i32,
    pub global_b6b4: i32,
}

pub trait CoreHost {
    fn mem_ctx_enter(&mut self, size: i32); // RAII ctx 0x2a in canon
    fn seam_dt(&mut self) -> f32; // global 0x01090bac
    fn src_b6ac(&mut self) -> i32;
    fn src_b6b0(&mut self) -> i32;
    fn src_f6e8e4(&mut self) -> i32;
    fn src_b6b4(&mut self) -> i32;
    fn player(&mut self) -> Id;
    fn player_detect_ctx(&mut self) -> Id; // 0x00773110
    fn player_mode(&mut self) -> i32; // 0x007730f0
    fn player_v420(&mut self) -> Id;
    fn actor_v214(&mut self, a: Id) -> i32;
    fn actor_faf20(&mut self, a: Id) -> bool;
    fn actor_f70e0(&mut self, a: Id) -> bool;
    fn actor_proc(&mut self, a: Id) -> Id;
    fn proc_p308(&mut self, p: Id) -> bool;
    fn actor_detect(&mut self, a: Id, detected: &mut bool) -> i32; // 0x007086f0 (0, player, &det, 0,0,0,0)
    fn actor_f73e0(&mut self, a: Id, x: i32) -> bool;
    fn actor_dist(&mut self, a: Id) -> f32; // to player, 0x004edbf0
    fn actor_v22c(&mut self, a: Id, x: i32) -> bool;
    fn actor_unk181(&mut self, a: Id) -> bool;
    fn actor_unk0f8(&mut self, a: Id) -> i32;
    fn detect_check(&mut self, ctx: Id, a: Id, x: i32) -> bool; // 0x004f3990
    fn seam_detect_setting(&mut self) -> f32;
    fn seam_cooldown_reset(&mut self) -> f32;
    fn actor_apply(&mut self, a: Id, subtype: i32); // f38a0 with made object (0, subtype)
    fn call_f27a10(&mut self);
    fn seam_global_flag1(&mut self) -> bool; // global == 1
    fn call_f4b540(&mut self);
    fn call_fbd20(&mut self, v: f32);
    fn seam_base_time(&mut self) -> f32;
    fn inv_entries(&mut self) -> Option<Vec<Id>>;
    fn actor_pkg(&mut self, a: Id) -> Id;
    fn actor_pkg2(&mut self, a: Id) -> Id;
    fn pkg_type(&mut self, p: Id) -> i32;
    fn actor_f650b0(&mut self, a: Id) -> bool;
    fn actor_v428(&mut self, a: Id, x: i32);
    fn actor_f4050(&mut self, a: Id, x: i32);
    fn actor_v25c(&mut self, a: Id); // with seam ptr 0x00e13068
    fn player_extra_add(&mut self, a: Id); // 0x004175f0
    fn inv_list_empty(&mut self) -> bool;
    fn player_extra_clear(&mut self); // 0x0040dd90
    fn call_e300(&mut self, v: f32, b: bool);
    fn call_e570(&mut self, v: f32, b: bool);
    fn call_e790(&mut self, v: f32, b: bool);
    fn call_f905a0(&mut self);
    fn seam_crowded_flag(&mut self) -> bool; // global byte 0x0107a0f2
    fn lock_acquire(&mut self);
    fn lock_release(&mut self);
}

// 0x007932d0
pub fn core_tick<H: CoreHost>(s: &mut CoreState, h: &mut H) {
    h.mem_ctx_enter(0x2a);
    let dt0 = h.seam_dt();
    if s.timer154 >= 0.0 {
        s.timer154 -= dt0;
    }
    if s.timer158 >= 0.0 {
        s.timer158 -= dt0;
    }
    s.global_b6ac = h.src_b6ac();
    s.global_b6b0 = h.src_b6b0();
    s.global_f6e8e4 = h.src_f6e8e4();
    s.global_b6b4 = h.src_b6b4();
    let player = h.player();
    let detect = h.player_detect_ctx();
    let mode = h.player_mode();
    if mode != 0 && s.timer154 <= 0.0 {
        let mut subtype: i32 = 0;
        let mut target: Id = 0;
        let mut detected = false;
        let mut radius: i32 = 350;
        let mut skip_apply = false;
        if mode == 9 {
            subtype = 8;
            target = h.player_v420();
            let mut reject = false;
            if target == 0 {
                reject = true;
            } else if h.actor_v214(target) == 9 {
                reject = true;
            } else if !h.actor_faf20(target) {
                reject = true;
            } else if h.actor_f70e0(target)
                && {
                    let p = h.actor_proc(target);
                    h.proc_p308(p)
                }
                && h.actor_detect(target, &mut detected) <= 0
            {
                reject = true;
            } else if h.actor_f73e0(target, 4) {
                reject = true;
            } else if h.actor_dist(target) > radius as f32 {
                reject = true;
            } else if h.actor_v22c(target, 0) {
                reject = true;
            } else if h.actor_unk0f8(target) != 0 {
                reject = true;
            }
            if reject {
                target = 0;
            }
        } else {
            h.lock_acquire();
            let count = s.actors.len() as i32;
            let mut i: i32 = 0;
            while i < count {
                if target != 0 {
                    break;
                }
                let actor = s.actors[i as usize];
                let mut ok = actor != 0
                    && h.actor_proc(actor) != 0
                    && !h.actor_unk181(actor)
                    && h.actor_v214(actor) != 9
                    && h.actor_faf20(actor)
                    && !h.actor_f70e0(actor)
                    && {
                        let p = h.actor_proc(actor);
                        !h.proc_p308(p)
                    }
                    && h.actor_detect(actor, &mut detected) > 0
                    && !h.actor_f73e0(actor, 4)
                    && h.actor_dist(actor) < radius as f32
                    && !h.actor_v22c(actor, 0)
                    && h.actor_faf20(actor)
                    && h.actor_unk0f8(actor) == 0;
                if ok && (mode == 7 || mode == 5) {
                    if detect == 0 || !h.detect_check(detect, actor, 1) || s.timer158 > 0.0 {
                        ok = false;
                    } else {
                        s.timer158 = h.seam_detect_setting();
                    }
                }
                if ok {
                    target = actor;
                }
                i += 1;
                if i >= count && radius < 1000 && target == 0 {
                    i = 0;
                    radius += 200;
                }
            }
            h.lock_release();
        }
        match mode {
            1 => {
                subtype = 1;
                if target == h.player_v420() {
                    skip_apply = true;
                }
            }
            2 => subtype = 2,
            3 => {
                subtype = 3;
                if target == h.player_v420() {
                    skip_apply = true;
                }
            }
            4 => subtype = 4,
            5 => subtype = 5,
            6 => subtype = 6,
            7 => subtype = 7,
            10 => subtype = 9,
            8 => subtype = 10,
            11 => subtype = 13,
            12 => subtype = 14,
            _ => {}
        }
        if !skip_apply && target != 0 {
            h.actor_apply(target, subtype);
            s.timer154 = h.seam_cooldown_reset();
        }
    }
    h.call_f27a10();
    if h.seam_global_flag1() {
        h.call_f4b540();
    }
    let dt = h.seam_dt();
    let bt = h.seam_base_time();
    h.call_fbd20(bt + dt);
    let fps = (1.0f32 / dt) as i32;
    let temp = s.accumulator + dt;
    let mut selected = true;
    s.field10354 = s.field24;
    s.accumulator = temp;
    if fps < 50 {
        if fps < 10 {
            if temp < 1.0 {
                selected = false;
                s.accumulator = temp + dt;
            } else {
                s.accumulator = 0.0;
            }
        } else if temp < 1.0 {
            selected = false;
            s.accumulator = temp + (1.0f32 - dt) * 0.5;
        } else {
            s.accumulator = 0.0;
        }
    }
    if let Some(entries) = h.inv_entries() {
        let all: Vec<Id> = entries.clone();
        let mut keep: Vec<Id> = Vec::new();
        for &a in &all {
            if a == player {
                continue;
            }
            if h.actor_proc(a) == 0 {
                continue;
            }
            let mut p = h.actor_pkg(a);
            let p2 = h.actor_pkg2(a);
            if p2 != 0 {
                p = p2;
            }
            if p != 0 && (h.pkg_type(p) == 1 || h.pkg_type(p) == 7) {
                if h.actor_f650b0(a) {
                    h.actor_v428(a, 0);
                    h.actor_f4050(a, 0);
                    h.actor_v25c(a);
                }
            } else {
                keep.push(a);
            }
        }
        for &a in &keep {
            h.player_extra_add(a);
        }
        if h.inv_list_empty() {
            h.player_extra_clear();
        }
    }
    if selected {
        let crowded = h.seam_crowded_flag();
        if s.flag1034d && !crowded {
            h.call_e300(0.0, false);
        }
        if s.flag1034f && !crowded {
            h.call_e570(0.0, false);
        }
        if s.flag1034e {
            h.call_e790(0.0, false);
        }
        if s.timer10358 <= 0.0 {
            h.call_f905a0();
        } else {
            s.timer10358 -= dt;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    struct Mock {
        mode: i32,
        v420: Id,
        v214: HashMap<Id, i32>,
        dist: HashMap<Id, f32>,
        applied: Vec<(Id, i32)>,
        dt: f32,
    }
    impl Mock {
        fn new() -> Self {
            Mock { dt: 0.02, ..Default::default() }
        }
    }
    impl CoreHost for Mock {
        fn mem_ctx_enter(&mut self, _s: i32) {}
        fn seam_dt(&mut self) -> f32 { self.dt }
        fn src_b6ac(&mut self) -> i32 { 0 }
        fn src_b6b0(&mut self) -> i32 { 0 }
        fn src_f6e8e4(&mut self) -> i32 { 0 }
        fn src_b6b4(&mut self) -> i32 { 0 }
        fn player(&mut self) -> Id { 999 }
        fn player_detect_ctx(&mut self) -> Id { 0 }
        fn player_mode(&mut self) -> i32 { self.mode }
        fn player_v420(&mut self) -> Id { self.v420 }
        fn actor_v214(&mut self, a: Id) -> i32 { *self.v214.get(&a).unwrap_or(&0) }
        fn actor_faf20(&mut self, _a: Id) -> bool { true }
        fn actor_f70e0(&mut self, _a: Id) -> bool { false }
        fn actor_proc(&mut self, _a: Id) -> Id { 50 }
        fn proc_p308(&mut self, _p: Id) -> bool { false }
        fn actor_detect(&mut self, _a: Id, _d: &mut bool) -> i32 { 1 }
        fn actor_f73e0(&mut self, _a: Id, _x: i32) -> bool { false }
        fn actor_dist(&mut self, a: Id) -> f32 { *self.dist.get(&a).unwrap_or(&0.0) }
        fn actor_v22c(&mut self, _a: Id, _x: i32) -> bool { false }
        fn actor_unk181(&mut self, _a: Id) -> bool { false }
        fn actor_unk0f8(&mut self, _a: Id) -> i32 { 0 }
        fn detect_check(&mut self, _c: Id, _a: Id, _x: i32) -> bool { true }
        fn seam_detect_setting(&mut self) -> f32 { 3.0 }
        fn seam_cooldown_reset(&mut self) -> f32 { 5.0 }
        fn actor_apply(&mut self, a: Id, st: i32) { self.applied.push((a, st)); }
        fn call_f27a10(&mut self) {}
        fn seam_global_flag1(&mut self) -> bool { false }
        fn call_f4b540(&mut self) {}
        fn call_fbd20(&mut self, _v: f32) {}
        fn seam_base_time(&mut self) -> f32 { 0.0 }
        fn inv_entries(&mut self) -> Option<Vec<Id>> { None }
        fn actor_pkg(&mut self, _a: Id) -> Id { 0 }
        fn actor_pkg2(&mut self, _a: Id) -> Id { 0 }
        fn pkg_type(&mut self, _p: Id) -> i32 { 0 }
        fn actor_f650b0(&mut self, _a: Id) -> bool { false }
        fn actor_v428(&mut self, _a: Id, _x: i32) {}
        fn actor_f4050(&mut self, _a: Id, _x: i32) {}
        fn actor_v25c(&mut self, _a: Id) {}
        fn player_extra_add(&mut self, _a: Id) {}
        fn inv_list_empty(&mut self) -> bool { false }
        fn player_extra_clear(&mut self) {}
        fn call_e300(&mut self, _v: f32, _b: bool) {}
        fn call_e570(&mut self, _v: f32, _b: bool) {}
        fn call_e790(&mut self, _v: f32, _b: bool) {}
        fn call_f905a0(&mut self) {}
        fn seam_crowded_flag(&mut self) -> bool { false }
        fn lock_acquire(&mut self) {}
        fn lock_release(&mut self) {}
    }

    #[test]
    fn detect_mode9_reject() {
        let mut s = CoreState::default();
        let mut h = Mock::new();
        h.mode = 9;
        h.v420 = 42;
        h.v214.insert(42, 9);
        core_tick(&mut s, &mut h);
        assert!(h.applied.is_empty());
    }

    #[test]
    fn detect_radius_escalation() {
        let mut s = CoreState { actors: vec![42], ..Default::default() };
        let mut h = Mock::new();
        h.mode = 2;
        h.dist.insert(42, 400.0); // > 350 first sweep, < 550 second
        core_tick(&mut s, &mut h);
        assert_eq!(h.applied, vec![(42, 2)]);
        assert_eq!(s.timer154, 5.0);
    }
}
