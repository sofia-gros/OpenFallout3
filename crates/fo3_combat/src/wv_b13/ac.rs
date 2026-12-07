//! Batch AC drafts (250-600-line bodies).
use super::Log;

// 0x007c9290: init sound-and-notify (reason, skip): result = false. If
// base form bit5 of flags60 and bit9 of flags_c0 clear: if the action
// object busy check: action stop; if busy again: action finish. If
// !skip: info = base form info; if info: text = info text or the
// shared default string; build sound handle via manager (text,
// 0x4102, info); handle set position (own position virtual); handle
// play (0). flags_c0 |= 0x200. allowed/tagged as in the search family
// (owner field virtual-100 check, else tagged lookup type 8). If
// !skip and (field dc != FLT_MAX sentinel 3.4028234663852886e+38 or
// can-take sibling (reason, allowed, tagged)): global notify (11, 1);
// if the global count > 0: call the player virtual at 0x478 (player,
// count). result = true. Return result.
pub fn init_sound_notify(
    form_bit5: bool,
    flags_c0: &mut u32,
    action_busy: [bool; 2],
    skip: bool,
    has_info: bool,
    has_info_text: bool,
    field_dc: f32,
    can_take: bool,
    global_count: i32,
    log: &mut Log,
) -> bool {
    let mut result = false;
    if form_bit5 && (*flags_c0 >> 9) & 1 == 0 {
        if action_busy[0] {
            log.rec("action_stop()");
            if action_busy[1] {
                log.rec("action_finish()");
            }
        }
        if !skip {
            if has_info {
                log.rec(if has_info_text { "manager_build(text,0x4102,info)" } else { "manager_build(default_text,0x4102,info)" });
                log.rec("handle_set_position(own_pos)");
                log.rec("handle_play(0)");
            }
        }
        *flags_c0 |= 0x200;
        if !skip && field_dc == 3.4028234663852886e+38f32 {
            log.rec("can_take_sibling(reason,allowed,tagged)");
        }
        if !skip && (field_dc != 3.4028234663852886e+38f32 || can_take) {
            log.rec("global_notify(11,1)");
            if global_count > 0 {
                log.rec("player_virtual_478(player,count)");
            }
        }
        result = true;
    }
    result
}

// 0x007ca1c0: update node from player: if bit2 of flags and !bit3 and
// global mode != 4, return. n = player parent node (virtual); if null:
// n = own node (virtual). If (bit18 or !bit2) and mode == 4 and the
// global selection call returns an object with field4 nonzero:
// allocate 0x14 bytes; field138 = allocation ? construct : null. If
// field114 zero: player helper (this, n, &field20.z, &field20,
// &field2c, shared const, shared const) — the same constant twice. n =
// own node (virtual); if n: n position = own position (virtual); build
// rotation from field20 (z, x, y); n rotation = it.
pub fn update_node_from_player(
    flags: u32,
    mode: i32,
    has_player_node: bool,
    selection_ok: bool,
    alloc_ok: bool,
    field114: i32,
    has_own_node: bool,
    field138_set: &mut bool,
    log: &mut Log,
) {
    let bit = |n: u32| (flags >> n) & 1 == 1;
    if bit(2) && !bit(3) && mode != 4 {
        return;
    }
    log.rec(if has_player_node { "player_parent_node()" } else { "own_node()" });
    if (bit(18) || !bit(2)) && mode == 4 && selection_ok {
        log.rec("alloc(0x14)");
        *field138_set = alloc_ok;
        if alloc_ok {
            log.rec("construct_obj138()");
        }
    }
    if field114 == 0 {
        log.rec("player_helper(this,n,&f20.z,&f20,&f2c,const,const)");
    }
    log.rec("own_node()");
    if has_own_node {
        log.rec("node_pos_assign(own_pos)");
        log.rec("matrix_from(f20.z,f20.x,f20.y)");
        log.rec("node_rot_assign()");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sound_notify_flow() {
        let mut log = Log::default();
        let mut flags = 0u32;
        assert!(init_sound_notify(true, &mut flags, [true, true], false, true, false, 0.0, false, 2, &mut log));
        assert!((flags & 0x200) != 0);
        let mut flags2 = 1 << 9;
        assert!(!init_sound_notify(true, &mut flags2, [false, false], false, false, false, 0.0, false, 0, &mut log));
    }

    #[test]
    fn node_update_gate() {
        let mut log = Log::default();
        let mut set = false;
        update_node_from_player(1 << 2, 0, true, false, false, 1, true, &mut set, &mut log);
        assert!(log.0.is_empty());
        update_node_from_player(0, 4, true, true, true, 0, true, &mut set, &mut log);
        assert!(set);
    }
}

// 0x007cb6a0: projectile load: call base load (buffer). Read in canon
// order: c0, c4, cc, c8, d0, d4, d8, dc, e0 (4 each); form id read and
// resolve with the weapon cast into field f0; read refs f4, f8; read
// fc (12), 108 (4), 110 (1), 11c (4), transform (36). If version >=
// 13: read transform translate (12) and scale (4). If version >= 8:
// read e4, e8. If version >= 14: read ec. cause id = 0xffffffff; read
// (4); field118 = resolve (cause id). If version >= 3: read has-extra
// (1); if set: allocate extra list; load it; if its count is zero:
// clear it, delete it, field13c = null. If version >= 14: count =
// read count; loop count times: allocate impact; impact load; if no
// node (virtual): impact field28 = 0; append to list. If version >=
// 16: read byte 88 (1).
pub fn projectile_load(
    version: u32,
    has_extra: bool,
    extra_count: i32,
    impact_count: u32,
    has_node: bool,
    log: &mut Log,
) {
    log.rec("base_load(buf)");
    for tag in ["r_c0", "r_c4", "r_cc", "r_c8", "r_d0", "r_d4", "r_d8", "r_dc", "r_e0", "r_form_resolve", "r_ref_f4", "r_ref_f8", "r_fc", "r_108", "r_110", "r_11c", "r_transform"] {
        log.rec(tag);
    }
    if version >= 13 {
        log.rec("r_transform_translate");
        log.rec("r_transform_scale");
    }
    if version >= 8 {
        log.rec("r_e4");
        log.rec("r_e8");
    }
    if version >= 14 {
        log.rec("r_ec");
    }
    log.rec("r_cause_id");
    log.rec("resolve_cause()");
    if version >= 3 {
        log.rec("r_has_extra");
        if has_extra {
            log.rec("extra_alloc_load()");
            if extra_count == 0 {
                log.rec("extra_clear_delete()");
            }
        }
    }
    if version >= 14 {
        log.rec("r_impact_count");
        for _ in 0..impact_count {
            log.rec("impact_alloc_load()");
            if !has_node {
                log.rec("impact_field28_clear()");
            }
            log.rec("list_append(impact)");
        }
    }
    if version >= 16 {
        log.rec("r_byte88");
    }
}

// 0x007cba30: process reset (arg): call base reset (arg). While the
// impact list is non-empty: delete the head item; remove head. Then
// the same default assignments as the constructor family (c0 = 0, c4
// = 1, c8 = 1, cc/d0/d4 = 0, 108 = 0, d8 = 1, point fc = zero, f0/f4/
// f8 = 0, pointer clears, the smart pointer released via its clear
// call if present, 11c = 0, dc = shared float, 110 = false, 88 =
// false, e0 = 0, ec = 1, sub-object init, 138 = 0). Object at 13c: if
// present: call its clear; heap-free it; field13c = null. If bit2 of
// arg field28: call the refresh virtual (0x308).
pub fn process_reset(impact_items: usize, has_smart: bool, has_obj13c: bool, arg_flags: u32, shared_float: f32, log: &mut Log) -> ProcessDefaults2 {
    log.rec("base_reset(arg)");
    for _ in 0..impact_items {
        log.rec("delete_head_item()");
        log.rec("remove_head()");
    }
    log.rec("ptr10c_clear()");
    log.rec("ptr114_clear()");
    if has_smart {
        log.rec("smart_clear_call()");
    }
    log.rec("sub8c_init()");
    if has_obj13c {
        log.rec("obj13c_clear()");
        log.rec("heap_free(obj13c)");
    }
    if (arg_flags >> 2) & 1 == 1 {
        log.rec("refresh_virtual_308()");
    }
    ProcessDefaults2 {
        shared_float,
        field_c0: 0,
        field_c4: 1.0,
        field_c8: 1.0,
        field_cc: 0.0,
        field_d0: 0.0,
        field_d4: 0.0,
        field_108: 0.0,
        field_d8: 1.0,
        point_fc: [0.0; 3],
        field_f0: 0,
        field_f4: 0,
        field_f8: 0,
        field_11c: 0.0,
        field_110: false,
        field_88: false,
        field_e0: 0.0,
        field_ec: 1.0,
        field_138: 0,
    }
}
#[derive(PartialEq, Debug)]
pub struct ProcessDefaults2 {
    pub shared_float: f32,
    pub field_c0: i32,
    pub field_c4: f32,
    pub field_c8: f32,
    pub field_cc: f32,
    pub field_d0: f32,
    pub field_d4: f32,
    pub field_108: f32,
    pub field_d8: f32,
    pub point_fc: [f32; 3],
    pub field_f0: i32,
    pub field_f4: i32,
    pub field_f8: i32,
    pub field_11c: f32,
    pub field_110: bool,
    pub field_88: bool,
    pub field_e0: f32,
    pub field_ec: f32,
    pub field_138: i32,
}

// 0x007cbcb0: world re-registration (unused arg): controller = char
// controller getter; if controller or flag 2: node = get 3d simple;
// cell = parent cell; old world = cell ? cell world : null. If
// controller: world = controller world (copied via a 4-byte copy in
// canon); if old != new: controller set state (0); height = cell ?
// cell height helper : 0; controller set height; controller set
// position (own pos). node2 = controller node; if node2 != node:
// controller set node (node). Else: collision = find collision (3d);
// if collision and its world object: new world = havok world of the
// holder; else new world = null. changed = false; if new != old: if
// new: add-to-world helper (node, true, false); changed = true. If
// old world: if changed: old add object (node, true, true, 0, 0);
// else attach helper (node, true, false).
pub fn world_reregister(
    has_controller: bool,
    flag2: bool,
    has_cell: bool,
    world_differs: bool,
    controller_node_differs: bool,
    has_collision_world: bool,
    log: &mut Log,
) {
    if !(has_controller || flag2) {
        return;
    }
    log.rec("get_3d_simple()");
    log.rec("cell_world()");
    let new_world = if has_controller {
        if world_differs {
            log.rec("controller_set_state(0)");
            log.rec(if has_cell { "controller_set_height(cell_height)" } else { "controller_set_height(0)" });
            log.rec("controller_set_position(own_pos)");
        }
        if controller_node_differs {
            log.rec("controller_set_node(node)");
        }
        true
    } else {
        log.rec("find_collision(3d)");
        has_collision_world
    };
    let old_world = has_cell;
    let mut changed = false;
    if new_world != old_world {
        if new_world {
            log.rec("add_to_world(node,true,false)");
        }
        changed = true;
    }
    if old_world {
        if changed {
            log.rec("old_world_add(node,true,true,0,0)");
        } else {
            log.rec("attach_helper(node,true,false)");
        }
    }
}

// 0x007ceaf0: queue-node constructor (source, value): base constructor
// (source); the three vtable pointers are assigned their canon tables
// (offsets 0, 0x260, 0x290); context field = value.
pub fn queue_node_construct(log: &mut Log) {
    log.rec("base_construct(source)");
    log.rec("vtable_assign(0)");
    log.rec("vtable_assign(0x260)");
    log.rec("vtable_assign(0x290)");
    log.rec("context_assign(value)");
}
