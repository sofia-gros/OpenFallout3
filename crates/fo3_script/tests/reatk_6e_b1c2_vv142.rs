use fo3_script::reatk_6e_b1c2::m04::*;
use fo3_script::reatk_6e_b1c2::m05::*;
use fo3_script::reatk_6e_b1c2::m06::*;
use fo3_script::reatk_6e_b1c2::m07::*;
use fo3_script::reatk_6e_b1c2::m08::*;

// 006e32a0: the owner chain call is evaluated twice — once for the
// condition and once for the notification target.
#[test]
fn vv142_object_dispose_evaluates_owner_chain_twice() {
    let base = DisposeSeams { identity_match: true, bit100: false, flag_bit6: true, owner_chain: [Some(true), Some(true)], global_flag: false, checker_bit: None, list_size: 0, list_capacity: 1, list_grow_by: 0 };
    let mut log = Vec::new();
    object_dispose(&base, &mut log);
    assert!(log.contains(&"owner_notify".to_string()));
    let mut d2 = base;
    d2.owner_chain = [Some(true), None];
    let mut log2 = Vec::new();
    object_dispose(&d2, &mut log2);
    assert!(!log2.contains(&"owner_notify".to_string()));
}

// 006e5ae0: the global word is really assigned 1 for the section and
// restored afterwards (not merely logged).
#[test]
fn vv142_shadow_stage_pass_assigns_and_restores_word() {
    let mut st = ShadowPass { gate: true, word: 9, bit11: false, settings_bit1: None, shadow_flag: false, current_stage: 16 };
    let mut log = Vec::new();
    shadow_stage_pass(&mut st, &mut log);
    assert_eq!(st.word, 9);
    assert_eq!(log[0], "word=1");
    assert_eq!(log[log.len() - 1], "word_restore:9");
}

// 006e9ba0: the flow performs the four global assignments for real.
#[test]
fn vv142_render_system_init_assigns_globals() {
    let mut globals = RenderGlobals { f0: 3.5, camera: 0, b48: 0, flag_a70: 0 };
    let mut log = Vec::new();
    render_system_init(false, true, &mut globals, &mut || 77, 1234, &mut || 5, &mut log);
    assert_eq!(globals.f0, 0.0);
    assert_eq!(globals.camera, 77);
    assert_eq!(globals.b48, 1234);
    assert_eq!(globals.flag_a70, 5);
    let pos = |name: &str| log.iter().position(|e| e == name).unwrap();
    assert!(pos("set_cull_callback") < pos("attach_root"));
}

// 006eab10: the scene branch really assigns resource and retained into the
// scene before the post calls.
#[test]
fn vv142_startup_sequence_assigns_scene_fields() {
    let s = StartupSeams { has_reset_source: false, reset_flag: false, has_a3c0: false, concurrent: false, count_gt1: false, has_scene: true, has_ef94: false, skip: false, has_active: false, has_argument: false, scene_resource: 41, scene_retained: 42 };
    let mut scene_state = (0, 0);
    let mut log = Vec::new();
    startup_sequence(&s, &mut scene_state, &mut log);
    assert_eq!(scene_state, (41, 42));
    let pos = |name: &str| log.iter().position(|e| e == name).unwrap();
    assert!(pos("scene_attach") < pos("post_a"));
}

// 006e7200: the interlocked decrement writes back into the real reference
// count and clears the slot.
#[test]
fn vv142_view_render_pass_decrements_real_count() {
    let s = ViewPassSeams { has_global_e0: false, has_active: true, active_is_singleton: false, has_scene: true, flag_216: false, dims_ok: false };
    let mut reference = Some(2);
    let mut counters = (0, 0);
    let mut log = Vec::new();
    view_render_pass(&s, &mut reference, &mut counters, &mut log);
    assert_eq!(reference, None);
    assert!(!log.contains(&"reference_destroy".to_string()));
    let mut reference2 = Some(1);
    let mut log2 = Vec::new();
    view_render_pass(&s, &mut reference2, &mut counters, &mut log2);
    assert!(log2.contains(&"reference_destroy".to_string()));
    assert_eq!(reference2, None);
}

// 006ef5a0: aspect = (double)w/h cast to float, outHeight is written back
// into *height, and the produced pixel data is returned.
#[test]
fn vv142_capture_flow_computes_aspect_and_height() {
    let seams = CaptureSeams { has_texture: true, surface_ok: true, filename: None, file_open_ok: false, surface_width: 400, surface_height: 300 };
    let mut width = 640;
    let mut height = 300;
    let mut log = Vec::new();
    let out = capture_flow(&seams, &mut width, &mut height, &mut |w, h| { assert_eq!((w, h), (640, 400)); 99 }, &mut log);
    assert_eq!(out, Some(99));
    assert_eq!(height, 400);
    let seams2 = CaptureSeams { has_texture: false, ..seams };
    let mut h2 = 300;
    let out2 = capture_flow(&seams2, &mut width, &mut h2, &mut |_, _| 99, &mut log);
    assert_eq!(out2, None);
}
