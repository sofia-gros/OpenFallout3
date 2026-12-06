//! 0x00787f00 apply load buffer to player.
use crate::{Id, V3};

#[derive(Default)]
pub struct ApplyState {
    pub scale: f32,
    pub state_a: i32,
    pub saved_state: i32,
    pub mode: i32,
    pub state_d: bool,
    pub state: Id,
    pub kind: i32,
    pub value: f32,
    pub position: V3,
    pub saved_position: V3,
    pub cell: Id,
    pub saved_cell: Id,
    pub fov: f32,
    pub data: Id,
    pub quest: Id,
    pub quest_a: i32,
    pub quest_b: i32,
    pub proc: Id,
}

pub trait ApplyHost {
    fn call_f28b20(&mut self, buffer: Id);
    fn buffer_has_flag4(&mut self, buffer: Id) -> bool;
    fn call_febb30(&mut self, v: f32);
    fn call_f75570(&mut self, v: i32);
    fn call_f700b0(&mut self, b: bool);
    fn seam_fov_global(&mut self) -> f32; // global 0x00f6ea24
    fn set_seam_fov_global(&mut self, v: f32);
    fn call_f22a10(&mut self);
    fn call_f757e0(&mut self);
    fn camera_f5ce90(&mut self);
    fn call_f7d670(&mut self, v: i32);
    fn seam_manager_enabled(&mut self) -> bool; // global obj 0x0107a0d4 .enabled
    fn call_f86770(&mut self, v: f32, x: i32);
    fn call_f841a0(&mut self, state: Id, kind: i32, value: f32);
    fn call_f619f10(&mut self, v: i32);
    fn cell_parent(&mut self, c: Id) -> Id; // 0x004d3780
    fn fov_manager(&mut self, fov: f32); // 0x00aaeaf0 (fov,0,0,0)
    fn call_fada410(&mut self, f: f32);
    fn call_f6a2710(&mut self, buffer: Id, data: Id);
    fn call_f75210(&mut self);
    fn quest_f55e1b0(&mut self, q: Id, b: &mut i32, a: &mut i32);
    fn call_f619eb0(&mut self);
    fn call_f76eda0(&mut self, v: f32);
    fn check_f6f9660(&mut self) -> bool;
    fn proc_activate(&mut self, p: Id, x: i32);
    fn call_f7034e0(&mut self, a: i32, b: i32, c: i32);
    fn target_f6b6d00(&mut self, spell: Id, b: bool) -> bool;
    fn seam_spell_global(&mut self) -> Id; // global 0x0106c86c -> spell, may be 0
    fn manager_f619e90(&mut self) -> Id;
    fn call_f6983c0(&mut self, mgr: Id, a: i32, b: i32, c: i32);
    fn call_last(&mut self);
}

// 0x00787f00
pub fn apply_buffer<H: ApplyHost>(s: &mut ApplyState, h: &mut H, buffer: Id) {
    h.call_f28b20(buffer);
    if h.buffer_has_flag4(buffer) {
        h.call_febb30(s.scale);
    }
    s.saved_state = s.state_a;
    if s.mode != 0 {
        if s.state_d {
            h.call_f75570(1);
        }
        h.call_f700b0(s.state_a == 0);
    }
    if h.seam_fov_global() < 1.0 {
        h.set_seam_fov_global(1.0);
        h.call_f22a10();
    }
    h.call_f757e0();
    h.camera_f5ce90();
    h.call_f7d670(1);
    if h.seam_manager_enabled() {
        h.call_f86770(0.0, 1);
    }
    if s.state != 0 && s.kind != 3 {
        h.call_f841a0(s.state, s.kind, s.value);
        h.call_f619f10(2);
    }
    s.saved_position = s.position;
    if s.cell != 0 && h.cell_parent(s.cell) != 0 {
        s.saved_cell = h.cell_parent(s.cell);
    } else {
        s.saved_cell = s.cell;
    }
    // SetFov(fov): assign, manager call, free call
    h.fov_manager(s.fov);
    h.call_fada410(s.fov);
    h.call_f6a2710(buffer, s.data);
    h.call_f75210();
    if s.quest != 0 {
        let (mut b, mut a) = (s.quest_b, s.quest_a);
        h.quest_f55e1b0(s.quest, &mut b, &mut a);
        s.quest_b = b;
        s.quest_a = a;
    }
    h.call_f619eb0();
    h.call_f76eda0(0.0);
    if h.check_f6f9660() {
        h.proc_activate(s.proc, 0);
        h.call_f7034e0(1, 0, 0);
    }
    let spell = h.seam_spell_global();
    if h.target_f6b6d00(spell, true) {
        let mgr = h.manager_f619e90();
        h.call_f6983c0(mgr, 1, 1, 1);
        let mgr = h.manager_f619e90();
        h.call_f6983c0(mgr, 0, 1, 1);
    }
    h.call_last();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Mock {
        calls: Vec<&'static str>,
    }
    impl ApplyHost for Mock {
        fn call_f28b20(&mut self, _b: Id) { self.calls.push("f28b20"); }
        fn buffer_has_flag4(&mut self, _b: Id) -> bool { false }
        fn call_febb30(&mut self, _v: f32) { self.calls.push("febb30"); }
        fn call_f75570(&mut self, _v: i32) { self.calls.push("f75570"); }
        fn call_f700b0(&mut self, _b: bool) { self.calls.push("f700b0"); }
        fn seam_fov_global(&mut self) -> f32 { 2.0 }
        fn set_seam_fov_global(&mut self, _v: f32) { self.calls.push("setfov"); }
        fn call_f22a10(&mut self) { self.calls.push("f22a10"); }
        fn call_f757e0(&mut self) { self.calls.push("f757e0"); }
        fn camera_f5ce90(&mut self) { self.calls.push("cam"); }
        fn call_f7d670(&mut self, _v: i32) { self.calls.push("f7d670"); }
        fn seam_manager_enabled(&mut self) -> bool { false }
        fn call_f86770(&mut self, _v: f32, _x: i32) { self.calls.push("f86770"); }
        fn call_f841a0(&mut self, _s: Id, _k: i32, _v: f32) { self.calls.push("f841a0"); }
        fn call_f619f10(&mut self, _v: i32) { self.calls.push("f619f10"); }
        fn cell_parent(&mut self, _c: Id) -> Id { 0 }
        fn fov_manager(&mut self, _f: f32) { self.calls.push("fovmgr"); }
        fn call_fada410(&mut self, _f: f32) { self.calls.push("fada410"); }
        fn call_f6a2710(&mut self, _b: Id, _d: Id) { self.calls.push("f6a2710"); }
        fn call_f75210(&mut self) { self.calls.push("f75210"); }
        fn quest_f55e1b0(&mut self, _q: Id, _b: &mut i32, _a: &mut i32) { self.calls.push("quest"); }
        fn call_f619eb0(&mut self) { self.calls.push("f619eb0"); }
        fn call_f76eda0(&mut self, _v: f32) { self.calls.push("f76eda0"); }
        fn check_f6f9660(&mut self) -> bool { false }
        fn proc_activate(&mut self, _p: Id, _x: i32) { self.calls.push("activate"); }
        fn call_f7034e0(&mut self, _a: i32, _b: i32, _c: i32) { self.calls.push("f7034e0"); }
        fn target_f6b6d00(&mut self, _s: Id, _b: bool) -> bool { false }
        fn seam_spell_global(&mut self) -> Id { 0 }
        fn manager_f619e90(&mut self) -> Id { 5 }
        fn call_f6983c0(&mut self, _m: Id, _a: i32, _b: i32, _c: i32) { self.calls.push("f6983c0"); }
        fn call_last(&mut self) { self.calls.push("last"); }
    }

    #[test]
    fn apply_buffer_sequence() {
        let mut s = ApplyState::default();
        let mut h = Mock::default();
        apply_buffer(&mut s, &mut h, 3);
        assert_eq!(
            h.calls,
            vec![
                "f28b20", "f757e0", "cam", "f7d670", "fovmgr", "fada410", "f6a2710", "f75210",
                "f619eb0", "f76eda0", "last"
            ]
        );
    }
}
