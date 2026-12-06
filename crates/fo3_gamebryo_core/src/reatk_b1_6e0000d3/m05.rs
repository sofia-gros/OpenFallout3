//! 0x006f8060 (combat-end cleanup for a paired target).
use std::collections::HashMap;

#[derive(Clone, Default)]
pub struct ActorRec {
    pub type_tag: u32,
    pub proc_id: u32, // 0 = none
    pub link: Option<u32>,
    pub link_actor: u32,
    pub field_08c_tag: Option<u32>,
    pub field_080_flag: bool,
    pub first: u32,
    pub second: u32,
    pub virt100: bool,
}

#[derive(Clone, Default)]
pub struct ProcRec {
    pub virt208: u32,
    pub virt228: u32,
    pub virt66c: u32,
    pub virt14c: bool,
    pub virt148: Option<u32>,
}

pub trait CombatSeam {
    fn global_check(&mut self) -> bool;
    fn player(&mut self) -> u32;
    fn player_field_1c4(&mut self) -> u32;
    fn set_player_field_1c4(&mut self, v: u32);
    fn actor(&mut self, id: u32) -> ActorRec;
    fn proc_rec(&mut self, id: u32) -> ProcRec;
    fn clear_field040(&mut self, actor: u32);
    fn link_clear_field040(&mut self, link: u32);
    fn link_remove_a(&mut self, link: u32);
    fn link_remove_b(&mut self, link: u32);
    fn call_7eb080(&mut self, actor: u32) -> u32;
    fn call_7eb090(&mut self, actor: u32) -> u32;
    fn call_7eb0d0(&mut self, actor: u32);
    fn call_5a3cc0(&mut self, actor: u32) -> bool;
    fn queue_748fd0(&mut self, actor: u32);
    fn set_field078(&mut self, actor: u32, v: u32);
    fn set_06c(&mut self, actor: u32, v: f32);
    fn virt274(&mut self, actor: u32, v: i32) -> bool;
    fn virt1e4(&mut self, actor: u32) -> bool;
    fn virt214(&mut self, actor: u32) -> i32;
    fn call_766020(&mut self, actor: u32) -> u32;
    fn call_766ef0(&mut self, actor: u32) -> bool;
    fn call_6f6c70(&mut self) -> i32;
    fn virt3e4(&mut self, actor: u32, value: u32, aux: i32);
    // process verbs (process id, ...)
    fn p_virt248(&mut self, p: u32, v: i32);
    fn p_virt208(&mut self, p: u32) -> u32;
    fn p_virt228(&mut self, p: u32) -> u32;
    fn p_virt210(&mut self, p: u32);
    fn p_virt61c(&mut self, p: u32, actor: u32);
    fn p_virt648(&mut self, p: u32, v: i32);
    fn p_virt370(&mut self, p: u32, v: i32);
    fn p_virt2e8(&mut self, p: u32, v: i32);
    fn p_virt708(&mut self, p: u32, actor: u32);
    fn p_virt710(&mut self, p: u32, v: i32);
    fn p_virt60c(&mut self, p: u32, v: i32);
    fn p_virt66c(&mut self, p: u32, v: i32) -> u32;
    fn p_virt14c(&mut self, p: u32) -> bool;
    fn p_virt148(&mut self, p: u32) -> Option<u32>;
}

/// 0x006f8060
pub fn end_combat(this_id: u32, fx: &mut dyn CombatSeam) {
    let this_rec = fx.actor(this_id);
    let proc_id = this_rec.proc_id;
    if proc_id == 0 || fx.global_check() {
        return;
    }
    let mut update_combat = true;
    let mut keep_second = true;
    fx.clear_field040(this_id);
    fx.p_virt248(proc_id, 0);
    let mut target = fx.p_virt208(proc_id);
    if target == 0 || fx.actor(target).type_tag != 0x1c {
        update_combat = false;
        target = fx.p_virt228(proc_id);
    }
    if target != 0 && fx.actor(target).type_tag == 0x1c {
        let trec = fx.actor(target);
        if target == fx.player_field_1c4() {
            fx.set_player_field_1c4(0);
        }
        let first = fx.call_7eb080(target);
        let second = fx.call_7eb090(target);
        if let Some(link) = trec.link {
            fx.link_clear_field040(link);
            fx.link_clear_field040(link);
            fx.link_remove_a(link);
            fx.link_remove_b(link);
        }
        if first != second && update_combat {
            let other = if this_id == first { second } else { first };
            if trec.field_08c_tag == Some(0xef) {
                let op = fx.actor(other).proc_id;
                if op != 0 && fx.p_virt208(op) == target {
                    fx.p_virt210(proc_id);
                    return;
                }
            } else if second != 0 {
                let sp = fx.actor(second).proc_id;
                if sp == 0 || fx.p_virt208(sp) != target {
                    keep_second = false;
                }
            }
        }
        if trec.field_080_flag {
            fx.call_7eb0d0(target);
        }
        if first != 0 && fx.actor(first).virt100 {
            fx.queue_748fd0(first);
            fx.set_field078(first, 1);
        }
        if second != 0 && fx.actor(second).virt100 {
            fx.queue_748fd0(second);
            fx.set_field078(second, 1);
        }
        let _ = fx.call_5a3cc0(target);
        if first != 0 && fx.actor(first).proc_id != 0 {
            let fp = fx.actor(first).proc_id;
            fx.p_virt648(fp, 1);
            fx.p_virt61c(fp, second);
            fx.set_06c(first, 1.0);
            fx.p_virt370(fp, 0);
            fx.p_virt2e8(fp, 0);
            if update_combat {
                fx.p_virt210(fp);
            } else {
                fx.p_virt708(fp, first);
            }
            if !fx.virt274(first, 1) {
                fx.p_virt710(proc_id, 0);
                if fx.virt1e4(first) {
                    let v = fx.virt214(first);
                    if v == 0 || v == 9 || v == 4 {
                        fx.p_virt60c(fp, 0x800);
                        fx.p_virt710(fp, 0);
                    }
                }
            }
        }
        if keep_second && second != 0 && first != second && second != fx.player() && fx.actor(second).proc_id != 0 {
            let sp = fx.actor(second).proc_id;
            if !fx.call_5a3cc0(target) {
                fx.p_virt648(sp, 1);
            }
            if !fx.call_5a3cc0(target) {
                fx.p_virt61c(sp, first);
                fx.set_06c(second, 1.0);
            }
            fx.p_virt370(sp, 0);
            fx.p_virt2e8(sp, 0);
            if update_combat {
                if fx.call_766020(second) == target {
                    fx.p_virt210(sp);
                }
            } else {
                let current = fx.p_virt208(sp);
                if fx.call_766ef0(second) && !fx.call_5a3cc0(target) {
                    if current != 0 && fx.actor(current).type_tag == 0x1c {
                        fx.p_virt210(sp);
                    } else {
                        fx.p_virt708(sp, second);
                    }
                }
            }
            if !fx.virt274(second, 1) {
                if fx.virt1e4(second) {
                    let v = fx.virt214(second);
                    if v == 0 || v == 9 || v == 4 {
                        fx.p_virt60c(sp, 0x800);
                        fx.p_virt710(sp, 0);
                    }
                }
            }
        }
    } else if proc_id != 0 {
        let pick = fx.p_virt66c(proc_id, 4);
        fx.p_virt648(proc_id, 1);
        fx.p_virt61c(proc_id, pick);
        fx.set_06c(this_id, 1.0);
        fx.p_virt710(proc_id, 0);
    }
    if proc_id != 0 && !fx.p_virt14c(proc_id) && fx.p_virt148(proc_id).is_some() {
        let value = fx.p_virt148(proc_id).unwrap_or(0);
        let aux = fx.call_6f6c70();
        fx.virt3e4(this_id, value, aux);
    }
}

/// Recording world used by the trace tests.
#[derive(Default)]
pub struct CombatFx {
    pub actors: HashMap<u32, ActorRec>,
    pub procs: HashMap<u32, ProcRec>,
    pub player_field_1c4: u32,
    pub player_id: u32,
    pub global: bool,
    pub log: Vec<String>,
}

impl CombatSeam for CombatFx {
    fn global_check(&mut self) -> bool { self.global }
    fn player(&mut self) -> u32 { self.player_id }
    fn player_field_1c4(&mut self) -> u32 { self.player_field_1c4 }
    fn set_player_field_1c4(&mut self, v: u32) { self.player_field_1c4 = v; }
    fn actor(&mut self, id: u32) -> ActorRec { self.actors.get(&id).cloned().unwrap_or_default() }
    fn proc_rec(&mut self, id: u32) -> ProcRec { self.procs.get(&id).cloned().unwrap_or_default() }
    fn clear_field040(&mut self, actor: u32) { self.log.push(format!("clear040:{actor}")); }
    fn link_clear_field040(&mut self, link: u32) { self.log.push(format!("linkclear:{link}")); }
    fn link_remove_a(&mut self, link: u32) { self.log.push(format!("linkremovea:{link}")); }
    fn link_remove_b(&mut self, link: u32) { self.log.push(format!("linkremoveb:{link}")); }
    fn call_7eb080(&mut self, actor: u32) -> u32 { self.actor(actor).first }
    fn call_7eb090(&mut self, actor: u32) -> u32 { self.actor(actor).second }
    fn call_7eb0d0(&mut self, actor: u32) { self.log.push(format!("call7eb0d0:{actor}")); }
    fn call_5a3cc0(&mut self, _actor: u32) -> bool { false }
    fn queue_748fd0(&mut self, actor: u32) { self.log.push(format!("queue748fd0:{actor}")); }
    fn set_field078(&mut self, actor: u32, v: u32) { self.log.push(format!("set078:{actor}:{v}")); }
    fn set_06c(&mut self, actor: u32, _v: f32) { self.log.push(format!("set06c:{actor}")); }
    fn virt274(&mut self, _actor: u32, _v: i32) -> bool { true }
    fn virt1e4(&mut self, _actor: u32) -> bool { false }
    fn virt214(&mut self, _actor: u32) -> i32 { 0 }
    fn call_766020(&mut self, _actor: u32) -> u32 { 0 }
    fn call_766ef0(&mut self, _actor: u32) -> bool { false }
    fn call_6f6c70(&mut self) -> i32 { 0 }
    fn virt3e4(&mut self, actor: u32, value: u32, aux: i32) { self.log.push(format!("virt3e4:{actor}:{value}:{aux}")); }
    fn p_virt248(&mut self, p: u32, v: i32) { self.log.push(format!("p{p}.virt248:{v}")); }
    fn p_virt208(&mut self, p: u32) -> u32 { self.proc_rec(p).virt208 }
    fn p_virt228(&mut self, p: u32) -> u32 { self.proc_rec(p).virt228 }
    fn p_virt210(&mut self, p: u32) { self.log.push(format!("p{p}.virt210")); }
    fn p_virt61c(&mut self, p: u32, actor: u32) { self.log.push(format!("p{p}.virt61c:{actor}")); }
    fn p_virt648(&mut self, p: u32, v: i32) { self.log.push(format!("p{p}.virt648:{v}")); }
    fn p_virt370(&mut self, p: u32, v: i32) { self.log.push(format!("p{p}.virt370:{v}")); }
    fn p_virt2e8(&mut self, p: u32, v: i32) { self.log.push(format!("p{p}.virt2e8:{v}")); }
    fn p_virt708(&mut self, p: u32, actor: u32) { self.log.push(format!("p{p}.virt708:{actor}")); }
    fn p_virt710(&mut self, p: u32, v: i32) { self.log.push(format!("p{p}.virt710:{v}")); }
    fn p_virt60c(&mut self, p: u32, v: i32) { self.log.push(format!("p{p}.virt60c:{v}")); }
    fn p_virt66c(&mut self, p: u32, v: i32) -> u32 { self.log.push(format!("p{p}.virt66c:{v}")); self.proc_rec(p).virt66c }
    fn p_virt14c(&mut self, p: u32) -> bool { self.proc_rec(p).virt14c }
    fn p_virt148(&mut self, p: u32) -> Option<u32> { self.proc_rec(p).virt148 }
}
