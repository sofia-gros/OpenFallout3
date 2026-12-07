use crate::vv101_a0000::m5::*;

fn stream(tags: &[u32], more: &[bool], ids: &[u32]) -> ChunkStream {
    ChunkStream { tags: tags.to_vec(), more: more.to_vec(), ids: ids.to_vec(), chunk_size: 16, version: 2 }
}

#[test]
fn collection_loader() {
    let s = stream(&[0x44494445, 0x4c444f4d, 0x53444f4d, 0x444e424f], &[true, true, true, false], &[]);
    let mut state = LoadState::default();
    let mut log = SeamLog::new();
    assert!(load_chunks(LoaderKind::Collection, &s, &mut state, &mut log));
    assert_eq!(log, ["base_load", "read_editor_id", "set_editor_id", "load_model", "read_chunk_data(16)", "process_chunk_data(16,2)", "read_bounds"]);
    // Continuation flag stops the loop early.
    let s = stream(&[0x44494445, 0x444e424f], &[false, true], &[]);
    let mut log = SeamLog::new();
    load_chunks(LoaderKind::Collection, &s, &mut LoadState::default(), &mut log);
    assert_eq!(log.len(), 3);
    // Prefixed variant logs the file call first.
    let s = stream(&[], &[], &[]);
    let mut log = SeamLog::new();
    load_chunks(LoaderKind::CollectionPrefixed, &s, &mut LoadState::default(), &mut log);
    assert_eq!(log, ["file_00448cc0", "base_load"]);
}

#[test]
fn form_loader_cases() {
    let s = stream(&[0x49524353, 0x4d414e4d, 0x54534544], &[true, true, false], &[42, 43]);
    let mut state = LoadState::default();
    let mut log = SeamLog::new();
    load_chunks(LoaderKind::FormBase, &s, &mut state, &mut log);
    assert_eq!(state.script_id, 42);
    assert_eq!(state.markers, 43);
    assert_eq!(log[0], "base_load");
    assert_eq!(log[1], "call_00454240(false)");
    // Sound variant: SNAM -> field74, SNV -> field88.
    let s = stream(&[0x4d414e53, 0x4d414e56], &[true, false], &[7, 8]);
    let mut state = LoadState::default();
    load_chunks(LoaderKind::FormWithSound, &s, &mut state, &mut SeamLog::new());
    assert_eq!((state.field74, state.field88), (7, 8));
    // Activator: MANS/MANV/MANW/MANR.
    let s = stream(&[0x4d414e53, 0x4d414e56, 0x4d414e57, 0x4d414e52], &[true, true, true, false], &[1, 2, 3, 4]);
    let mut state = LoadState::default();
    load_chunks(LoaderKind::Activator, &s, &mut state, &mut SeamLog::new());
    assert_eq!((state.sound, state.voice, state.radio, state.extra), (1, 2, 3, 4));
    // Linked: PFPC reads an i32, PFIG an id.
    let mut s = stream(&[0x43504650, 0x47494650], &[true, false], &[9]);
    s.chunk_size = 77;
    let mut state = LoadState::default();
    load_chunks(LoaderKind::FormLinked, &s, &mut state, &mut SeamLog::new());
    assert_eq!((state.linked8, state.linked4), (77, 9));
}

#[test]
fn leveled_loader() {
    let s = stream(&[0x4f4c564c, 0x444c564c, 0x474c564c], &[true, true, false], &[55]);
    let mut state = LeveledState::default();
    let mut log = SeamLog::new();
    assert!(!load_leveled_list(0x34, 0x35, &s, &[0x4f4c564c], &[(1, 2, 3)], 9, 4, &mut state, &mut log));
    assert!(load_leveled_list(0x34, 0x34, &s, &[0x4f4c564c], &[(1, 2, 3)], 9, 4, &mut state, &mut log));
    assert_eq!(state.entries, [(1, 2, 3)]);
    assert_eq!(state.chance, 9);
    assert_eq!(state.global, 55);
    assert_eq!(log.last().unwrap(), "call_00454240(false)");
}

#[test]
fn init_once_and_markers() {
    let mut log = SeamLog::new();
    init_once_ae240(true, &mut log);
    assert!(log.is_empty());
    init_once_ae240(false, &mut log);
    assert_eq!(log.len(), 3);
    let mut log = SeamLog::new();
    init_once_af180(false, &mut log);
    assert_eq!(log.len(), 3);
    let mut log = SeamLog::new();
    check_furniture_markers(1 << 14, 0, false, "p", "n", &mut log);
    assert!(log.is_empty());
    check_furniture_markers(0, 5, false, "p", "n", &mut log);
    assert!(log.is_empty());
    check_furniture_markers(0, 0, false, "path.nif", "n", &mut log);
    assert_eq!(log[0], "warn(MODELS: No FurnitureMarkers found in 'path.nif'.)");
    let mut log = SeamLog::new();
    check_furniture_markers(0, 0, true, "p", "chair", &mut log);
    assert_eq!(log[0], "warn(MODELS: You have not selected any FurnitureMarkers for 'chair'.)");
    assert_eq!(log[1], "reset(0)");
}

#[test]
fn status_and_big_copy() {
    let mut log = SeamLog::new();
    assert!(!status_query(None, 0.0, &mut log));
    assert!(!status_query(Some(0x80), 0.0, &mut log)); // &0x7f == 0
    assert!(status_query(Some(1), 0.0, &mut log));
    assert!(!status_query(Some(1), 2.0, &mut log));
    assert!(status_query(Some(2), 2.0, &mut log));
    let mut block = [0u8; 0x134];
    let mut log = SeamLog::new();
    copy_big_record(&mut block, None, &mut log);
    assert!(log.is_empty());
    copy_big_record(&mut block, Some([3u8; 0x134]), &mut log);
    assert_eq!(block, [3u8; 0x134]);
    assert_eq!(log.len(), 5);
}

#[test]
fn tree_copy() {
    let (mut seeds, mut data, mut tail) = (vec![9], 0u64, [0; 2]);
    let mut log = SeamLog::new();
    copy_tree(&mut seeds, &[1, 2], &mut data, 42, &mut tail, [7, 8], false, &mut log);
    assert_eq!(seeds, [9]);
    copy_tree(&mut seeds, &[1, 2], &mut data, 42, &mut tail, [7, 8], true, &mut log);
    assert_eq!(seeds, [1, 2]);
    assert_eq!(data, 42);
    assert_eq!(tail, [7, 8]);
}

#[test]
fn save_bodies_m5() {
    let mut log = SeamLog::new();
    save_record_a5990(Some(3), &mut log);
    assert_eq!(log.len(), 7);
    let mut log = SeamLog::new();
    assert!(save_record_b6640(true, &mut log));
    assert_eq!(log.len(), 9);
    let mut log = SeamLog::new();
    save_record_b7360(Some(1), None, 2, &mut log);
    assert!(log.contains(&"save_tag(0x4d414e53,1)".to_string()));
    assert!(!log.iter().any(|l| l.contains("4d414e51")));
    let mut data = 0x01020304;
    let mut log = SeamLog::new();
    save_node(5, Some(6), true, &mut data, &mut log);
    assert_eq!(data, 0x01020304);
    let mut d = [0x11111111, 0x22222222];
    let mut log = SeamLog::new();
    save_saved_form(Some(9), true, &mut d, &mut log);
    assert_eq!(d, [0x11111111, 0x22222222]); // the copy is swapped, not the source
    let mut log = SeamLog::new();
    copy_debris(false, &[Some((1, "x", 2))], &mut log);
    assert!(log.is_empty());
    copy_debris(true, &[Some((1, "x", 2)), None], &mut log);
    assert_eq!(log.len(), 3);
}

#[test]
fn weapon_defaults_exact() {
    let mut log = SeamLog::new();
    let d = reset_weapon_defaults(&mut log);
    assert_eq!(d.ammo_use, 1);
    assert_eq!(d.action_points, 5.0);
    assert_eq!(d.body_part_chance, 10.0);
    assert_eq!(d.base_vats_chance, 5);
    assert_eq!(d.attack_animation, 255);
    assert_eq!(d.projectile_count, 1);
    assert_eq!(d.minimum_range, 500.0);
    assert_eq!(d.maximum_range, 2000.0);
    assert_eq!(d.right_rumble, 0.5);
    assert_eq!(d.damage_to_weapon_multiplier, 0.33);
    assert_eq!(d.skill, 45);
    assert_eq!(d.resistance, -1);
    assert_eq!(d.minimum_semi_auto_delay, 0.1);
    assert_eq!(d.maximum_semi_auto_delay, 0.5);
    assert!(d.critical_effect_on_death);
    assert_eq!(d.critical_chance_multiplier, 1.0);
    assert_eq!(d.casting_type, 2);
    assert_eq!(d.sound_level, 1);
}

#[test]
fn projectile_node_names() {
    let mut log = SeamLog::new();
    assert_eq!(find_projectile_node(0, Some("Custom"), None, Some(5), None, &mut log), Some(5));
    assert_eq!(log[0], "find_node(ProjectileNode,1)");
    let mut log = SeamLog::new();
    assert_eq!(find_projectile_node(0x20, Some("Custom"), Some(6), None, None, &mut log), Some(6));
    assert_eq!(log[0], "find_node(Custom,1)");
    let mut log = SeamLog::new();
    assert_eq!(find_projectile_node(0x20, Some(""), None, None, Some(7), &mut log), Some(7));
    assert_eq!(log[1], "find_node(##ProjectileNode,1)");
}

#[test]
fn list_copy_and_create() {
    let mut log = SeamLog::new();
    assert!(copy_list(Some(false), true, &[1, 2], &[], &mut log));
    assert_eq!(log, ["dst_add(1,0.0)", "dst_add(2,0.0)"]);
    let mut log = SeamLog::new();
    copy_list(None, true, &[1, 2], &[true, false], &mut log);
    assert_eq!(log[0], "create_list(true)");
    assert!(log.contains(&"heap_free(copy)".to_string()));
    let mut log = SeamLog::new();
    assert_eq!(create_object(0, 3, Some(10), true, 20, &mut log), Some(10));
    assert_eq!(create_object(2, 3, Some(10), false, 20, &mut log), Some(20));
    assert_eq!(create_object(0, 3, None, false, 20, &mut log), None);
}

#[test]
fn actor_resets() {
    let mut log = SeamLog::new();
    assert!(actor_reset(&mut log));
    assert_eq!(log.len(), 4);
    let mut log = SeamLog::new();
    assert!(actor_reset_with_name(9, &mut log));
    assert_eq!(log[1], "register_name(9,1,1)");
    assert_eq!(log.len(), 6);
}

#[test]
fn reset_b5a60_cases() {
    let mut hi = 0x41u8;
    let mut log = SeamLog::new();
    reset_record_b5a60(true, &mut hi, 0x25, &mut log);
    assert!(log.is_empty());
    reset_record_b5a60(false, &mut hi, 0x25, &mut log);
    assert_eq!(hi, 0x41); // in range: unchanged
    assert_eq!(log.len(), 7);
    let mut hi = 0x41u8;
    reset_record_b5a60(false, &mut hi, 0x10, &mut SeamLog::new());
    assert_eq!(hi, 0xff);
    let mut hi = 0xffu8;
    let mut log = SeamLog::new();
    reset_record_b5a60(false, &mut hi, 0x10, &mut log);
    assert_eq!(log.len(), 6); // no convert call when already 0xff
}

#[test]
fn scene_walk() {
    let mut root = SceneNode {
        is_group: true,
        children: vec![
            SceneNode { is_group: false, children: vec![], property: Some(([0.0; 4], 3)) },
            SceneNode { is_group: false, children: vec![], property: None },
            SceneNode { is_group: true, children: vec![SceneNode { is_group: false, children: vec![], property: Some(([1.0; 4], 0)) }], property: None },
        ],
        property: None,
    };
    let mut log = SeamLog::new();
    reset_property_vectors(&mut root, [9.0; 4], &mut log);
    assert_eq!(root.children[0].property.unwrap().0, [9.0; 4]);
    assert_eq!(root.children[0].property.unwrap().1, 4);
    assert_eq!(root.children[2].children[0].property.unwrap().1, 1);
    assert_eq!(log.len(), 2);
}

#[test]
fn collection_ignores_form_only_chunks() {
    // FULL/SCRI/DEST/DTSD are not cases in the Collection canon
    // switches: no log entries, no script_id side effect. (The old
    // unguarded form set script_id and would fail this.)
    let s = stream(&[0x4c4c5546, 0x49524353, 0x54534544, 0x44545344], &[true, true, true, false], &[42]);
    let mut state = LoadState::default();
    let mut log = SeamLog::new();
    assert!(load_chunks(LoaderKind::Collection, &s, &mut state, &mut log));
    assert_eq!(state.script_id, 0);
    assert_eq!(log, ["base_load"]);
    let mut state = LoadState::default();
    let mut log = SeamLog::new();
    load_chunks(LoaderKind::CollectionPrefixed, &s, &mut state, &mut log);
    assert_eq!(state.script_id, 0);
    assert_eq!(log, ["file_00448cc0", "base_load"]);
    // FormBase still handles SCRI (canon case there).
    let s = stream(&[0x49524353], &[false], &[42]);
    let mut state = LoadState::default();
    load_chunks(LoaderKind::FormBase, &s, &mut state, &mut SeamLog::new());
    assert_eq!(state.script_id, 42);
}

#[test]
fn form_base_ignores_snam() {
    // SNAM is not a case in the FormBase canon switch (it belongs to
    // the FormWithSound row): field74 must stay untouched.
    let s = stream(&[0x4d414e53], &[false], &[7]);
    let mut state = LoadState::default();
    let mut log = SeamLog::new();
    load_chunks(LoaderKind::FormBase, &s, &mut state, &mut log);
    assert_eq!(state.field74, 0);
    assert!(!log.iter().any(|l| l.starts_with("read_id")));
}

#[test]
fn leveled_glvl_consumes_ids_in_order() {
    // Two GLVL chunks: the second read consumes the next id, so the
    // final global is the second id. (The old first()-fixed form
    // would leave 55 and fail this.)
    let s = stream(&[0x474c564c, 0x474c564c], &[true, false], &[55, 66]);
    let mut state = LeveledState::default();
    let mut log = SeamLog::new();
    assert!(load_leveled_list(0x34, 0x34, &s, &[], &[], 0, 0, &mut state, &mut log));
    assert_eq!(state.global, 66);
    assert!(log.contains(&"read_id(55)".to_string()));
    assert!(log.contains(&"read_id(66)".to_string()));
}

#[test]
fn phase_update_b1580() {
    // First branch (flags & 0x48 == 0), flag 0x80: step 0.1 toward the
    // target; reaching it with no zero input rewrites the target from
    // owner_b4 (target > 0.5 -> owner_b4 * 0.25).
    let seams = PhaseSeams { object_present: true, global_delta: 10.0, global_scale: 0.0, randoms: vec![], manager_check: false };
    let mut obj = PhaseObject::default();
    let mut target = 1.0f32;
    let mut log = SeamLog::new();
    assert!(!update_phase_or_target(0x80, 8.0, &mut obj, &mut target, None, &seams, &mut log));
    assert_eq!(obj.value_c4, 1.0);
    assert_eq!(obj.counter, 1);
    assert_eq!(target, 2.0);
    // Zero input present: reaching the target returns true.
    let mut obj = PhaseObject::default();
    let mut target = 1.0f32;
    assert!(update_phase_or_target(0, 8.0, &mut obj, &mut target, Some(0.0), &seams, &mut SeamLog::new()));
    // No branch condition met: nothing changes.
    let mut obj = PhaseObject::default();
    let mut target = 1.0f32;
    assert!(!update_phase_or_target(0, 8.0, &mut obj, &mut target, Some(1.0), &seams, &mut SeamLog::new()));
    assert_eq!(obj, PhaseObject::default());
    // Second branch (flags & 0x48 set, here 0x08 so no delta halving):
    // randoms are consumed in order; with zero randoms, delta 1:
    // phase = (1.1*1+0, 1.2*1+0, 1.3*1+0) before the wrap checks
    // (the object is present, so its zeroed phase fields are read);
    // counter grows by 3 then by 1.
    let seams = PhaseSeams { object_present: true, global_delta: 1.0, global_scale: 1.0, randoms: vec![0, 0, 0], manager_check: true };
    let mut obj = PhaseObject::default();
    let mut target = 0.0f32;
    let mut log = SeamLog::new();
    assert!(!update_phase_or_target(0x08, 2.0, &mut obj, &mut target, None, &seams, &mut log));
    assert_eq!(obj.counter, 4);
    assert!((obj.phase[0] - 1.1).abs() < 1e-6);
    assert!((obj.phase[1] - 1.2).abs() < 1e-6);
    assert!((obj.phase[2] - 1.3).abs() < 1e-6);
    assert_eq!(log, ["manager_notify(object)"]);
    assert!(obj.value_c4.is_finite());
}
