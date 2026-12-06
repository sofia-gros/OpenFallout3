// Trace-derived expectations, written from the canon bodies before the
// implementation. Seams are scripted closures; expected event order and
// values come only from reading the bodies.
use fo3_gamebryo_core::reatk_b1_4c0000d2::m01::*;
use fo3_gamebryo_core::reatk_b1_4c0000d2::m02::*;
use fo3_gamebryo_core::reatk_b1_4c0000d2::m03::*;
use fo3_gamebryo_core::reatk_b1_4c0000d2::m04::*;
use fo3_gamebryo_core::reatk_b1_4c0000d2::m05::*;
use fo3_gamebryo_core::reatk_b1_4c0000d2::Ev;

#[test]
fn walk_gate() {
    let mut ev: Ev = vec![];
    walk_items(5, true, &mut ev, &mut || Some(1), &mut |_| (None, None, None), &mut |_| false, &mut |_| 0, &mut |_, _| {});
    assert!(ev.is_empty());
    let mut ev: Ev = vec![];
    walk_items(6, false, &mut ev, &mut || Some(1), &mut |_| (None, None, None), &mut |_| false, &mut |_| 0, &mut |_, _| {});
    assert!(ev.is_empty());
}

#[test]
fn walk_filter() {
    // items 1(check=false,byte='x')->act, 2(check=true)->skip, 3(byte='%')->skip, then end
    let mut seq = vec![1u32, 2, 3].into_iter();
    let mut adv = vec![(Some(1u32), Some(2u32)), (Some(2), Some(3)), (Some(3), None)].into_iter();
    let mut ev: Ev = vec![];
    walk_items(6, true, &mut ev,
        &mut || seq.next(),
        &mut |_| { let (r, n) = adv.next().unwrap(); (r, None, n) },
        &mut |i| i == 2,
        &mut |i| if i == 3 { b'%' } else { b'x' },
        &mut |e, i| e.push(format!("act:{i}")));
    assert_eq!(ev, vec!["first".to_string(), "advance:1".into(), "check:1".into(), "byte:1".into(), "act:1".into(),
        "advance:2".into(), "check:2".into(), "advance:3".into(), "check:3".into(), "byte:3".into()]);
}

#[test]
fn height_flag_branches() {
    let (mut out, mut ev) = (0.0f32, vec![]);
    let r = ground_height(1, 5.0, None, [0.0, 0.0, 9.0], &[], &mut out, &mut ev);
    assert!(!r && out == -3.402823466e38f32);
    let (mut out, mut ev) = (0.0f32, vec![]);
    let r = ground_height(2, 5.0, None, [0.0, 0.0, 9.0], &[], &mut out, &mut ev);
    assert!(!r && out == 5.0);
    // sentinel height falls back to source, then to 0
    let (mut out, mut ev) = (0.0f32, vec![]);
    let sentinel = f32::from_bits(0x7f7f_ffff); // not the exact sentinel; use real one below
    let _ = sentinel;
    let r = ground_height(2, 3.4028234663852886e38f32, Some(7.5), [0.0, 0.0, 9.0], &[], &mut out, &mut ev);
    assert!(!r && out == 7.5);
    let (mut out, mut ev) = (0.0f32, vec![]);
    let r = ground_height(0, 5.0, None, [0.0, 0.0, 9.0], &[], &mut out, &mut ev);
    assert!(!r && out == -3.402823466e38f32);
}

#[test]
fn height_list_scan() {
    // entry0: type calls -> [1], test true, result z=10 -> out raised, found
    // entry1: hit none -> point/direction/body chain only
    // entry2: type -> [2,2] (two calls), test false -> no raise
    let entries = vec![
        EntryScript { hit: Some(HitScript { shape_types: vec![1], shape_value: 42.0, test_result: true, result_z: 10.0 }) },
        EntryScript { hit: None },
        EntryScript { hit: Some(HitScript { shape_types: vec![2, 2], shape_value: 43.0, test_result: false, result_z: 99.0 }) },
    ];
    let (mut out, mut ev) = (0.0f32, vec![]);
    let r = ground_height(0, 0.0, None, [1.0, 2.0, 3.0], &entries, &mut out, &mut ev);
    assert!(r && out == 10.0);
    // pos.z seen by test: entry0 -> 42 (type1), entry2 -> 43 (type2)
    assert!(ev.iter().any(|e| e == "test:42"), "{ev:?}");
    assert!(ev.iter().any(|e| e == "test:43"), "{ev:?}");
}

fn band_data(v: f32) -> EffectData {
    EffectData {
        band: [[v; 2]; 21],
        color1: [v, v, v, v], color2: [v, v, v, v],
        f4fc: v, f514: v, f574: v, f58c: v, f5a4: v, f5bc: v, f5d4: v, f5ec: v,
        f604: v, f61c: v, f634: v,
        use_source_uv: false, uv: [v, v], use_source_pos: false, pos_flag: false,
    }
}

#[test]
fn blend_bands_dispatch() {
    let a = band_data(0.0); let b = band_data(1.0);
    let mut ev: Ev = vec![];
    blend_effects(0.5, &a, &b, 2.0, 4.0, None, None, &mut ev);
    // scale = lerp(2,4,0.5)=3 ; band sends: k0..13 type1 (14), k14..16 type0 (3), k17..20 type3 (4) = 21 sends
    let sends: Vec<&String> = ev.iter().filter(|e| e.starts_with("send_band")).collect();
    assert_eq!(sends.len(), 21);
    assert_eq!(sends[0], "send_band:1:0:0.5,0.5:3");
    assert_eq!(sends[14], "send_band:0:0:0.5,0.5:3");
    assert_eq!(sends[17], "send_band:3:0:0.5,0.5:3");
    assert_eq!(sends[20], "send_band:3:3:0.5,0.5:3");
}

#[test]
fn blend_color_clamp_and_calls() {
    let mut a = band_data(0.0); let mut b = band_data(1.0);
    a.color1 = [0.0, 0.0, 0.0, 0.8]; b.color1 = [0.0, 0.0, 0.0, 0.8];
    let mut ev: Ev = vec![];
    blend_effects(0.5, &a, &b, 2.0, 4.0, None, None, &mut ev);
    // alpha 0.8 * scale 3 = 2.4 -> clamped 1
    assert!(ev.iter().any(|e| e == "set_color1:0,0,0,1"), "{ev:?}");
    // f4fc = lerp(0,1,.5)=0.5*3=1.5 ; f514*scale = 0.5*3=1.5
    assert!(ev.iter().any(|e| e == "set_f4fc:1.5"), "{ev:?}");
    assert!(ev.iter().any(|e| e == "set_f514:1.5"), "{ev:?}");
    // uv fallback: a.uv=(0,0), b.uv=(1,1) -> mid (0.5,0.5); set_uv args f574*scale=1.5, f58c=.5, f5a4=.5, f5bc=.5, f5d4=.5
    assert!(ev.iter().any(|e| e == "set_uv:1.5,0.5,0.5,0.5,0.5:0.5,0.5"), "{ev:?}");
    // pos fallback: (f604,f61c) both (0,0)/(1,1) -> (0.5,0.5); flag from a because t<0.5 is false at t=0.5 -> b flag=false -> 0
    assert!(ev.iter().any(|e| e == "set_pos:1.5,0,0,0.5,0.5"), "{ev:?}");
    assert!(ev.iter().any(|e| e == "set_f634:0.5"), "{ev:?}");
}

#[test]
fn blend_source_uv_prepare_bug() {
    // A uses source: prepare A, ctx A. B uses source: original calls A's prepare
    // again (not B's) but B's context. Faithful trace must show prepare:A twice.
    let mut a = band_data(0.0); let mut b = band_data(1.0);
    a.use_source_uv = true; b.use_source_uv = true;
    let sa = SourceInfo { context_token: 11 }; let sb = SourceInfo { context_token: 22 };
    let mut ev: Ev = vec![];
    blend_effects(0.5, &a, &b, 1.0, 1.0, Some((&sa, "A")), Some((&sb, "B")), &mut ev);
    let preps: Vec<&String> = ev.iter().filter(|e| e.starts_with("prepare")).collect();
    assert_eq!(preps, vec![&"prepare:A".to_string(), &"prepare:A".to_string()]);
    assert!(ev.iter().any(|e| e == "uv_from_ctx:11"), "{ev:?}");
    assert!(ev.iter().any(|e| e == "uv_from_ctx:22"), "{ev:?}");
}

#[test]
fn reset_walk_clears() {
    let mut items = vec![
        ItemState { is_sentinel: false, object: Some(0) },
        ItemState { is_sentinel: true, object: None },
        ItemState { is_sentinel: false, object: None },
    ];
    let mut objects = vec![ObjectState { component: Some(0) }, ObjectState { component: None }];
    let mut comps = vec![CompState { sub: Some(0) }, CompState { sub: Some(1) }];
    let mut subs = vec![SubState { flags: 0x4000 | 0x3, a: 9.0, b: 8.0 }, SubState { flags: 0x4000, a: 1.0, b: 2.0 }];
    let ctx = CtxState { current_item: Some(2), component: Some(1) };
    let nodes = vec![Some(0usize), Some(1), Some(2)];
    let mut guard = GuardState { count: 1, value: 77 };
    let mut ev: Ev = vec![];
    reset_items(&nodes, &mut items, &objects, &mut comps, &mut subs, &ctx, &mut guard, &mut ev);
    assert_eq!(subs[0].flags, 0x3); assert_eq!(subs[0].a, 0.0); assert_eq!(subs[0].b, 0.0);
    assert_eq!(subs[1].flags, 0); // ctx-matched item 2 uses ctx component 1
    assert!(ev.iter().any(|e| e == "slot115:0"), "{ev:?}");
    assert!(ev.iter().any(|e| e == "slot115:2"), "{ev:?}");
    assert!(!ev.iter().any(|e| e == "slot115:1"), "{ev:?}"); // sentinel skipped
    assert_eq!(guard.count, 0); assert_eq!(guard.value, 0); // release CAS at zero
    assert_eq!(ev[0], "guard_enter");
    assert_eq!(ev[1], "release_all");
}

#[test]
fn cell_load_not_loaded_reports() {
    let mut cell = CellState {
        loaded: false, flags08: 0, cell_flags: 1, name: Some("A very long cell name that exceeds it".into()),
        name_len: 5, name_cap: 9, form_id: 0x1234, grid: Some((3, 4)), world: Some(WorldInfo { form_id: 0x99, name: "World".into() }),
        lighting: None, objects: vec![], meshes: None,
    };
    let mut warn = WarnState { warnings: 7, during: 0, global_counter: 0, tls_flags: 0 };
    let mut ev: Ev = vec![];
    load_cell(&mut cell, &mut warn, 0, &mut ev, &mut |_| None, &mut || false);
    assert_eq!(warn.warnings, 7); // restored
    assert!(cell.name.is_some()); // interior flag: name is kept, not freed
    assert!(ev.iter().any(|e| e.starts_with("report_long_name")), "{ev:?}");
    // warnings scripted 0 inside -> no world report: emulate via second run with loaded=true check below
    assert_eq!(warn.tls_flags & 1, 0); // restore=true (was 0) -> flag cleared at end
}

#[test]
fn cell_objects_relink() {
    // ref0 parent != self and flags08 lacks 0x400 -> current resets to head repeatedly?
    // head node: previous=None, mismatch -> current = head again would loop; the body
    // advances only via previous->next or head assignment. With head mismatch and
    // previous None it re-reads head: original loops only if list links change via
    // callee side effects; our scripted refs mark parent=self after init via closure.
    let mut cell = CellState {
        loaded: true, flags08: 0x400, cell_flags: 0, name: None, name_len: 0, name_cap: 0,
        form_id: 1, grid: None, world: None, lighting: None,
        objects: vec![
            RefState { loaded: true, base_is_marker: false, parent_is_self: false, value28: 0.0 },
            RefState { loaded: false, base_is_marker: false, parent_is_self: true, value28: 0.0 },
        ],
        meshes: Some(vec![5, 6]),
    };
    let mut warn = WarnState { warnings: 0, during: 0, global_counter: 0, tls_flags: 1 };
    let mut ev: Ev = vec![];
    load_cell(&mut cell, &mut warn, 0, &mut ev, &mut |_| None, &mut || false);
    // flags08 has 0x400 -> advance normally despite parent mismatch
    assert!(ev.iter().any(|e| e == "ref_init:1"), "{ev:?}");
    assert!(ev.iter().any(|e| e == "mesh_init:5"), "{ev:?}");
    assert!(ev.iter().any(|e| e == "mesh_init:6"), "{ev:?}");
    assert_eq!(warn.tls_flags & 1, 1); // restore=false (was 1) -> flag stays set
}

#[test]
fn cell_marker_value() {
    let mut cell = CellState {
        loaded: true, flags08: 0x400, cell_flags: 1, name: None, name_len: 0, name_cap: 0,
        form_id: 1, grid: None, world: None, lighting: None,
        objects: vec![RefState { loaded: true, base_is_marker: true, parent_is_self: true, value28: 2.5 }],
        meshes: None,
    };
    let mut warn = WarnState { warnings: 0, during: 0, global_counter: 0, tls_flags: 0 };
    let mut ev: Ev = vec![];
    load_cell(&mut cell, &mut warn, 0, &mut ev, &mut |_| None, &mut || false);
    assert!(ev.iter().any(|e| e == "data_set:-2.5"), "{ev:?}");
}

fn empty_land() -> LandState {
    LandState {
        land_flags: 0, data: None, holder_exists: false,
        tables_a8: [0.0; 4], tables_98: [0.0; 4], default_texture: Some(777),
    }
}

#[test]
fn land_bad_header() {
    let mut land = empty_land();
    let file = LandFile { first_byte: 0x41, endian_swap: false, record_size: 0, filename: "f.esp".into(), chunks: vec![] };
    let mut seams = LandSeams::default();
    let mut ev: Ev = vec![];
    let r = load_land_record(&mut land, &file, &mut seams, &mut ev);
    assert!(!r);
    assert_eq!(ev, vec!["ctx_enter:27".to_string(), "ctx_exit".into()]);
}

#[test]
fn land_data_chunk_flag_preserve() {
    let mut land = empty_land();
    land.land_flags = 0x400 | 0x8 | 0x2;
    let chunks = vec![Chunk { tag: TAG_DATA, has_next: false, data_flags: Some(0xffff_ffff), heights: None, normals: None, colors: None, weights: vec![], tex: None, new_collision: None }];
    let file = LandFile { first_byte: 0x42, endian_swap: false, record_size: 0, filename: "f".into(), chunks };
    let mut seams = LandSeams::default();
    let mut ev: Ev = vec![];
    let r = load_land_record(&mut land, &file, &mut seams, &mut ev);
    assert!(r);
    // payload all-ones, keep bit10 from old flags (=1) -> flags |= 0x400; bit3 cleared; not loaded -> bit3 stays 0
    assert_eq!(land.land_flags & 0x400, 0x400);
    assert_eq!(land.land_flags & 0x8, 0);
    assert_eq!(land.land_flags, 0xffff_ffff & !8u32 & !0x400 | 0x400);
}

#[test]
fn land_heights_trace() {
    let mut land = empty_land();
    land.land_flags = 1;
    let mut deltas = [0i8; 1089];
    deltas[0] = 1; deltas[1] = 2; deltas[33] = 4;
    let chunks = vec![
        Chunk { tag: TAG_VHGT, has_next: false, data_flags: None, heights: Some(HeightRecord { base_offset: 10.0, deltas }), normals: None, colors: None, weights: vec![], tex: None, new_collision: None },
    ];
    let file = LandFile { first_byte: 0x42, endian_swap: false, record_size: 0, filename: "f".into(), chunks };
    let mut seams = LandSeams::default();
    seams.has_records = true; // makes loaded=true (flags lack 0x400)
    let mut ev: Ev = vec![];
    let r = load_land_record(&mut land, &file, &mut seams, &mut ev);
    assert!(r);
    let d = land.data.as_ref().unwrap();
    // heights: h0=11, h1=13, h33: previous resets to heights[1]=13 at idx33? trace:
    // idx32 end: (33)%33==0 -> previous=heights[0]=11; idx33 h=4+11=15
    // vertex q0 i=0: value=heights[0]=11 -> z=88; min/max over all: base heights mostly 10 -> z=80
    // extents min=80 (h=10), max: h1=13 -> 104? heights[1]=13 -> vertex (row0,col1) z=104
    // heights range: min 11 (idx0) -> z 88, max 15 (idx33 onward) -> z 120
    assert_eq!(d.extents, (88.0, 120.0));
    assert_eq!(d.base_height, 104.0);
    // vertex q0[0].z = 88-104 = -16
    assert_eq!(d.vertices[0][0], [0.0, 0.0, -16.0]);
    assert_eq!(land.land_flags & 0x8, 0x8); // loaded -> bit3 set
}

#[test]
fn land_vtex_bad_size_and_atxt_clamp() {
    let mut land = empty_land();
    land.land_flags = 0;
    let chunks = vec![
        Chunk { tag: TAG_ATXT, has_next: true, data_flags: None, heights: None, normals: None, colors: None, weights: vec![], tex: Some(TexChunk { form_id: 55, quadrant: 2, flags: 0, layer: 9 }), new_collision: None },
        Chunk { tag: TAG_VTEX, has_next: false, data_flags: None, heights: None, normals: None, colors: None, weights: vec![(3, 250.0)], tex: None, new_collision: None },
    ];
    let file = LandFile { first_byte: 0x42, endian_swap: false, record_size: 7, filename: "f.esp".into(), chunks };
    let mut seams = LandSeams::default();
    seams.has_records = true;
    seams.lookups = vec![Some(900)].into_iter().collect();
    let mut ev: Ev = vec![];
    let r = load_land_record(&mut land, &file, &mut seams, &mut ev);
    assert!(r);
    let d = land.data.as_ref().unwrap();
    assert_eq!(d.quad_textures[2][5], Some(900)); // layer clamped 9 -> 5
    assert!(ev.iter().any(|e| e.starts_with("report_clamp")), "{ev:?}");
    assert!(ev.iter().any(|e| e.starts_with("report_vtex_size")), "{ev:?}");
    assert!(ev.iter().any(|e| e == "cleanup"), "{ev:?}"); // has_error triggers the cleanup call
}

#[test]
fn land_vtex_weight_scale() {
    let mut land = empty_land();
    let chunks = vec![
        Chunk { tag: TAG_ATXT, has_next: true, data_flags: None, heights: None, normals: None, colors: None, weights: vec![], tex: Some(TexChunk { form_id: 0, quadrant: 1, flags: 0, layer: 3 }), new_collision: None },
        Chunk { tag: TAG_VTEX, has_next: false, data_flags: None, heights: None, normals: None, colors: None, weights: vec![(7, 250.0), (8, 0.5)], tex: None, new_collision: None },
    ];
    let file = LandFile { first_byte: 0x42, endian_swap: false, record_size: 16, filename: "f".into(), chunks };
    let mut seams = LandSeams::default();
    seams.has_records = true;
    let mut ev: Ev = vec![];
    assert!(load_land_record(&mut land, &file, &mut seams, &mut ev));
    // form_id 0 -> default texture 777; weights: 250 -> 2.5, 0.5 unchanged; quad=1 layer=3
    assert!(ev.iter().any(|e| e == "weight:1:7:3:2.5"), "{ev:?}");
    assert!(ev.iter().any(|e| e == "weight:1:8:3:0.5"), "{ev:?}");
    let d = land.data.as_ref().unwrap();
    assert_eq!(d.quad_textures[1][3], Some(777));
}
