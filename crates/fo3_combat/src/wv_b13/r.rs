//! Batch R drafts.
use super::Log;

// 0x007c7730: orient node to aim: node = get 3d; null returns. node
// position = aim position (virtual). If arg1: build a rotation matrix
// from the angles vector (z, x, y order into the matrix builder); node
// rotation = it. If arg2 and bit6 of flags_c0: copy node rotation;
// extract euler (a, b, c); b = -asin(aim vector at 0xfc .z); rebuild the
// matrix (a, b, c); node rotation = it.
pub struct OrientState {
    pub node_position: [f32; 3],
    pub node_rotation: [f32; 9],
}
pub fn orient_to_aim(
    s: &mut OrientState,
    has_node: bool,
    aim_position: [f32; 3],
    arg1: bool,
    arg2: bool,
    flags_c0: u32,
    angles: [f32; 3],
    aim_vec: [f32; 3],
    matrix_from_euler: impl Fn(f32, f32, f32) -> [f32; 9],
    euler_from_matrix: impl Fn([f32; 9]) -> (f32, f32, f32),
    log: &mut Log,
) {
    if !has_node {
        return;
    }
    log.rec("aim_position()");
    s.node_position = aim_position;
    if arg1 {
        s.node_rotation = matrix_from_euler(angles[2], angles[0], angles[1]);
        log.rec("matrix_from_euler(z,x,y)");
    }
    if arg2 && (flags_c0 >> 6) & 1 == 1 {
        let (a, _b, c) = euler_from_matrix(s.node_rotation);
        let b = -aim_vec[2].asin();
        s.node_rotation = matrix_from_euler(a, b, c);
        log.rec("matrix_from_euler(a,-asin(z),c)");
    }
}

// 0x007c78e0: can-take check: result = false; out byte = 0. If the
// global counter > 0 or actor != stored actor: if the actor virtual
// (0) returns false: if no item or actor count query (item, 1) == -1:
// if faction present: r = faction relation (actor, &out); if r == 0 or
// r == 1: result = true; else (no faction) result = true. Return result.
pub fn can_take(
    global_counter: i32,
    same_actor: bool,
    actor_virtual: bool,
    has_item: bool,
    count_query: i32,
    has_faction: bool,
    faction_result: i32,
) -> bool {
    let mut result = false;
    if global_counter > 0 || !same_actor {
        if !actor_virtual {
            if !has_item || count_query == -1 {
                if has_faction {
                    if faction_result == 0 || faction_result == 1 {
                        result = true;
                    }
                } else {
                    result = true;
                }
            }
        }
    }
    result
}

// 0x007c7d00 / 0x007c7e80: replace process: if current process present:
// manager notify (this, process value at 0x28). Create the new process
// (heap allocation in canon); attach previous (virtual slot 1); delete
// the old process; store the new one; manager register (this, LEVEL, 0,
// 0, 0) with LEVEL = 1 for 7d00 and 3 for 7e80. Return true.
pub fn replace_process(has_process: bool, level: i32, log: &mut Log) -> bool {
    if has_process {
        log.rec("manager_notify(this,process.value28)");
    }
    log.rec("create_process()");
    log.rec("attach_previous(created,old)");
    log.rec("delete_process(old)");
    log.rec("store_process(created)");
    match level {
        1 => log.rec("manager_register(this,1,0,0,0)"),
        _ => log.rec("manager_register(this,3,0,0,0)"),
    }
    true
}

// 0x007c7fd0: apply extracted angles: extract (b, a, c) from the matrix
// helper into the three out-params (canon order &b, &a, &c); call the
// virtual with b; call the sibling with a. (c is extracted but unused.)
pub fn apply_angles(extracted: (f32, f32, f32), log: &mut Log) -> (f32, f32) {
    log.rec("extract_angles(&b,&a,&c)");
    log.rec("virtual(b)");
    log.rec("sibling(a)");
    (extracted.0, extracted.1)
}

// 0x007c80a0: process constructor defaults (in canon's assignment
// order): field60 = 0; field_c0 = 0; c4 = 1; c8 = 1; cc = 0; d0 = 0;
// d4 = 0; field108 = 0; e4 = 0; e8 = 0; d8 = 1; point fc = zero point;
// f0/f4/f8 = 0; pointer 10c clear; pointer 114 clear; smart 118 clear;
// field11c = 0; dc = shared float constant; field110 = false; field88
// = false; e0 = 0; sub-object at 0x8c init; ec = 1; field138 = 0;
// field13c = null; base flag setter (false).
#[derive(Default, PartialEq, Debug)]
pub struct ProcessDefaults {
    pub f60: u32,
    pub fc0: i32,
    pub fc4: f32,
    pub fc8: f32,
    pub fcc: f32,
    pub fd0: f32,
    pub fd4: f32,
    pub f108: f32,
    pub fe4: f32,
    pub fe8: f32,
    pub fd8: f32,
    pub point_fc: [f32; 3],
    pub ff0: i32,
    pub ff4: i32,
    pub ff8: i32,
    pub f11c: f32,
    pub fdc: f32,
    pub f110: bool,
    pub f88: bool,
    pub fe0: f32,
    pub fec: f32,
    pub f138: i32,
}
pub fn process_construct(shared_float: f32, log: &mut Log) -> ProcessDefaults {
    log.rec("ptr10c_clear()");
    log.rec("ptr114_clear()");
    log.rec("smart118_clear()");
    log.rec("sub8c_init()");
    log.rec("base_flag_set(false)");
    ProcessDefaults {
        f60: 0,
        fc0: 0,
        fc4: 1.0,
        fc8: 1.0,
        fcc: 0.0,
        fd0: 0.0,
        fd4: 0.0,
        f108: 0.0,
        fe4: 0.0,
        fe8: 0.0,
        fd8: 1.0,
        point_fc: [0.0; 3],
        ff0: 0,
        ff4: 0,
        ff8: 0,
        f11c: 0.0,
        fdc: shared_float,
        f110: false,
        f88: false,
        fe0: 0.0,
        fec: 1.0,
        f138: 0,
    }
}

// 0x007c8650: debug print + state: if the global debug flag set and
// field84 == 0 and field80 == 0 and target present: part = part lookup
// (target part id); form = target form; name = form has-name ? form
// virtual name : form fallback name; print (format A, name, form id);
// print (format B, part ? part name : ""). If type == 0x3e: call the
// global handler (this). If the registry contains field_c: call virtual
// at 0xc4 with 1; else call the unload sibling.
pub fn debug_and_state(
    debug_flag: bool,
    field84: i32,
    field80: i32,
    has_target: bool,
    has_part: bool,
    form_has_name: bool,
    ty: u8,
    registry_contains: bool,
    log: &mut Log,
) {
    if debug_flag && field84 == 0 && field80 == 0 && has_target {
        log.rec("part_lookup(part_id)");
        log.rec(if form_has_name { "form_virtual_name()" } else { "form_fallback_name()" });
        log.rec("print(fmt_a,name,form_id)");
        log.rec(if has_part { "print(fmt_b,part_name)" } else { "print(fmt_b,empty)" });
    }
    if ty == 0x3e {
        log.rec("global_handler(this)");
    }
    if registry_contains {
        log.rec("virtual_c4(1)");
    } else {
        log.rec("unload_sibling()");
    }
}

// 0x007c8730: find in the global array (free function): result = null;
// i = 0; do { if i >= count break; o = array[i]; if o and o.valid() and
// o.field1c == b and o.field_f4 == a: result = o; i++ } while result is
// null. Return result. Note the do-while runs at least once even when
// count is 0 (the break check happens first inside).
pub fn find_in_array(entries: &[(bool, i32, i32)], a: i32, b: i32) -> Option<usize> {
    let mut result = None;
    let mut i = 0usize;
    loop {
        if i >= entries.len() {
            break;
        }
        let (valid, f1c, ff4) = entries[i];
        if valid && f1c == b && ff4 == a {
            result = Some(i);
        }
        i += 1;
        if result.is_some() {
            break;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn can_take_matrix() {
        assert!(can_take(0, false, false, false, 0, false, 0));
        assert!(!can_take(0, true, false, false, 0, false, 0));
        assert!(can_take(1, true, false, true, -1, false, 0));
        assert!(!can_take(1, true, false, true, 0, false, 0));
        assert!(can_take(1, true, false, false, 0, true, 1));
        assert!(!can_take(1, true, false, false, 0, true, 2));
    }

    #[test]
    fn find_semantics() {
        let e = [(false, 1, 2), (true, 5, 7), (true, 5, 7)];
        assert_eq!(find_in_array(&e, 7, 5), Some(1));
        assert_eq!(find_in_array(&e, 9, 9), None);
        assert_eq!(find_in_array(&[], 1, 1), None);
    }

    #[test]
    fn construct_defaults() {
        let mut log = Log::default();
        let d = process_construct(0.25, &mut log);
        assert_eq!(d.fc4, 1.0);
        assert_eq!(d.fdc, 0.25);
        assert_eq!(d.fec, 1.0);
    }

    #[test]
    fn replace_levels() {
        let mut log = Log::default();
        assert!(replace_process(true, 1, &mut log));
        assert!(replace_process(false, 3, &mut log));
        assert!(log.0.iter().any(|t| t.contains("1,0,0,0")));
        assert!(log.0.iter().any(|t| t.contains("3,0,0,0")));
    }
}
