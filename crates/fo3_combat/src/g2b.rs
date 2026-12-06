// 0x00791ca0 group target-clear; 0x0078f410 manager target-clear.
// Shared per-actor package-clear sequence (canon duplicates it in both).
use crate::Id;
pub trait SweepHost {
    fn is_actor_kind(&self, a: Id) -> bool; // v100
    fn is_other_kind(&self, a: Id) -> bool; // v224
    fn is_dead_kind(&self, a: Id) -> bool; // v220
    fn flag21(&self, a: Id) -> bool;
    fn flag11(&self, a: Id) -> bool;
    fn proc_of(&self, a: Id) -> Id; // 0 = null
    fn call(&mut self, name: &str, a: Id, arg: i32);
    fn get_field(&self, a: Id, field: u8) -> Id; // 0:target68 1:unkb8 2:extra19target 3:current-target128 4:target2c8 5:pkg-unka4-holder
    fn set_field(&mut self, a: Id, field: u8, v: Id);
    fn pkg(&self, a: Id, which: u8) -> Option<(u8, Id, Id)>; // (type, holder_target, pkg_target) for current pkgs
    fn pkg_active(&self, a: Id, which: u8) -> bool;
    fn clear_pkg_slot(&mut self, a: Id, which: u8, slot: u8); // 0=holder target,1=pkg target,2=unka4 (type16 pkg)
    fn combat_pkg(&self, a: Id) -> Option<(u8, Id)>; // (type, unka4)
    fn has_orders(&self, a: Id) -> bool; // the orders query (arg 0)
    fn alt_orders(&self, a: Id) -> bool; // the alt orders query (f410 only)
    fn is_fleeing(&self, a: Id) -> bool; // fleeing query
    fn notify(&mut self, target: Id);
    fn final_sweep(&mut self, target: Id);
}
// package clear used by 00791ca0 for pkg1/pkg2 (which: 0=proc current, 1=actor current)
pub fn clear_pkg<H: SweepHost>(h: &mut H, a: Id, which: u8, target: Id) {
    if let Some((ty, holder_t, pkg_t)) = h.pkg(a, which) {
        if h.pkg_active(a, which) && ty != 0x12 {
            if holder_t != 0 && holder_t == target { h.clear_pkg_slot(a, which, 0); }
            if pkg_t == target { h.clear_pkg_slot(a, which, 1); }
        }
    }
}
pub fn clear_target_refs<H: SweepHost>(h: &mut H, a: Id, target: Id, full: bool) {
    // shared body of both loops in 00791ca0 (full=array loop: also v798; list loop omits it)
    let proc = h.proc_of(a);
    if h.get_field(a, 0) == target {
        h.set_field(a, 0, 0);
        if proc == 0 { return; }
        h.call("v30c", proc, 0);
        h.call("v49c", proc, 0);
    }
    if proc == 0 { return; }
    clear_pkg(h, a, 0, target);
    clear_pkg(h, a, 1, target);
    h.call("v478", proc, target as i32);
    if full { h.call("v798", proc, target as i32); }
    if h.get_field(a, 2) == target { h.set_field(a, 2, 0); }
    if h.get_field(a, 1) == target { h.set_field(a, 1, 0); }
    if h.has_orders(a) {
        if let Some((ty, unka4)) = h.combat_pkg(a) {
            if ty == 0x16 && unka4 == target { h.clear_pkg_slot(a, 2, 2); }
        }
        h.call("clear_orders_target", a, target as i32);
    }
    if h.get_field(a, 5) != 0 { h.call("mover_clear", a, target as i32); }
    h.call("extra_remove", a, target as i32);
    if h.get_field(a, 3) == target { h.call("proc_clear128", proc, 0); }
    if h.get_field(a, 4) == target { h.call("clear2c8", a, 0); }
}
pub struct Group91 {
    pub actors: Vec<Id>, pub count28: usize, pub count24: usize,
    pub list: Vec<Id>, pub player: Id, pub player_target68: Id,
}
pub fn group_clear_target<H: SweepHost>(h: &mut H, g: &mut Group91, target: Id) {
    h.notify(target);
    if h.is_actor_kind(target) {
        h.call("player_list_remove", g.player, target as i32);
        let pp = h.proc_of(g.player);
        if pp != 0 { h.call("v2c0", pp, 3); }
        if g.player_target68 == target { g.player_target68 = 0; }
    }
    let mut i = 0usize;
    let mut last_actor: Id = 0;
    while i < g.actors.len() {
        let a = g.actors[i];
        last_actor = a;
        if a == 0 || h.flag21(a) { i += 1; continue; }
        if h.is_actor_kind(a) {
            let proc = h.proc_of(a);
            // gated block (i < count28) precedes shared body in canon order for v2c0 etc.
            if i < g.count28 && proc != 0 {
                h.call("v2c0", proc, 3);
                // current-target reaction block
                if h.get_field(a, 6) == target {
                    if h.is_fleeing(a) { h.call("v288", a, 0); }
                    else if h.combat_pkg(a).is_some() && h.pkg_active(a, 2) { h.call("clear_orders", a, 0); }
                    else { h.call("v230", proc, 0); h.call("v210", proc, 0); }
                }
                h.call("notify_pos", a, target as i32);
                if i < g.count24 { h.call("v65c", proc, target as i32); }
            }
            clear_target_refs(h, a, target, true);
        } else if h.is_other_kind(a) {
            h.call("cb510", a, target as i32);
            if h.flag11(a) && g.actors[i] != a { /* canon re-reads array; modelled: no shift in draft */ }
            if h.flag11(a) { /* i-- re-scan in canon when array element changed; host seam reports change via call */ h.call("rescan_check", a, 0); }
        } else if h.is_dead_kind(a) {
            h.call("bcf90", a, target as i32);
        }
        i += 1;
    }
    // list loop: canon reuses exhausted i for gates (i<2, i<1) and stale `actor` in else branches
    for node in g.list.clone() {
        if node == 0 { break; }
        if h.is_actor_kind(node) && !h.flag21(node) {
            let proc = h.proc_of(node);
            if i < 2 && proc != 0 {
                h.call("v2c0", proc, 3);
                if h.get_field(node, 6) == target {
                    if h.is_fleeing(node) { h.call("v288", node, 0); }
                    else if h.combat_pkg(node).is_some() { h.call("clear_orders", node, 0); }
                    else { h.call("v230", proc, 0); h.call("v210", proc, 0); }
                }
                h.call("notify_pos", node, target as i32);
                if i < 1 { h.call("v65c", proc, target as i32); }
            }
            clear_target_refs(h, node, target, false);
        } else if h.is_other_kind(last_actor) {
            h.call("cb510", last_actor, target as i32); // canon: stale actor variable
        } else if h.is_dead_kind(last_actor) {
            h.call("bcf90", last_actor, target as i32);
        }
    }
    h.final_sweep(target);
}
// 0x0078f410: manager variant. Differences from 00791ca0 (per canon tail):
// - player pre-block also clears player proc targets (vf684/vf480/pkg) and calls vf458.
// - array inner loop walks the actor's extra-list chain (while actor), reduced/different call set.
// - flag-gated sub-clear runs only in array loop; list loop runs it unconditionally.
// Modelled as ordered seam calls over host-provided chains.
pub trait MgrHost {
    fn is_actor_kind(&self, a: Id) -> bool;
    fn is_other_kind(&self, a: Id) -> bool;
    fn flag_bit21(&self, a: Id) -> bool;
    fn call(&mut self, name: &str, a: Id, arg: i32);
    fn player(&self) -> Id;
    fn player_proc(&self) -> Id;
    fn player_extra_nonempty(&self) -> bool;
    fn player_target68(&self) -> Id;
    fn set_player_target68(&mut self, v: Id);
    fn proc_target(&self, p: Id, which: u8) -> Id; // 0:vf684 1:vf480 2:pkg unk18 3:vf128 4:vf4c4
    fn chain_of(&self, a: Id) -> Vec<Id>; // extra-list chain items in order
    fn proc_of(&self, a: Id) -> Id;
    fn proc_rank(&self, p: Id) -> u32; // proc field +0x28
    fn actor_target68(&self, a: Id) -> Id;
    fn set_actor_target68(&mut self, a: Id, v: Id);
    fn extra19_target(&self, a: Id) -> Id;
    fn clear_extra19(&mut self, a: Id);
    fn has_orders(&self, a: Id) -> bool;
    fn alt_orders(&self, a: Id) -> bool;
    fn combat_pkg(&self, a: Id) -> Option<(u8, Id)>;
    fn clear_combat_unka4(&mut self, a: Id);
    fn notify_combat(&mut self, a: Id, target: Id);
    fn current_target_is(&self, a: Id, target: Id) -> bool;
    fn is_fleeing(&self, a: Id) -> bool;
    fn combat_pkg_active(&self, a: Id) -> bool;
    fn sub_target_is(&self, a: Id, target: Id, which: u8) -> bool; // 0=actor combat sub, 1=proc combat sub
    fn clear_sub(&mut self, a: Id, which: u8);
    fn mover_of(&self, a: Id) -> Id;
    fn target2c8(&self, a: Id) -> Id;
    fn sound_target_is(&self, p: Id, target: Id) -> bool; // vf3cc == &ref->unk8c
    fn other_f4(&self, a: Id) -> Id;
    fn set_other_f4(&mut self, a: Id, v: Id);
    fn entry_target64(&self, a: Id) -> Id;
    fn extra_target_is(&self, a: Id, target: Id) -> bool; // extra list current == ref
}
fn mgr_actor_body<H: MgrHost>(h: &mut H, a: Id, target: Id, flag: bool, gated_v2c0: Option<usize>) {
    // one iteration of the canon while(actor) chain body (array variant)
    h.call("actor_touch", a, target as i32);
    if h.extra_target_is(a, target) { h.call("extra_clear", a, 0); }
    let proc = h.proc_of(a);
    if h.actor_target68(a) == target {
        h.set_actor_target68(a, 0);
        if proc != 0 { h.call("vf30c", proc, 0); h.call("vf49c", proc, 0); }
    }
    if proc == 0 { return; }
    if h.proc_rank(proc) < 2 {
        if gated_v2c0.is_none() { h.call("vf2c0", proc, 3); }
        h.call("vf25c", proc, target as i32);
        h.call("vf798", proc, target as i32);
        if h.proc_target(proc, 2) == target { h.call("vf100", proc, 0); }
        if h.proc_target(proc, 0) == target { h.call("vf268", proc, 0); }
        if h.proc_target(proc, 1) == target { h.call("vf484", proc, 0); }
        h.call("vf0c0", proc, target as i32);
        // target-object reaction
        if h.current_target_is(a, target) {
            if h.is_fleeing(a) { h.call("vf288", a, 0); }
            else if h.combat_pkg_active(a) { h.call("clear_orders", a, 0); }
        }
    }
    h.call("vf478", proc, target as i32);
    if h.extra19_target(a) == target { h.clear_extra19(a); }
    if h.has_orders(a) {
        if let Some((ty, u)) = h.combat_pkg(a) { if ty == 0x16 && u == target { h.clear_combat_unka4(a); } }
        h.call("clear_orders_target", a, target as i32);
    } else if h.alt_orders(a) {
        if let Some((ty, _)) = h.combat_pkg(a) { if ty == 0x18 { h.notify_combat(a, target); } }
    }
    h.call("vf008", proc, target as i32);
    h.call("extra_notify", a, target as i32);
    if h.sound_target_is(proc, target) { h.call("vf3d0", proc, 0); }
    if h.proc_rank(proc) == 0 { h.call("vf0ac", proc, 0); }
    if h.actor_target68(a) == target { h.set_actor_target68(a, 0); }
    if flag {
        if h.sub_target_is(a, target, 0) { h.clear_sub(a, 0); }
        if h.sub_target_is(a, target, 1) { h.clear_sub(a, 1); }
    }
    if h.mover_of(a) != 0 { h.call("mover_clear", a, target as i32); }
    if h.proc_target(proc, 3) == target { h.call("vf12c", proc, 0); }
    if h.target2c8(a) == target { h.call("clear2c8", a, 0); }
    if h.current_target_is(a, target) {
        if h.is_fleeing(a) { h.call("vf288", a, 0); }
        else if h.combat_pkg_active(a) { h.call("clear_orders", a, 0); }
        else { h.call("vf230", proc, 0); h.call("vf210", proc, 0); }
    }
    h.call("vf65c", proc, target as i32);
    if h.proc_target(proc, 4) == target { h.call("sound_reset", proc, target as i32); }
}
pub fn mgr_clear_target<H: MgrHost>(h: &mut H, entries: &[Id], list: &[Id], target: Id, flag: bool) {
    let player = h.player();
    if h.is_actor_kind(target) {
        if h.player_extra_nonempty() { h.call("player_extra_remove", player, target as i32); }
        let pp = h.player_proc();
        if pp != 0 { h.call("vf2c0", pp, 3); }
        h.call("self_list_remove", 0, target as i32);
    }
    if h.player_target68() == target { h.set_player_target68(0); }
    let pp = h.player_proc();
    if pp != 0 {
        if h.proc_target(pp, 0) == target { h.call("vf268", pp, 0); }
        if h.proc_target(pp, 1) == target { h.call("vf484", pp, 0); }
        if h.proc_target(pp, 2) == target { h.call("vf100", pp, 0); }
    }
    if h.is_actor_kind(target) { h.call("vf458", player, target as i32); }
    for &a in entries {
        if a == 0 || h.flag_bit21(a) { continue; }
        let mut actor = 0;
        let mut other = 0;
        if h.is_actor_kind(a) { actor = a; } else if h.is_other_kind(a) { other = a; }
        if other != 0 && h.other_f4(other) == target { h.set_other_f4(other, 0); }
        if actor == 0 {
            if h.entry_target64(a) == target { h.call("vf288", a, 0); }
        } else {
            if h.player_extra_nonempty() { h.call("extra_remove_ref", actor, target as i32); }
            for item in h.chain_of(actor) {
                mgr_actor_body(h, item, target, flag, None);
            }
            if h.chain_of(actor).is_empty() { mgr_actor_body(h, actor, target, flag, None); }
        }
    }
    // list loop: reduced body; sub-clear unconditional (flag ignored in canon list loop)
    for &a in list {
        if a == 0 || h.flag_bit21(a) { continue; }
        let mut actor = 0;
        let mut other = 0;
        if h.is_actor_kind(a) { actor = a; } else if h.is_other_kind(a) { other = a; }
        if other != 0 && h.other_f4(other) == target { h.set_other_f4(other, 0); }
        if actor != 0 {
            let items = h.chain_of(actor);
            let items = if items.is_empty() { vec![actor] } else { items };
            for item in items {
                // list variant: vf2c0 gated by stale i<2 handled by host call order; use full body with flag=true semantics
                mgr_actor_body(h, item, target, true, Some(2));
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct M { log: Vec<String>, pkgs: std::collections::HashMap<(Id, u8), (u8, Id, Id)> }
    impl SweepHost for M {
        fn is_actor_kind(&self, _a: Id) -> bool { true }
        fn is_other_kind(&self, _a: Id) -> bool { false }
        fn is_dead_kind(&self, _a: Id) -> bool { false }
        fn flag21(&self, _a: Id) -> bool { false }
        fn flag11(&self, _a: Id) -> bool { false }
        fn proc_of(&self, a: Id) -> Id { a + 100 }
        fn call(&mut self, n: &str, a: Id, arg: i32) { self.log.push(format!("{n}:{a}:{arg}")); }
        fn get_field(&self, _a: Id, _f: u8) -> Id { 0 }
        fn set_field(&mut self, _a: Id, _f: u8, _v: Id) {}
        fn pkg(&self, a: Id, w: u8) -> Option<(u8, Id, Id)> { self.pkgs.get(&(a, w)).copied() }
        fn pkg_active(&self, _a: Id, _w: u8) -> bool { true }
        fn clear_pkg_slot(&mut self, a: Id, w: u8, s: u8) { self.log.push(format!("pkgclr:{a}:{w}:{s}")); }
        fn combat_pkg(&self, _a: Id) -> Option<(u8, Id)> { None }
        fn has_orders(&self, _a: Id) -> bool { false }
        fn alt_orders(&self, _a: Id) -> bool { false }
        fn is_fleeing(&self, _a: Id) -> bool { false }
        fn notify(&mut self, _t: Id) {}
        fn final_sweep(&mut self, _t: Id) {}
    }
    #[test]
    fn pkg_type12_not_cleared() {
        let mut m = M::default();
        m.pkgs.insert((5, 0), (0x12, 9, 9));
        clear_pkg(&mut m, 5, 0, 9);
        assert!(m.log.is_empty());
        m.pkgs.insert((5, 0), (0x10, 9, 9));
        clear_pkg(&mut m, 5, 0, 9);
        assert_eq!(m.log.len(), 2);
    }
}
