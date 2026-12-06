//! 0x0078fe50 nearby notify scan; 0x00786560 pending request dispatch.
use crate::Id;

pub struct NotifyMgr {
    pub forms: Vec<Id>,
}

pub trait NotifyHost {
    fn form_present(&mut self, f: Id) -> bool;
    fn is_reference(&mut self, f: Id) -> bool;
    fn ref_cell(&mut self, r: Id) -> Id;
    fn ref_world(&mut self, r: Id) -> Id;
    fn cell_interior(&mut self, c: Id) -> bool;
    fn ref_unk_f8(&mut self, r: Id) -> i32;
    fn ref_v304(&mut self, r: Id) -> bool;
    fn dist(&mut self, a: Id, b: Id) -> f32;
    fn seam_distance_limit(&mut self) -> f32;
    fn notify(&mut self, r: Id, target: Id); // proc slot 0x338/4 with trailing args (0..,1,0)
    fn player_proc_state(&mut self) -> i32;
    fn set_player_proc_state(&mut self, v: i32);
    fn item_holder(&mut self, item: Id) -> Id;
    fn holder_ref(&mut self, holder: Id) -> Id;
}

// items: linked item-node list modelled as (item, has_item) sequence
// 0x0078fe50
pub fn notify_scan<H: NotifyHost>(
    m: &NotifyMgr,
    h: &mut H,
    target: Id,
    items: &[Id],
) -> Vec<Id> {
    let mut result: Vec<Id> = Vec::new();
    let target_cell = h.ref_cell(target);
    let target_world = h.ref_world(target);
    let state = h.player_proc_state();
    h.set_player_proc_state(1 - state);
    for &form in &m.forms {
        if !h.form_present(form) {
            continue;
        }
        let r = if h.is_reference(form) { form } else { 0 };
        if r == 0 {
            continue;
        }
        // canon chain iterator starts null: body runs exactly once per form
        let cell = h.ref_cell(r);
        let world = h.ref_world(r);
        if h.ref_unk_f8(r) == 0 && h.ref_v304(r) {
            let direct = (cell != 0 && h.cell_interior(cell) && cell == target_cell)
                || (target_world == world
                    && ((cell != 0 && !h.cell_interior(cell))
                        || (target_cell != 0 && !h.cell_interior(target_cell))));
            if direct {
                let d = h.dist(r, target);
                if d <= h.seam_distance_limit() {
                    h.notify(r, target);
                    result.push(r);
                }
            } else {
                for &item in items {
                    if item == 0 {
                        break;
                    }
                    let holder = h.item_holder(item);
                    if holder != 0 {
                        let other = h.holder_ref(holder);
                        let other_cell = h.ref_cell(other);
                        if other_cell == cell
                            || (other_cell == 0 && h.ref_world(other) == world)
                        {
                            let d = h.dist(r, other);
                            if d <= h.seam_distance_limit() {
                                h.notify(r, target);
                                result.push(r);
                                break;
                            }
                        }
                    }
                }
            }
        }
    }
    result
}

#[derive(Clone, Copy, Default)]
pub struct Request {
    pub obj30: Id,
    pub world: Id,
    pub cell: Id,
    pub pos_a: [f32; 3],
    pub pos_b: [f32; 3],
    pub flag20: u8,
    pub obj2c: Id,
    pub has_callback: bool,
    pub argument: Id,
}

pub struct DispatchState {
    pub request: Option<Request>,
    pub retained: Id,
}

pub trait DispatchHost {
    fn global_f33490(&mut self);
    fn obj_f7800(&mut self, o: Id) -> Id;
    fn player_f82bd0(&mut self, o: Id);
    fn place_world(&mut self, a: [f32; 3], b: [f32; 3], world: Id, flag: u8); // 0x00782b00
    fn place_cell(&mut self, a: [f32; 3], b: [f32; 3], cell: Id, flag: u8); // 0x007820f0
    fn callback(&mut self, arg: Id);
    fn error_seam(&mut self); // 0x00887da0 with seam string 0x00e18858
    fn obj_f7210(&mut self, o: Id) -> bool;
    fn actor_result(&mut self) -> i32;
    fn obj_base(&mut self, o: Id) -> Id;
    fn base_fadd40(&mut self, b: Id) -> bool;
    fn obj_f7070(&mut self, o: Id, x: i32) -> i32;
    fn obj_fec140(&mut self, o: Id, idx: i32, result: i32) -> bool;
    fn use_object(&mut self, o: Id, result: i32, idx: i32, flag: bool); // 0x006fbf80
    fn global_f39c0(&mut self);
    fn free_request(&mut self);
    fn manager_flag_set(&mut self) -> bool; // global 0x01079858
    fn set_player_movement_pending(&mut self, v: i32);
    fn player(&mut self) -> Id;
}

// 0x00786560
pub fn dispatch_request<H: DispatchHost>(s: &mut DispatchState, h: &mut H) -> bool {
    let mut ok = false;
    if let Some(req) = s.request {
        h.global_f33490();
        s.retained = 0;
        if req.obj30 != 0 {
            let obj = h.obj_f7800(req.obj30);
            h.player_f82bd0(if obj != 0 { obj } else { req.obj30 });
            ok = true;
        } else {
            if req.world != 0 || req.cell != 0 {
                if req.world != 0 {
                    h.place_world(req.pos_a, req.pos_b, req.world, req.flag20);
                } else {
                    h.place_cell(req.pos_a, req.pos_b, req.cell, req.flag20);
                }
                if req.has_callback {
                    h.callback(req.argument);
                }
                ok = true;
            } else {
                h.error_seam();
            }
            if req.obj2c != 0 && h.obj_f7210(req.obj2c) {
                let result = h.actor_result();
                let base = h.obj_base(req.obj2c);
                let flag = h.base_fadd40(base);
                let index = h.obj_f7070(req.obj2c, 1);
                if index != -1 && h.obj_fec140(req.obj2c, index, result) {
                    h.use_object(req.obj2c, result, index, flag);
                }
            }
        }
        h.global_f39c0();
        h.free_request();
        s.request = None;
    }
    if ok && !h.manager_flag_set() {
        let _ = h.player();
        h.set_player_movement_pending(1);
    }
    ok
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    struct NMock {
        cell: HashMap<Id, Id>,
        world: HashMap<Id, Id>,
        interior: HashMap<Id, bool>,
        dist: f32,
        notified: Vec<Id>,
        state: i32,
        holder: HashMap<Id, Id>,
        href: HashMap<Id, Id>,
    }
    impl NotifyHost for NMock {
        fn form_present(&mut self, f: Id) -> bool { f != 0 }
        fn is_reference(&mut self, _f: Id) -> bool { true }
        fn ref_cell(&mut self, r: Id) -> Id { *self.cell.get(&r).unwrap_or(&0) }
        fn ref_world(&mut self, r: Id) -> Id { *self.world.get(&r).unwrap_or(&0) }
        fn cell_interior(&mut self, c: Id) -> bool { *self.interior.get(&c).unwrap_or(&false) }
        fn ref_unk_f8(&mut self, _r: Id) -> i32 { 0 }
        fn ref_v304(&mut self, _r: Id) -> bool { true }
        fn dist(&mut self, _a: Id, _b: Id) -> f32 { self.dist }
        fn seam_distance_limit(&mut self) -> f32 { 100.0 }
        fn notify(&mut self, r: Id, _t: Id) { self.notified.push(r); }
        fn player_proc_state(&mut self) -> i32 { self.state }
        fn set_player_proc_state(&mut self, v: i32) { self.state = v; }
        fn item_holder(&mut self, i: Id) -> Id { *self.holder.get(&i).unwrap_or(&0) }
        fn holder_ref(&mut self, hd: Id) -> Id { *self.href.get(&hd).unwrap_or(&0) }
    }

    #[test]
    fn notify_direct() {
        let m = NotifyMgr { forms: vec![10] };
        let mut h = NMock::default();
        h.cell.insert(10, 5);
        h.cell.insert(99, 5);
        h.interior.insert(5, true);
        h.dist = 10.0;
        let out = notify_scan(&m, &mut h, 99, &[]);
        assert_eq!(out, vec![10]);
        assert_eq!(h.state, 1); // toggled 0 -> 1
    }

    #[test]
    fn notify_item_branch() {
        let m = NotifyMgr { forms: vec![10] };
        let mut h = NMock::default();
        h.cell.insert(10, 5); // ref cell 5, exterior
        h.cell.insert(99, 6); // target cell 6 exterior, worlds differ -> not direct
        h.world.insert(10, 1);
        h.world.insert(99, 2);
        h.cell.insert(42, 5); // holder ref in same cell as ref
        h.holder.insert(7, 8);
        h.href.insert(8, 42);
        h.dist = 50.0;
        let out = notify_scan(&m, &mut h, 99, &[7]);
        assert_eq!(out, vec![10]);
    }

    #[derive(Default)]
    struct DMock {
        calls: Vec<&'static str>,
        freed: bool,
    }
    impl DispatchHost for DMock {
        fn global_f33490(&mut self) { self.calls.push("f33490"); }
        fn obj_f7800(&mut self, _o: Id) -> Id { 0 }
        fn player_f82bd0(&mut self, _o: Id) { self.calls.push("f82bd0"); }
        fn place_world(&mut self, _a: [f32; 3], _b: [f32; 3], _w: Id, _f: u8) { self.calls.push("world"); }
        fn place_cell(&mut self, _a: [f32; 3], _b: [f32; 3], _c: Id, _f: u8) { self.calls.push("cell"); }
        fn callback(&mut self, _a: Id) { self.calls.push("cb"); }
        fn error_seam(&mut self) { self.calls.push("err"); }
        fn obj_f7210(&mut self, _o: Id) -> bool { false }
        fn actor_result(&mut self) -> i32 { 0 }
        fn obj_base(&mut self, _o: Id) -> Id { 0 }
        fn base_fadd40(&mut self, _b: Id) -> bool { false }
        fn obj_f7070(&mut self, _o: Id, _x: i32) -> i32 { -1 }
        fn obj_fec140(&mut self, _o: Id, _i: i32, _r: i32) -> bool { false }
        fn use_object(&mut self, _o: Id, _r: i32, _i: i32, _f: bool) {}
        fn global_f39c0(&mut self) { self.calls.push("f39c0"); }
        fn free_request(&mut self) { self.freed = true; }
        fn manager_flag_set(&mut self) -> bool { false }
        fn set_player_movement_pending(&mut self, _v: i32) { self.calls.push("pending"); }
        fn player(&mut self) -> Id { 999 }
    }

    #[test]
    fn request_world() {
        let mut s = DispatchState {
            request: Some(Request { world: 3, has_callback: true, argument: 7, ..Default::default() }),
            retained: 55,
        };
        let mut h = DMock::default();
        let ok = dispatch_request(&mut s, &mut h);
        assert!(ok);
        assert_eq!(h.calls, vec!["f33490", "world", "cb", "f39c0", "pending"]);
        assert!(h.freed);
        assert!(s.request.is_none());
        assert_eq!(s.retained, 0);
    }

    #[test]
    fn request_none() {
        let mut s = DispatchState { request: None, retained: 0 };
        let mut h = DMock::default();
        assert!(!dispatch_request(&mut s, &mut h));
        assert!(h.calls.is_empty());
    }
}
