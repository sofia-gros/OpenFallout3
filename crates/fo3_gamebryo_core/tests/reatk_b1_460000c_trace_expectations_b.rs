// Trace expectations written from the canon traces BEFORE the implementation.
// Covers m04 (0x00460ed0, 0x004715f0, 0x004781c0, 0x0047f050, 0x00461190),
// m05 (0x0046d800, 0x0047fa70, 0x0047dd50, 0x0047f350, 0x00478350),
// m06 (0x00478620, 0x004610b0, 0x00472ce0, 0x0046d230, 0x00471020).
use fo3_gamebryo_core::reatk_b1_460000c::m04::*;
use fo3_gamebryo_core::reatk_b1_460000c::m05::*;
use fo3_gamebryo_core::reatk_b1_460000c::m06::*;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn ed0_input_moves_to_output_and_new_entry_created() {
    let seq = Rc::new(SeqS { id: 5, name: "n".into(), state: 0 });
    let mut owner = OwnerE::new();
    owner.field_04 = 3;
    owner.input = Some(EntryE { section: 2, sequence: Some(seq.clone()) });
    owner.section_seqs[2] = Some(5);
    let mut made: Vec<(u32, u32)> = Vec::new();
    owner.enqueue(9, 4, &mut |idle, section| { made.push((idle, section)); EntryE { section, sequence: None } }, &mut |_| {});
    assert_eq!(made, vec![(9, 4)]);
    assert!(owner.output[0].is_some());
    assert_eq!(owner.input.as_ref().unwrap().section, 4);
    assert_eq!(owner.deactivate_log, vec![(2, false)]);
    assert_eq!(owner.tls.log, vec![0x33, 0]);
}

#[test]
fn ed0_active_sequence_state_2_or_5_returns_early() {
    let seq = Rc::new(SeqS { id: 5, name: "busy".into(), state: 5 });
    let mut owner = OwnerE::new();
    owner.input = Some(EntryE { section: 21, sequence: Some(seq) });
    owner.section_seqs[4] = Some(5); // section 21 remaps to index 4
    let mut made = 0;
    owner.enqueue(9, 4, &mut |_, section| { made += 1; EntryE { section, sequence: None } }, &mut |_| {});
    assert_eq!(made, 0);
    assert_eq!(owner.log_lines, vec!["busy".to_string()]);
    assert!(owner.input.is_some());
    assert_eq!(owner.tls.log, vec![0x33, 0]);
}

#[test]
fn f0_load_parts_queued_and_direct() {
    let mut owner = OwnerP::new(1);
    owner.holder.object_is_npc = true;
    owner.slots[0].part = PartRef::Real(PartP { flags: 1, id: 10 });
    owner.slots[1].part = PartRef::Real(PartP { flags: 2, id: 11 });
    owner.slots[1].form_id = 3;
    let mut seams = LoadSeams {
        load_queued: &mut |_, _, _| Some(99),
        resolve_part: &mut |_, id| id,
        lookup_form: &mut |_| Some(FormP { name: "nm".into() }),
        queue_check: &mut || true,
        globals: (true, true),
        player_holder_id: 1,
    };
    let out = owner.load_parts(7, 8, &mut seams);
    assert_eq!(out, Some(99));
    // slot0 queued (flags&1, globals on, check true) -> no direct load; slot1 direct load + named load.
    assert_eq!(owner.loader_log.len(), 2);
    assert_eq!(owner.finish_log, vec![(2, 7, 8)]);
}

#[test]
fn c0_remove_named_child() {
    let mut node = SceneNodeN { children: vec![
        SceneObjN { name: Some("other".into()), node: None },
        SceneObjN { name: Some("Bip01".into()), node: None },
    ], remove_log: Vec::new() };
    assert!(remove_named(&mut node, "Bip01", "Bip"));
    assert_eq!(node.remove_log, vec![1]);
    assert!(!remove_named(&mut node, "Bip01", "Bip"));
}

#[test]
fn c0_prefix_match_recurses() {
    let inner = SceneNodeN { children: vec![SceneObjN { name: Some("TargetName".into()), node: None }], remove_log: Vec::new() };
    let mut node = SceneNodeN { children: vec![
        SceneObjN { name: Some("PrefixXYZ".into()), node: Some(Box::new(inner)) },
    ], remove_log: Vec::new() };
    assert!(remove_named(&mut node, "TargetName", "PrefixXYZ"));
}

#[test]
fn f050_value_skips_quest_and_caps() {
    let quest = Rc::new(FormV { id: 1, is_quest: true, ref_id: 3 });
    let caps = Rc::new(FormV { id: 2, is_quest: false, ref_id: 15 });
    let plain = Rc::new(FormV { id: 3, is_quest: false, ref_id: 4 });
    let container = ContainerV {
        nodes: vec![
            CNodeV { item: Some(CEntryV { count: 2, form: quest }), next: Some(1) },
            CNodeV { item: Some(CEntryV { count: 2, form: caps }), next: Some(2) },
            CNodeV { item: Some(CEntryV { count: 2, form: plain.clone() }), next: Some(3) },
            CNodeV { item: None, next: None },
        ],
        head: 0,
    };
    let owner = OwnerV { entries: Vec::new(), entry_head: None, base: Some(container) };
    // Only plain counts: 2 * 5 = 10.
    assert_eq!(owner.total_value(false, false, &mut |_| 5), 10);
    // Including everything: (2+2+2)*5 = 30.
    assert_eq!(owner.total_value(true, true, &mut |_| 5), 30);
}

#[test]
fn p1190_shutdown_sequence() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let l2 = log.clone();
    let mut state_calls = 0;
    let mut seams = ProcSeams {
        state: Box::new(move || { state_calls += 1; 0 }),
        stop_slot: Box::new(move |slot, _| l2.borrow_mut().push(format!("stop{slot}"))),
        reset: Box::new(|| {}),
        release_ref: Box::new(|_| {}),
        clear: Box::new(|| {}),
        set_mode: Box::new(|_| {}),
        global: Box::new(|_| {}),
    };
    let mut proc = Process::new();
    proc.shutdown(&mut seams);
    // state()!=1: stop7, stop0 (flag_114 false); stop1; state()!=1: stop2; stop3, stop5, stop6.
    assert_eq!(log.borrow().clone(), vec!["stop7", "stop0", "stop1", "stop2", "stop3", "stop5", "stop6"]);
}

// ---------- m05 ----------

#[test]
fn d800_scale_fills_vertices_from_table() {
    let table: [[f64; 3]; 112] = std::array::from_fn(|i| [i as f64, 1.0, -2.0]);
    let mut shape = ScaledShape {
        scale_fields: [0.0; 3],
        geom: Some(GeomS { data: Some(Box::new(GeomDataS { vertices: vec![[0.0; 3]; 112], bound_center: [9.0; 3], bound_radius: 9.0, mark_log: Vec::new() })), refresh_count: 0 }),
        node: None,
    };
    shape.set_scale(-2.0, &table);
    let data = shape.geom.as_ref().unwrap().data.as_ref().unwrap();
    assert_eq!(data.vertices[3], [6.0, 2.0, -4.0]);
    assert_eq!(data.mark_log, vec![true]);
    assert_eq!(shape.scale_fields, [2.0, 2.0, 2.0]);
}

#[test]
fn fa70_container_pass_then_entry_pass() {
    let mut owner = OwnerI::new();
    owner.forms = vec![FormI { id: 1, is_quest: false, type_id: 0, flags100: 0, extra: None }];
    owner.container = Some(ContainerI {
        nodes: vec![
            CNodeI { item: Some(CEntryI { count: 4, form: 1 }), next: Some(1) },
            CNodeI { item: None, next: None },
        ],
        head: 0,
        counts: vec![(1, 6)],
    });
    owner.entry_nodes = vec![ENodeI { item: Some(EEntryI { field_00: 8, count: 1, form: 1 }), next: None }];
    owner.entry_head = Some(0);
    let mut s = IterState::default();
    // Container entry 1 is shadowed by the existing entry node -> skipped; entry pass yields total 1 + 6 = 7.
    let out = owner.next_entry(&mut s, 0);
    assert_eq!(out, Some((8, 7, 1)));
    assert!(s.done);
    assert_eq!(owner.next_entry(&mut s, 0), None);
}

#[test]
fn dd50_write_block_counts_items_and_patches() {
    let mut w = SelfW {
        nodes: vec![
            SNode { item: Some(0), next: Some(1) },
            SNode { item: Some(1), next: Some(2) },
            SNode { item: None, next: None },
        ],
        head: Some(0), field_4: 7, owner_id: 11,
        items: vec![ItemS { write_log: Vec::new() }, ItemS { write_log: Vec::new() }],
    };
    let mut buf = SaveBuf { data: Vec::new(), open: true, rec: None };
    let mut logs: Vec<LogLine> = Vec::new();
    w.write_block(&mut buf, false, &mut |_| FormName { name: "x".into() }, &mut logs);
    // tag(4) + size(2) + id(4) + field(4) + count(4) = 18 bytes.
    assert_eq!(buf.data.len(), 18);
    assert_eq!(&buf.data[0..4], &[0x4b, 0x4f, 0x4c, 0x42]);
    let count = i32::from_le_bytes(buf.data[14..18].try_into().unwrap());
    assert_eq!(count, 2);
    let size = i16::from_le_bytes(buf.data[4..6].try_into().unwrap());
    assert_eq!(size, 14);
    assert_eq!(w.items[0].write_log, vec![(0, 0)]);
}

#[test]
fn f350_processes_matching_type_only() {
    let mut owner = OwnerF::new();
    owner.reference.is_special = false;
    owner.reference.level = 5;
    owner.inventory.nodes = vec![
        INodeF { item: Some(ItemF { count: -3, form: Some(FormF2 { type_id: 0x34 }), extra: None }), next: Some(1) },
        INodeF { item: Some(ItemF { count: 1, form: Some(FormF2 { type_id: 0x10 }), extra: None }), next: Some(2) },
        INodeF { item: None, next: None },
    ];
    owner.inventory.head = 0;
    owner.process(&mut |_| false);
    let log = owner.log.borrow().clone();
    assert!(log.iter().any(|l| l == "build:5:3:0"));
    assert!(log.iter().any(|l| l == "commit:0"));
}

#[test]
fn p8350_find_and_hide_clears_cache() {
    let mut globals = SearchGlobals { cached: None, controller: None };
    let mut node = SearchNode {
        id: 1, name: Some("Secret".into()), extra_flags: Some(0x20),
        data_controller: Some(CtrlS { hidden_log: Vec::new() }),
        parent: None, children: Vec::new(),
    };
    assert!(find_and_hide(&mut node, &mut globals, "Secret"));
    assert!(globals.cached.is_none());
    assert!(globals.controller.is_none());
}

#[test]
fn p8350_no_extra_no_cache_returns_false() {
    let mut globals = SearchGlobals { cached: None, controller: None };
    let mut node = SearchNode { id: 1, name: Some("Secret".into()), extra_flags: None, data_controller: None, parent: None, children: Vec::new() };
    assert!(!find_and_hide(&mut node, &mut globals, "Secret"));
}

// ---------- m06 ----------

#[test]
fn m8620_creates_material_with_colors_and_applies() {
    let mut obj = AvObjM { prop3: Some(PropM { rtti_chain: vec![PROP_RTTI_M], set_log: Vec::new() }), children: None };
    let mut material: Option<Rc<RefCell<Material>>> = None;
    let mut next_id = 1usize;
    apply_material(&mut obj, &[1.0, 0.5, 0.25], &mut material, &mut next_id);
    let m = material.as_ref().unwrap().borrow();
    assert_eq!(m.colors[2], [1.0, 0.5, 0.25, 0.5]);
    assert_eq!(m.colors[0], [1.0, 0.5, 0.25, 0.5]);
    assert_eq!(m.f5c, 9);
    assert_eq!(m.f60, 10);
    assert_eq!(m.f64, 1);
    assert_eq!(m.f68, 4);
    assert_eq!(obj.prop3.as_ref().unwrap().set_log, vec![m.id]);
}

#[test]
fn b0_process_graph_activates_matching_and_drains_pending() {
    let mut owner = OwnerG::new();
    owner.graph = Some(Graph {
        entries: vec![
            Some(GraphObj { rtti_chain: vec![3, TARGET_RTTI_G], activate_count: 0 }),
            Some(GraphObj { rtti_chain: vec![4], activate_count: 0 }),
            None,
        ],
        size: 3,
    });
    let p1 = Rc::new(RefCell::new(PendingItem { process_count: 0 }));
    let p2 = Rc::new(RefCell::new(PendingItem { process_count: 0 }));
    owner.pending.items.push_back(p1.clone());
    owner.pending.items.push_back(p2.clone());
    owner.process_graph(&mut |list| !list.items.is_empty());
    assert_eq!(owner.graph.as_ref().unwrap().entries[0].as_ref().unwrap().activate_count, 1);
    assert_eq!(owner.graph.as_ref().unwrap().entries[1].as_ref().unwrap().activate_count, 0);
    assert!(owner.pending.items.is_empty());
    assert_eq!(p1.borrow().process_count, 2);
    assert_eq!(p2.borrow().process_count, 2);
}

#[test]
fn ce0_equip_first_matching_slot() {
    let mut anim = BipedAnim::new();
    let mut seams = BipSeams {
        get_biped: Box::new(|_| Some(50)),
        cast_addon: Box::new(|_| false),
        is_player: Box::new(|| false),
        first_person_name: Box::new(|_, _| false),
        has_slot: Box::new(|_, slot, check| check && slot == 2),
        remove_scene: Box::new(|_| {}),
        global_check: Box::new(|| false),
        destroy_scene: Box::new(|_| {}),
        queue_scene: Box::new(|_| {}),
        unload: Box::new(|_| {}),
        clear_form: Box::new(|_| {}),
        store_fp: Box::new(|_, _| 0),
    };
    anim.equip(9, Some(3), 0, &mut seams);
    assert_eq!(anim.objects[2].parent, Some(9));
    assert_eq!(anim.objects[2].model, Some(3));
}

#[test]
fn d230_box_corners_and_sign_vertices() {
    let mut bx = BoxObj::new();
    bx.geom24 = Some(GeomB::with_vertices(vec![[0.0; 3]; 8]));
    bx.geom28 = Some(GeomB::with_vertices(vec![[-5.0, 0.0, 3.0], [2.0, -1.0, -8.0]]));
    bx.geom28.as_mut().unwrap().data.as_mut().unwrap().vertex_count = 2;
    let mut ext = [-2.0, 3.0, -4.0];
    bx.set_extents(&mut ext, [0.0, 0.0, 0.0]);
    assert_eq!(ext, [2.0, 3.0, 4.0]);
    let v = &bx.geom24.as_ref().unwrap().data.as_ref().unwrap().vertices;
    assert_eq!(v[0], [-2.0, 3.0, 4.0]);
    assert_eq!(v[6], [2.0, -3.0, -4.0]);
    let v2 = &bx.geom28.as_ref().unwrap().data.as_ref().unwrap().vertices;
    assert_eq!(v2[0], [-2.0, 3.0, 4.0]);
    assert_eq!(v2[1], [2.0, -3.0, -4.0]);
    // mark(1) called once per vertex in the geom28 loop.
    assert_eq!(bx.geom28.as_ref().unwrap().data.as_ref().unwrap().mark_log, vec![1, 1]);
}

#[test]
fn t1020_release_finds_key_and_removes() {
    let target = ObjT { id: 2, kind: 1, flag_bc: 1, entry: None };
    let table = MgrEntry { nodes: vec![1, 2, 3], children: Vec::new() };
    let mut owner = OwnerT { mgr: Mgr { table: Some(table), remove_log: Vec::new() } };
    owner.release(&target, 0x0106e804);
    assert_eq!(owner.mgr.remove_log, vec![0x0106e804]);
}

#[test]
fn t1020_release_recurses_children_when_kind_zero() {
    let child = ObjT { id: 5, kind: 1, flag_bc: 0, entry: None };
    let parent = ObjT { id: 4, kind: 0, flag_bc: 0, entry: Some(MgrEntry { nodes: Vec::new(), children: vec![child] }) };
    let mut owner = OwnerT { mgr: Mgr { table: Some(MgrEntry { nodes: Vec::new(), children: Vec::new() }), remove_log: Vec::new() } };
    // child kind!=0 but flag_bc==0 -> returns without removal; traversal still recursed.
    owner.release(&parent, 0x0106e804);
    assert!(owner.mgr.remove_log.is_empty());
}
