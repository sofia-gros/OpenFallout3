//! Group 1K: package-user search (0x007901b0), dialogue-partner search (0x00793ba0), interaction trigger (0x00788130), hand refresh (0x0079a1e0).

use crate::Id;

// ---------- 0x007901b0 + 0x00793ba0 ----------
pub trait SearchHost {
    fn actor_v100(&mut self, a: Id) -> bool;
    fn actor_field_f8(&self, a: Id) -> Id;
    fn actor_package_a(&mut self, a: Id) -> Id; // 0x006f5580, type 0x12 checked by host helper
    fn package_target_is(&self, p: Id, target: Id) -> bool;
    fn package_matches(&mut self, p: Id, target: Id) -> bool; // 0x00798820
    fn package_type(&self, p: Id) -> i32;
    fn actor_v21c(&mut self, a: Id) -> bool;
    fn actor_check_b8f0(&mut self, a: Id) -> bool; // 0x004eb8f0, negated in canon
    fn actor_deactivate(&mut self, a: Id); // virtual +0x428(0)
    fn actor_package_b(&mut self, a: Id) -> Id; // 0x00766020
    fn actor_v304(&mut self, a: Id) -> bool;
    fn actor_process_target(&self, a: Id) -> Id; // process virtual +0x128
    fn sort_ids(&mut self, v: &mut Vec<Id>); // sort with comparator 0x0078bfc0
}
/// Faithful port of 0x007901b0.
pub fn find_package_users<H: SearchHost>(
    h: &mut H,
    actors: &[Id],
    begin1c: u32,
    end24: u32,
    end2c: u32,
    target: Id,
    ty: i32,
    first: bool,
) -> Vec<Id> {
    let mut result: Vec<Id> = Vec::new();
    for (idx, &actor) in actors.iter().enumerate() {
        let i = idx as u32;
        if actor == 0 {
            continue;
        }
        if first && i >= end24 {
            continue;
        }
        let in_range = i >= begin1c && i < end2c;
        if !h.actor_v100(actor) {
            continue;
        }
        if h.actor_field_f8(actor) != 0 && ty == 0x12 {
            let package = h.actor_package_a(actor);
            let matched = if first {
                package != 0 && h.package_target_is(package, target)
            } else {
                package != 0 && h.package_matches(package, target)
            };
            if matched {
                if in_range && (h.actor_v21c(actor) || !h.actor_check_b8f0(actor)) {
                    h.actor_deactivate(actor);
                } else {
                    result.push(actor);
                }
            }
        } else {
            let package = h.actor_package_b(actor);
            if package != 0 && (h.actor_v304(actor) || ty != 0x15) {
                if h.actor_process_target(actor) == target && h.package_type(package) == ty {
                    result.push(actor);
                }
            }
        }
    }
    result
}

pub trait PartnerHost {
    fn actor_flags(&self, a: Id) -> u32;
    fn actor_blocked(&mut self, a: Id, arg: i32) -> bool;
    fn process_available(&mut self, a: Id) -> i32;
    fn process_set_count(&mut self, a: Id, n: i32);
    fn candidate_ok(&mut self, a: Id) -> bool; // IsA && state != 3 && !IsB combined seam predicates
    fn candidate_state(&self, a: Id) -> i32;
    fn candidate_score(&mut self, c: Id, actor: Id, found: &mut bool) -> i32; // 0x007086f0(0, actor, &found, 0,0,0,0)
    fn sort_ids(&mut self, v: &mut Vec<Id>);
}
/// Faithful port of 0x00793ba0. The nested 0x007901b0 call is delegated to the
/// host seam `nested_count` through process_set_count path (see PLACEMENT note).
pub fn find_partners<H: PartnerHost>(h: &mut H, actors: &[Id], actor: Id, nested_count: i32) -> Vec<Id> {
    let mut result: Vec<Id> = Vec::new();
    if actor != 0 {
        let flags = h.actor_flags(actor);
        if ((flags >> 11) as u8 & 1) != 0 || ((flags >> 5) as u8 & 1) != 0 || h.actor_blocked(actor, 1) {
            return result;
        }
    }
    let avail = if actor != 0 { h.process_available(actor) } else { 0 };
    if avail > 0 {
        h.process_set_count(actor, nested_count);
    }
    for &candidate in actors {
        if candidate != 0
            && h.candidate_ok(candidate)
            && candidate != actor
            && !h.actor_blocked(candidate, 0)
            && ((h.actor_flags(candidate) >> 11) as u8 & 1) == 0
        {
            let mut found = false;
            if h.candidate_score(candidate, actor, &mut found) > 0 {
                result.push(candidate);
            }
        }
    }
    if !result.is_empty() {
        h.sort_ids(&mut result);
    }
    result
}

// ---------- 0x00788130 ----------
pub trait InteractHost {
    fn input_object(&mut self) -> Id; // manager chain 0x006e4eb0
    fn input_pressed(&mut self, code: i32) -> bool; // 0x00be97a0(0x1B, 1)
    fn mode_get(&mut self) -> i32; // free call 0x00619ef0
    fn mode_set(&mut self, v: i32); // free call 0x00619f10
    fn global_byte(&self) -> u8; // global 0x0107bfa1
    fn set_global_byte(&mut self, v: u8);
    fn field594(&self) -> Id;
    fn field59c(&self) -> i32;
    fn continue_action(&mut self, delta: f32); // 0x00784c40(a)
    fn reset_action(&mut self); // 0x00780cc0
    fn picked_object(&mut self) -> Id; // free call 0x00619400
    fn picked_field1c(&self, o: Id) -> Id;
    fn excluded_a(&self) -> Id; // global 0x01071698
    fn excluded_b(&self) -> Id; // global 0x0107169c
    fn picked_base(&mut self, o: Id) -> Id; // virtual +0x1D0
    fn data_of(&mut self, base: Id) -> Id; // free call 0x00477d90
    fn stat_of(&self, d: Id) -> Id; // field +0x10
    fn stat_ok(&mut self, st: Id) -> bool; // virtual +0x98
    fn stat_value(&mut self, st: Id) -> f32; // 0x00475710
    fn threshold(&self) -> f32; // setting 0x00f61ba4 (seam)
    fn start_action(&mut self, o: Id, delta: f32); // 0x007841a0(s, 1, global 0x01013974)
    fn picked_v048(&mut self, o: Id); // virtual +0x48(4)
    fn picked_attach_a(&mut self, o: Id); // field +0x40 call 0x0040d000(s, this)
    fn picked_attach_b(&mut self, o: Id); // field +0x40 call 0x0040a3f0(0x7C)
}
/// Faithful port of 0x00788130.
pub fn interaction_trigger<H: InteractHost>(h: &mut H, delta: f32) {
    let _mgr = h.input_object();
    let busy = h.input_pressed(0x1b);
    if busy {
        h.mode_set(0);
    }
    let mode = h.mode_get();
    let is1 = mode == 1;
    let is2 = mode == 2;
    if mode == 1 {
        h.mode_set(2);
    }
    let g = h.global_byte();
    if busy || g != 0 || h.field594() != 0 || is1 || is2 {
        if h.field594() != 0 {
            if h.field59c() == 1 {
                if (g != 0 && !busy) || is2 {
                    h.continue_action(delta);
                } else {
                    h.reset_action();
                    h.set_global_byte(0);
                }
            }
        } else if (busy || is1) && h.field59c() == 0 {
            let s = h.picked_object();
            if s != 0 && h.picked_field1c(s) != h.excluded_a() && h.picked_field1c(s) != h.excluded_b() {
                let base = h.picked_base(s);
                if base != 0 {
                    let d = h.data_of(base);
                    if d != 0 {
                        let st = h.stat_of(d);
                        if st != 0 && h.stat_ok(st) {
                            let v = h.stat_value(st);
                            if h.threshold() >= v {
                                h.start_action(s, delta);
                                if h.field594() != 0 {
                                    h.picked_v048(s);
                                }
                                h.set_global_byte(1);
                                h.picked_attach_a(s);
                                h.picked_attach_b(s);
                            }
                        }
                    }
                }
            }
        }
    }
}

// ---------- 0x0079a1e0 ----------
pub trait RefreshHost {
    fn base_refresh(&mut self, arg: Id); // 0x005a70d0(a1)
    fn handle_bc(&self) -> Id;
    fn handle_c0(&self) -> Id;
    fn resolve_handle(&mut self, handle: Id) -> Id; // free calls 0x00455190 + 0x00c0050a with string globals (seams)
    fn register_pair(&mut self, g: Id, bc: Id); // manager sub call 0x007b5f40(g, bc)
    fn slot84(&self) -> Id;
    fn slot88(&self) -> Id;
    fn slot_call(&mut self, slot: Id, arg: Id); // virtual slot +0x40(a1)
    fn slots(&self) -> Vec<Id>; // array at +0x90, count at +0x94
    fn obj9c_call(&mut self, arg: Id); // 0x007ae860(a1)
    fn obj_a0(&self) -> Id;
    fn obj_a0_call(&mut self, o: Id, arg: Id); // 0x0078c030((unsigned)a1)
    fn obj80(&self) -> Id;
    fn set_obj80(&mut self, v: Id);
    fn obj80_check_a(&mut self, o: Id, hand: Id) -> bool; // 0x007a1d60(hand)
    fn obj80_check_b(&mut self, o: Id, hand: Id) -> bool; // 0x007a3db0(hand)
    fn obj80_attach_a(&mut self, o: Id, hand: Id); // 0x007a5120(hand)
    fn obj80_attach_b(&mut self, o: Id, hand: Id); // 0x007a2000(hand)
    fn manager_new_obj80(&mut self) -> Id; // manager call 0x007a7d70
}
/// Faithful port of 0x0079a1e0.
pub fn refresh_hands<H: RefreshHost>(h: &mut H, arg: Id) {
    h.base_refresh(arg);
    let bc = if h.handle_bc() != 0 { h.resolve_handle(h.handle_bc()) } else { 0 };
    let c0 = if h.handle_c0() != 0 { h.resolve_handle(h.handle_c0()) } else { 0 };
    // canon stores both back into fields +0xBC / +0xC0 (host state)
    if c0 != 0 {
        h.register_pair(c0, bc);
    }
    if h.slot84() != 0 {
        h.slot_call(h.slot84(), arg);
    }
    if h.slot88() != 0 {
        h.slot_call(h.slot88(), arg);
    }
    for slot in h.slots() {
        h.slot_call(slot, arg);
    }
    h.obj9c_call(arg);
    if h.obj_a0() != 0 {
        h.obj_a0_call(h.obj_a0(), arg);
    }
    if h.obj80() != 0 {
        if !h.obj80_check_a(h.obj80(), bc) && !h.obj80_check_b(h.obj80(), bc) {
            h.set_obj80(0);
        }
    }
    if h.obj80() == 0 {
        let o = h.manager_new_obj80();
        h.set_obj80(o);
        h.obj80_check_b(o, bc);
        if c0 != 0 {
            h.obj80_attach_a(o, c0);
            h.obj80_attach_b(o, c0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn partners_blocked_actor_returns_empty() {
        struct PH;
        impl PartnerHost for PH {
            fn actor_flags(&self, _a: Id) -> u32 { 1 << 11 }
            fn actor_blocked(&mut self, _a: Id, _x: i32) -> bool { false }
            fn process_available(&mut self, _a: Id) -> i32 { 0 }
            fn process_set_count(&mut self, _a: Id, _n: i32) {}
            fn candidate_ok(&mut self, _a: Id) -> bool { true }
            fn candidate_state(&self, _a: Id) -> i32 { 0 }
            fn candidate_score(&mut self, _c: Id, _a: Id, _f: &mut bool) -> i32 { 1 }
            fn sort_ids(&mut self, _v: &mut Vec<Id>) {}
        }
        let mut h = PH;
        assert!(find_partners(&mut h, &[2, 3], 1, 0).is_empty());
    }
}
