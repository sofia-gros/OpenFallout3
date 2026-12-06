// Trace expectations written from the canon traces BEFORE the implementation.
// Covers m07 (0x00474c70, 0x0047e210, 0x00471ef0, 0x00471ca0),
// m08 (0x0047a850, 0x00475f70, 0x004647c0, 0x00479c00),
// m09 (0x0047f1e0, 0x00472f70, 0x00460090, 0x00470fd0, 0x0046ab00).
use fo3_gamebryo_core::reatk_b1_460000c::m07::*;
use fo3_gamebryo_core::reatk_b1_460000c::m08::*;
use fo3_gamebryo_core::reatk_b1_460000c::m09::*;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn c70_register_creates_entry_and_clones() {
    let mut mgr = ManagerC::new();
    let template = Rc::new(RefCell::new(RefObjC { refs: 0, destroyed: false }));
    let t2 = template.clone();
    mgr.register(Some(9), 1, &mut move |_, _| Some(t2.clone()), &mut || LinkC { data: None, next: None });
    assert_eq!(mgr.slots.len(), 1);
    let entry = mgr.slots[0].as_ref().unwrap();
    assert_eq!(entry.key, 9);
    assert!(entry.holder_obj.is_some());
    // clone refs: +1 for the temporary hold, +1 for the holder, -1 when the hold drops -> 1.
    assert_eq!(template.borrow().refs, 1);
    assert_eq!(mgr.tls.log, vec![0x31, 0]);
}

#[test]
fn c70_register_null_form_does_nothing() {
    let mut mgr = ManagerC::new();
    mgr.register(None, 3, &mut |_, _| None, &mut || LinkC { data: None, next: None });
    assert!(mgr.slots.is_empty());
    assert!(mgr.tls.log.is_empty());
}

#[test]
fn c70_second_clone_chains_previous_holder() {
    let mut mgr = ManagerC::new();
    let mut made = 0;
    let mut clone_seam = move |_: usize, _: &CopyInfo| {
        made += 1;
        Some(Rc::new(RefCell::new(RefObjC { refs: 0, destroyed: false })))
    };
    mgr.register(Some(9), 2, &mut clone_seam, &mut || LinkC { data: None, next: None });
    let entry = mgr.slots[0].as_ref().unwrap();
    // Second clone displaced the first into the chain.
    assert!(entry.chain.is_some());
    assert!(entry.chain.as_ref().unwrap().data.is_some());
}

#[test]
fn e210_armor_with_flagged_extra_found() {
    let mut c = ContainerE2 {
        entries: vec![
            Some(EntryE2 { extras: vec![Some(ExtraChk { check_result: true, check_calls: Vec::new() })], form_type: 0x18, form_flags: 1 }),
            None,
        ],
    };
    assert!(c.any_flagged_armor());
    let mut c2 = ContainerE2 {
        entries: vec![Some(EntryE2 { extras: vec![Some(ExtraChk { check_result: true, check_calls: Vec::new() })], form_type: 0x18, form_flags: 0 })],
    };
    assert!(!c2.any_flagged_armor());
}

struct SeqMock {
    log: Vec<String>,
}
impl SeqSeams for SeqMock {
    fn is_variant(&mut self, _loaded: &Scene) -> bool { false }
    fn world_clone(&mut self, _loaded: &Scene, _ctx: &CloneCtx) -> Option<Rc<RefCell<Scene>>> { None }
    fn attach(&mut self, _l: &Scene, _r: &Scene, _s: i32, _a: usize) { self.log.push("attach".into()); }
    fn finalize(&mut self, _r: &Scene) { self.log.push("finalize".into()); }
    fn merge(&mut self, _t: &Scene, _r: &Scene, _l: &Scene, _s: i32) { self.log.push("merge".into()); }
    fn find_attach(&mut self, _t: &Scene, _k: usize) -> Option<Rc<RefCell<Scene>>> { None }
    fn log_line(&mut self, _n: &str) { self.log.push("log".into()); }
}

fn scene(id: usize) -> Rc<RefCell<Scene>> {
    Rc::new(RefCell::new(Scene::new(id)))
}

#[test]
fn ef0_build_sequence_happy_path() {
    let loaded = scene(1);
    loaded.borrow_mut().clone_result = Some(scene(3));
    let l2 = loaded.clone();
    let target = scene(2);
    let model = ModelS { path: Some("a.nif".into()), swap: false };
    let actor = ActorS { id: 7, scene: Some(target.clone()) };
    let mut seams = SeqMock { log: Vec::new() };
    let mut ctx_log: Vec<String> = Vec::new();
    let result = build_sequence(None, Some(&model), -1, Some(&actor), None,
        &mut move |_| Some(l2.clone()), &mut seams, &[], &[], [0, 0, 0], [[0.0; 3]; 3], &mut ctx_log);
    assert!(result.is_some());
    assert_eq!(seams.log, vec!["attach", "finalize", "merge"]);
    let r = result.unwrap();
    assert_eq!(r.borrow().translation, [0, 0, 0]);
    assert!(ctx_log.contains(&"ctx_new".to_string()));
    assert!(ctx_log.contains(&"ctx_drop".to_string()));
}

#[test]
fn ef0_missing_model_or_actor_returns_none() {
    let mut seams = SeqMock { log: Vec::new() };
    let mut ctx_log: Vec<String> = Vec::new();
    let actor = ActorS { id: 7, scene: Some(scene(2)) };
    assert!(build_sequence(None, None, -1, Some(&actor), None, &mut |_| None, &mut seams, &[], &[], [0; 3], [[0.0; 3]; 3], &mut ctx_log).is_none());
    let model = ModelS { path: Some("a".into()), swap: false };
    assert!(build_sequence(None, Some(&model), -1, None, None, &mut |_| None, &mut seams, &[], &[], [0; 3], [[0.0; 3]; 3], &mut ctx_log).is_none());
    let model2 = ModelS { path: Some("".into()), swap: false };
    assert!(build_sequence(None, Some(&model2), -1, Some(&actor), None, &mut |_| None, &mut seams, &[], &[], [0; 3], [[0.0; 3]; 3], &mut ctx_log).is_none());
}

#[test]
fn ca0_load_entry_sets_transform_and_mode() {
    let mut owner = OwnerL::new();
    let model = ModelL { variant: false, clone_result: Some(Rc::new(RefCell::new(SceneL::new(4)))) };
    let mut ctx_log: Vec<String> = Vec::new();
    let out = owner.load_entry(0, true, Some(&model),
        &mut |_, _| None, &mut |_| true, &mut |_| {}, &mut ctx_log, [1, 2, 3], [[9.0; 3]; 3]);
    assert!(out.is_some());
    let s = out.unwrap();
    assert_eq!(s.borrow().mode_log, vec![7]);
    assert_eq!(s.borrow().translation, [1, 2, 3]);
    // Existing entry blocks a second load.
    owner.entries[0].existing = Some(1);
    let out2 = owner.load_entry(0, true, Some(&model),
        &mut |_, _| None, &mut |_| true, &mut |_| {}, &mut ctx_log, [1, 2, 3], [[9.0; 3]; 3]);
    assert!(out2.is_none());
}

// ---------- m08 ----------

fn weld_geom(id: usize, verts: Vec<Pt>, normals: Vec<Pt>) -> WeldGeometry {
    WeldGeometry { id, vertices: verts.clone(), normals, world: Transform::identity(), mark_log: Vec::new(), data_present: true }
}

#[test]
fn a850_weld_copies_nearest_normal() {
    let mut source = weld_geom(1, vec![Pt::new(0.0, 0.0, 0.0)], vec![Pt::new(0.0, 0.0, 1.0)]);
    let mut target = weld_geom(2, vec![Pt::new(0.0, 0.0, 0.0)], vec![Pt::new(1.0, 0.0, 0.0)]);
    let mut seams = WeldSeams {
        positions: Box::new(|g: &WeldGeometry| Some(g.vertices.clone())),
        inv_rot: Box::new(|_| [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]),
        approx: Box::new(|a, b, e| (a - b).abs() < e),
        derive: Box::new(|_| {}),
    };
    let mut last: Option<usize> = None;
    let changed = weld_normals(&mut source, &mut target, 1.0, false, &mut seams, &mut last);
    assert!(changed);
    assert_eq!(target.normals[0], Pt::new(0.0, 0.0, 1.0));
    assert_eq!(target.mark_log, vec![3]);
    assert_eq!(last, Some(1));
}

#[test]
fn a850_same_geometry_rejected() {
    let mut a = weld_geom(1, vec![Pt::new(0.0, 0.0, 0.0)], vec![Pt::new(0.0, 0.0, 1.0)]);
    let mut b = weld_geom(1, vec![Pt::new(0.0, 0.0, 0.0)], vec![Pt::new(0.0, 0.0, 1.0)]);
    let mut seams = WeldSeams {
        positions: Box::new(|g: &WeldGeometry| Some(g.vertices.clone())),
        inv_rot: Box::new(|_| [[1.0; 3]; 3]),
        approx: Box::new(|_, _, _| false),
        derive: Box::new(|_| {}),
    };
    let mut last = None;
    assert!(!weld_normals(&mut a, &mut b, 1.0, false, &mut seams, &mut last));
}

#[test]
fn f70_segment_outside_returns_false() {
    let rect = RectL { left: 0, top: 10, right: 10, bottom: 0 };
    let mut out = Pt5::new(-1.0, -1.0, -1.0);
    assert!(!segment_rect_hit(&rect, &Pt5::new(-5.0, 5.0, 0.0), &Pt5::new(-1.0, 5.0, 0.0), &mut out));
}

#[test]
fn f70_vertical_segment_enters_at_bottom() {
    let rect = RectL { left: 0, top: 10, right: 10, bottom: 0 };
    let mut out = Pt5::new(0.0, 0.0, 0.0);
    // start below (y=-5), end inside; vertical line x=5: start.y > end.y is false -> bottom edge point.
    assert!(segment_rect_hit(&rect, &Pt5::new(5.0, -5.0, 0.0), &Pt5::new(5.0, 5.0, 0.0), &mut out));
    assert_eq!(out, Pt5::new(5.0, 0.0, 0.0));
}

#[test]
fn f70_diagonal_crossing_picks_near_intersect() {
    let rect = RectL { left: 0, top: 10, right: 10, bottom: 0 };
    let mut out = Pt5::new(0.0, 0.0, 0.0);
    assert!(segment_rect_hit(&rect, &Pt5::new(-5.0, 5.0, 0.0), &Pt5::new(15.0, 5.0, 0.0), &mut out));
    assert_eq!(out.x, 0.0);
    assert_eq!(out.y, 5.0);
}

#[test]
fn f70_both_inside_returns_false() {
    let rect = RectL { left: 0, top: 10, right: 10, bottom: 0 };
    let mut out = Pt5::new(0.0, 0.0, 0.0);
    assert!(!segment_rect_hit(&rect, &Pt5::new(2.0, 2.0, 0.0), &Pt5::new(8.0, 8.0, 0.0), &mut out));
}

#[test]
fn c7_set_idle_increments_and_activates() {
    let mut owner = IdleOwner::new();
    owner.mode = 1;
    let idle = Rc::new(RefCell::new(IdleRef { refs: 0, users: 0 }));
    owner.set_idle(Some(idle.clone()), &mut |_, _| None, &mut |_, _| {});
    assert_eq!(idle.borrow().refs, 1);
    assert_eq!(idle.borrow().users, 1);
    assert_eq!(owner.field_08, 1);
    assert_eq!(owner.tls.log, vec![0x33, 0]);
}

#[test]
fn c7_set_idle_null_clears_state() {
    let mut owner = IdleOwner::new();
    owner.set_idle(None, &mut |_, _| None, &mut |_, _| {});
    assert_eq!(owner.field_08, 0);
}

#[test]
fn c7_mode3_notifies_when_check_a_true() {
    let mut owner = IdleOwner::new();
    owner.mode = 3;
    owner.field_18 = 21;
    let anim = Rc::new(RefCell::new(AnimC { check_a: true, check_b: false, stop_log: Vec::new() }));
    let mut actor = ActorC { anim: Some(anim), palette_value: 0, flag_142: false, notify_log: Vec::new() };
    owner.actor = Some(actor.clone());
    let idle = Rc::new(RefCell::new(IdleRef { refs: 0, users: 0 }));
    owner.set_idle(Some(idle), &mut |_, _| None, &mut |_, _| {});
    actor = owner.actor.take().unwrap();
    assert_eq!(actor.notify_log, vec![(0xd, 21)]);
}

#[test]
fn n9_octahedron_geometry() {
    let shape = make_octahedron(2.0, [1.0, 0.0, 0.0, 1.0], false);
    assert_eq!(shape.vertex_count, 6);
    assert_eq!(shape.triangle_count, 8);
    assert_eq!(shape.vertices[0], [0.0, 0.0, 2.0 * 1.4142135]);
    assert_eq!(shape.vertices[1], [-2.0, 2.0, 0.0]);
    assert_eq!(shape.vertices[5], [0.0, 0.0, -2.0 * 1.4142135]);
    assert_eq!(&shape.triangles[0..3], &[0, 2, 1]);
    assert_eq!(&shape.triangles[21..24], &[4, 1, 5]);
    assert!(shape.colors.iter().all(|c| *c == [1.0, 0.0, 0.0, 1.0]));
    assert!(!shape.property);
    let shape2 = make_octahedron(1.0, [0.0; 4], true);
    assert!(shape2.property);
    assert_eq!(shape2.post_log, vec![(0, 0)]);
}

// ---------- m09 ----------

#[test]
fn f1_worn_weight_sums_matching() {
    let mut list = ListW::new();
    list.nodes = vec![
        Some(EntryW { form_type: 0x10, form_id: 1, extras: vec![Some(ExtraW { check_result: true })] }),
        Some(EntryW { form_type: 0x29, form_id: 2, extras: vec![Some(ExtraW { check_result: true })] }),
        None,
    ];
    let total = list.worn_weight(None, &mut |_| 2.0, &mut |_| 3, &mut Vec::new());
    assert_eq!(total, 6.0);
}

#[test]
fn f2_reset_copies_previous_when_actor_present() {
    let mut anim = BipedAnimR::new();
    anim.objects[0].parent = Some(5);
    anim.actor_present = true;
    anim.actor_node = true;
    let mut equipped: Vec<(usize, i32)> = Vec::new();
    anim.reset_for_race(Some(3), 0, &[0, 1, 2], &[-1, -1, -1, -1, -1], &mut |race, slot| equipped.push((race, slot)), &mut |_, _, _| None);
    assert_eq!(anim.previous[0].parent, Some(5));
    assert_eq!(anim.objects[0].parent, None);
    assert_eq!(equipped.len(), 3);
}

#[test]
fn s90_free_special_moves_input_to_output() {
    let idle = Rc::new(IdleA { section: 3, sequence: None });
    let mut anim = Animation::new();
    anim.input = Some(idle);
    anim.free_special(false, false);
    assert!(anim.input.is_none());
    assert!(anim.output[0].is_some());
    // free_queued false and state empty: else branch assigns input = state (None).
    assert!(anim.state_value.is_none());
}

#[test]
fn s90_active_state_blocks_with_log() {
    let seq = Rc::new(SeqA { id: 1, name: "act".into(), state: 2 });
    let idle = Rc::new(IdleA { section: 21, sequence: Some(seq) });
    let mut anim = Animation::new();
    anim.tiles[4] = Some(Rc::new(SeqA { id: 1, name: "act".into(), state: 2 }));
    anim.input = Some(idle);
    anim.free_special(false, false);
    assert_eq!(anim.log_lines.len(), 1);
    assert!(anim.input.is_some());
}

#[test]
fn fd0_init_zeroes_and_sets_field() {
    let mut obj = BigObj { words: [7; 173] };
    let mut calls = Vec::new();
    obj.init(42, 5, &mut |b| calls.push(b));
    assert!(obj.words[..172].iter().all(|w| *w == 0));
    assert_eq!(obj.words[172], 42);
    assert_eq!(calls, vec![5]);
    let mut obj2 = BigObj { words: [7; 173] };
    obj2.init(1, 0, &mut |b| calls.push(b));
    assert_eq!(calls, vec![5]);
}

#[test]
fn ab0_process_list_removes_flagged() {
    let obj = Rc::new(RefCell::new(ListObj { id: 1, flag_1a: 0, flag_1c: 0, counter_24: 0, flag_18: 1, flag_19: 0, flag_2d: false, extra_name: Some("e".into()), check: false, update_count: 0, apply_count: 0, color_log: Vec::new() }));
    let mut mgr = ManagerL { items: vec![obj.clone()], count: 1, removed_log: Vec::new() };
    let mut globals = GlobalsL { debug: false, flags: 0x10 | 1, counter: 0, alpha: 0.5, crit_log: Vec::new(), log_lines: Vec::new() };
    mgr.process_list(&mut globals, &mut |_| {});
    assert!(mgr.items.is_empty());
    assert_eq!(mgr.count, 0);
    // flag_2d false and flags&0x10: red color mode 1 applied before removal.
    assert_eq!(obj.borrow().color_log, vec![([1.0, 0.0, 0.0, 1.0], 1)]);
    assert_eq!(globals.crit_log, vec!["enter", "leave"]);
}

#[test]
fn ab0_empty_list_no_critical_section() {
    let mut mgr = ManagerL { items: Vec::new(), count: 0, removed_log: Vec::new() };
    let mut globals = GlobalsL { debug: false, flags: 0, counter: 0, alpha: 0.0, crit_log: Vec::new(), log_lines: Vec::new() };
    mgr.process_list(&mut globals, &mut |_| {});
    assert!(globals.crit_log.is_empty());
}
