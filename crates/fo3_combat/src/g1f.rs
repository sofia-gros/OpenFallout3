//! Group 1F: candidate selection (0x00799410), arrival handling (0x00783280),
//! nearest-enemy search (0x0078cd90), combat-controller constructor (0x0079a3f0).

use crate::Id;
use crate::g1a::Vec3;
use crate::g1d::P3;

// ---------- 0x00799410 ----------
pub trait CandHost {
    fn owner_submit_record(&mut self, owner: Id, rec: u32); // 0x006f8de0
    fn owner_submit_output(&mut self, owner: Id, out: [f32; 3]); // same call, record built from output vector
    fn owner_check_a(&mut self, owner: Id) -> bool; // 0x006f8d80
    fn owner_check_b(&mut self, owner: Id) -> bool; // 0x006f8c60
    fn owner_apply(&mut self, owner: Id, value: f32) -> [f32; 3]; // virtual Apply
    fn owner_reference(&mut self, owner: Id) -> [f32; 3]; // free call 0x007b7d20
    fn owner_result_z(&self, owner: Id) -> f32; // GetResult()->z
    fn owner_reset(&mut self, owner: Id); // 0x006f8e10
    fn global_value(&self) -> f32; // global float at 0x00f5f610 (seam)
}
pub struct CandState {
    pub owner: Id,          // field at +0xBC
    pub bytes_140: [u8; 3], // bytes at +0x140,+0x141,+0x142
    pub records: [u32; 2],  // record array at +0x128 (opaque record ids)
}
/// Faithful port of 0x00799410.
pub fn pick_candidate<H: CandHost>(h: &mut H, s: &CandState) {
    let owner = s.owner;
    let mut maximum: u32 = 1;
    let mut selected: u32 = u32::MAX;
    for i in 0..2u32 {
        let value = s.bytes_140[i as usize] as u32;
        if value >= maximum {
            maximum = value;
            selected = i;
        }
    }
    if selected != u32::MAX && maximum >= s.bytes_140[2] as u32 + 1 {
        h.owner_submit_record(owner, s.records[selected as usize]);
        return;
    }
    if h.global_value() > 0.0 && h.owner_check_a(owner) && h.owner_check_b(owner) {
        let gv = h.global_value();
        let mut output = h.owner_apply(owner, gv);
        let reference = h.owner_reference(owner);
        let pair = reference[2] as f64;
        output[2] = (pair - h.owner_result_z(owner) as f64 + output[2] as f64) as f32;
        h.owner_submit_output(owner, output);
    } else {
        h.owner_reset(owner);
    }
}

// ---------- 0x00783280 ----------
pub struct ArrivalState {
    pub dest_form: Id,
    pub destination: P3,
    pub rotation: P3,
    pub position: P3,
}
pub trait ArrivalHost {
    fn show_message(&mut self); // free call 0x0061b850 with global string args (seams)
    fn form_type(&self, form: Id) -> i32;
    fn place_at_dest_a(&mut self, s: &ArrivalState, form: Id); // 0x00782b00(dest, rot, form, false)
    fn place_at_dest_b(&mut self, s: &ArrivalState, form: Id); // 0x007820f0(dest, rot, form, false)
    fn controller(&mut self) -> Id; // 0x00764ea0
    fn controller_flag_byte(&self, c: Id) -> u8;
    fn set_position_from_dest(&mut self, s: &mut ArrivalState); // 0x004eeae0(&destination)
    fn controller_apply(&mut self, c: Id, dest: P3); // 0x004e6580
    fn cell_for_grid(&mut self, gx: i32, gy: i32, form: Id) -> Id; // manager call 0x0043c690
    fn set_parent_cell(&mut self, cell: Id);
    fn scene_node(&mut self) -> Id;
    fn aux_node(&mut self) -> Id;
    fn node_set_position(&mut self, node: Id, p: P3);
    fn node_update_a(&mut self, node: Id); // free call 0x008da3b0(node, true)
    fn node_update_b(&mut self, node: Id); // 0x008264c0 with fresh update-data
}
/// Faithful port of 0x00783280. Canon shows the message before the branch in both
/// paths (compiler-merged); the draft calls it once per path in the same position
/// relative to observable effects. Note: canon dereferences the scene node without
/// a null check in the light path (possible UB in canon, not reproduced; host seam).
pub fn arrive<H: ArrivalHost>(h: &mut H, s: &mut ArrivalState, arg: u8) {
    if s.dest_form == 0 {
        return;
    }
    if arg != 0 {
        h.show_message();
        let form = s.dest_form;
        if form == 0 {
            return;
        }
        match h.form_type(form) {
            0x41 => h.place_at_dest_a(s, form),
            0x39 => h.place_at_dest_b(s, form),
            _ => {}
        }
        return;
    }
    h.show_message();
    let controller = h.controller();
    if controller != 0 && (h.controller_flag_byte(controller) & 1) == 0 {
        s.destination.z = s.position.z;
    }
    let target = s.destination;
    h.set_position_from_dest(s);
    if controller != 0 {
        h.controller_apply(controller, target);
    }
    let form = s.dest_form;
    if form != 0 {
        let cell = match h.form_type(form) {
            0x41 => {
                let x = (s.destination.x as i32) >> 12;
                let y = (s.destination.y as i32) >> 12;
                h.cell_for_grid(x, y, form)
            }
            0x39 => form,
            _ => 0,
        };
        if cell != 0 {
            h.set_parent_cell(cell);
            h.set_parent_cell(cell); // canon calls it twice
        }
    }
    let node = h.scene_node();
    let other = h.aux_node();
    h.node_set_position(node, target);
    h.node_set_position(other, target);
    h.node_update_a(node);
    h.node_update_a(other);
    h.node_update_b(node);
    h.node_update_b(other);
}

// ---------- 0x0078cd90 ----------
pub trait EnemyHost {
    fn player(&self) -> Id; // global 0x0107a104
    fn ref_v100(&mut self, r: Id) -> bool;
    fn ref_blocked0(&mut self, r: Id) -> bool; // virtual at +0x22c with arg 0, negated in canon
    fn ref_field_fc(&self, r: Id) -> i32; // field at +0xFC
    fn ref_sub_index(&mut self, r: Id, a1: i32, is_player: bool) -> i32; // sub-object call 0x0044f6a0
    fn ref_perception(&mut self, r: Id) -> i32; // process virtual +0x2d0 vs player, >0 tested
    fn ref_v21c(&mut self, r: Id) -> bool;
    fn ref_distance_to_player(&mut self, r: Id) -> f32; // 0x004edbf0(player,0,0)
}
/// Faithful port of 0x0078cd90.
pub fn find_enemy<H: EnemyHost>(h: &mut H, refs: &[Id], a1: i32, a2: bool, a3: bool) -> Id {
    let mut best_dist = 10000.0f32;
    let mut result: Id = 0;
    let mut alt: Id = 0;
    let mut other: Id = 0;
    let mut alt2: Id = 0;
    let player = h.player();
    let mut i = 0usize;
    while !((result != 0 && a3) || i >= refs.len()) {
        let r = refs[i];
        i += 1;
        if r == 0 || !h.ref_v100(r) || h.ref_blocked0(r) || h.ref_field_fc(r) == 3 {
            continue;
        }
        let idx = h.ref_sub_index(r, a1, r == player);
        if idx > -1 && (!a2 || h.ref_perception(r) > 0) {
            result = r;
            if a3 {
                let dist = h.ref_distance_to_player(r);
                if dist < best_dist {
                    alt = r;
                    if h.ref_v21c(r) {
                        alt2 = r;
                        alt = 0;
                    }
                    best_dist = dist;
                }
            }
            if h.ref_v21c(r) {
                other = r;
                result = 0;
            }
        }
    }
    if result == 0 && other != 0 {
        result = other;
        if a3 {
            alt = alt2;
            result = alt;
        }
    } else if a3 && alt != 0 {
        result = alt;
    }
    result
}

// ---------- 0x0079a3f0 combat-controller constructor ----------
pub struct CtorState {
    pub context: Id,
    pub state_phase: f32,
    pub update_timer: f32,
    pub elapsed: f32,
    pub actor: Id,
    pub cc: f32,   // +0xCC = 128.0
    pub d0: f32,   // +0xD0 = 64.0
    pub e0: f32,   // +0xE0 = -1.0
    pub c6: u8,    // +0xC6 = 0xFF
    pub d4: bool,
    pub d5: bool,
    pub d8: f32,   // 1.0
    pub dc: f32,   // 1.0
    pub package_type: i32, // 0xC
    pub f148: f32,
}
pub trait CtorHost {
    fn counter(&self) -> i32; // global 0x0108c670
    fn set_counter(&mut self, v: i32);
    fn now(&self) -> f32; // global 0x0108cba0
    fn base_init(&mut self, arg: i32); // 0x005a85f0(0x12)
    fn new_state(&mut self, phase: f32); // state object ctor(this, phase)
    fn actor_process_target(&mut self, actor: Id) -> Id; // process GetCombatTarget
    fn set_target(&mut self, target: Id); // 0x00798c90
}
/// Faithful port of the constructor body at 0x0079a3f0 (assignment order preserved
/// for the observable fields; zeroed arrays are default state).
pub fn construct_controller<H: CtorHost>(h: &mut H, actor: Id, context: Id, target_in: Id) -> CtorState {
    let stagger = h.counter() % 10;
    h.set_counter(h.counter() + 1);
    let phase = stagger as f32 * 0.1;
    let mut s = CtorState {
        context,
        state_phase: phase,
        update_timer: 0.0,
        elapsed: 0.0,
        actor,
        cc: 0.0,
        d0: 0.0,
        e0: 0.0,
        c6: 0,
        d4: false,
        d5: false,
        d8: 0.0,
        dc: 0.0,
        package_type: 0,
        f148: 0.0,
    };
    h.new_state(phase);
    s.update_timer = h.now();
    s.elapsed = 0.1;
    s.f148 = 0.0;
    h.base_init(0x12);
    s.e0 = -1.0;
    s.cc = 128.0;
    s.d0 = 64.0;
    s.d4 = true;
    s.d8 = 1.0;
    s.d5 = true;
    s.dc = 1.0;
    s.c6 = 0xff;
    s.package_type = 0xc;
    let mut target = target_in;
    if actor != 0 {
        if target == 0 {
            target = h.actor_process_target(actor);
        }
        h.set_target(target);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    struct EH { player: Id }
    impl EnemyHost for EH {
        fn player(&self) -> Id { self.player }
        fn ref_v100(&mut self, _r: Id) -> bool { true }
        fn ref_blocked0(&mut self, _r: Id) -> bool { false }
        fn ref_field_fc(&self, _r: Id) -> i32 { 0 }
        fn ref_sub_index(&mut self, _r: Id, _a: i32, _p: bool) -> i32 { 0 }
        fn ref_perception(&mut self, _r: Id) -> i32 { 1 }
        fn ref_v21c(&mut self, _r: Id) -> bool { false }
        fn ref_distance_to_player(&mut self, _r: Id) -> f32 { 5.0 }
    }
    #[test]
    fn enemy_first_match_without_a3() {
        // precondition: a3=false -> loop does not early-stop on result; last matching ref wins as result,
        // but v21c false and alt unused, so result = last ref
        let mut h = EH { player: 99 };
        assert_eq!(find_enemy(&mut h, &[11, 12], 0, false, false), 12);
    }
    #[test]
    fn factory_ctor_defaults() {
        struct TH { c: i32 }
        impl CtorHost for TH {
            fn counter(&self) -> i32 { self.c }
            fn set_counter(&mut self, v: i32) { self.c = v; }
            fn now(&self) -> f32 { 42.0 }
            fn base_init(&mut self, _a: i32) {}
            fn new_state(&mut self, _p: f32) {}
            fn actor_process_target(&mut self, _a: Id) -> Id { 0 }
            fn set_target(&mut self, _t: Id) {}
        }
        let mut h = TH { c: 13 };
        let s = construct_controller(&mut h, 0, 7, 0);
        assert_eq!(s.state_phase, 3.0 * 0.1);
        assert_eq!(h.c, 14);
        assert_eq!(s.update_timer, 42.0);
        assert_eq!(s.elapsed, 0.1);
        assert_eq!(s.cc, 128.0);
        assert_eq!(s.c6, 0xff);
        assert_eq!(s.package_type, 0xc);
        let _ = Vec3::default();
    }
}
