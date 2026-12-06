//! Group 1B: cell teleport prep (0x00783100), actor reset cascade (0x00783860),
//! event broadcast (0x0078d2a0).

use crate::Id;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Pos {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

// ---------- 0x00783100 ----------
pub trait CellHost {
    fn pre_call(&mut self); // free call at 0x00c24b70
    fn find_cell_by_name(&mut self, name: Id) -> Id; // handler at global 0x0106cdcc, call 0x0043c600
    fn flush_present(&self) -> bool; // global 0x01070b50 non-null
    fn flush_call(&mut self); // 0x004c1be0
    fn find_world_by_name(&mut self, name: Id) -> (Id, i32, i32); // 0x0043c730 (world, y, x)
    fn cell_flags24(&self, cell: Id) -> i32;
    fn cell_world(&mut self, cell: Id) -> Id; // 0x004d3780
    fn cell_grid_a(&mut self, cell: Id) -> i32; // 0x004d3430
    fn cell_grid_b(&mut self, cell: Id) -> i32; // 0x004d3450
    fn enter_world(&mut self, cell: Id, world: Id); // 0x00774e90
    fn world_cell_at(&mut self, world: Id, a: i32, b: i32) -> Id; // 0x00503ea0
    fn cell_pose(&mut self, cell: Id) -> (Pos, [f32; 3]); // 0x004e1a70 with default rotation global
    fn move_to_pose(&mut self, pos: Pos, rot: [f32; 3], cell: Id); // 0x007820f0 flag=true
    fn land_height(&mut self, pos: &Pos) -> f32; // land global 0x0107a0d8, call 0x00435870
    fn vcall_set_pos(&mut self, pos: &Pos); // vtable slot +0x2a8
}
/// Faithful port of the canon body at 0x00783100.
pub fn teleport_to_cell<H: CellHost>(h: &mut H, name: Id, mut cell: Id) {
    h.pre_call();
    let mut pos = Pos::default();
    let mut world: Id = 0;
    if cell == 0 {
        cell = h.find_cell_by_name(name);
    }
    if h.flush_present() {
        h.flush_call();
    }
    if cell == 0 {
        let (w, y, x) = h.find_world_by_name(name);
        world = w;
        if world != 0 {
            h.enter_world(cell, world);
            cell = h.world_cell_at(world, y, x);
        }
    } else if h.cell_flags24(cell) & 1 == 0 {
        world = h.cell_world(cell);
        if world != 0 {
            h.enter_world(cell, world);
            let a = h.cell_grid_a(cell);
            let b = h.cell_grid_b(cell);
            h.world_cell_at(world, a, b);
        }
    }
    if cell != 0 {
        let (p, rot) = h.cell_pose(cell);
        pos = p;
        h.move_to_pose(pos, rot, cell);
        if h.cell_flags24(cell) & 1 == 0 {
            let height = h.land_height(&pos);
            pos.z = if height >= 0.0 { height } else { 0.0 };
            h.vcall_set_pos(&pos);
        }
    }
    let _ = world;
}

// ---------- 0x00783860 ----------
pub struct ResetGlobals {
    pub manager_present: bool, // global pointer at 0x01079ca4, field +0x48 tested
    pub manager_field48: i32,
}
pub trait ResetHost {
    fn base_reset(&mut self, flags: u32); // 0x007289f0
    fn clear_globals(&mut self); // writes 0 to globals 0x0107ba34 / 0x0107ba3c
    fn sub_reset_a(&mut self); // 0x0076cc20
    fn container_clear_global(&mut self); // global container 0x0107bd58, call 0x006c8220
    fn field_1cc(&self) -> Id;
    fn pair_call(&mut self, target: Id); // free call 0x006a2210(target, this)
    fn field_5ec(&self) -> Id;
    fn target_notify(&mut self, target: Id); // 0x00461190
    fn tick_now(&mut self) -> u32; // function pointer global 0x00d9b090
    fn set_field_6d8(&mut self, v: u32);
    fn sub_reset_b(&mut self); // 0x00780cc0
    fn container_clear_784(&mut self); // container at +0x784, call 0x006c8220
    fn sub_at_7b0(&mut self, flags: u32); // sub-object at +0x7B0, call 0x0078c030
    fn set_field_6b9(&mut self);
}
/// Faithful port of the canon body at 0x00783860.
pub fn reset_actor<H: ResetHost>(h: &mut H, g: &ResetGlobals, flags: u32) {
    h.base_reset(flags);
    if g.manager_present && g.manager_field48 == 0 {
        h.clear_globals();
        h.sub_reset_a();
        h.container_clear_global();
        let target = h.field_1cc();
        h.pair_call(target);
        if flags & 0x1000_0000 != 0 {
            let special = h.field_5ec();
            if special != 0 {
                h.target_notify(special);
            }
        }
        let tick = h.tick_now();
        h.set_field_6d8(tick);
        h.sub_reset_b();
        h.container_clear_784();
    }
    h.sub_at_7b0(flags);
    h.set_field_6b9();
}

// ---------- 0x0078d2a0 event broadcast ----------
pub struct BroadcastGlobals {
    pub begin: u32,       // global 0x0107c0b4
    pub end: u32,         // global 0x0107c0d0
    pub special_event: Id, // global 0x0107a104
    pub actors: Vec<Id>,  // global array 0x0107c0a8 indexed from begin
}
pub trait BroadcastHost {
    fn actor_vcall_test(&mut self, actor: Id, slot: usize) -> bool; // slot 0x100/4 = 64, and 0x21c/4 = 135
    fn actor_handles_event(&mut self, actor: Id, event: Id) -> bool; // 0x00703950
    fn actor_notify_vcall(&mut self, actor: Id, event: Id); // vtable slot 0x428/4 = 266
    fn actor_is_local(&mut self, actor: Id) -> bool; // 0x006f6ff0
    fn actor_key_id(&mut self, actor: Id) -> Option<u32>; // base->key chain, key call 0x005ad6c0; None if any null
    fn actor_reset_flag(&mut self, actor: Id); // 0x00704050(0)
    fn actor_process_notify(&mut self, actor: Id); // process vtable slot 0x63c/4 = 399, arg 1
    fn actor_on_special(&mut self, actor: Id); // 0x00703a00
    fn actor_metadata_touch(&mut self, actor: Id); // metadata call 0x00413bf0
    fn actor_attachment_id(&mut self, actor: Id) -> u32; // metadata call 0x0040e4f0, id at +0xC, 0 if null
    fn actor_root_data(&self, actor: Id) -> u32; // root at +0x1C, data at +0x5C
    fn actor_gather_equipment(&mut self, actor: Id, cap: u32, data: u32, attach: u32) -> Vec<Id>; // 0x007032b0, cap 128
    fn equipment_flags(&self, item: Id) -> u32; // field at +0x34
    fn equipment_apply(&mut self, item: Id); // 0x005512f0(16, 0)
}
/// Faithful port of the canon body at 0x0078d2a0.
pub fn broadcast_event<H: BroadcastHost>(h: &mut H, g: &BroadcastGlobals, event: Id, suppress: bool) {
    let mut index = g.begin;
    let mut saved_index = index;
    if index < g.end {
        loop {
            let actor = g.actors[(index - g.begin) as usize];
            if actor != 0 && h.actor_vcall_test(actor, 64) {
                if h.actor_handles_event(actor, event) {
                    h.actor_notify_vcall(actor, event);
                } else if !suppress && h.actor_is_local(actor) {
                    if let Some(key) = h.actor_key_id(actor) {
                        if key == event || event == 0 {
                            h.actor_reset_flag(actor);
                            h.actor_process_notify(actor);
                        }
                    }
                }
                if event == g.special_event {
                    h.actor_on_special(actor);
                    h.actor_metadata_touch(actor);
                    if h.actor_vcall_test(actor, 135) {
                        let data = h.actor_root_data(actor);
                        let attach = h.actor_attachment_id(actor);
                        let items = h.actor_gather_equipment(actor, 128, data, attach);
                        for item in items {
                            if item != 0 && ((h.equipment_flags(item) >> 4) as u8 & 1) != 0 {
                                h.equipment_apply(item);
                            }
                        }
                        index = saved_index;
                    }
                }
            }
            saved_index = index + 1;
            index = saved_index;
            if index >= g.end {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct CH {
        log: Vec<String>,
        height: f32,
        world: Id,
    }
    impl CellHost for CH {
        fn pre_call(&mut self) { self.log.push("pre".into()); }
        fn find_cell_by_name(&mut self, _n: Id) -> Id { self.log.push("find_cell".into()); 0 }
        fn flush_present(&self) -> bool { false }
        fn flush_call(&mut self) {}
        fn find_world_by_name(&mut self, _n: Id) -> (Id, i32, i32) { (0, 0, 0) }
        fn cell_flags24(&self, _c: Id) -> i32 { 0 }
        fn cell_world(&mut self, _c: Id) -> Id { self.world }
        fn cell_grid_a(&mut self, _c: Id) -> i32 { 0 }
        fn cell_grid_b(&mut self, _c: Id) -> i32 { 0 }
        fn enter_world(&mut self, _c: Id, _w: Id) {}
        fn world_cell_at(&mut self, _w: Id, _a: i32, _b: i32) -> Id { 0 }
        fn cell_pose(&mut self, _c: Id) -> (Pos, [f32; 3]) { (Pos { x: 0.0, y: 0.0, z: 9.0 }, [0.0; 3]) }
        fn move_to_pose(&mut self, _p: Pos, _r: [f32; 3], _c: Id) { self.log.push("move".into()); }
        fn land_height(&mut self, _p: &Pos) -> f32 { self.height }
        fn vcall_set_pos(&mut self, p: &Pos) { self.log.push(format!("setpos:{}", p.z)); }
    }
    #[test]
    fn cell_height_negative_clamps_to_zero() {
        // precondition: cell given non-null, flag bit0 clear, world null, height -1
        let mut h = CH { height: -1.0, ..Default::default() };
        teleport_to_cell(&mut h, 5, 42);
        assert_eq!(h.log, vec!["pre".to_string(), "move".to_string(), "setpos:0".to_string()]);
    }
    #[test]
    fn cell_height_positive_used() {
        let mut h = CH { height: 2.5, ..Default::default() };
        teleport_to_cell(&mut h, 5, 42);
        assert_eq!(h.log.last().unwrap(), "setpos:2.5");
    }
    #[test]
    fn reset_skips_block_when_manager_field_nonzero() {
        struct RH { log: Vec<String> }
        impl ResetHost for RH {
            fn base_reset(&mut self, _f: u32) { self.log.push("base".into()); }
            fn clear_globals(&mut self) { self.log.push("clear".into()); }
            fn sub_reset_a(&mut self) {}
            fn container_clear_global(&mut self) {}
            fn field_1cc(&self) -> Id { 0 }
            fn pair_call(&mut self, _t: Id) {}
            fn field_5ec(&self) -> Id { 0 }
            fn target_notify(&mut self, _t: Id) {}
            fn tick_now(&mut self) -> u32 { 0 }
            fn set_field_6d8(&mut self, _v: u32) {}
            fn sub_reset_b(&mut self) {}
            fn container_clear_784(&mut self) {}
            fn sub_at_7b0(&mut self, _f: u32) { self.log.push("sub7b0".into()); }
            fn set_field_6b9(&mut self) { self.log.push("set6b9".into()); }
        }
        let mut h = RH { log: vec![] };
        let g = ResetGlobals { manager_present: true, manager_field48: 3 };
        reset_actor(&mut h, &g, 0);
        assert_eq!(h.log, vec!["base".to_string(), "sub7b0".to_string(), "set6b9".to_string()]);
    }
}
