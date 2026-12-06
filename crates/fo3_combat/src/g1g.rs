//! Group 1G: actor-update sweeps (0x0078e300 budgeted, 0x0078e790 kind-1,
//! 0x0078e570 kind-2) and combat-controller tick (0x0079b4f0).

use crate::Id;

// ---------- shared sweep model ----------
pub struct SweepActor {
    pub id: Id,
    pub flags: u32, // bit21/bit11/bit5 tested as (flags>>n)&1
    pub proc_kind: i32, // -1 = no process
    pub proc_time: f32,
    pub has_unk7f: bool, // 0x0078e300 only
    pub special_state: bool, // 0x0078e570 only
    pub special_mode: u8,
    pub is_special: bool,
    pub can_destroy: bool,
}
pub fn bit(flags: u32, n: u32) -> bool {
    ((flags >> n) as u8 & 1) != 0
}
pub trait SweepHost {
    fn now(&mut self) -> f32; // clock global 0x01079f68 call 0x006e2a90
    fn counter_now(&mut self) -> i64; // performance counter (seam)
    fn budget_ms(&self) -> (i64, i64); // globals 0x0107c07c / 0x0107c040 (seams)
    fn resume_index(&self) -> u32; // global 0x0107c050
    fn set_resume_index(&mut self, v: u32);
    fn proc_start(&mut self, a: Id); // 0x00749fd0 / 0x00764e80 family
    fn proc_can_update(&mut self, a: Id) -> bool;
    fn actor_update(&mut self, a: Id, delta: f32);
    fn actor_refresh(&mut self, a: Id);
    fn global_check(&mut self) -> bool; // free call 0x00516780
    fn actor_post(&mut self, a: Id); // 0x004e6c50
    fn sub_process(&mut self, a: Id, kind: i32); // sub-object call 0x0078ba80(a, kind)
    fn proc_destroy(&mut self, a: Id); // info/process Destroy(1), then pointer cleared by caller logic
    fn actor_kind(&mut self, a: Id) -> i32; // 0x007650b0
    fn update_special(&mut self, a: Id); // info UpdateSpecial (0x0078e570)
    fn actor_can_destroy(&mut self, a: Id) -> bool;
    fn actor_destroy(&mut self, a: Id); // Destroy(1)
    fn threshold(&self) -> f64; // per-sweep global double (seam): 0x00e05630 / 0x00dc8060
}

/// Canon body at 0x0078e300 (budgeted sweep, resume index global, kind==3).
/// Pending list preserves canon order: canon prepends, so the deferred pass runs
/// in reverse accumulation order — modelled by collecting then iterating reversed.
pub fn sweep_budgeted<H: SweepHost>(h: &mut H, actors: &[SweepActor], first: u32, end: u32, delta: f32, force: bool) -> Vec<bool> {
    let mut proc_alive: Vec<bool> = actors.iter().map(|a| a.proc_kind >= 0).collect();
    let deadline = h.counter_now() + {
        let (a, b) = h.budget_ms();
        a * b / 1000
    };
    let finish = end;
    if h.resume_index() == 0 || h.resume_index() >= finish {
        h.set_resume_index(first);
    }
    let now = h.now();
    let mut done = false;
    let mut pending: Vec<usize> = Vec::new();
    let mut i = h.resume_index();
    while i < finish && !done {
        let a = &actors[i as usize];
        if !force && i % 5 == 0 && h.counter_now() >= deadline {
            done = true;
        }
        if a.id != 0 && a.proc_kind >= 0 && !bit(a.flags, 21) {
            if !bit(a.flags, 11) && !bit(a.flags, 5) && a.proc_kind == 3 {
                if a.has_unk7f {
                    let start = a.proc_time;
                    if start == -1.0 {
                        h.proc_start(a.id);
                    } else {
                        let elapsed = now - start;
                        if elapsed >= 1.0 || elapsed < 0.0 || delta != 0.0 {
                            if h.proc_can_update(a.id) {
                                h.actor_update(a.id, delta);
                                if h.global_check() {
                                    h.actor_post(a.id);
                                }
                                h.actor_refresh(a.id);
                            }
                        }
                    }
                } else {
                    h.proc_start(a.id);
                }
            } else {
                pending.push(i as usize);
            }
        }
        i += 1;
        h.set_resume_index(i);
    }
    for &ai in pending.iter().rev() {
        let a = &actors[ai];
        h.sub_process(a.id, 3);
        if bit(a.flags, 11) {
            if proc_alive[ai] {
                h.proc_destroy(a.id);
            }
            proc_alive[ai] = false;
        }
    }
    proc_alive
}

/// Canon body at 0x0078e790 (kind==1 sweep, no budget).
pub fn sweep_kind1<H: SweepHost>(h: &mut H, actors: &[SweepActor], first: u32, end: u32, delta: f32) -> Vec<bool> {
    let mut proc_alive: Vec<bool> = actors.iter().map(|a| a.proc_kind >= 0).collect();
    let mut pending: Vec<usize> = Vec::new();
    let mut i = first;
    while i < end {
        let a = &actors[i as usize];
        i += 1;
        if a.id == 0 || bit(a.flags, 21) {
            continue;
        }
        if !bit(a.flags, 11) && !bit(a.flags, 5) && h.actor_kind(a.id) == 1 {
            let age = a.proc_time;
            let now = h.now();
            h.actor_refresh(a.id);
            if age == -1.0 {
                h.proc_start(a.id);
            } else if (now as f64) - (age as f64) >= h.threshold() || now < age || delta != 0.0 {
                if h.proc_can_update(a.id) {
                    h.actor_update(a.id, delta);
                    if h.global_check() {
                        h.actor_post(a.id);
                    }
                    h.actor_refresh(a.id);
                }
            }
        } else {
            pending.push((i - 1) as usize);
        }
    }
    for &ai in pending.iter().rev() {
        let a = &actors[ai];
        h.sub_process(a.id, 1);
        if h.actor_can_destroy(a.id) {
            h.actor_destroy(a.id);
        } else if bit(a.flags, 11) {
            if proc_alive[ai] {
                h.proc_destroy(a.id);
            }
            proc_alive[ai] = false;
        }
    }
    proc_alive
}

/// Canon body at 0x0078e570 (kind==2 sweep with special-actor path).
pub fn sweep_kind2<H: SweepHost>(h: &mut H, actors: &[SweepActor], first: u32, end: u32, delta: f32) -> Vec<bool> {
    let mut proc_alive: Vec<bool> = actors.iter().map(|a| a.proc_kind >= 0).collect();
    let mut pending: Vec<usize> = Vec::new();
    let mut i = first;
    while i < end {
        let a = &actors[i as usize];
        i += 1;
        if a.id == 0 || bit(a.flags, 21) {
            continue;
        }
        let special = if a.is_special { a.id } else { 0 };
        if !bit(a.flags, 11) && !bit(a.flags, 5) && h.actor_kind(a.id) == 2 {
            if !a.special_state && special != 0 && a.special_mode == 0 {
                h.update_special(a.id);
                continue;
            }
            let age = a.proc_time;
            let now = h.now();
            if age == -1.0 {
                h.proc_start(a.id);
            } else if (now as f64) - (age as f64) >= h.threshold() || now < age || delta != 0.0 {
                if h.proc_can_update(a.id) {
                    h.actor_update(a.id, delta);
                    if h.global_check() {
                        h.actor_post(a.id);
                    }
                    let _ = a.is_special; // canon re-queries IsSpecial with no effect
                }
            }
        } else {
            pending.push((i - 1) as usize);
        }
    }
    for &ai in pending.iter().rev() {
        let a = &actors[ai];
        h.sub_process(a.id, 2);
        if bit(a.flags, 11) {
            if proc_alive[ai] {
                h.proc_destroy(a.id);
            }
            proc_alive[ai] = false;
        }
    }
    proc_alive
}

// ---------- 0x0079b4f0 combat tick ----------
pub struct CombatState2 {
    pub initialized: bool,
    pub elapsed: f32,
    pub state: i32,
    pub target: Id,
    pub actor: Id,
    pub has_action: bool,
    pub has_movement: bool,
    pub action_failed: bool,
    pub movement_failed: bool,
    pub action_finished: bool,
    pub movement_finished: bool,
    pub flee_state: u8,
    pub search_count: i32,
}
pub trait CombatHost {
    fn init_controller(&mut self); // 0x0079afe0
    fn timer_set(&mut self, v: f32);
    fn timer_expired(&mut self) -> bool;
    fn timer_elapsed(&mut self) -> f32;
    fn set_target_from_actor(&mut self, s: &mut CombatState2, t: Id); // 0x00798b30
    fn actor_cell_id(&mut self, a: Id) -> Id; // 0x004ec040
    fn group_target(&mut self, actor: Id) -> Id; // group call 0x007a51f0
    fn clear_procedures(&mut self); // 0x00798960
    fn brain_update(&mut self); // 0x007b5500
    fn brain_fleeing(&mut self) -> bool; // 0x007ac9b0
    fn brain_detected(&mut self) -> bool; // 0x00798410
    fn brain_lost(&mut self) -> bool; // 0x00798440 (negated in canon)
    fn actor_pos(&mut self, a: Id) -> crate::g1d::P3; // 0x004eea80
    fn dist_sq(&self, a: crate::g1d::P3, b: crate::g1d::P3) -> f32; // 0x004c0dc0
    fn detection_range(&self) -> f32; // setting at 0x00f5fb58 (seam)
    fn fail_procedure(&mut self, is_action: bool); // 0x00798530
    fn install_movement(&mut self, kind: i32); // 0x00798920 with new procedure (kinds in MAPPING)
    fn install_action(&mut self, kind: i32); // 0x007988e0
    fn flee_location(&mut self) -> Option<(bool, f64)>; // 0x007b4de0 -> (found, flags&1); distance via dist
    fn move_target_ok(&mut self, target: Id) -> bool; // location build 0x007ab9e0 + check 0x007ae4a0
    fn last_detected_ok(&mut self, target: Id) -> Option<f32>; // group 0x007a2ae0 + check; returns dist from actor
    fn update_movement(&mut self);
    fn update_action(&mut self);
    fn actor_busy_check(&mut self, actor: Id) -> bool; // 0x006f8d80
    fn actor_apply_global(&mut self, actor: Id); // 0x004e8710 with global 0x00db9568
    fn manager_present(&self) -> bool; // global 0x0108c8a8
}
/// Faithful port of 0x0079b4f0.
pub fn combat_tick<H: CombatHost>(h: &mut H, s: &mut CombatState2) {
    if !s.initialized {
        h.init_controller();
        s.initialized = true;
    }
    if s.elapsed < 0.0 {
        h.timer_set(1.0);
        s.elapsed = 0.0;
        if s.target != 0 && h.manager_present() && h.actor_cell_id(s.target) != h.actor_cell_id(s.actor) {
            h.set_target_from_actor(s, 0);
        }
    }
    if h.timer_expired() {
        let mut procedures_finished = false;
        let failed = (s.has_action && s.action_failed) || (s.has_movement && s.movement_failed);
        let finished = (s.has_action && s.action_finished)
            || (s.has_movement && s.movement_finished)
            || (!s.has_action && !s.has_movement);
        if failed {
            if s.has_action && s.action_failed {
                h.fail_procedure(true);
            }
            if s.has_movement && s.movement_failed {
                h.fail_procedure(false);
            }
            h.set_target_from_actor(s, 0);
        } else if finished {
            h.clear_procedures();
            s.state = 0;
            procedures_finished = true;
        }
        if s.target == 0 {
            let t = h.group_target(s.actor);
            h.set_target_from_actor(s, t);
            h.clear_procedures();
            s.state = 0;
        }
        if s.target == 0 {
            return;
        }
        h.brain_update();
        let mut next = 0i32;
        let attacker_loc = h.actor_pos(s.actor);
        let target_loc = h.actor_pos(s.target);
        if h.brain_fleeing() {
            next = 5;
        } else if h.brain_detected() {
            let r = h.detection_range();
            next = if h.dist_sq(attacker_loc, target_loc) < r * r { 1 } else { 2 };
        } else if !h.brain_lost() {
            next = 3;
        } else if s.search_count > 0 {
            next = 4;
        }
        if next != s.state {
            h.clear_procedures();
            let old_flee = s.flee_state;
            s.flee_state = 0;
            match next {
                5 => {
                    if procedures_finished && old_flee != 0 {
                        s.flee_state = 2;
                    } else {
                        let r = h.detection_range() as f64;
                        let distance = h.dist_sq(attacker_loc, target_loc) as f64;
                        if distance < r * r {
                            s.flee_state = 1;
                            if let Some((flagged, _)) = h.flee_location() {
                                h.install_movement(if flagged { 12 } else { 13 });
                            }
                        } else {
                            s.flee_state = 2;
                        }
                    }
                }
                1 => h.install_action(1),
                2 => {
                    if h.move_target_ok(s.target) {
                        h.install_movement(2);
                    }
                }
                3 => {
                    next = 0;
                    if let Some(dist) = h.last_detected_ok(s.target) {
                        if dist > 100.0 {
                            h.install_movement(3);
                            next = 3;
                        }
                    }
                }
                4 => h.install_movement(4),
                _ => {}
            }
            s.state = next;
        }
        if s.has_movement {
            h.update_movement();
        }
        if s.has_action {
            h.update_action();
        }
        if h.actor_busy_check(s.actor) {
            s.elapsed = h.timer_elapsed();
            h.actor_apply_global(s.actor);
        }
        h.timer_set(1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bit_tests() {
        assert!(bit(1 << 21, 21));
        assert!(!bit(1 << 21, 11));
        assert!(bit(1 << 5, 5));
    }
    #[test]
    fn sweep_kind1_pending_for_flagged() {
        struct SH { subs: Vec<(Id, i32)> }
        impl SweepHost for SH {
            fn now(&mut self) -> f32 { 10.0 }
            fn counter_now(&mut self) -> i64 { 0 }
            fn budget_ms(&self) -> (i64, i64) { (0, 0) }
            fn resume_index(&self) -> u32 { 0 }
            fn set_resume_index(&mut self, _v: u32) {}
            fn proc_start(&mut self, _a: Id) {}
            fn proc_can_update(&mut self, _a: Id) -> bool { true }
            fn actor_update(&mut self, _a: Id, _d: f32) {}
            fn actor_refresh(&mut self, _a: Id) {}
            fn global_check(&mut self) -> bool { false }
            fn actor_post(&mut self, _a: Id) {}
            fn sub_process(&mut self, a: Id, k: i32) { self.subs.push((a, k)); }
            fn proc_destroy(&mut self, _a: Id) {}
            fn actor_kind(&mut self, _a: Id) -> i32 { 1 }
            fn update_special(&mut self, _a: Id) {}
            fn actor_can_destroy(&mut self, _a: Id) -> bool { false }
            fn actor_destroy(&mut self, _a: Id) {}
            fn threshold(&self) -> f64 { 1.0 }
        }
        let mut h = SH { subs: vec![] };
        let actors = vec![SweepActor { id: 5, flags: 1 << 11, proc_kind: 0, proc_time: 0.0, has_unk7f: false, special_state: false, special_mode: 0, is_special: false, can_destroy: false }];
        let alive = sweep_kind1(&mut h, &actors, 0, 1, 0.0);
        assert_eq!(h.subs, vec![(5, 1)]);
        assert_eq!(alive, vec![false]); // bit11 path destroys process info
    }
}
