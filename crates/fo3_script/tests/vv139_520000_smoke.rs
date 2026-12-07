use std::cell::RefCell;
use std::rc::Rc;
use fo3_script::vv139_520000::part01::*;
use fo3_script::vv139_520000::part02::*;
use fo3_script::vv139_520000::part03::*;

#[test]
fn spells_count_matching_states_only() {
    let nodes = vec![
        SpellListNode { item: Some(10), next: Some(1) },
        SpellListNode { item: None, next: Some(2) },
        SpellListNode { item: Some(11), next: None },
    ];
    let mut states = |id: usize| if id == 10 { 2 } else { 1 };
    let mut added: Vec<usize> = Vec::new();
    let mut add = |id: usize| {
        added.push(id);
        true
    };
    let mut printed = 0u32;
    let mut print = |_fmt: &str, n: u32| printed = n;
    assert!(add_all_spells(&nodes, 0, &mut states, &mut add, &mut print));
    assert_eq!(added, vec![10]);
    assert_eq!(printed, 1);
}

#[test]
fn lock_clamps_level_and_stores_byte() {
    let mut extract = |level: &mut i32, owner: &mut i32| {
        *level = 9;
        *owner = 0;
        true
    };
    let mut flag4 = |_: usize| false;
    let mut clear = |_: usize, _: bool, _: bool| panic!("no clear");
    let mut lock_of = |_: usize| None;
    let mut base_type = |_: usize| 0x17u8;
    let mut door_level = 0i32;
    let mut door = |_: usize, level: i32| door_level = level;
    let mut free = |_: usize, _: bool| {};
    let mut create = |_: usize| -> Option<usize> { panic!("no create") };
    let mut states = [0i8; 4];
    let mut update = |_: usize, _: bool| panic!("no lock");
    let mut refresh = |_: usize| panic!("no refresh");
    let mut extra_of = |_: usize| -> Option<usize> { panic!("no extra") };
    let mut extra_apply = |_: usize, _: usize, _: bool| panic!("no extra apply");
    let mut altered = |_: usize, _: bool| panic!("no altered");
    let mut name = |_: usize| "door".to_string();
    let mut printed_level = -1i32;
    let mut print = |_fmt: &str, _name: &str, level: i32| printed_level = level;
    assert!(lock_reference(
        &mut extract,
        Some(1),
        &mut flag4,
        &mut clear,
        &mut lock_of,
        &mut base_type,
        &mut door,
        &mut free,
        &mut create,
        &mut states,
        &mut update,
        &mut refresh,
        &mut extra_of,
        &mut extra_apply,
        &mut altered,
        true,
        &mut name,
        &mut print,
    ));
    assert_eq!(door_level, 5);
    assert_eq!(printed_level, 5);
}

#[test]
fn repair_stores_difference_then_global() {
    let mut calls: Vec<(i32, f32)> = Vec::new();
    let mut is_actor = |_: usize| true;
    let mut get = |_: usize, _: i32| 40.0f32;
    let mut get_base = |_: usize, _: i32| 100.0f32;
    let mut set = |_: usize, idx: i32, v: f32| calls.push((idx, v));
    assert!(repair_actor_values(Some(3), &mut is_actor, &mut get, &mut get_base, &mut set));
    assert_eq!(calls[0], (16, 60.0));
    assert_eq!(calls[1], (29, 999.0));
    assert_eq!(calls.len(), 8);
}

#[test]
fn select_falls_back_to_context_search() {
    let mut extract = |a: &mut i32, b: &mut i32| {
        *a = 7;
        *b = 8;
        true
    };
    let mut manager = || None;
    let mut context = || Some(42usize);
    let mut first = |_: usize, _: i32, _: i32| None;
    let mut second = |_: usize, _: i32, _: i32| None;
    let mut ctx_search = |_: i32, a: i32, b: i32, _: usize| {
        assert_eq!((a, b), (7, 8));
        Some(99usize)
    };
    let mut global = || {};
    let mut set_calls = 0;
    let mut set = |_: i32, _: usize| set_calls += 1;
    let mut active = false;
    assert!(select_world_object(
        &mut extract, &mut manager, &mut context, false, &mut || {}, &mut first, &mut second,
        &mut ctx_search, &mut global, &mut set, &mut active,
    ));
    assert_eq!(set_calls, 1);
    assert!(active);
}

#[test]
fn rotate_uses_double_degrees() {
    let mut got = 0.0f32;
    let mut rx = |_: usize, v: f32| got = v;
    let mut ry = |_: usize, _: f32| panic!("wrong axis");
    let mut rz = |_: usize, _: f32| panic!("wrong axis");
    let mut scene = |_: usize| None;
    let mut rotation = |_: usize| RotationMatrix::default();
    let mut rotations = [RotationMatrix::default(); 2];
    let mut notify = |_: usize, _: i32| panic!("no object");
    let mut physics = |_: usize| true;
    let mut update = |_: usize, _: &UpdateContext| panic!("no object");
    rotate_reference(
        Some(1), b'X', 180.0, &mut rx, &mut ry, &mut rz, &mut scene, &mut rotation,
        &mut rotations, &mut notify, &mut physics, &mut update,
    );
    assert!((got - std::f32::consts::PI).abs() < 1e-6);
}

#[test]
fn time_scale_clamps_and_flags() {
    let mut extract = |v: &mut f32| {
        *v = -2.0;
        true
    };
    let mut state = |_: usize| [0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0];
    let mut ratio = 0.0f32;
    let mut set_ratio = |_: usize, v: f32| ratio = v;
    let mut applied = false;
    let mut apply = |_: usize, _: &[f32; 7]| applied = true;
    let mut manager_flag = false;
    let mut set_flag = |v: bool| manager_flag = v;
    assert!(set_time_scale(&mut extract, Some(1), &mut state, &mut set_ratio, &mut apply, &mut set_flag));
    assert_eq!(ratio, 163840.0 / 2.0);
    assert!(applied);
    assert!(manager_flag);
}

#[test]
fn rotate_by_value_wraps_in_double() {
    let mut extract = |axis: &mut u8, value: &mut i32| {
        *axis = b'Z';
        *value = 0;
        true
    };
    let mut hit = |_: usize| Some(0usize);
    let mut got = 0.0f32;
    let mut rx = |_: usize, _: f32| panic!("wrong axis");
    let mut ry = |_: usize, _: f32| panic!("wrong axis");
    let mut rz = |_: usize, v: f32| got = v;
    let mut rotation = |_: usize| [0.0f32; 9];
    let mut matrix = [0.0f32; 9];
    let mut check = |_: usize| true;
    let mut update = |_: usize| panic!("check passed");
    assert!(rotate_by_value(
        &mut extract, Some(1), [0.0, 0.0, 7.0], 1.0, &mut hit, &mut rx, &mut ry, &mut rz,
        &mut rotation, &mut matrix, &mut check, &mut update,
    ));
    let expected = (7.0f64 - 6.2831854820251465f64) as f32;
    assert_eq!(got, expected);
}

#[test]
fn combat_debug_empty_toggles_all_on() {
    let mut extract = |text: &mut String| {
        text.clear();
        true
    };
    let mut options = CombatDebugOptions::default();
    let mut lines: Vec<String> = Vec::new();
    let mut print = |line: String| lines.push(line);
    assert!(toggle_combat_debug(&mut extract, &mut options, true, &mut print));
    assert!(options.cover.value && options.area.value && options.plos.value);
    assert!(!options.color.value);
    assert_eq!(lines, vec!["All Combat debugging turned On".to_string()]);
}

#[test]
fn combat_debug_size_wraps_to_one() {
    let mut extract = |text: &mut String| {
        *text = "size".to_string();
        true
    };
    let mut options = CombatDebugOptions::default();
    options.size = 0.12;
    let mut print = |_: String| {};
    assert!(toggle_combat_debug(&mut extract, &mut options, false, &mut print));
    assert_eq!(options.size, 1.0);
}

#[test]
fn disposition_difference_applied() {
    let mut check = |_: usize| true;
    let mut extract = |current: &mut Option<usize>, target: &mut i32| {
        *current = Some(5);
        *target = 50;
        true
    };
    let mut diff = |_: usize, _: usize, _: i32| 20i32;
    let mut applied = 0.0f32;
    let mut apply = |_: usize, _: usize, v: f32| applied = v;
    assert!(adjust_disposition(Some(9), &mut check, &mut extract, &mut diff, &mut apply));
    assert_eq!(applied, 30.0);
}

#[test]
fn texture_map_size_formats() {
    let mut extract = |name: &mut String| {
        *name = "out.txt".to_string();
        true
    };
    let mut get_use = |_: usize| 0i32;
    let mut seed_use = |_: i32, _: i32| panic!("default seed expected");
    let mut seeded = false;
    let mut seed_default = |_: i32| seeded = true;
    let mut write = |_: &str| true;
    let mut total = || 0x100001u32;
    let lines = Rc::new(RefCell::new(Vec::new()));
    let lines2 = lines.clone();
    let mut print = move |line: String| lines2.borrow_mut().push(line);
    assert!(write_texture_use_map(
        &mut extract, Some(1), &mut get_use, &mut seed_use, &mut seed_default, &mut write,
        &mut total, &mut print,
    ));
    assert!(seeded);
    let lines = lines.borrow();
    assert_eq!(lines[0], "map written to file 'out.txt'");
    assert_eq!(lines[1], "1 MB textures in use.");
}

#[test]
fn sex_value_one_sets_flag() {
    let mut extract = |value: &mut i32, _form: &mut Option<usize>| {
        *value = 1;
        true
    };
    let mut is_class = |_: usize| false;
    let mut sex_calls = 0;
    let mut sex_of = |_: usize| {
        sex_calls += 1;
        0
    };
    let mut base_form = |_: usize| 7usize;
    let mut sub = |_: usize| None;
    let mut sub_call = |_: usize| panic!("no sub");
    let mut flag_args: Vec<(u32, bool, bool)> = Vec::new();
    let mut flags = |_: usize, mask: u32, v: bool, u: bool| flag_args.push((mask, v, u));
    let mut race_check = |_: usize| false;
    let mut form_race = |_: usize| 0u32;
    let mut form_sex = |_: usize| 0i32;
    let mut race_list = |_: u32, _: i32| vec![];
    let mut apply = |_: usize, _: usize| panic!("no target form");
    let mut refreshed = false;
    let mut refresh = |_: usize| refreshed = true;
    let mut name = |_: usize| "npc".to_string();
    let mut id = |_: usize| 0x2au32;
    let mut lines: Vec<String> = Vec::new();
    let mut print = |line: String| lines.push(line);
    assert!(set_character_sex(
        &mut extract, None, Some(3), &mut is_class, &mut sex_of, &mut base_form, &mut sub,
        &mut sub_call, &mut flags, &mut race_check, &mut form_race, &mut form_sex, &mut race_list,
        &mut apply, &mut refresh, true, &mut name, &mut id, &mut print,
    ));
    assert_eq!(flag_args, vec![(1, true, true)]);
    assert!(refreshed);
    assert_eq!(lines, vec!["\"npc\" (0000002a) is now Female".to_string()]);
    let _ = sex_calls;
}

#[test]
fn run_state_equal_uses_default() {
    use fo3_script::vv139_520000::part04::*;
    let mut extract = |r: &mut Option<usize>| {
        *r = Some(1);
        true
    };
    let mut cast = || Some(2usize);
    let mut flags = |_: usize| 1u32 << 13;
    let mut default_calls = 0;
    let mut default = |_: usize| default_calls += 1;
    let mut apply = |_: usize, _: bool| panic!("value differs");
    let mut notified = 0u32;
    let mut notify = |_: usize, v: u32| notified = v;
    assert!(set_run_state(&mut extract, &mut cast, &mut flags, &mut default, &mut apply, &mut notify));
    assert_eq!(default_calls, 1);
    assert_eq!(notified, 0x8000_0000);
}

#[test]
fn force_run_sets_result_before_failed_extract() {
    use fo3_script::vv139_520000::part04::*;
    let mut cast = || Some(0usize);
    let mut extract = |_: &mut Option<usize>| false;
    let mut enabled = [false; 1];
    let mut print = |_: &str, _: bool| panic!("no print");
    let mut result = 0.0f64;
    assert!(!set_force_run(&mut cast, &mut extract, &mut enabled, false, &mut print, &mut result));
    assert_eq!(result, 1.0);
}

use fo3_script::vv139_520000::part16::*;
use fo3_script::vv139_520000::part17::*;
use fo3_script::vv139_520000::part22::*;

#[test]
fn group_walk_stops_at_missing_link() {
    let nodes = vec![
        LinkNode { previous: None, next: Some(1) },
        LinkNode { previous: Some(0), next: Some(2) },
        LinkNode { previous: Some(1), next: None },
    ];
    let mut extract = |count: &mut i32| {
        *count = 5;
        true
    };
    let mut predicate = |_: usize| true;
    let mut base_of = |_: usize| 7usize;
    let mut base_node = |_: usize| 0usize;
    let applied = Rc::new(RefCell::new(Vec::new()));
    let applied_clone = applied.clone();
    let mut base_apply = move |base: usize, node: usize, other: Option<usize>| {
        applied_clone.borrow_mut().push((base, node, other));
    };
    let mut second = |_: usize| false;
    let mut refresh = |_: usize| {};
    assert!(move_within_group(
        &mut extract,
        Some(3),
        &mut predicate,
        &mut base_of,
        &mut base_node,
        &nodes,
        &mut base_apply,
        &mut second,
        &mut refresh,
    ));
    assert_eq!(*applied.borrow(), vec![(7, 2, None)]);
}

#[test]
fn shader_state_one_recomputes_flags() {
    let mut state = ShaderState {
        counter: 2,
        mode: 9,
        level: 0,
        flags: 0,
        sc_bool: false,
        opt_bool: false,
        psh_bool: false,
        t_value: 0,
    };
    let mut extract = |text: &mut String| {
        *text = "1".to_string();
        true
    };
    let mut mode_call = |_: i32| {};
    let mut toggle_query = || false;
    let mut toggle_apply = |_: bool| {};
    let mut apply_call = || {};
    let mut shader_apply = || {};
    let mut free_call = |_: i32| {};
    let mut target_identity = |_: usize| 0usize;
    let items: [(usize, usize, bool); 0] = [];
    let mut set_shadow = |_: usize, _: bool| {};
    assert!(set_shader_state(
        &mut extract,
        &mut state,
        &mut mode_call,
        &mut toggle_query,
        &mut toggle_apply,
        &mut apply_call,
        &mut shader_apply,
        &mut free_call,
        None,
        &mut target_identity,
        &items,
        &mut set_shadow,
    ));
    assert_eq!(state.mode, 0);
    assert_eq!(state.flags, 0x20 | 0x0f);
}

#[test]
fn body_data_expression_listing_uses_special_last() {
    let mut globals = BodyGlobals { flag_3a00: 0, value_3a10: 0 };
    let mut extract = |kind: &mut String, index: &mut i32, value: &mut i32| {
        *kind = "expression".to_string();
        *index = -1;
        *value = 0;
        true
    };
    let mut body_of = |_: usize, _: i32| Some(5usize);
    let mut print_line = |_: &str| panic!("no print");
    let mut table_entry = |_: i32, i: i32| format!("entry{}", i);
    let mut special = |_: i32| "last".to_string();
    let shown = Rc::new(RefCell::new(String::new()));
    let shown_clone = shown.clone();
    let mut display = move |text: String| *shown_clone.borrow_mut() = text;
    let mut set_value = |_: usize, _: i32, _: f32| panic!("no set");
    let mut get_weight = |_: usize, _: i32| 0.0f32;
    let mut set_weights = |_: usize, _: [f32; 17], _: f32| panic!("no weights");
    let mut get_other = |_: usize, _: i32| 0.0f32;
    let mut set_other = |_: usize, _: [f32; 17], _: f32| panic!("no other weights");
    let mut set_mode = |_: usize, _: f32, _: bool, _: bool, _: bool, _: bool, _: bool| panic!("no mode");
    let mut right_attach = |_: usize, _: i32| None;
    let mut set_attach = |_: usize, _: Option<usize>, _: bool, _: bool, _: bool| panic!("no attach");
    let mut is_actor = |_: usize| false;
    let mut cell_of = |_: usize| 0usize;
    let mut node_of = |_: usize| None;
    let mut node_root = |_: usize| None;
    let mut process_of = |_: usize| None;
    let mut process_extra = |_: usize| None;
    let mut extra_token = |_: usize| 0usize;
    let mut attach_body = |_: usize| None;
    let mut detach = |_: usize, _: usize| panic!("no detach");
    let mut reset_right = |_: usize, _: i32| panic!("no reset");
    let mut reset_left = |_: usize, _: i32| panic!("no reset");
    let mut reset_flag = |_: usize, _: i32| panic!("no reset");
    let mut remove_attach = |_: usize, _: usize| panic!("no remove");
    let mut controller_of = |_: usize| 0usize;
    let mut controller_update = |_: usize| panic!("no update");
    let mut cell_refresh = |_: usize| panic!("no refresh");
    let mut cell_bounds = |_: usize, _: &mut u32, _: &mut u32| panic!("no bounds");
    let mut cell_place = |_: usize, _: usize, _: usize, _: u32, _: u32| panic!("no place");
    let mut subject_data = |_: usize| 0usize;
    let mut cell_op = |_: usize| 0usize;
    let mut cell_op_run = |_: usize, _: usize, _: i32, _: i32| panic!("no op");
    let mut node_update = |_: usize| panic!("no node update");
    let mut left_attach = |_: usize, _: i32| None;
    assert!(set_body_data(
        &mut extract,
        Some(3),
        &mut body_of,
        &mut print_line,
        &mut table_entry,
        &mut special,
        &mut display,
        &mut set_value,
        &mut get_weight,
        &mut set_weights,
        &mut get_other,
        &mut set_other,
        &mut set_mode,
        &mut globals,
        &mut right_attach,
        &mut set_attach,
        &mut is_actor,
        &mut cell_of,
        &mut node_of,
        &mut node_root,
        &mut process_of,
        &mut process_extra,
        &mut extra_token,
        &mut attach_body,
        &mut detach,
        &mut reset_right,
        &mut reset_left,
        &mut reset_flag,
        &mut remove_attach,
        &mut controller_of,
        &mut controller_update,
        &mut cell_refresh,
        &mut cell_bounds,
        &mut cell_place,
        &mut subject_data,
        &mut cell_op,
        &mut cell_op_run,
        &mut node_update,
        &mut left_attach,
    ));
    let text = shown.borrow();
    assert!(text.starts_with("0. entry0, "));
    assert!(text.ends_with("14. last"));
}
