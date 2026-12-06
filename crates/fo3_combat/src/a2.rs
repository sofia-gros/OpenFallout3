//! 0x00790720 target acquisition sweep.
use crate::{Id, V3};

pub struct AcquireMgr {
    pub slots: Vec<Id>,
}

pub trait AcquireHost {
    fn global_list(&mut self) -> Vec<Id>;
    fn global_list_destroy(&mut self); // list field +0x94 destroy call
    fn global_notify(&mut self, v: i32); // 0x00aa4b30 on global target
    fn slot_present(&mut self, o: Id) -> bool;
    fn obj_v100(&mut self, o: Id) -> bool;
    fn obj_v22c(&mut self, o: Id, x: i32) -> bool;
    fn obj_v218(&mut self, o: Id) -> bool;
    fn obj_is_dead(&mut self, o: Id) -> bool;
    fn obj_is_disabled(&mut self, o: Id) -> bool;
    fn obj_v214(&mut self, o: Id) -> i32;
    fn obj_proc(&mut self, o: Id) -> Id;
    fn proc_state(&mut self, p: Id) -> i32;
    fn obj_f3100(&mut self, o: Id, x: i32);
    fn obj_f8810(&mut self, o: Id) -> i32;
    fn obj_f5f80(&mut self, o: Id) -> Id;
    fn obj_f55f0(&mut self, o: Id) -> Id;
    fn obj_f6020(&mut self, o: Id) -> Id;
    fn obj_type(&mut self, o: Id) -> i32;
    fn proc_v270(&mut self, p: Id) -> Id;
    fn obj_v008(&mut self, o: Id) -> i32;
    fn obj_fee380(&mut self, o: Id) -> Id;
    fn obj_facd80(&mut self, o: Id) -> Id;
    fn obj_facce0(&mut self, o: Id) -> i32;
    fn obj_f7800(&mut self, o: Id) -> Id;
    fn proc_v50c(&mut self, p: Id) -> Id;
    fn proc_v4cc(&mut self, p: Id) -> i64;
    fn obj_f7210(&mut self, o: Id) -> bool;
    fn obj_base(&mut self, o: Id) -> Id;
    fn base_fadd40(&mut self, b: Id) -> bool;
    fn base_fadd30(&mut self, b: Id) -> bool;
    fn obj_f7070(&mut self, o: Id, b: bool) -> i32;
    fn obj_fec140(&mut self, o: Id, idx: i32, object: i64) -> bool;
    fn obj_v13c(&mut self, o: Id, j: Id, x: i32, f: f32, y: i32) -> bool;
    fn obj_is_sitting(&mut self, o: Id) -> bool;
    fn proc_v280(&mut self, p: Id, v: i32);
    fn proc_v284(&mut self, p: Id, j: Id, v: i32);
    fn obj_v200(&mut self, o: Id, v: i32);
    fn obj_f6460(&mut self, o: Id) -> i32;
    fn obj_f7390(&mut self, o: Id) -> bool;
    fn node_is_empty(&mut self, item: Id) -> bool; // 0x00645c20
    fn obj_f26c0(&mut self, o: Id) -> i32;
    fn obj_f3990(&mut self, o: Id, j: Id, b: bool) -> bool;
    fn list_remove_current(&mut self, items: &mut Vec<Id>, idx: usize); // 0x00421610 on node
    fn obj_v1d0(&mut self, o: Id) -> Id;
    fn obj_use(&mut self, o: Id, accepted: Id, object: i64, idx: i32, visible: bool) -> bool; // 0x006fbf80
    fn obj_v1f4(&mut self, o: Id) -> V3;
    fn obj_world(&mut self, o: Id) -> Id;
    fn obj_cell(&mut self, o: Id) -> Id;
    fn free_f1540(&mut self, world: Id, cell: Id, origin: &V3, pt: &V3);
    fn obj_feae0(&mut self, o: Id, pt: &V3);
    fn obj_ea7f0(&mut self, o: Id);
}

// 0x00790720
pub fn acquire_sweep<H: AcquireHost>(m: &AcquireMgr, h: &mut H) {
    let mut items = h.global_list();
    let mut chosen: Id = 0;
    let mut result_flag = false;
    for &slot in &m.slots {
        let b = slot;
        let j = if h.slot_present(b) && h.obj_v100(b) { b } else { 0 };
        if j == 0 {
            continue;
        }
        if h.obj_v22c(j, 0) {
            continue;
        }
        if !h.obj_v218(j) {
            continue;
        }
        if h.obj_is_dead(j) {
            continue;
        }
        if h.obj_is_disabled(j) {
            continue;
        }
        if h.obj_v214(j) != 0 {
            continue;
        }
        let proc = h.obj_proc(j);
        if h.proc_state(proc) != 0 {
            continue;
        }
        h.obj_f3100(j, 0);
        let p_obj4 = h.obj_f8810(j);
        let mut accepted: Id = 0;
        let mut visible = false;
        let mut x = false;
        let found = h.obj_f5f80(j);
        let mut refr38 = h.obj_f55f0(j);
        let tmp26 = h.obj_f6020(j);
        if tmp26 != 0 && h.obj_type(tmp26) == 13 {
            let p5c = h.proc_v270(proc);
            if p5c != 0 && h.obj_v008(p5c) == 13 {
                refr38 = h.obj_fee380(p5c);
            }
        }
        let mut q: Id = 0;
        if found != 0 {
            q = h.obj_facd80(found);
        }
        if found != 0 && h.obj_facce0(found) == 6 {
            q = h.obj_f7800(j);
        }
        if q == 0 {
            q = if proc != 0 { h.proc_v50c(proc) } else { 0 };
        }
        let object = h.proc_v4cc(proc);
        let mut idx13: i32 = -1;
        if refr38 != 0 && h.obj_f7210(refr38) && h.obj_f8810(refr38) == p_obj4 {
            accepted = refr38;
            chosen = h.obj_base(accepted);
            if h.base_fadd40(chosen) {
                visible = true;
            }
            idx13 = h.obj_f7070(accepted, true);
            if idx13 == -1 || !h.obj_fec140(accepted, idx13, object) {
                accepted = 0;
                x = true;
            }
        } else if q != 0 && h.obj_f7210(q) && h.obj_f8810(q) == p_obj4 {
            accepted = q;
            chosen = h.obj_base(accepted);
            if h.base_fadd40(chosen) {
                visible = true;
            }
            idx13 = h.obj_f7070(accepted, true);
            if idx13 == -1 || !h.obj_fec140(accepted, idx13, object) {
                accepted = 0;
                x = true;
            }
        } else if tmp26 != 0 && h.obj_type(tmp26) == 4 && h.obj_v13c(tmp26, j, 0, -1.0, 0) {
            if !h.obj_is_sitting(j) {
                h.proc_v280(proc, 1);
            }
            let mut idx = 0usize;
            while idx < items.len() {
                let item = items[idx];
                if h.node_is_empty(item) || accepted != 0 {
                    break;
                }
                let mut flag = false;
                if h.obj_f8810(item) == p_obj4
                    && (h.obj_f26c0(item) == 0 || h.obj_f3990(item, j, true))
                {
                    chosen = h.obj_base(item);
                    if h.base_fadd40(chosen) {
                        idx13 = h.obj_f7070(item, true);
                        if idx13 == -1 || !h.obj_fec140(item, idx13, object) {
                            h.list_remove_current(&mut items, idx);
                            items = h.global_list();
                            idx = 0;
                            flag = true;
                        } else {
                            accepted = item;
                            visible = true;
                        }
                    }
                }
                if !flag {
                    idx += 1;
                }
            }
        } else if tmp26 != 0 && h.obj_type(tmp26) == 3 && h.obj_v13c(tmp26, j, 0, -1.0, 0) {
            if h.obj_f6460(j) != 0 && !h.obj_f7390(j) {
                h.proc_v284(proc, j, 1);
                h.obj_v200(j, 1);
                let mut idx = 0usize;
                while idx < items.len() && !h.node_is_empty(items[idx]) && accepted == 0 {
                    let item = items[idx];
                    let mut flag = false;
                    if h.obj_f8810(item) == p_obj4 && item != 0 {
                        if h.obj_f26c0(item) == 0 || h.obj_f3990(item, j, true) {
                            chosen = h.obj_base(item);
                            if h.base_fadd30(chosen) {
                                idx13 = h.obj_f7070(item, true);
                                if idx13 == -1 || !h.obj_fec140(item, idx13, object) {
                                    h.list_remove_current(&mut items, idx);
                                    items = h.global_list();
                                    idx = 0;
                                    flag = true;
                                } else {
                                    accepted = item;
                                    visible = false;
                                }
                            }
                        }
                    }
                    if !flag {
                        idx += 1;
                    }
                }
            }
        }
        if accepted != 0 && h.obj_v1d0(j) != 0 {
            result_flag = h.obj_use(j, accepted, object, idx13, visible);
        } else if x {
            let origin = h.obj_v1f4(j);
            let pt = origin;
            let w = h.obj_world(j);
            let c = h.obj_cell(j);
            h.free_f1540(w, c, &origin, &pt);
            h.obj_feae0(j, &pt);
            h.obj_ea7f0(j);
        }
        let _ = chosen;
    }
    if result_flag {
        h.global_notify(0);
    }
    h.global_list_destroy();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Mock {
        destroyed: bool,
        notified: bool,
    }
    impl AcquireHost for Mock {
        fn global_list(&mut self) -> Vec<Id> { vec![] }
        fn global_list_destroy(&mut self) { self.destroyed = true; }
        fn global_notify(&mut self, _v: i32) { self.notified = true; }
        fn slot_present(&mut self, o: Id) -> bool { o != 0 }
        fn obj_v100(&mut self, _o: Id) -> bool { true }
        fn obj_v22c(&mut self, _o: Id, _x: i32) -> bool { false }
        fn obj_v218(&mut self, _o: Id) -> bool { true }
        fn obj_is_dead(&mut self, _o: Id) -> bool { false }
        fn obj_is_disabled(&mut self, _o: Id) -> bool { false }
        fn obj_v214(&mut self, _o: Id) -> i32 { 0 }
        fn obj_proc(&mut self, _o: Id) -> Id { 9 }
        fn proc_state(&mut self, _p: Id) -> i32 { 0 }
        fn obj_f3100(&mut self, _o: Id, _x: i32) {}
        fn obj_f8810(&mut self, _o: Id) -> i32 { 0 }
        fn obj_f5f80(&mut self, _o: Id) -> Id { 0 }
        fn obj_f55f0(&mut self, _o: Id) -> Id { 0 }
        fn obj_f6020(&mut self, _o: Id) -> Id { 0 }
        fn obj_type(&mut self, _o: Id) -> i32 { 0 }
        fn proc_v270(&mut self, _p: Id) -> Id { 0 }
        fn obj_v008(&mut self, _o: Id) -> i32 { 0 }
        fn obj_fee380(&mut self, _o: Id) -> Id { 0 }
        fn obj_facd80(&mut self, _o: Id) -> Id { 0 }
        fn obj_facce0(&mut self, _o: Id) -> i32 { 0 }
        fn obj_f7800(&mut self, _o: Id) -> Id { 0 }
        fn proc_v50c(&mut self, _p: Id) -> Id { 0 }
        fn proc_v4cc(&mut self, _p: Id) -> i64 { 0 }
        fn obj_f7210(&mut self, _o: Id) -> bool { false }
        fn obj_base(&mut self, _o: Id) -> Id { 0 }
        fn base_fadd40(&mut self, _b: Id) -> bool { false }
        fn base_fadd30(&mut self, _b: Id) -> bool { false }
        fn obj_f7070(&mut self, _o: Id, _b: bool) -> i32 { -1 }
        fn obj_fec140(&mut self, _o: Id, _i: i32, _ob: i64) -> bool { false }
        fn obj_v13c(&mut self, _o: Id, _j: Id, _x: i32, _f: f32, _y: i32) -> bool { false }
        fn obj_is_sitting(&mut self, _o: Id) -> bool { false }
        fn proc_v280(&mut self, _p: Id, _v: i32) {}
        fn proc_v284(&mut self, _p: Id, _j: Id, _v: i32) {}
        fn obj_v200(&mut self, _o: Id, _v: i32) {}
        fn obj_f6460(&mut self, _o: Id) -> i32 { 0 }
        fn obj_f7390(&mut self, _o: Id) -> bool { false }
        fn node_is_empty(&mut self, _i: Id) -> bool { false }
        fn obj_f26c0(&mut self, _o: Id) -> i32 { 0 }
        fn obj_f3990(&mut self, _o: Id, _j: Id, _b: bool) -> bool { false }
        fn list_remove_current(&mut self, items: &mut Vec<Id>, idx: usize) { items.remove(idx); }
        fn obj_v1d0(&mut self, _o: Id) -> Id { 0 }
        fn obj_use(&mut self, _o: Id, _a: Id, _ob: i64, _i: i32, _v: bool) -> bool { false }
        fn obj_v1f4(&mut self, _o: Id) -> V3 { V3::default() }
        fn obj_world(&mut self, _o: Id) -> Id { 0 }
        fn obj_cell(&mut self, _o: Id) -> Id { 0 }
        fn free_f1540(&mut self, _w: Id, _c: Id, _o: &V3, _p: &V3) {}
        fn obj_feae0(&mut self, _o: Id, _p: &V3) {}
        fn obj_ea7f0(&mut self, _o: Id) {}
    }

    #[test]
    fn acquire_no_slot_match() {
        let m = AcquireMgr { slots: vec![0, 0] };
        let mut h = Mock::default();
        acquire_sweep(&m, &mut h);
        assert!(h.destroyed); // final destroy runs unconditionally
        assert!(!h.notified);
    }
}
