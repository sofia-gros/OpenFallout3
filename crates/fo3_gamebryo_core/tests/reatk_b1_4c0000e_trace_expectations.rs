//! Trace expectations written from the canon traces BEFORE the
//! implementations. Seams record into a shared log so call order is
//! asserted, not just outcomes.
use fo3_gamebryo_core::reatk_b1_4c0000e::m01::*;
use fo3_gamebryo_core::reatk_b1_4c0000e::m02::*;
use fo3_gamebryo_core::reatk_b1_4c0000e::m03::*;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn log() -> Log { Rc::new(RefCell::new(Vec::new())) }

// ---------- m01: cell chunk loader (0x004d9470) ----------

struct FileScript {
    chunks: VecDeque<u32>,
    sizes: VecDeque<u32>,
    u32s: VecDeque<u32>,
    bytes: VecDeque<u8>,
    checks: VecDeque<bool>,
    env: bool,
    image_present: bool,
    exterior: bool,
    interior: bool,
}

fn run_load(st: &mut CellLoad, form_type: u8, saved: Option<u32>, script: &mut FileScript, lg: &Log) -> bool {
    let l2 = lg.clone();
    let mut ev = move |s: &str| l2.borrow_mut().push(s.to_string());
    let sc = RefCell::new(script);
    load_cell_record(
        st, form_type, saved.is_some(), saved, 2.5,
        &mut ev,
        &mut || sc.borrow_mut().chunks.pop_front().unwrap_or(0),
        &mut || !sc.borrow().chunks.is_empty(),
        &mut || sc.borrow_mut().sizes.pop_front().unwrap_or(0),
        &mut || sc.borrow_mut().u32s.pop_front().unwrap_or(0),
        &mut || sc.borrow_mut().bytes.pop_front().unwrap_or(0),
        &mut || sc.borrow_mut().checks.pop_front().unwrap_or(false),
        &mut || sc.borrow().env,
        &mut || sc.borrow().image_present,
        &mut || sc.borrow().exterior,
        &mut || sc.borrow().interior,
    )
}

fn base_script() -> FileScript {
    FileScript { chunks: VecDeque::new(), sizes: VecDeque::new(), u32s: VecDeque::new(),
        bytes: VecDeque::new(), checks: VecDeque::new(), env: true,
        image_present: true, exterior: false, interior: false }
}

#[test]
fn loader_rejects_wrong_form_type_before_anything() {
    let lg = log();
    let mut st = CellLoad::default();
    let mut sc = base_script();
    assert!(!run_load(&mut st, 0x38, None, &mut sc, &lg));
    assert!(lg.borrow().is_empty());
}

#[test]
fn loader_data_chunk_full_word_path() {
    // DATA with field size 4, value 0x81: interior+0x80 set -> sky
    // adjust fires; env predicate false -> 0x40 cleared (already 0);
    // post step; interior && saved source -> apply saved.
    let lg = log();
    let mut st = CellLoad::default();
    let mut sc = base_script();
    sc.chunks = VecDeque::from(vec![0x41544144]);
    sc.sizes = VecDeque::from(vec![4]);
    sc.u32s = VecDeque::from(vec![0x81]);
    sc.env = false;
    assert!(run_load(&mut st, 0x39, Some(7), &mut sc, &lg));
    assert_eq!(st.flags, 0x81);
    let want = vec!["begin_load", "sky_adjust:2.5", "post_data", "apply_saved:7", "end_load:false"];
    assert_eq!(*lg.borrow(), want);
}

#[test]
fn loader_data_chunk_byte_path_sets_bit1() {
    // DATA with size != 4 reads one byte; value 0 -> bit0 clear so
    // bit1 is set; no adjust; env true -> no 0x40 clear.
    let lg = log();
    let mut st = CellLoad::default();
    let mut sc = base_script();
    sc.chunks = VecDeque::from(vec![0x41544144]);
    sc.sizes = VecDeque::from(vec![1]);
    sc.bytes = VecDeque::from(vec![0]);
    assert!(run_load(&mut st, 0x39, None, &mut sc, &lg));
    assert_eq!(st.flags, 2);
    let want = vec!["begin_load", "post_data", "end_load:false"];
    assert_eq!(*lg.borrow(), want);
}

#[test]
fn loader_scalar_and_text_chunks() {
    // XCLW stores a u32 into water height; LTMP into lighting
    // template; LNAM into lighting inheritance; XNAM with size 0
    // reads no text and does not set the name.
    let lg = log();
    let mut st = CellLoad::default();
    let mut sc = base_script();
    sc.chunks = VecDeque::from(vec![0x574c4358, 0x504d544c, 0x4d414e4c, 0x4d414e58]);
    sc.u32s = VecDeque::from(vec![111, 222, 333]);
    sc.sizes = VecDeque::from(vec![0]);
    assert!(run_load(&mut st, 0x39, None, &mut sc, &lg));
    assert_eq!(st.water_height, 111);
    assert_eq!(st.lighting_template, 222);
    assert_eq!(st.lighting_inheritance, 333);
    assert!(!lg.borrow().iter().any(|e| e == "name_set"));
}

#[test]
fn loader_xclc_resets_on_size_mismatch_twice() {
    // Exterior present; size-check true and size 24 != 12 both times
    // -> reset before and after the 12-byte read.
    let lg = log();
    let mut st = CellLoad::default();
    let mut sc = base_script();
    sc.chunks = VecDeque::from(vec![0x434c4358]);
    sc.exterior = true;
    sc.checks = VecDeque::from(vec![true, true]);
    sc.sizes = VecDeque::from(vec![24, 24]);
    assert!(run_load(&mut st, 0x39, None, &mut sc, &lg));
    let want = vec!["begin_load", "exterior_reset", "read_into:12", "exterior_reset", "end_load:false"];
    assert_eq!(*lg.borrow(), want);
}

#[test]
fn loader_image_space_created_only_when_absent() {
    let lg = log();
    let mut st = CellLoad::default();
    let mut sc = base_script();
    sc.chunks = VecDeque::from(vec![0x46504d49]);
    sc.image_present = false;
    assert!(run_load(&mut st, 0x39, None, &mut sc, &lg));
    let want = vec!["begin_load", "image_create", "image_add", "image_load", "end_load:false"];
    assert_eq!(*lg.borrow(), want);
}

// ---------- m02: ortho cell render (0x004dbee0) ----------

fn ortho_args() -> OrthoArgs {
    OrthoArgs {
        is_interior: true, has_3d: true,
        default_pos: [1.0, 2.0, 3.0],
        bound: Bound { center: [0.0, 0.0, 10.0], radius: 4.0 },
        z_extra: 0.5, far_extra: 2.0,
        frustum_a: -8.0, frustum_b: 8.0,
        marker_angle: None,
        child0_cull: Some(false), child1_cull: Some(true), child6_present: true,
        player_cull: Some(false),
        old_lock: true, result: Some(42),
    }
}

#[test]
fn ortho_early_out_when_not_interior_or_no_3d() {
    let lg = log();
    let mut a = ortho_args();
    a.is_interior = false;
    let l2 = lg.clone();
    let mut ev = move |s: &str| l2.borrow_mut().push(s.to_string());
    let mut xform = |p: [f32; 3]| p;
    let mut render = |_ev: &mut dyn FnMut(&str)| Some(9);
    assert_eq!(render_cell_ortho(&a, 0, 0, &mut ev, &mut xform, &mut render), None);
    assert!(lg.borrow().is_empty());
}

#[test]
fn ortho_geometry_and_event_order() {
    let lg = log();
    let a = ortho_args();
    let l2 = lg.clone();
    let mut ev = move |s: &str| l2.borrow_mut().push(s.to_string());
    let mut xform = |p: [f32; 3]| p;
    let mut render = |_ev: &mut dyn FnMut(&str)| Some(42);
    // grid (1, -1): x = (1<<12)+0x1080 = 8320, y = (-4096)+4224 = 128
    let out = render_cell_ortho(&a, 1, -1, &mut ev, &mut xform, &mut render);
    assert_eq!(out, Some(42));
    let entries = lg.borrow();
    let setup = entries.iter().find(|e| e.starts_with("setup:")).unwrap().clone();
    // pos z = (10+4) + 0.5 = 14.5; far = 14.5 - 6 + 2 = 10.5
    assert_eq!(setup, "setup:8320:128:14.5:-8:8:8:-8:100:10.5");
    let order: Vec<&str> = entries.iter().map(|s| if s.starts_with("setup:") { "setup" } else { s.as_str() }).collect();
    assert_eq!(order, vec!["rotate_euler", "setup", "new_camera", "new_node",
        "attach_child_to_node", "set_translate", "attach_node_to_shadow",
        "marker_lookup", "set_camera_rotate", "set_frustum", "update_node",
        "update_camera", "cull_child0", "cull_child1", "fetch_child6",
        "cull_player", "lock_set:false", "render", "lock_restore:true", "restore_player", "restore_child0",
        "restore_child1", "detach_node", "clear_node", "clear_camera"]);
}

#[test]
fn ortho_marker_rotation_composes_before_camera_rotate() {
    let lg = log();
    let mut a = ortho_args();
    a.marker_angle = Some(0.5);
    let l2 = lg.clone();
    let mut ev = move |s: &str| l2.borrow_mut().push(s.to_string());
    let mut xform = |p: [f32; 3]| p;
    let mut render = |_ev: &mut dyn FnMut(&str)| None;
    let _ = render_cell_ortho(&a, 0, 0, &mut ev, &mut xform, &mut render);
    let entries = lg.borrow();
    let z = entries.iter().position(|e| e == "zrot_compose:0.5").unwrap();
    let s = entries.iter().position(|e| e == "set_camera_rotate").unwrap();
    assert!(z < s);
}

// ---------- m03: cell view update (0x004df9a0) ----------

fn view() -> ViewState {
    ViewState { flags24: 0, state26: 0, ref_expected_a8: 0, ref_count_aa: 0,
        water_present: false, water_timer: 0.0, water_ce: false, water_cf: false,
        water_d0: false, water_d2: false, has_loaded: false,
        dynamic_node: None, root_present: false }
}

fn globals() -> ViewGlobals {
    ViewGlobals { task_threshold: 2, timer_factor_a: 2.0, timer_factor_b: 3.0,
        timer_step: 0.25, color_extra: 10.0, default_color: [0.0, 0.0, 0.0],
        camera_id: 77, player_light: None }
}

struct Seams {
    threaded: bool,
    flags: (bool, bool, bool),
    check: bool,
    weather_found: bool,
    sky_blend: f32,
}

fn run_view(st: &mut ViewState, g: &ViewGlobals, time: f32, skip: bool,
    refs: Vec<RefEntry>, actors: Vec<ActorEntry>, colors: &mut [FormView],
    lights: &mut [LightEntry], sm: &Seams, lg: &Log) {
    let l2 = lg.clone();
    let mut ev = move |s: &str| l2.borrow_mut().push(s.to_string());
    let mut is_threaded = || sm.threaded;
    let f = sm.flags;
    let mut update_node = move |_id: u32, _t: f32, _th: bool| f;
    let mut check = || sm.check;
    let mut weather = || sm.weather_found;
    let b = sm.sky_blend;
    let mut blend = move || b;
    update_view(st, g, time, skip, refs, actors, colors, lights,
        &mut ev, &mut is_threaded, &mut update_node, &mut check, &mut weather, &mut blend);
}

fn seams() -> Seams { Seams { threaded: false, flags: (false, false, false), check: true, weather_found: false, sky_blend: 0.0 } }

#[test]
fn view_root_update_gate() {
    let lg = log();
    let mut st = view();
    st.flags24 = 1; st.state26 = 6; st.root_present = true;
    let g = globals();
    run_view(&mut st, &g, 0.0, false, vec![], vec![], &mut [], &mut [], &seams(), &lg);
    assert_eq!(*lg.borrow(), vec!["update_root"]);
}

#[test]
fn view_water_refcount_trigger_and_timer() {
    let lg = log();
    let mut st = view();
    st.ref_expected_a8 = 3; st.ref_count_aa = 3; st.state26 = 1;
    st.water_present = true; st.water_timer = 99.0;
    let g = globals();
    run_view(&mut st, &g, 0.0, false, vec![], vec![], &mut [], &mut [], &seams(), &lg);
    // trigger zeroes the timer and sets ce; then the ce block adds
    // the step (0.25) because 0 < 2*3.
    assert!(st.water_ce);
    assert_eq!(st.water_timer, 0.25);
}

#[test]
fn view_water_timer_expiry_enables_and_clears() {
    let lg = log();
    let mut st = view();
    st.water_ce = true; st.water_present = true; st.water_timer = 6.0;
    let g = globals();
    run_view(&mut st, &g, 0.0, false, vec![], vec![], &mut [], &mut [], &seams(), &lg);
    assert!(st.water_d0 && !st.water_ce);
    assert_eq!(st.water_timer, 6.25);
    assert!(lg.borrow().iter().any(|e| e == "water_enable"));
}

#[test]
fn view_skip_loaded_updates_ref_nodes_with_shadow() {
    let lg = log();
    let mut st = view();
    st.has_loaded = true;
    let g = globals();
    let mut sm = seams();
    sm.flags = (true, false, false); // update_shadow set
    let refs = vec![RefEntry { node: Some(5), has_next: false }];
    run_view(&mut st, &g, 1.0, true, refs, vec![], &mut [], &mut [], &sm, &lg);
    let want = vec!["update_node:5", "shadow_submit:5", "task_submit:5"];
    assert_eq!(*lg.borrow(), want);
}

#[test]
fn view_actor_type25_gate_and_root_skip() {
    let lg = log();
    let mut st = view();
    st.has_loaded = true; st.dynamic_node = Some(9);
    let g = globals();
    let mut sm = seams();
    sm.check = false; // type 0x25 actor rejected by the check seam
    let actors = vec![
        ActorEntry { key_type: 0x25, node: Some(ActorNode { id: 3, root: Some(1) }) },
        ActorEntry { key_type: 0x10, node: Some(ActorNode { id: 4, root: Some(9) }) }, // root == dynamic node
        ActorEntry { key_type: 0x10, node: Some(ActorNode { id: 6, root: Some(2) }) },
    ];
    run_view(&mut st, &g, 0.0, false, vec![], actors, &mut [], &mut [], &sm, &lg);
    // The dynamic node (9) is updated first; actor 3 is root-skipped,
    // actor 6 is the only actor updated.
    let want = vec!["update_node:9", "task_submit:9", "update_node:6", "task_submit:6"];
    assert_eq!(*lg.borrow(), want);
}

#[test]
fn view_color_packed_unpack() {
    let lg = log();
    let mut st = view();
    st.has_loaded = true;
    let g = globals();
    let mut colors = vec![FormView { form_type: 0x1e, has_weather: false, color_a4: 0x00ff_8040, color: [0.0; 3] }];
    run_view(&mut st, &g, 0.0, false, vec![], vec![], &mut colors, &mut [], &seams(), &lg);
    assert!((colors[0].color[0] - 64.0 / 255.0).abs() < 1e-6);
    assert!((colors[0].color[1] - 128.0 / 255.0).abs() < 1e-6);
    assert!((colors[0].color[2] - 1.0).abs() < 1e-6);
}

#[test]
fn view_light_base_packed_multiplies_and_counts() {
    let lg = log();
    let mut st = view();
    st.has_loaded = true;
    let mut g = globals();
    g.default_color = [1.0, 1.0, 1.0];
    let base = FormView { form_type: 0x1e, has_weather: false, color_a4: 0x00ff_8040, color: [0.0; 3] };
    let mut lights = vec![LightEntry { present: true, source: None, base,
        object: Some(LightObject { color: [0.0; 3], update_count: 0 }) }];
    run_view(&mut st, &g, 0.0, false, vec![], vec![], &mut [], &mut lights, &seams(), &lg);
    let obj = lights[0].object.as_ref().unwrap();
    assert_eq!(obj.update_count, 1);
    assert!((obj.color[0] - 64.0 / 255.0).abs() < 1e-6);
    assert!((obj.color[2] - 1.0).abs() < 1e-6);
}
