//! 0x0079b040 combat controller tick.
use crate::Id;

#[derive(Default)]
pub struct CombatState {
    pub byte126: bool,
    pub byte125: bool,
    pub byte_c6: u8,
    pub initialized: bool,
    pub current: Id,
    pub queued: Id,
    pub plan: Id,
    pub current_goal: Id,
    pub planner_data: Id,
    pub combat_thread: Id,
    pub field144: i32,
    pub attacker: Id,
    pub background: Vec<Id>,
}

pub trait CombatHost {
    fn seam_global_enabled(&mut self) -> bool; // global byte 0x00f6f784
    fn attacker(&mut self) -> Id;
    fn actor_proc(&mut self, a: Id) -> Id;
    fn check_f98f0(&mut self) -> bool;
    fn stop_combat(&mut self, a: Id, target: Id);
    fn actor_node(&mut self, a: Id) -> Id;
    fn actor_anim(&mut self, a: Id) -> Id;
    fn proc_fade_state(&mut self, p: Id) -> i32;
    fn actor_sit_sleep(&mut self, a: Id) -> i32;
    fn init_fafe0(&mut self);
    fn actor_is_dying(&mut self, a: Id) -> bool;
    fn actor_is_dead(&mut self, a: Id, b: bool) -> bool;
    fn call_faa90(&mut self);
    fn target(&mut self) -> Id;
    fn actor_is_disabled(&mut self, a: Id) -> bool;
    fn actor_is_deleted(&mut self, a: Id) -> bool;
    fn proc_anim_action(&mut self, p: Id) -> i16;
    fn actor_is_knocked(&mut self, a: Id) -> bool;
    fn actor_is_paralyzed(&mut self, a: Id) -> bool;
    fn combat_fb5500(&mut self);
    fn combat_is_suspended(&mut self) -> bool;
    fn anim_f5c980(&mut self, an: Id) -> bool;
    fn actor_f7490(&mut self, a: Id) -> bool;
    fn check_f989c0(&mut self) -> bool;
    fn proc_failed(&mut self, p: Id) -> bool;
    fn proc_finished(&mut self, p: Id) -> bool;
    fn call_f8530(&mut self, p: Id);
    fn timer_expired(&mut self) -> bool; // 0x0073bc30
    fn timer_set(&mut self, v: f32);
    fn check_f989f0(&mut self) -> bool;
    fn plan_goal(&mut self, p: Id) -> Id;
    fn group_fa45e0(&mut self, this: Id, goal: Id);
    fn plan_fa94d0(&mut self, p: Id, this: Id);
    fn call_f998a0(&mut self);
    fn call_f99dd0(&mut self);
    fn call_f98b30(&mut self, a: Id);
    fn group_fa51f0(&mut self, attacker: Id) -> Id;
    fn proc_before_plan(&mut self, p: Id);
    fn proc_after_plan(&mut self, p: Id);
    fn planner_make(&mut self, this: Id, b: bool) -> Id; // 0x007ab350
    fn planner_fa9c90(&mut self);
    fn call_f98a30(&mut self);
    fn call_f98960(&mut self);
    fn combat_fb2040(&mut self);
    fn proc_update(&mut self, p: Id);
    fn proc_stop(&mut self, p: Id);
    fn proc_delete(&mut self, p: Id);
    fn actor_in_combat(&mut self, a: Id) -> bool;
    fn call_f99410(&mut self);
    fn actor_f34e0(&mut self, a: Id, b1: bool, b2: bool, finished: &mut bool);
}

// 0x0079b040
pub fn combat_tick<H: CombatHost>(s: &mut CombatState, h: &mut H, this: Id) {
    if !h.seam_global_enabled() {
        return;
    }
    if s.byte126 {
        return;
    }
    let actor = h.attacker();
    s.attacker = actor;
    if actor == 0 || h.actor_proc(actor) == 0 {
        return;
    }
    if h.check_f98f0() {
        h.stop_combat(actor, 0);
        return;
    }
    let animation = h.actor_anim(actor);
    if h.actor_node(actor) == 0 || animation == 0 {
        return;
    }
    let proc = h.actor_proc(actor);
    let fade = h.proc_fade_state(proc);
    if fade != 0 && fade != 2 && fade != 1 {
        return;
    }
    if h.actor_sit_sleep(actor) != 0 {
        return;
    }
    if !s.initialized {
        h.init_fafe0();
        s.initialized = true;
    }
    if h.actor_is_dying(actor) {
        return;
    }
    if h.actor_is_dead(actor, false) {
        h.stop_combat(actor, 0);
        return;
    }
    h.call_faa90();
    let opponent = h.target();
    if opponent != 0
        && ((h.actor_is_dead(opponent, false) && !h.actor_is_dying(opponent))
            || h.actor_is_disabled(opponent)
            || h.actor_is_deleted(opponent))
    {
        h.stop_combat(actor, opponent);
        return;
    }
    let action = h.proc_anim_action(proc);
    let recoiling = action == 8 || action == 10;
    if recoiling || h.actor_is_knocked(actor) || h.actor_is_paralyzed(actor) {
        return;
    }
    h.combat_fb5500();
    if s.byte125 {
        return;
    }
    if h.combat_is_suspended() {
        return;
    }
    if h.anim_f5c980(animation) {
        return;
    }
    if h.actor_is_knocked(actor) {
        return;
    }
    if h.actor_f7490(actor) {
        return;
    }
    let mut need_new_plan = false;
    if h.check_f989c0() {
        need_new_plan = true;
        if s.current != 0 && h.proc_failed(s.current) {
            h.call_f8530(s.current);
        }
        if s.queued != 0 && h.proc_failed(s.queued) {
            h.call_f8530(s.queued);
        }
    }
    if h.timer_expired() {
        need_new_plan = true;
    }
    if !need_new_plan && h.check_f989f0() && s.plan != 0 {
        if h.proc_finished(s.plan) {
            let goal = h.plan_goal(s.plan);
            h.group_fa45e0(this, goal);
            need_new_plan = true;
        } else {
            h.plan_fa94d0(s.plan, this);
        }
    }
    if need_new_plan {
        h.call_f998a0();
        h.call_f99dd0();
        let a = h.group_fa51f0(s.attacker);
        h.call_f98b30(a);
        if s.queued != 0 {
            h.proc_before_plan(s.queued);
        }
        if s.current != 0 {
            h.proc_before_plan(s.current);
        }
        s.plan = h.planner_make(this, false);
        s.current_goal = if s.plan != 0 { h.plan_goal(s.plan) } else { 0 };
        h.call_f98a30();
        h.planner_fa9c90();
        s.planner_data = 0;
        h.timer_set(1.0);
        if s.plan != 0 {
            h.plan_fa94d0(s.plan, this);
        } else {
            h.call_f98960();
            s.combat_thread = 0;
        }
        if s.queued != 0 {
            h.proc_after_plan(s.queued);
        }
        if s.current != 0 {
            h.proc_after_plan(s.current);
        }
        h.combat_fb2040();
        h.call_faa90();
    }
    if s.queued != 0 {
        h.proc_update(s.queued);
    }
    if s.current != 0 {
        h.proc_update(s.current);
    }
    if !h.actor_in_combat(actor) {
        return;
    }
    let mut i = 0usize;
    while i < s.background.len() {
        let item = s.background[i];
        h.proc_update(item);
        if h.proc_finished(item) || h.proc_failed(item) {
            if h.proc_failed(item) {
                h.call_f8530(item);
            }
            h.proc_stop(item);
            h.proc_delete(item);
            s.background.remove(i);
            continue; // canon --i then loop ++i
        }
        i += 1;
    }
    h.call_f99410();
    let mut finished = false;
    h.actor_f34e0(actor, s.byte_c6 == 1, false, &mut finished);
    s.field144 = 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Mock {
        enabled: bool,
        dead: std::collections::HashMap<Id, bool>,
        stops: Vec<(Id, Id)>,
        calls: Vec<&'static str>,
    }
    impl CombatHost for Mock {
        fn seam_global_enabled(&mut self) -> bool { self.enabled }
        fn attacker(&mut self) -> Id { 10 }
        fn actor_proc(&mut self, _a: Id) -> Id { 20 }
        fn check_f98f0(&mut self) -> bool { false }
        fn stop_combat(&mut self, a: Id, t: Id) { self.stops.push((a, t)); }
        fn actor_node(&mut self, _a: Id) -> Id { 1 }
        fn actor_anim(&mut self, _a: Id) -> Id { 1 }
        fn proc_fade_state(&mut self, _p: Id) -> i32 { 0 }
        fn actor_sit_sleep(&mut self, _a: Id) -> i32 { 0 }
        fn init_fafe0(&mut self) { self.calls.push("init"); }
        fn actor_is_dying(&mut self, _a: Id) -> bool { false }
        fn actor_is_dead(&mut self, a: Id, _b: bool) -> bool { *self.dead.get(&a).unwrap_or(&false) }
        fn call_faa90(&mut self) { self.calls.push("faa90"); }
        fn target(&mut self) -> Id { 30 }
        fn actor_is_disabled(&mut self, _a: Id) -> bool { false }
        fn actor_is_deleted(&mut self, _a: Id) -> bool { false }
        fn proc_anim_action(&mut self, _p: Id) -> i16 { 0 }
        fn actor_is_knocked(&mut self, _a: Id) -> bool { false }
        fn actor_is_paralyzed(&mut self, _a: Id) -> bool { false }
        fn combat_fb5500(&mut self) { self.calls.push("fb5500"); }
        fn combat_is_suspended(&mut self) -> bool { false }
        fn anim_f5c980(&mut self, _a: Id) -> bool { false }
        fn actor_f7490(&mut self, _a: Id) -> bool { false }
        fn check_f989c0(&mut self) -> bool { false }
        fn proc_failed(&mut self, _p: Id) -> bool { false }
        fn proc_finished(&mut self, _p: Id) -> bool { false }
        fn call_f8530(&mut self, _p: Id) {}
        fn timer_expired(&mut self) -> bool { false }
        fn timer_set(&mut self, _v: f32) {}
        fn check_f989f0(&mut self) -> bool { false }
        fn plan_goal(&mut self, _p: Id) -> Id { 0 }
        fn group_fa45e0(&mut self, _t: Id, _g: Id) {}
        fn plan_fa94d0(&mut self, _p: Id, _t: Id) {}
        fn call_f998a0(&mut self) {}
        fn call_f99dd0(&mut self) {}
        fn call_f98b30(&mut self, _a: Id) {}
        fn group_fa51f0(&mut self, _a: Id) -> Id { 0 }
        fn proc_before_plan(&mut self, _p: Id) {}
        fn proc_after_plan(&mut self, _p: Id) {}
        fn planner_make(&mut self, _t: Id, _b: bool) -> Id { 0 }
        fn planner_fa9c90(&mut self) {}
        fn call_f98a30(&mut self) {}
        fn call_f98960(&mut self) {}
        fn combat_fb2040(&mut self) {}
        fn proc_update(&mut self, _p: Id) {}
        fn proc_stop(&mut self, _p: Id) {}
        fn proc_delete(&mut self, _p: Id) {}
        fn actor_in_combat(&mut self, _a: Id) -> bool { true }
        fn call_f99410(&mut self) { self.calls.push("f99410"); }
        fn actor_f34e0(&mut self, _a: Id, _b1: bool, _b2: bool, _f: &mut bool) { self.calls.push("f34e0"); }
    }

    #[test]
    fn combat_early_return() {
        let mut s = CombatState::default();
        let mut h = Mock::default(); // enabled = false
        combat_tick(&mut s, &mut h, 1);
        assert!(h.calls.is_empty());
        assert!(h.stops.is_empty());
    }

    #[test]
    fn combat_dead_opponent() {
        let mut s = CombatState::default();
        let mut h = Mock::default();
        h.enabled = true;
        h.dead.insert(30, true);
        combat_tick(&mut s, &mut h, 1);
        assert_eq!(h.stops, vec![(10, 30)]);
    }
}
