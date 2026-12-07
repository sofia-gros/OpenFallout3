//! Batch J drafts (medium bodies).
use super::Log;

// 0x007c45b0: predicate: if state != 4 and the registry contains the key,
// return 0; else return 1.
pub fn state_or_permission(state: u32, registry_contains_key: bool) -> i32 {
    if state != 4 && registry_contains_key {
        return 0;
    }
    1
}

// 0x007c46f0: recompute flag word: mode = shared global; chance =
// obj.chance_query(); c = (mode == 4) ? false : (obj.flags60 & 1) != 0;
// b = obj.flag17() || obj.value64 > 0 (then a redundant `if (!b) b = false`
// in canon, no effect); then in order: set bit 0x10 = chance, bit 1 = c,
// bit 8 = c, bit 0x20 = chance && c, bit 2 = !chance && c, bit 0x40 =
// b && !c; flags |= 0x100; set bit 0x8000 = !c, bit 0x2000 = c; then call
// the update helper. SetFlag takes the mask itself (canon passes masks).
pub fn recompute_chance_flags(
    flags: &mut u32,
    mode: i32,
    chance: bool,
    obj_flags60: u32,
    obj_flag17: bool,
    obj_value64: f32,
    log: &mut Log,
) {
    let c = if mode == 4 { false } else { obj_flags60 & 1 != 0 };
    let b = obj_flag17 || obj_value64 > 0.0;
    let set = |flags: &mut u32, mask: u32, on: bool| {
        if on {
            *flags |= mask;
        } else {
            *flags &= !mask;
        }
    };
    set(flags, 0x10, chance);
    set(flags, 1, c);
    set(flags, 8, c);
    set(flags, 0x20, chance && c);
    set(flags, 2, !chance && c);
    set(flags, 0x40, b && !c);
    *flags |= 0x100;
    set(flags, 0x8000, !c);
    set(flags, 0x2000, c);
    log.rec("update_helper()");
}

// 0x007c4a10: mover state: if state == 3 { state = 4; return } if field84
// == 0 and field80 == 0, return. state = 1; if base.flag8, state = 3;
// b0 = bit0; if b0 && !bit1, state = 0; if !bit0 && (base.flag4 ||
// field13c != 0), state = 2.
pub struct MoverState {
    pub state: i32,
    pub field80: i32,
    pub field84: i32,
    pub field13c: i32,
    pub flags_c0: u32,
}
pub fn mover_transition(m: &mut MoverState, base_flag8: bool, base_flag4: bool) {
    if m.state == 3 {
        m.state = 4;
        return;
    }
    if m.field84 == 0 && m.field80 == 0 {
        return;
    }
    m.state = 1;
    if base_flag8 {
        m.state = 3;
    }
    let bit0 = m.flags_c0 & 1 != 0;
    let bit1 = (m.flags_c0 >> 1) & 1 != 0;
    if bit0 && !bit1 {
        m.state = 0;
    }
    if !bit0 && (base_flag4 || m.field13c != 0) {
        m.state = 2;
    }
}

// 0x007c63d0: impact dispatch: t = type; if t == 4 or t == 3: e = entry;
// if t == 4, e = list ? list.head : null; if e && e.ref && e.ref.query()
// call the impact worker. Then (outside) if type == 4, call the cleanup
// worker.
pub fn impact_dispatch(
    kind: i32,
    entry_ref_ok: Option<bool>,
    list_head_ref_ok: Option<bool>,
    log: &mut Log,
) {
    if kind == 4 || kind == 3 {
        let ref_ok = if kind == 4 { list_head_ref_ok } else { entry_ref_ok };
        if ref_ok == Some(true) {
            log.rec("impact_worker()");
        }
    }
    if kind == 4 {
        log.rec("cleanup_worker()");
    }
}

// 0x007c6800: projectile impact tick: res = false; if not impacted and the
// impact list is not empty: if flags & 1: range = range field; step =
// speed_query() * 0.0333; if val > 0 and dist <= range - |step| (canon
// compares with the negation form !(val<=0) && !(dist > range-|step|)),
// return false at once. res = impact_query(); if res: if the manager's
// first projectile is this, manager.notify_a(0); if the second is this,
// manager.notify_b(0); switch on impact result: 1/2/3/4 call the four
// handlers. Return res.
pub struct ImpactTick {
    pub impacted: bool,
    pub list_empty: bool,
    pub flags: u32,
    pub range: f32,
    pub value: f32,
    pub distance: f32,
    pub impact_result: u32,
}
pub fn impact_tick(
    t: &ImpactTick,
    speed: f32,
    impact_ok: bool,
    manager_first_is_this: bool,
    manager_second_is_this: bool,
    log: &mut Log,
) -> bool {
    let mut res = false;
    if !t.impacted && !t.list_empty {
        if t.flags & 1 != 0 {
            let step = speed * 0.0333;
            if !(t.value <= 0.0) && !(t.distance > t.range - step.abs()) {
                return res;
            }
        }
        log.rec("impact_query()");
        res = impact_ok;
        if res {
            if manager_first_is_this {
                log.rec("manager_notify_a(0)");
            }
            if manager_second_is_this {
                log.rec("manager_notify_b(0)");
            }
            match t.impact_result {
                1 => log.rec("handler_1()"),
                2 => log.rec("handler_2()"),
                3 => log.rec("handler_3()"),
                4 => log.rec("handler_4()"),
                _ => {}
            }
        }
    }
    res
}

// 0x007c6f40: load and play: s = (form && form.flag3) ? form.text : null;
// if s && s.length > 0: loaded = loader.load(s.text_value, 0, 1, 0, 0, 0);
// if loaded, node = loaded.clone_node() (smart-pointer assign). If node
// present: play_a(node); sibling(node-arg); if node && form.addon present,
// extra = addon.build(null, node, 1); play_b(node); node.update();
// build update data with time = clock - 0.032999999821186066, controllers
// true, others false; node.update(data); data.time = clock;
// node.update(data) again.
pub fn load_and_play(
    form_flag3: bool,
    text_len: usize,
    loaded_clone: bool,
    has_node: bool,
    addon_present: bool,
    clock: f64,
    log: &mut Log,
) -> Option<f32> {
    let has_text = form_flag3 && text_len > 0;
    let mut node = has_node;
    if has_text {
        log.rec("loader_load(text,0,1,0,0,0)");
        if loaded_clone {
            log.rec("node_assign(loaded_clone)");
            node = true;
        }
    }
    if node {
        log.rec("play_a(node)");
        log.rec("sibling(arg)");
        if addon_present {
            log.rec("addon_build(null,node,1)");
        }
        log.rec("play_b(node)");
        log.rec("node_update()");
        let first_time = (clock - 0.032999999821186066) as f32;
        log.rec("node_update_data(t-0.033)");
        log.rec("node_update_data(t)");
        return Some(first_time);
    }
    None
}

// 0x007c7160: constructor from source: two smart pointers start null (the
// canon assignments of null into fresh pointers decref nothing); info =
// src ? src.info : null; extra = src ? src.extra : null; f4 = 0; arg = a;
// bytes b0/b1/b2 = false; f8 = info.value (info dereferenced
// unconditionally — null info is canon UB, a named seam requirement);
// then call the load-and-play sibling with a.
pub struct SourceState {
    pub has_info: bool,
    pub has_extra: bool,
    pub f4: f32,
    pub f8: f32,
    pub arg: i32,
}
pub fn source_state_new(has_source: bool, info_value: f32, arg: i32, log: &mut Log) -> SourceState {
    let out = SourceState {
        has_info: has_source,
        has_extra: has_source,
        f4: 0.0,
        f8: info_value,
        arg,
    };
    log.rec("load_and_play(arg)");
    out
}

// 0x007c7290: save: write vec04 (12,0), vec10 (12,0), field20 (4,0),
// field24 (4,0), byte28 (1,0); field2a = 0; field2c = 0; if owner and
// field1c both present: field2a = measure_a(owner.node), field2c =
// measure_b(owner.node, field1c); write field2a (2,0), field2c (2,0);
// write the owner pointer (class 0).
pub fn save_with_measures(has_owner: bool, has_field1c: bool, log: &mut Log) -> (u16, u16) {
    log.rec("write(vec04,12,0)");
    log.rec("write(vec10,12,0)");
    log.rec("write(field20,4,0)");
    log.rec("write(field24,4,0)");
    log.rec("write(byte28,1,0)");
    let mut a = 0u16;
    let mut c = 0u16;
    if has_owner && has_field1c {
        log.rec("measure_a(owner_node)");
        log.rec("measure_b(owner_node,field1c)");
        a = 1;
        c = 1;
    }
    log.rec("write(field2a,2,0)");
    log.rec("write(field2c,2,0)");
    log.rec("write_ptr(owner,0)");
    (a, c)
}

// 0x007c7360: load: read vec04 (12), vec10 (12), field20 (4), field24 (4),
// byte28 (1); if version >= 0x11: read field2a (2), field2c (2); read the
// form id into this.
pub fn load_with_version(version: u8, log: &mut Log) {
    log.rec("read(vec04,12)");
    log.rec("read(vec10,12)");
    log.rec("read(field20,4)");
    log.rec("read(field24,4)");
    log.rec("read(byte28,1)");
    if version >= 0x11 {
        log.rec("read(field2a,2)");
        log.rec("read(field2c,2)");
    }
    log.rec("read_form(this)");
}

// 0x007c7af0: actor process check: prev = process ? process.state28 : 3;
// state = 3; b = actor bool slot; key = field3c; if actor int slot != 0 or
// the detector passes: if combat(key, 1) state = 0; else if b and
// combat(key, 0) state = 1. If prev == state return true. If state == 0:
// call slot_a, return true. If state == 1: call slot_b, return true.
// k = field0c; if registry contains k: if b, global reset(actor, 0); call
// slot_c(actor, 1); return false. Else: manager replace(actor,
// process.state28) — process dereferenced here even though it may be null
// (canon UB seam); if process present, destroy it (flag 1); process = null;
// reset process; finish reset; return true.
pub struct ProcessCheck {
    pub process_state: Option<i32>,
    pub actor_bool: bool,
    pub actor_int_nonzero: bool,
    pub detector_ok: bool,
    pub combat_mode1: bool,
    pub combat_mode0: bool,
    pub registry_contains: bool,
}
pub fn actor_process_check(p: &ProcessCheck, log: &mut Log) -> bool {
    let prev = p.process_state.unwrap_or(3);
    let mut state = 3;
    log.rec("actor_bool_slot()");
    if p.actor_int_nonzero || p.detector_ok {
        log.rec("actor_int_slot()");
        if p.combat_mode1 {
            state = 0;
        } else if p.actor_bool && p.combat_mode0 {
            state = 1;
        }
    }
    if prev == state {
        return true;
    }
    if state == 0 {
        log.rec("slot_a()");
        return true;
    }
    if state == 1 {
        log.rec("slot_b()");
        return true;
    }
    if p.registry_contains {
        if p.actor_bool {
            log.rec("global_reset(actor,0)");
        }
        log.rec("slot_c(actor,1)");
        return false;
    }
    log.rec("manager_replace(actor,process_state)");
    if p.process_state.is_some() {
        log.rec("process_destroy(1)");
    }
    log.rec("reset_process()");
    log.rec("finish_reset()");
    true
}

// 0x007c7c30: create process: if a process exists, manager replace(this,
// process.state28); allocate a new process; attach it with the old process
// as previous; if the old process exists, destroy it (flag 1) — canon uses
// `delete` here via the p000 slot; process = new; manager create(this, 0,
// 0, 0, 0); call actor slot (0); call process slot at 0x48; return true.
pub fn create_process(has_process: bool, log: &mut Log) -> bool {
    if has_process {
        log.rec("manager_replace(this,process_state)");
    }
    log.rec("new_process()");
    log.rec("attach(new,old)");
    if has_process {
        log.rec("old_destroy(1)");
    }
    log.rec("manager_create(this,0,0,0,0)");
    log.rec("actor_slot(0)");
    log.rec("process_slot48()");
    true
}

// 0x007c7dc0: replace process with the specific derived type: if a process
// exists, manager replace(this, process.level); allocate the derived
// process; attach with old; delete old (unconditional — deleting null is a
// no-op in canon); process = replacement; manager create(this, 2, 0, 0,
// 0); return true.
pub fn replace_process_derived(has_process: bool, log: &mut Log) -> bool {
    if has_process {
        log.rec("manager_replace(this,process_level)");
    }
    log.rec("new_derived_process()");
    log.rec("attach(new,old)");
    log.rec("delete(old)");
    log.rec("manager_create(this,2,0,0,0)");
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chance_flags() {
        let mut log = Log::default();
        let mut flags = 0u32;
        recompute_chance_flags(&mut flags, 0, true, 1, false, 0.0, &mut log);
        assert!(flags & 0x10 != 0 && flags & 1 != 0 && flags & 0x20 != 0 && flags & 0x2000 != 0);
        let mut flags2 = 0u32;
        recompute_chance_flags(&mut flags2, 4, true, 1, false, 0.0, &mut log);
        assert!(flags2 & 1 == 0 && flags2 & 0x8000 != 0);
    }

    #[test]
    fn mover_states() {
        let mut m = MoverState { state: 3, field80: 0, field84: 0, field13c: 0, flags_c0: 0 };
        mover_transition(&mut m, false, false);
        assert_eq!(m.state, 4);
        let mut m2 = MoverState { state: 0, field80: 1, field84: 0, field13c: 0, flags_c0: 0b01 };
        mover_transition(&mut m2, false, false);
        assert_eq!(m2.state, 0);
        let mut m3 = MoverState { state: 0, field80: 1, field84: 0, field13c: 5, flags_c0: 0 };
        mover_transition(&mut m3, false, false);
        assert_eq!(m3.state, 2);
    }

    #[test]
    fn impact_tick_paths() {
        let mut log = Log::default();
        let t = ImpactTick { impacted: false, list_empty: false, flags: 1, range: 100.0, value: 1.0, distance: 10.0, impact_result: 3 };
        assert!(!impact_tick(&t, 1.0, true, false, false, &mut log));
        assert!(log.0.is_empty());
        let t2 = ImpactTick { distance: 1000.0, ..t };
        assert!(impact_tick(&t2, 1.0, true, true, false, &mut log));
        assert!(log.0.contains(&"handler_3()"));
    }

    #[test]
    fn process_check_paths() {
        let mut log = Log::default();
        let p = ProcessCheck {
            process_state: Some(3), actor_bool: false, actor_int_nonzero: false,
            detector_ok: false, combat_mode1: false, combat_mode0: false,
            registry_contains: false,
        };
        assert!(actor_process_check(&p, &mut log));
        let p2 = ProcessCheck { process_state: Some(0), registry_contains: true, ..p };
        assert!(!actor_process_check(&p2, &mut log));
        assert!(create_process(true, &mut log));
        assert!(replace_process_derived(false, &mut log));
    }
}
