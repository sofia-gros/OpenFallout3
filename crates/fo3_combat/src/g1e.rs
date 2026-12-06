//! Group 1E: corner bounds (0x0079fb00), object destructor (0x0079a6b0),
//! load-game (0x0079abd0), package factory switch (0x00795960).

use crate::Id;
use crate::g1a::Vec3;

// ---------- 0x0079fb00 ----------
pub trait CornerHost {
    fn corner_is_max(&self, index: usize) -> bool; // external table s_cornerMax[24] (seam)
    fn shape_position(&mut self, shape: Id) -> Vec3;
}
/// Faithful port of 0x0079fb00.
pub fn compute_corners<H: CornerHost>(h: &mut H, corners: &mut [Vec3; 8], shapes: &[Id], keep: bool) {
    if !keep {
        for i in (0..24).step_by(3) {
            let base = i / 3;
            let neg = -3.402823466e+38f32;
            let pos = 3.402823466e+38f32;
            corners[base].x = if h.corner_is_max(i) { neg } else { pos };
            corners[base].y = if h.corner_is_max(i + 1) { neg } else { pos };
            corners[base].z = if h.corner_is_max(i + 2) { neg } else { pos };
        }
    }
    for &s in shapes {
        let p = h.shape_position(s);
        for i in 0..8 {
            if h.corner_is_max(i * 3) {
                if corners[i].x < p.x { corners[i].x = p.x; }
            } else if corners[i].x > p.x {
                corners[i].x = p.x;
            }
            if h.corner_is_max(i * 3 + 1) {
                if corners[i].y < p.y { corners[i].y = p.y; }
            } else if corners[i].y > p.y {
                corners[i].y = p.y;
            }
            if h.corner_is_max(i * 3 + 2) {
                if corners[i].z < p.z { corners[i].z = p.z; }
            } else if corners[i].z > p.z {
                corners[i].z = p.z;
            }
        }
    }
}

// ---------- 0x0079a6b0 destructor ----------
pub struct DtorState {
    pub watcher: Id,
    pub handler88: Id,
    pub handler84: Id,
    pub process: Id,
    pub tracker: Id,
    pub actor: Id,
    pub flag_f8: bool,
}
pub trait DtorHost {
    fn set_vtable(&mut self);
    fn global_bit(&self, bit: u32) -> bool; // flag object at 0x01079858
    fn manager_flag_5a9(&self) -> bool; // manager 0x0106cdcc byte +0x5A9
    fn clear_object(&mut self, arg: Id); // 0x00798b30(0)
    fn handler_shutdown(&mut self, hd: Id);
    fn handler_delete(&mut self, hd: Id);
    fn actor_detach_a(&mut self, actor: Id); // 0x006f8e10
    fn actor_detach_b(&mut self, actor: Id); // 0x007034e0(0,0,0)
    fn base_dtor_part(&mut self); // 0x00799dd0
    fn process_field_dc(&self, proc_: Id) -> i32;
    fn process_apply_dc(&mut self, proc_: Id, v: i32); // 0x007ac760
    fn tracker_release(&mut self, t: Id); // 0x007a9440 + heap free
    fn watcher_notify(&mut self, w: Id, actor: Id); // 0x0079ef00
    fn process_release(&mut self, p: Id); // 0x007b1490 + heap free
    fn manager_check_fails(&mut self) -> bool; // NOT manager call 0x008257f0
    fn actor_has_flag(&mut self, actor: Id) -> bool; // 0x006fcb00
    fn actor_clear(&mut self, actor: Id); // 0x00707830(0)
    fn counter_value(&self) -> i32; // global 0x0108c670
    fn set_counter(&mut self, v: i32);
}
/// Faithful port of the destructor body at 0x0079a6b0.
pub fn destroy_object<H: DtorHost>(h: &mut H, s: &mut DtorState) {
    h.set_vtable();
    s.flag_f8 = true;
    if h.global_bit(1) && !h.global_bit(3) {
        s.watcher = 0;
    }
    if !h.manager_flag_5a9() {
        h.clear_object(0);
        if s.handler88 != 0 {
            h.handler_shutdown(s.handler88);
            if s.handler88 != 0 {
                h.handler_delete(s.handler88);
            }
        }
        s.handler88 = 0;
        h.actor_detach_a(s.actor);
        h.actor_detach_b(s.actor);
        if s.handler84 != 0 {
            h.handler_shutdown(s.handler84);
            if s.handler84 != 0 {
                h.handler_delete(s.handler84);
            }
        }
        s.handler84 = 0;
    }
    h.base_dtor_part();
    if s.tracker != 0 {
        let dc = h.process_field_dc(s.process);
        h.process_apply_dc(s.process, dc);
        let t = s.tracker;
        if t != 0 {
            h.tracker_release(t);
        }
        s.tracker = 0;
    }
    if s.watcher != 0 {
        h.watcher_notify(s.watcher, s.actor);
    }
    let p = s.process;
    if p != 0 {
        h.process_release(p);
    }
    if h.manager_check_fails() && s.actor != 0 && h.actor_has_flag(s.actor) {
        h.actor_clear(s.actor);
    }
    let v = h.counter_value() - 1;
    h.set_counter(if v < 0 { 0 } else { v });
}

// ---------- 0x0079abd0 load-game ----------
pub trait LoadHost {
    fn base_load(&mut self);
    fn read_ref(&mut self, tag: &str);
    fn read_i32(&mut self, tag: &str) -> i32;
    fn read_u8(&mut self, tag: &str) -> i32;
    fn read_bool(&mut self) -> bool;
    fn read_point(&mut self, index: usize);
    fn resolve_form(&mut self, id: i32) -> Id;
    fn controller_load(&mut self);
    fn list_load(&mut self, which: u8);
    fn read_count(&mut self) -> u32;
    fn effects_set_size(&mut self, n: u32);
    fn effect_create(&mut self, ty: i32) -> Id;
    fn effect_set_owner(&mut self, fx: Id);
    fn effect_load(&mut self, fx: Id);
    fn tracker_new(&mut self);
    fn tracker_load(&mut self);
    fn tracker_value(&self) -> i32;
    fn type_table(&self, index: i32) -> i32;
    fn list_b4_load(&mut self);
    fn stream_version(&self) -> u32;
}
pub struct LoadState {
    pub resolved: Id,
    pub tracker: Id,
    pub tracker_value: i32,
    pub ty: i32,
}
/// Faithful port of 0x0079abd0 (read order preserved).
pub fn load_object<H: LoadHost>(h: &mut H, s: &mut LoadState) {
    h.base_load();
    h.read_ref("bc");
    h.read_ref("c0");
    let id = h.read_i32("id");
    s.resolved = h.resolve_form(id);
    h.controller_load();
    h.list_load(84);
    h.list_load(88);
    let count = h.read_count();
    h.effects_set_size(count);
    for _ in 0..count {
        let ty = h.read_u8("fx_type") as i8;
        if ty != -1 {
            let fx = h.effect_create(ty as i32);
            h.effect_set_owner(fx);
            h.effect_load(fx);
        }
    }
    if h.read_bool() {
        h.tracker_new();
        s.tracker = 1;
        h.tracker_load();
        s.tracker_value = h.tracker_value();
    }
    let type_index = h.read_u8("type_index") as i8;
    if type_index != -1 {
        s.ty = h.type_table(type_index as i32);
    }
    h.read_i32("b0");
    h.list_b4_load();
    h.read_u8("c7");
    h.read_i32("c8");
    h.read_i32("d8");
    h.read_i32("dc");
    h.read_u8("e4");
    h.read_u8("f125");
    h.read_u8("f126");
    h.read_i32("f144");
    h.read_i32("f148");
    for j in 0..2 {
        h.read_point(j);
        h.read_u8("point_flags");
    }
    h.read_u8("f142");
    if h.stream_version() >= 10 {
        h.read_u8("c6");
        h.read_u8("c5");
    }
}

// ---------- 0x00795960 factory ----------
/// Faithful port of 0x00795960: switch over type 0..=26 constructs the matching
/// class (identity = type tag here); any other type returns null.
pub fn create_by_type(ty: u32) -> Option<u32> {
    match ty {
        0..=26 => Some(ty),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct CHost { max: [bool; 24] }
    impl CornerHost for CHost {
        fn corner_is_max(&self, i: usize) -> bool { self.max[i] }
        fn shape_position(&mut self, _s: Id) -> Vec3 { Vec3 { x: 1.0, y: 2.0, z: 3.0 } }
    }
    #[test]
    fn corners_reset_and_fold() {
        let mut h = CHost { max: [true; 24] };
        let mut c = [Vec3::default(); 8];
        compute_corners(&mut h, &mut c, &[9], false);
        assert_eq!(c[0].x, 1.0);
        assert_eq!(c[7].z, 3.0);
    }
    #[test]
    fn factory_types() {
        assert_eq!(create_by_type(2), Some(2));
        assert_eq!(create_by_type(26), Some(26));
        assert_eq!(create_by_type(27), None);
    }
}
