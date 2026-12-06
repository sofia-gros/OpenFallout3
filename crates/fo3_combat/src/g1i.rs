//! Group 1I: package target assignment (0x00798c90), full reset (0x00783ce0),
//! player input update (0x00786770), dialogue gate (0x0079cbc0),
//! actor list partition (0x00791a20), search-area finalize (0x0079fdb0).

use crate::Id;

// ---------- 0x00798c90 ----------
pub struct AssignState {
    pub flags: u32, // bits 25/26 = first/second
    pub region: Id,
    pub changed: bool,
    pub elapsed: f32,
}
pub trait AssignHost {
    fn target_type(&self) -> Option<u8>; // target Type() byte
    fn target_clear(&mut self);
    fn target_set_mode(&mut self, m: i32);
    fn actor_current_target(&mut self) -> Id; // 0x006f74c0
    fn finish_update(&mut self, s: &mut AssignState); // Finish(): changed + Update when target changed
    fn package_region(&self, p: Id) -> Id;
    fn package_flags(&self, p: Id) -> u32;
    fn package_target_kind(&self, p: Id) -> Option<i32>; // TargetInfo()->Kind()
    fn package_type(&self, p: Id) -> i32;
    fn package_special(&self, p: Id) -> bool; // (packFlags>>2)&1
    fn package_has_target(&self, p: Id) -> bool; // !Special
    fn package_radius_for(&mut self, p: Id) -> f32; // 0x005a5690(actor)
    fn package_data_radius(&self, p: Id) -> Option<f32>;
    fn package_data_target(&self, p: Id) -> Id;
    fn proc_target(&mut self) -> Id; // process Target(actor, 0)
    fn proc_distance(&mut self) -> f32;
    fn proc_fallback(&mut self) -> Id;
    fn actor(&self) -> Id;
    fn is_teammate(&mut self) -> bool;
    fn setting(&self, key: u8) -> f32; // float settings (seams, keys in MAPPING)
    fn clamp_min(&self, v: f32, max: f32) -> f32; // free call 0x00401e20 (min semantics per canon use)
    fn assign_reference(&mut self, r: Id, mode: i32, radius: f32, near: f32);
    fn set_location(&mut self, mode: i32, radius: f32, near: f32); // location built from proc Position/space by host
    fn set_other(&mut self, mode: i32, r: Id, next: Id);
    fn self_update(&mut self);
    fn actor_update(&mut self);
    fn default_radius(&self) -> f32; // global 0x00db99c8 (seam)
}
/// Faithful port of 0x00798c90.
pub fn assign_package_target<H: AssignHost>(h: &mut H, s: &mut AssignState, package: Id) {
    if (s.flags >> 25) & 1 != 0 || (s.flags >> 26) & 1 != 0 {
        if let Some(t) = h.target_type() {
            if t == 1 || t == 0 {
                h.target_clear();
            }
        }
        h.target_set_mode(2);
    }
    s.flags &= !0x2000000;
    s.flags &= !0x4000000;
    s.region = 0;
    if package == 0 {
        h.finish_update(s);
        return;
    }
    s.region = h.package_region(package);
    let flags = h.package_flags(package);
    if flags & 0x6000000 != 0 {
        if flags & 0x2000000 != 0 { s.flags |= 0x2000000; }
        if flags & 0x4000000 != 0 { s.flags |= 0x4000000; }
        let mut use_ref = true;
        if let Some(kind) = h.package_target_kind(package) {
            if (1..=3).contains(&kind) {
                use_ref = false;
            }
        }
        let mut ref5 = h.proc_target();
        let mut distance16 = h.proc_distance();
        if ref5 == 0 || ref5 == h.actor() {
            ref5 = h.proc_fallback();
            if ref5 == 0 {
                let dt = h.package_data_target(package);
                if dt != 0 {
                    ref5 = dt;
                    distance16 = h.package_data_radius(package).unwrap_or(0.0);
                }
            }
        }
        match h.package_type(package) {
            14 => {
                if h.package_special(package) {
                    use_ref = true;
                }
                let radius = if h.package_has_target(package) && h.package_target_kind(package).is_some() {
                    h.package_radius_for(package)
                } else if let Some(r) = h.package_data_radius(package) {
                    r
                } else {
                    h.default_radius()
                };
                let mut near = radius * h.setting(14);
                near = h.clamp_min(near, h.setting(15));
                if use_ref {
                    h.assign_reference(ref5, 1, radius, near);
                } else {
                    h.set_location(1, radius, near);
                }
            }
            1 | 7 => {
                let teammate = h.is_teammate();
                let mult = h.setting(if teammate { 21 } else { 20 });
                let maxd = h.setting(if teammate { 23 } else { 22 });
                let off = h.setting(if teammate { 25 } else { 24 });
                let radius_b = h.package_data_radius(package).unwrap_or(0.0);
                let mut near = radius_b * mult + off;
                near = h.clamp_min(near, maxd);
                if use_ref {
                    h.assign_reference(ref5, 1, radius_b, near);
                } else {
                    h.set_location(1, radius_b, near);
                }
            }
            0 | 17 => {
                h.set_other(2, ref5, 0);
            }
            _ => {
                if use_ref {
                    h.assign_reference(ref5, 0, distance16, distance16);
                } else {
                    h.set_location(0, distance16, distance16);
                }
                h.self_update();
                h.actor_update();
            }
        }
    }
    h.finish_update(s);
}

// ---------- 0x00783ce0 full reset ----------
// Canon body is a long ordered sequence of field clears plus container drains.
// The draft preserves the observable operation order: scalar clears are grouped
// in canon order segments (host seam), interleaved with the concrete calls.
pub trait ResetAllHost {
    fn clear_segment(&mut self, seg: u8); // ordered field-clear segments 0..=6 (see MAPPING)
    fn set_tick_field(&mut self); // field +0x6D8 = tick()
    fn clear_container_global(&mut self); // global container 0x0107bd58 call 0x006c8220
    fn clear_node(&mut self, which: u8); // nodes at +0x784/+0x604/+0x618/+0x60C/+0x570/+0x620
    fn call_a(&mut self); // 0x0077a2c0
    fn call_b(&mut self); // 0x0077a1b0
    fn sub_reset(&mut self); // sub-object +0x7B0 call 0x0072a730(stream)
    fn slot_call_650(&mut self); // optional object at +0x650 virtual slot +0x10(1), then cleared
    fn has_650(&self) -> bool;
    fn sub_clear_654(&mut self); // sub-object +0x654 call 0x0060fe20
    fn drain_list_590(&mut self); // intrusive list drain with heap frees (canon while loop)
    fn clear_list_7b4(&mut self); // list at +0x7B4: free data items then clear
    fn clear_array_7bc(&mut self); // 37 entries cleared
    fn free_field_1b0(&mut self);
    fn relink_cells(&mut self); // 0x006a2dc0 + global cell-list scan -> node604 AddHead for flagged items
    fn apply_node604(&mut self); // free call 0x00564490(1, &node604)
    fn drain_node_70c(&mut self);
    fn self_reset_b(&mut self); // 0x00780cc0 (also called by clear sequence)
}
/// Faithful-order port of 0x00783ce0.
pub fn reset_all<H: ResetAllHost>(h: &mut H) {
    h.clear_segment(0);
    h.clear_container_global();
    h.set_tick_field();
    h.self_reset_b();
    for w in 0..6 {
        h.clear_node(w);
    }
    h.call_a();
    h.call_b();
    h.sub_reset();
    h.clear_segment(1);
    if h.has_650() {
        h.slot_call_650();
    }
    h.sub_clear_654();
    h.clear_segment(2);
    h.drain_list_590();
    h.clear_segment(3);
    h.clear_list_7b4();
    h.clear_array_7bc();
    h.free_field_1b0();
    h.relink_cells();
    h.apply_node604();
    h.drain_node_70c();
    h.clear_segment(4);
}

// ---------- 0x00786770 player input update (sequence draft) ----------
pub trait InputHost {
    fn pre_update(&mut self); // head sequence: movement/action handling before the tail (see PLACEMENT FIN note)
    fn set_first_person(&mut self, v: i32);
    fn first_person(&self) -> i32;
    fn update120(&mut self);
    fn apply_view(&mut self); // 0x0071f3c0 with global pair (seams)
    fn check_a(&mut self) -> bool; // 0x005a1e50
    fn apply_a(&mut self); // 0x0076c8f0
    fn clear_input(&mut self); // 0x00454010(0)
    fn mover_move(&mut self); // mover call 0x007e8dd0(right)
    fn mover_update(&mut self, dt: f32);
    fn move_flags(&self) -> u32;
    fn set_changed(&mut self);
    fn input_pressed(&mut self, code: i32) -> bool; // input call with (code, 1): codes 5, 25, 26 in tail
    fn check_b(&mut self) -> bool; // 0x00619160
    fn check_c(&mut self) -> bool; // 0x005a03f0(1)
    fn is_creature(&mut self) -> bool;
    fn grabbing(&self) -> bool;
    fn interact(&mut self); // reference/process interaction block (0x0061a0c0 + 0x004ee000 chain)
    fn marker_active(&self) -> bool; // global 0x0107ba90
    fn marker_counter(&self) -> u32; // global 0x0107bf9c
    fn marker_inc(&mut self);
    fn marker_place(&mut self); // marker calls 0x004e60b0 / 0x004e93a0 with offset globals (seams)
    fn is_dead(&mut self) -> bool; // Dead(0)
    fn is_busy(&mut self) -> bool;
    fn idle_call(&mut self); // 0x00723100(0)
    fn anim_pair_sync(&mut self); // third/first-person animation sync (0x00950a60 family)
    fn anim_update(&mut self, dt: f32, first_person: i32); // 0x00729160 + 0x0070d7d0 pair, run twice with toggles
    fn anim_finish(&mut self); // 0x0071ed50
    fn extra_update(&mut self, dt: f32); // process extra call 0x007c7060(dt, this) when present
    fn has_extra(&self) -> bool;
    fn flag99(&self) -> bool; // global byte 0x0107bf99
    fn set_flag99(&mut self, v: u8);
    fn flag98(&self) -> bool; // global byte 0x0107bf98
    fn set_flag98(&mut self, v: u8);
    fn menu_call_a(&mut self); // manager 0x010799fc call 0x006d6190
    fn menu_call_b(&mut self); // manager call 0x006d5920
}
/// Port of 0x00786770 tail sequence (head handled by pre_update seam; see PLACEMENT).
pub fn player_input_update<H: InputHost>(h: &mut H, dt: f32) {
    h.pre_update();
    let saved_person = h.first_person();
    h.set_first_person(1);
    h.update120();
    h.apply_view();
    h.set_first_person(saved_person);
    if h.check_a() {
        h.apply_a();
    }
    h.clear_input();
    h.mover_move();
    h.mover_update(dt);
    if h.move_flags() & 15 != 0 {
        h.set_changed();
    }
    if h.input_pressed(5) && !h.check_b() && !h.check_c() && !h.is_creature() && !h.grabbing() {
        h.interact();
        h.set_changed();
    }
    if h.marker_active() && h.marker_counter() < 20 {
        h.marker_inc();
        h.marker_place();
    }
    if !h.is_dead() && !h.is_busy() {
        h.idle_call();
    }
    h.anim_pair_sync();
    let fp = h.first_person();
    h.set_first_person(if fp == 0 { 1 } else { 0 });
    h.anim_update(dt, h.first_person());
    h.set_first_person(if h.first_person() == 0 { 1 } else { 0 });
    h.anim_update(dt, h.first_person());
    h.anim_finish();
    if h.has_extra() {
        h.extra_update(dt);
    }
    if h.input_pressed(25) && !h.flag99() {
        h.set_flag99(1);
        h.menu_call_a();
        h.set_flag99(0);
    }
    if h.input_pressed(26) && !h.flag98() {
        h.set_flag98(1);
        h.menu_call_b();
        h.set_flag98(0);
    }
}



#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn assign_no_package_finishes() {
        struct AH { finished: bool }
        impl AssignHost for AH {
            fn target_type(&self) -> Option<u8> { None }
            fn target_clear(&mut self) {}
            fn target_set_mode(&mut self, _m: i32) {}
            fn actor_current_target(&mut self) -> Id { 0 }
            fn finish_update(&mut self, _s: &mut AssignState) { self.finished = true; }
            fn package_region(&self, _p: Id) -> Id { 0 }
            fn package_flags(&self, _p: Id) -> u32 { 0 }
            fn package_target_kind(&self, _p: Id) -> Option<i32> { None }
            fn package_type(&self, _p: Id) -> i32 { 0 }
            fn package_special(&self, _p: Id) -> bool { false }
            fn package_has_target(&self, _p: Id) -> bool { false }
            fn package_radius_for(&mut self, _p: Id) -> f32 { 0.0 }
            fn package_data_radius(&self, _p: Id) -> Option<f32> { None }
            fn package_data_target(&self, _p: Id) -> Id { 0 }
            fn proc_target(&mut self) -> Id { 0 }
            fn proc_distance(&mut self) -> f32 { 0.0 }
            fn proc_fallback(&mut self) -> Id { 0 }
            fn actor(&self) -> Id { 1 }
            fn is_teammate(&mut self) -> bool { false }
            fn setting(&self, _k: u8) -> f32 { 1.0 }
            fn clamp_min(&self, v: f32, _m: f32) -> f32 { v }
            fn assign_reference(&mut self, _r: Id, _m: i32, _ra: f32, _n: f32) {}
            fn set_location(&mut self, _m: i32, _ra: f32, _n: f32) {}
            fn set_other(&mut self, _m: i32, _r: Id, _n: Id) {}
            fn self_update(&mut self) {}
            fn actor_update(&mut self) {}
            fn default_radius(&self) -> f32 { 0.0 }
        }
        let mut h = AH { finished: false };
        let mut s = AssignState { flags: 0, region: 5, changed: false, elapsed: 0.0 };
        assign_package_target(&mut h, &mut s, 0);
        assert!(h.finished);
        assert_eq!(s.region, 0);
    }
}
