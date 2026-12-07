use crate::vv101_a0000::m7::*;

#[test]
fn t_load_setting() {
    let mut value = (0i32, 0.0f32, String::new());
    let mut log = vec![];
    assert!(!load_setting(false, 0x41544144, 3, (true, 5), (true, 1.0), "x", &mut value, &mut log));
    assert!(log.is_empty());
    assert!(load_setting(true, 0x41544144, 3, (true, 5), (true, 1.0), "x", &mut value, &mut log));
    assert_eq!(value.0, 5);
    assert!(load_setting(true, 0x41544144, 5, (true, 0), (true, 2.5), "x", &mut value, &mut log));
    assert_eq!(value.1, 2.5);
    assert!(load_setting(true, 0x41544144, 6, (true, 0), (true, 0.0), "hello", &mut value, &mut log));
    assert_eq!(value.2, "hello");
    assert!(!load_setting(true, 0x11111111, 3, (true, 5), (true, 1.0), "x", &mut value, &mut log));
    assert!(!load_setting(true, 0x41544144, 9, (true, 5), (true, 1.0), "x", &mut value, &mut log));
}

#[test]
fn t_load_region_music() {
    let mut state = RegionMusicState { field08: 0, music: 0 };
    let mut log = vec![];
    // wrong tag -> false
    assert!(!load_region_music(true, 0x12345678, 0, 0, false, 0, &[], &[], &mut state, &mut log));
    // tag A (0x444d4452) reads a value and returns true
    assert!(load_region_music(true, 0x444d4452, 0, 0, false, 0, &[], &[], &mut state, &mut log));
    assert_eq!(log, ["read_value(0)"]);
    // RSDD entries path: two entries, only first valid
    let entries = [[10, 1, 2], [20, 3, 4]];
    let mut log = vec![];
    assert!(load_region_music(true, 0x44534452, 0, 0, false, 24, &entries, &[true, false], &mut state, &mut log));
    assert!(log.contains(&"list_add(entry0)".to_string()));
    assert!(log.contains(&"heap_free(entry)".to_string()));
    // size 4 -> false
    let mut log = vec![];
    assert!(!load_region_music(true, 0x44534452, 0, 0, false, 4, &entries, &[true], &mut state, &mut log));
}

#[test]
fn t_load_debris_gate_and_model() {
    let mut state = DebrisLoadState { last_entry: None };
    let mut log = vec![];
    assert!(!load_debris(0x51, &[], &[], &[], 0, &mut state, &mut log));
    assert_eq!(log, ["file_form_type"]);
    // MODT before any DATA -> warning path
    let mut log = vec![];
    assert!(load_debris(0x52, &[0x54444f4d], &[false], &[], 0, &mut state, &mut log));
    assert!(log.contains(&"warn_no_entry_for_model".to_string()));
    // DATA then MODT -> entry model load
    let mut state = DebrisLoadState { last_entry: None };
    let mut log = vec![];
    let chunks = [Some((10u8, "a.nif".to_string(), None))];
    assert!(load_debris(0x52, &[0x41544144, 0x54444f4d], &[true, false], &chunks, 77, &mut state, &mut log));
    assert_eq!(state.last_entry, Some(77));
    assert!(log.contains(&"entry_model_load(77)".to_string()));
    assert!(log.contains(&"create_entry(10,a.nif,0)".to_string()));
}

#[test]
fn t_load_water() {
    let mut state = WaterState { water: 0, flags: 9, form_flags: 0 };
    let mut log = vec![];
    assert!(!load_water(0x22, &[], &[], (0, 0), (0, 0), false, 10, &mut state, &mut log));
    assert!(load_water(0x23, &[0x41544144], &[false], (0x0102, 0x0a0b0c0d), (0, 0), true, 10, &mut state, &mut log));
    assert_eq!(state.water, 0x0d0c0b0a);
    assert_eq!(state.flags, 0);
    assert_eq!(state.form_flags & 0xa4d, 0xa4d);
    assert_eq!(state.form_flags & 0x4000_0000, 0);
    // DNAM with old version clears the form flag bit
    let mut state = WaterState { water: 0, flags: 0, form_flags: 0x4000_0000 };
    let mut log = vec![];
    assert!(load_water(0x23, &[0x4d414e44], &[false], (0, 0), (3, 4), false, 8, &mut state, &mut log));
    assert_eq!(state.flags, 3);
    assert_eq!(state.water, 4);
    assert_eq!(state.form_flags & 0x4000_0000, 0);
}

#[test]
fn t_load_texture_form_chances() {
    let (mut c94, mut c98) = (0.5f32, 2.0f32);
    let mut swapped = false;
    let mut log = vec![];
    assert!(!load_texture_form(0x4e, &[], &[], false, &mut swapped, &mut c94, &mut c98, 2.0, &mut log));
    assert!(load_texture_form(0x4f, &[0x41544144], &[false], true, &mut swapped, &mut c94, &mut c98, 2.0, &mut log));
    assert_eq!(c94, 1.0); // 0.5 * 2.0
    assert_eq!(c98, 2.0); // > 1.0, untouched
    assert!(!swapped); // swapped twice
    assert_eq!(log.iter().filter(|l| *l == "block_swap").count(), 2);
}

#[test]
fn t_load_model_form_and_zone() {
    let mut field38 = 0u32;
    let mut log = vec![];
    assert!(!load_model_form(0x4c, &[], &[], &[], &mut field38, &mut log));
    assert!(load_model_form(0x4d, &[0x41544144], &[false], &[123], &mut field38, &mut log));
    assert_eq!(field38, 123);
    let mut data = (0u32, 0u32);
    let mut log = vec![];
    assert!(load_encounter_zone(0x61, &[0x41544144], &[false], (0x01020304, 55), true, &mut data, &mut log));
    assert_eq!(data, (0x04030201, 55)); // only owner word swapped
}

#[test]
fn t_resolve_grass() {
    let mut log = vec![];
    let out = resolve_grass(false, 50, 0x24, 60, 0x12, false, &mut log);
    assert_eq!(out.object, 50);
    assert_eq!(out.parent, 60);
    let mut log = vec![];
    let out = resolve_grass(false, 50, 0x25, 60, 0x12, false, &mut log);
    assert_eq!(out.object, 0);
    assert_eq!(out.parent, 0);
    assert!(log.contains(&"warn(fmt_b)".to_string()));
    let mut log = vec![];
    let out = resolve_grass(true, 0, 0, 60, 0x13, true, &mut log);
    assert_eq!(out.parent, 0);
    assert!(log.iter().any(|l| l.starts_with("warn(fmt_c")));
}

#[test]
fn t_resolve_impact() {
    let mut ptrs = [1, 0, 3, 4, 5];
    let mut log = vec![];
    resolve_impact(true, &mut ptrs, [9; 5], &mut log);
    assert!(log.is_empty());
    assert_eq!(ptrs, [1, 0, 3, 4, 5]);
    resolve_impact(false, &mut ptrs, [100, 0, 300, 0, 0], &mut log);
    assert_eq!(ptrs, [100, 0, 300, 0, 0]);
    assert!(log.contains(&"warn(fmt_90)".to_string()));
    assert!(log.contains(&"warn(fmt_70)".to_string()));
    assert_eq!(log.last().unwrap(), "call_00454240(true)");
}

#[test]
fn t_resolve_projectile() {
    let mut ptrs = [1, 2, 3, 0, 5, 6, 7];
    let mut log = vec![];
    resolve_projectile(true, &mut ptrs, [9; 7], true, &mut log);
    assert!(log.is_empty());
    resolve_projectile(false, &mut ptrs, [10, 20, 30, 0, 50, 60, 70], false, &mut log);
    assert_eq!(ptrs, [10, 20, 0, 0, 50, 60, 70]); // explosion ptr cleared
    // a cleared pointer is zero, so a later resolve does not revive it
    resolve_projectile(false, &mut ptrs, [10, 20, 30, 0, 50, 60, 70], true, &mut log);
    assert_eq!(ptrs[2], 0);
    // with the flag set from the start, the explosion pointer survives
    let mut ptrs = [1, 2, 3, 0, 5, 6, 7];
    let mut log = vec![];
    resolve_projectile(false, &mut ptrs, [10, 20, 30, 0, 50, 60, 70], true, &mut log);
    assert_eq!(ptrs[2], 30);
}

#[test]
fn t_resolve_activator() {
    let mut ptrs = [1, 2, 3, 4];
    let mut log = vec![];
    resolve_activator(true, &mut ptrs, [9; 4], true, &mut log);
    assert!(log.is_empty());
    resolve_activator(false, &mut ptrs, [10, 0, 30, 40], false, &mut log);
    assert_eq!(ptrs, [10, 0, 30, 0]); // radio zeroed: invalid query
    assert!(log.iter().any(|l| l.contains("activate sound")));
    assert!(log.iter().any(|l| l.contains("radio station")));
    let mut ptrs = [1, 2, 3, 4];
    let mut log = vec![];
    resolve_activator(false, &mut ptrs, [10, 20, 30, 40], true, &mut log);
    assert_eq!(ptrs, [10, 20, 30, 40]);
}

#[test]
fn t_resolve_container() {
    let mut ptrs = [1, 2];
    let mut log = vec![];
    resolve_container(true, &mut ptrs, [9; 2], &mut log);
    assert!(log.is_empty());
    resolve_container(false, &mut ptrs, [0, 20], &mut log);
    assert_eq!(ptrs, [0, 20]);
    assert_eq!(log.len(), 4 + 3 + 2 + 1);
    assert_eq!(log.last().unwrap(), "set_initialized(true)");
}
