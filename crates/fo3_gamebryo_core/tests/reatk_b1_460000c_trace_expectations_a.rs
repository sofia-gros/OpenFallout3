// Trace expectations written from the canon traces BEFORE the implementation.
// Covers m01 (0x0046c490, 0x00478ce0, 0x0046c9b0, 0x0047ed10, 0x0046e750)
// and m02 (0x0047ee00, 0x004788d0, 0x00469ae0, 0x0047acf0, 0x00460660)
// and m03 (0x00460ba0, 0x00473ab0, 0x004617a0, 0x0047f4b0, 0x0047d400).
use fo3_gamebryo_core::reatk_b1_460000c::m01::*;
use fo3_gamebryo_core::reatk_b1_460000c::m02::*;
use fo3_gamebryo_core::reatk_b1_460000c::m03::*;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn c490_ctor_order_and_fields() {
    let mut calls: Vec<(i32, i32, i32)> = Vec::new();
    let obj = Derived46c490::new(7, 8, 9, &mut |a, b, c| calls.push((a, b, c)));
    assert_eq!(calls, vec![(7, 8, 9)]);
    assert_eq!(obj.flag_e4, 1);
    assert_eq!(obj.flag_e5, 1);
    assert_eq!(obj.field_40, 0);
    assert_eq!(obj.field_fc, 0);
    assert_eq!(obj.field_100, 0);
    assert_eq!(obj.ptr_104, None);
}

fn chain(ids: &[usize], val: f32) -> Option<Box<ChainNode>> {
    let mut head: Option<Box<ChainNode>> = None;
    for id in ids.iter().rev() {
        head = Some(Box::new(ChainNode { id: *id, value_slot: val, next: head, alt_next: None }));
    }
    head
}

#[test]
fn ce0_spread_sets_own_chain_and_recurses_only_on_sentinel() {
    // child A: alt chain contains sentinel id 999 -> recursion sets its main chain.
    let mut child_a = SpreadObj { head: chain(&[1], 0.0), children: Vec::new(), sentinel_present: true };
    child_a.head.as_mut().unwrap().alt_next = chain(&[999], 0.0);
    // child B: no sentinel -> not recursed.
    let child_b = SpreadObj { head: chain(&[2], 0.0), children: Vec::new(), sentinel_present: false };
    let mut root = SpreadObj { head: chain(&[10, 11], 0.0), children: vec![Some(child_a), None, Some(child_b)], sentinel_present: false };
    spread_value(&mut root, 3.5, 999);
    assert_eq!(root.head.as_ref().unwrap().value_slot, 3.5);
    assert_eq!(root.head.as_ref().unwrap().next.as_ref().unwrap().value_slot, 3.5);
    let a = root.children[0].as_ref().unwrap();
    assert_eq!(a.head.as_ref().unwrap().value_slot, 3.5);
    let b = root.children[2].as_ref().unwrap();
    assert_eq!(b.head.as_ref().unwrap().value_slot, 0.0);
}

#[test]
fn c9b0_set_color_fills_eight_slots_notifies_and_culls() {
    let mut owner = OwnerC {
        color: Color4 { r: 0.0, g: 0.0, b: 0.0, a: 0.0 },
        primary: Some(MeshC { data: Some(GeomC { colors: vec![Color4 { r: 9.0, g: 9.0, b: 9.0, a: 9.0 }; 8], notify_log: Vec::new() }) }),
        secondary: Some(FlagsC { flags: 0 }),
    };
    let v = Color4 { r: 1.0, g: 2.0, b: 3.0, a: 0.0005 };
    owner.set_color(v);
    assert_eq!(owner.color, v);
    let g = owner.primary.as_ref().unwrap().data.as_ref().unwrap();
    assert!(g.colors.iter().all(|c| *c == v));
    assert_eq!(g.notify_log, vec![4]);
    assert_eq!(owner.secondary.as_ref().unwrap().flags & 1, 1);
    // alpha above threshold clears the bit.
    let v2 = Color4 { a: 0.5, ..v };
    owner.set_color(v2);
    assert_eq!(owner.secondary.as_ref().unwrap().flags & 1, 0);
}

#[test]
fn ed10_relevant_found_then_cancelled_by_matching_change() {
    let form = Rc::new(FormT { id: 1, relevant: true });
    let base = vec![BaseNode { item: Some(Rc::new(BaseEntry { count: 2, form: form.clone() })), next: None }];
    let changes = vec![ChangeNode { item: Some(Rc::new(ChangeEntry { count: -2, form: form.clone() })), next: None }];
    let owner = OwnerEd { base: Some((base, 0)), change_nodes: changes, change_head: Some(0) };
    assert!(!owner.has_relevant_changes());
    // Without the cancelling change, the same base entry makes it true.
    let owner2 = OwnerEd { base: owner.base.clone(), change_nodes: Vec::new(), change_head: None };
    assert!(owner2.has_relevant_changes());
}

#[test]
fn ed10_second_pass_positive_change() {
    let form = Rc::new(FormT { id: 2, relevant: true });
    let changes = vec![ChangeNode { item: Some(Rc::new(ChangeEntry { count: 3, form })), next: None }];
    let owner = OwnerEd { base: None, change_nodes: changes, change_head: Some(0) };
    assert!(owner.has_relevant_changes());
}

#[test]
fn e750_kind_counts() {
    let leaf4 = TileNode { kind: 4, children: Vec::new() };
    assert_eq!(count_kind4(Some(&leaf4)), 1);
    let other = TileNode { kind: 7, children: Vec::new() };
    assert_eq!(count_kind4(Some(&other)), 10);
    assert_eq!(count_kind4(None), 0);
    let parent = TileNode { kind: 11, children: vec![Some(Box::new(TileNode { kind: 4, children: Vec::new() })), None, Some(Box::new(TileNode { kind: 4, children: Vec::new() }))] };
    // None child breaks the scan, so only the first leaf is counted.
    assert_eq!(count_kind4(Some(&parent)), 1);
}

// ---------- m02 ----------

fn form_w(id: usize, quest: bool, ty: u8) -> Rc<FormW> {
    Rc::new(FormW { id, is_quest: quest, type04: ty })
}

#[test]
fn ee00_cached_weight_returned_without_recompute() {
    let mut ch = InvChanges {
        entries: Vec::new(), entry_head: None,
        ref_obj: RefW { is_actor: false, container: None },
        total_weight: 42.0, armor_weight: 0.0, av_calls: Vec::new(),
    };
    let mut calls = 0;
    let w = ch.total_weight(&mut |_| { calls += 1; 1.0 });
    assert_eq!(w, 42.0);
    assert_eq!(calls, 0);
}

#[test]
fn ee00_container_entry_combines_delta() {
    let f = form_w(1, false, 0);
    let container = ContainerW {
        nodes: vec![CNodeW { item: Some(CEntryW { count: 2, form: f.clone() }), next: None }],
        head: 0,
    };
    let mut ch = InvChanges {
        entries: vec![INodeW { item: Some(InvEntryW { count_delta: 3, form: f.clone(), worn: false }), next: None }],
        entry_head: Some(0),
        ref_obj: RefW { is_actor: false, container: Some(container) },
        total_weight: -1.0, armor_weight: 0.0, av_calls: Vec::new(),
    };
    // weight 2.0: container pass gives (3+2)*2 = 10; entry pass skipped (form is in container).
    let w = ch.total_weight(&mut |_| 2.0);
    assert_eq!(w, 10.0);
    assert_eq!(ch.total_weight, 10.0);
}

#[test]
fn ee00_entry_only_armor_worn_reduces_count() {
    let f = form_w(1, false, 0x18);
    let mut ch = InvChanges {
        entries: vec![INodeW { item: Some(InvEntryW { count_delta: 3, form: f, worn: true }), next: None }],
        entry_head: Some(0),
        ref_obj: RefW { is_actor: true, container: None },
        total_weight: -1.0, armor_weight: 1.0, av_calls: Vec::new(),
    };
    // actor + armor + worn: +weight once, then (3-1)*weight = 2*2 -> total 2 + 4 = 6.
    let w = ch.total_weight(&mut |_| 2.0);
    assert_eq!(w, 6.0);
    assert_eq!(ch.av_calls, vec![(0x2e, 1.0, 5.0, 0)]);
}

#[test]
fn d0_property_cleared_only_for_matching_rtti() {
    let mut child = AvObj { prop3: None, children: None };
    child.prop3 = Some(PropObj { rtti_chain: vec![5, PROP_RTTI], set_calls: Vec::new() });
    let mut root = AvObj { prop3: Some(PropObj { rtti_chain: vec![1, 2], set_calls: Vec::new() }), children: Some(vec![child]) };
    clear_property_recursive(&mut root);
    assert!(root.prop3.as_ref().unwrap().set_calls.is_empty());
    let c = root.children.as_ref().unwrap()[0].prop3.as_ref().unwrap();
    assert_eq!(c.set_calls, vec![0]);
}

#[test]
fn ae0_query_cleanup_releases_inner_and_clears() {
    let inner = RenderQuery { id: 9, inner: None, value_calls: Vec::new(), release_count: 0 };
    let q = RenderQuery { id: 8, inner: Some(Box::new(inner)), value_calls: Vec::new(), release_count: 0 };
    let mut owner = QueryOwner {
        nodes: vec![QueryNode { query: Some(q), next: None }],
        head: Some(0), pending: 1,
    };
    let mut crit: Vec<&'static str> = Vec::new();
    let mut dealloc: Vec<usize> = Vec::new();
    owner.process_queries(&mut crit, &mut dealloc);
    assert_eq!(crit, vec!["enter", "leave"]);
    assert_eq!(dealloc, vec![9]);
    let stored = owner.nodes[0].query.as_ref().unwrap();
    assert!(stored.inner.is_none());
}

#[test]
fn ae0_no_pending_no_critical_section() {
    let mut owner = QueryOwner { nodes: Vec::new(), head: None, pending: 0 };
    let mut crit: Vec<&'static str> = Vec::new();
    let mut dealloc: Vec<usize> = Vec::new();
    owner.process_queries(&mut crit, &mut dealloc);
    assert!(crit.is_empty());
}

#[test]
fn acf0_applies_property_only_to_geometry_without_one() {
    let mut obj = TravObj { is_geometry: true, prop3: None, apply_log: Vec::new(), children: Some(vec![TravObj { is_geometry: true, prop3: Some(4), apply_log: Vec::new(), children: None }]) };
    let mut next = 100usize;
    ensure_property(&mut obj, &mut || { let v = next; next += 1; v });
    assert_eq!(obj.apply_log, vec![100]);
    assert!(obj.children.as_ref().unwrap()[0].apply_log.is_empty());
}

#[test]
fn c660_ctor_defaults() {
    let o = BigCtor::new([7.0, 8.0, 9.0]);
    assert_eq!(o.point_10, [7.0, 8.0, 9.0]);
    assert_eq!(o.point_1c, [7.0, 8.0, 9.0]);
    assert_eq!(o.flag_cc, -1);
    assert_eq!(o.field_116, 0xff);
    assert_eq!(o.field_10c, 1.0);
    assert_eq!(o.field_110, 1.0);
    assert!(o.arr_28.iter().all(|v| *v == 0));
    assert!(o.arr_4c.iter().all(|v| *v == -1));
    assert!(o.arr_9c.iter().all(|v| *v == -1));
    assert_eq!(o.map_dc.as_ref().unwrap().hash_size, 101);
    assert_eq!(o.field_108, 0);
    assert_eq!(o.field_12c, 0);
    assert!(!o.flag_cd);
}

// ---------- m03 ----------

#[test]
fn ba0_no_model_not_ready() {
    let mut live = 0;
    let form = FormStub { id: 1, model_name: 5 };
    let mut seams = IdleSeams {
        sub_idle: &mut |_, _| None,
        format_name: &mut |_| "x".to_string(),
        load_with_owner: &mut |_| None,
        load_direct: &mut |_| None,
        build_seq: &mut |_| None,
        apply_palette: &mut |_, _| {},
    };
    let anim = IdleAnim::new(&form, 2, 3, None, false, 4, &mut live, &mut seams);
    assert_eq!(anim.ready, 0);
    assert_eq!(live, 1);
    assert_eq!(anim.section, 2);
    assert_eq!(anim.kind, 3);
}

#[test]
fn ba0_model_builds_sequences_and_marks_user() {
    let mut live = 0;
    let form = FormStub { id: 1, model_name: 5 };
    let model = Rc::new(RefCell::new(KfModel { refs: 0, users: 0 }));
    let model2 = model.clone();
    let mut palettes: Vec<(usize, usize)> = Vec::new();
    let mut seams = IdleSeams {
        sub_idle: &mut |_, i| Some(10 + i as usize),
        format_name: &mut |_| "path".to_string(),
        load_with_owner: &mut move |_| Some(model2.clone()),
        load_direct: &mut |_| None,
        build_seq: &mut |sub| Some(sub + 100),
        apply_palette: &mut |seq, pal| palettes.push((seq, pal)),
    };
    let actor = ActorStub { palette: 77, flag_142: false };
    let anim = IdleAnim::new(&form, 0, 0, Some(actor), false, 0, &mut live, &mut seams);
    assert_eq!(anim.ready, 1);
    assert_eq!(anim.sequences, [Some(110), Some(111)]);
    assert_eq!(palettes, vec![(110, 77), (111, 77)]);
    assert_eq!(model.borrow().users, 1);
    assert_eq!(model.borrow().refs, 1);
    assert!(anim.actor.as_ref().unwrap().flag_142);
}

#[test]
fn ab0_attach_node_children_last_result_wins() {
    let mut att = Attacher {
        root: Some(RootStub { found: None, fallback: 55 }),
        parts: std::array::from_fn(|_| PartStub { has_anim: false }),
    };
    let obj = AttachObj { id: 1, rtti_chain: vec![NODE_RTTI], children: vec![
        AttachObj { id: 2, rtti_chain: Vec::new(), children: Vec::new() },
        AttachObj { id: 3, rtti_chain: Vec::new(), children: Vec::new() },
    ]};
    let mut calls: Vec<(usize, Option<usize>)> = Vec::new();
    let (result, released) = {
        let mut seams = AttachSeams {
            has_anim: &mut |_| true,
            attach_part: &mut |id, parent| { calls.push((id, parent)); Some(id + 1000) },
            release_log: Vec::new(),
        };
        let r = att.attach(&obj, 0, false, false, 0, &mut seams);
        let rel = std::mem::take(&mut seams.release_log);
        (r, rel)
    };
    assert_eq!(result, Some(1003));
    assert_eq!(calls, vec![(2, None), (3, None)]);
    assert_eq!(released, vec![1]);
    assert!(att.parts[0].has_anim);
}

#[test]
fn ab0_no_root_returns_object_unchanged() {
    let mut att = Attacher { root: None, parts: std::array::from_fn(|_| PartStub { has_anim: false }) };
    let obj = AttachObj { id: 7, rtti_chain: Vec::new(), children: Vec::new() };
    let mut seams = AttachSeams { has_anim: &mut |_| true, attach_part: &mut |_, _| None, release_log: Vec::new() };
    assert_eq!(att.attach(&obj, 0, false, false, 0, &mut seams), Some(7));
}

#[test]
fn a0_update_zero_time_stops_anim() {
    let mut owner = OwnerA::new();
    owner.offset_d0 = 2.0;
    let anim = AnimA { start: 1.0, end: 4.0, flag: 1, payload: None, calls: Vec::new() };
    owner.anims[0] = Some(Box::new(anim));
    owner.controller = Some(ControllerA { log: Vec::new() });
    owner.update(0.0, &mut |_| {});
    assert!(owner.anims[0].is_none());
    assert_eq!(owner.ids_52[0], 0xff);
    assert_eq!(owner.ids_a2[0], 0xff);
    assert_eq!(owner.triples[0][0], -1);
}

#[test]
fn a0_update_progress_applies_scaled_time() {
    let mut owner = OwnerA::new();
    owner.offset_d0 = 2.0;
    owner.anims[0] = Some(Box::new(AnimA { start: 1.0, end: 4.0, flag: 1, payload: None, calls: Vec::new() }));
    owner.update(0.5, &mut |_| {});
    // v = (4-1)*0.5 + 1 = 2.5 stored; apply called with v - 2.0 = 0.5.
    assert_eq!(owner.offset_d4, 2.5);
    let calls = &owner.anims[0].as_ref().unwrap().calls;
    assert_eq!(calls.len(), 1);
    assert!(calls[0].contains("apply"));
}

#[test]
fn f4b0_param_guards() {
    let mut owner = OwnerF4::new();
    assert!(!owner.run(None));
    let p = ParamF4 { triple: [0; 3], field_3c: 0, field_38: 0 };
    assert!(!owner.run(Some(&p)));
    assert!(owner.lock.acquire_log.is_empty());
}

#[test]
fn f4b0_matching_type_sets_result_and_restarts_on_flag() {
    let form = Rc::new(RefCell::new(FormF { id: 1, flags: 8, type_id: 0x11, eval: true, eval_calls: Vec::new() }));
    let elem = ElemF { form: Some(form.clone()), compute_result: 0, compute_calls: Vec::new() };
    let mut owner = OwnerF4::new();
    owner.elems = vec![elem];
    owner.items = vec![ItemF { elems: vec![ENodeF { elem: Some(0), next: None }], head: Some(0), field_08: 42 }];
    owner.nodes = vec![ONodeF { item: Some(0), next: None }];
    owner.head = Some(0);
    let p = ParamF4 { triple: [1, 2, 3], field_3c: 9, field_38: 0 };
    assert!(owner.run(Some(&p)));
    assert_eq!(owner.glob.field_3c, 0);
    assert_eq!(owner.glob.set_context_log, vec![42, 0]);
    assert_eq!(owner.glob.sub_reset_log, vec![0]);
    assert_eq!(owner.glob.sub_activate_log, vec![1]);
    assert_eq!(owner.lock.count, 0);
}

#[test]
fn d400_armor_percentage_rounds_up() {
    let owner = OwnerD { form: Some(FormD { id: 1, type_id: 0x18, percentage: 150 }) };
    // count 4, mode value 10.0 -> per unit 2.5; percentage field 150/100 = 1.5 -> (u16)1; adjust(1, 2.5) = 2.2 -> ceil-like 3.0
    let r = owner.compute(&mut |_| 4, &mut |_| 10.0, &mut |_, _| 2.2);
    assert_eq!(r, 3.0);
    let owner2 = OwnerD { form: Some(FormD { id: 1, type_id: 0x10, percentage: 150 }) };
    let r2 = owner2.compute(&mut |_| 4, &mut |_| 10.0, &mut |_, _| 2.2);
    assert_eq!(r2, -1.0);
}
