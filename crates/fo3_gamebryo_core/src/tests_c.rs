use crate::measured_d::*;
use crate::measured_e::*;
use crate::measured_f::*;
use std::collections::VecDeque;

// ---- 00567c60 ----
#[test]
fn event_special_child_offset() {
    let ctx = EventCtx { special: true, parent_child_base: Some(0x1000), player_id: 7 };
    let mut enq: Vec<(u32, i32)> = Vec::new();
    let mut ran: Vec<u32> = Vec::new();
    // current = 0x1000+16 = 0x1010; owner mismatch -> false, nothing happens
    let r = event_dispatch(&ctx, false, 0x1000, &|_| Some(9), 0, 0, &|_| 55,
        &mut |t, k| enq.push((t, k)), &mut |s| ran.push(s));
    assert!(!r && enq.is_empty() && ran.is_empty());
    // owner matches, queued -> enqueue(target,5), return false
    let r = event_dispatch(&ctx, true, 0x1010, &|_| Some(9), 0, 0, &|_| 55,
        &mut |t, k| enq.push((t, k)), &mut |s| ran.push(s));
    assert!(!r);
    assert_eq!(enq, vec![(9, 5)]);
    // not queued -> run script of target
    let r = event_dispatch(&ctx, false, 0x1010, &|_| Some(9), 0, 0, &|_| 55,
        &mut |t, k| enq.push((t, k)), &mut |s| ran.push(s));
    assert!(!r);
    assert_eq!(ran, vec![55]);
}

#[test]
fn event_normal_player_gate() {
    let ctx = EventCtx { special: false, parent_child_base: None, player_id: 7 };
    let mut ran: Vec<u32> = Vec::new();
    let r = event_dispatch(&ctx, false, 0, &|h| if h == 1 { Some(8) } else { Some(9) }, 1, 2, &|_| 3,
        &mut |_, _| {}, &mut |s| ran.push(s));
    assert!(!r && ran.is_empty()); // owner resolves to 8 != player 7
}

// ---- 00573170 / 00573ea0 ----
fn base_event() -> WaterEventInput {
    WaterEventInput {
        source: Some(10), water_ref: Some(20), water_restricted: false,
        unrestricted_global: false, group: Some(3), reference_handle: 100,
        player_handle: 999, player_cell_height: 42.0, extra_water_type: None,
        player_cell_water_type: 77, source_deleted: false, body: Some(5),
        process_calls: Vec::new(),
    }
}

#[test]
fn water_record_branches() {
    let mut g = WaterGlobals::default();
    let mut recs: Vec<WaterRecord> = Vec::new();
    let mut ev = base_event();
    assert!(water_record_handle(&mut ev, &mut g, &mut recs));
    assert_eq!(recs.len(), 1);
    assert_eq!(recs[0], WaterRecord { reference: 10, body: 5, water: 20, group: 3, source_handle: 100 });
    // duplicate body -> no new record, still true
    let mut ev = base_event();
    assert!(water_record_handle(&mut ev, &mut g, &mut recs));
    assert_eq!(recs.len(), 1);
    // no water ref -> false
    let mut ev = base_event(); ev.water_ref = None;
    assert!(!water_record_handle(&mut ev, &mut g, &mut recs));
    // restricted + not unrestricted -> false
    let mut ev = base_event(); ev.water_restricted = true;
    assert!(!water_record_handle(&mut ev, &mut g, &mut recs));
    // player branch: source None, handle matches -> globals from cell (no extra entry)
    let mut ev = base_event(); ev.source = None; ev.reference_handle = 999;
    assert!(water_record_handle(&mut ev, &mut g, &mut recs));
    assert_eq!(g, WaterGlobals { flag48: false, height: 42.0, flag4a: false, water_type: 77 });
    // with extra entry -> its water type wins
    let mut ev = base_event(); ev.source = None; ev.reference_handle = 999; ev.extra_water_type = Some(88);
    assert!(water_record_handle(&mut ev, &mut g, &mut recs));
    assert_eq!(g.water_type, 88);
    // no body -> process path
    let mut ev = base_event(); ev.body = None;
    assert!(water_record_handle(&mut ev, &mut g, &mut recs));
    assert_eq!(ev.process_calls.len(), 1);
    assert_eq!(ev.process_calls[0].body, 0);
}

#[test]
fn water_update_order() {
    let mut g = WaterGlobals::default();
    let inp = WaterUpdateInput {
        destination: None, destination_handle: 500, player_current_form: 500,
        player_id: 7, source: Some(10), water_restricted: false,
        unrestricted_global: false, source_pos_z: 12.5, water_type: 33,
        manager_flag: true, queue_present: true,
    };
    let mut fx = WaterUpdateEffects::default();
    assert!(water_update_handle(&inp, &mut g, &mut fx));
    assert_eq!(g, WaterGlobals { flag48: true, height: 12.5, flag4a: true, water_type: 33 });
    // full path: queue route when flag && present
    let inp2 = WaterUpdateInput { destination: Some(7), ..WaterUpdateInput {
        destination: None, destination_handle: 0, player_current_form: 500,
        player_id: 7, source: Some(10), water_restricted: false,
        unrestricted_global: false, source_pos_z: 0.0, water_type: 44,
        manager_flag: true, queue_present: true } };
    let mut fx2 = WaterUpdateEffects::default();
    assert!(water_update_handle(&inp2, &mut g, &mut fx2));
    assert_eq!(fx2.trace, vec!["build_update", "notify_update", "queue_route", "post"]);
    assert_eq!(fx2.post, Some((7, 0, 1)));
    assert_eq!(g.water_type, 44); // destination == player sets water type
}

// ---- 00575790 ----
#[test]
fn sky_init_paths() {
    let mut st = SkyState::default();
    let r = sky_atmosphere_init(&mut st, 1, 9, false, Vec3 { x: 1.0, y: 2.0, z: 3.0 },
        true, Some(true), 50, 51, false);
    assert_eq!(r, Some(51));
    assert_eq!(st.fog, Some(9));
    assert_eq!(st.fog_calls, vec![(0, 9)]);
    assert!(st.quad_selective);
    assert_eq!(st.quad_translate.x, 1.0);
    // no node found -> early return before fog
    let mut st2 = SkyState::default();
    let r = sky_atmosphere_init(&mut st2, 1, 9, true, Vec3::default(),
        true, Some(false), 50, 51, false);
    assert_eq!(r, None);
    assert_eq!(st2.fog, None);
    // not a node but kindof -> root itself
    let mut st3 = SkyState::default();
    let r = sky_atmosphere_init(&mut st3, 1, 9, true, Vec3::default(),
        true, Some(false), 50, 51, true);
    assert_eq!(r, Some(50));
}

// ---- loaders (00566170 / 005669e0) ----
struct MockReader {
    chunks: VecDeque<u32>,
    advances: VecDeque<bool>,
    form: u8,
    seek: bool,
    size: u32,
    form_type: u8,
}
impl ChunkReader for MockReader {
    fn seek_record(&mut self) -> bool { self.seek }
    fn form_byte(&mut self) -> u8 { self.form }
    fn next_chunk(&mut self) -> u32 { self.chunks.pop_front().unwrap_or(0) }
    fn chunk_size(&self) -> u32 { self.size }
    fn read_bytes(&mut self, n: u32) -> Vec<u8> { vec![b'x'; n as usize] }
    fn read_form_id(&mut self) -> u32 { 4242 }
    fn resolve_form_id(&mut self, _id: u32) {}
    fn lookup_form(&mut self, id: u32) -> Option<(u32, u8)> { Some((id, self.form_type)) }
    fn advance(&mut self) -> bool { self.advances.pop_front().unwrap_or(true) }
}

#[test]
fn topic_loader_chunks() {
    let loader = TopicLoader { is_global_singleton: false, record_present: true };
    let mut global = ResponseList::default();
    let mut out = ResponseList::default();
    let mut rd = MockReader {
        chunks: VecDeque::from(vec![TAG_TRDT, TAG_NAM1, TAG_SNAM, TAG_LNAM, 0]),
        advances: VecDeque::from(vec![true, true, true, true]),
        form: 0x46, seek: true, size: 3, form_type: 72,
    };
    let t = load_topic_responses(&loader, Some(&mut out), &mut global, Some(&mut rd));
    assert_eq!(t, ListTarget::Out);
    assert_eq!(out.items.len(), 1);
    assert_eq!(out.items[0].text.len(), 3);
    assert_eq!(out.items[0].speaker, Some(4242));
    assert_eq!(out.items[0].listener, Some(4242));
    // wrong form type for idle -> None
    let mut out2 = ResponseList::default();
    let mut rd2 = MockReader {
        chunks: VecDeque::from(vec![TAG_TRDT, TAG_SNAM, 0]),
        advances: VecDeque::from(vec![true, true]),
        form: 0x46, seek: true, size: 0, form_type: 71,
    };
    load_topic_responses(&loader, Some(&mut out2), &mut global, Some(&mut rd2));
    assert_eq!(out2.items[0].speaker, None);
    // bad form byte -> empty
    let mut out3 = ResponseList::default();
    let mut rd3 = MockReader {
        chunks: VecDeque::from(vec![TAG_TRDT, 0]),
        advances: VecDeque::from(vec![true]),
        form: 0x47, seek: true, size: 0, form_type: 72,
    };
    load_topic_responses(&loader, Some(&mut out3), &mut global, Some(&mut rd3));
    assert!(out3.items.is_empty());
    // singleton path copies head
    let loader2 = TopicLoader { is_global_singleton: true, record_present: true };
    global.head = 66;
    let mut out4 = ResponseList::default();
    let t = load_topic_responses(&loader2, Some(&mut out4), &mut global, None);
    assert_eq!(t, ListTarget::Out);
    assert_eq!(out4.head, 66);
}

struct MockScript {
    chunks: VecDeque<u32>,
    advances: VecDeque<bool>,
    flag: u32,
}
impl ScriptReader for MockScript {
    fn seek_record(&mut self) -> bool { true }
    fn form_byte(&mut self) -> u8 { 0x46 }
    fn next_chunk(&mut self) -> u32 { self.chunks.pop_front().unwrap_or(0) }
    fn chunk_size(&self) -> u32 { 4 }
    fn read_bytes(&mut self, _cap: u32) -> Vec<u8> { vec![1, 2] }
    fn read_u32(&mut self) -> u32 { 0xAB }
    fn flag_word(&self) -> u32 { self.flag }
    fn advance(&mut self) -> bool { self.advances.pop_front().unwrap_or(true) }
}

#[test]
fn script_cache_chunks() {
    let owner = ScriptOwner { is_singleton: false, flags: 0x2000, record_present: true };
    let mut caches: [ScriptCache; 2] = Default::default();
    // SCRO, NEXT, SCRV, SCHR(with post), SLSD inner SLSD
    let mut rd = MockScript {
        chunks: VecDeque::from(vec![TAG_SCRO, TAG_NEXT, TAG_SCRV, TAG_SCHR, TAG_SLSD, TAG_SLSD, 0]),
        advances: VecDeque::from(vec![true, true, true, true, true]),
        flag: 0x100,
    };
    let mut var_id = 0u32;
    let mut var_name: Option<Vec<u8>> = None;
    let idx = load_script_cache(&owner, &mut caches, 1, Some(&mut rd), &mut var_id, &mut var_name);
    assert_eq!(idx, 1);
    assert_eq!(caches[0].ref_reads, vec![false]);
    assert_eq!(caches[1].ref_reads, vec![true]);
    assert_eq!(caches[1].header18, 0xAB);
    assert_eq!(caches[1].post_process_count, 1);
    assert_eq!(caches[1].vars, vec![1]);
    assert_eq!(caches[0].finalise_count, 1);
    assert!(!caches[0].changed && !caches[1].changed);
    // flag bit clear -> no load, still resets
    let owner2 = ScriptOwner { is_singleton: false, flags: 0x1000, record_present: true };
    let mut caches2: [ScriptCache; 2] = Default::default();
    let idx = load_script_cache(&owner2, &mut caches2, 0, None, &mut var_id, &mut var_name);
    assert_eq!(idx, 0);
    assert_eq!(caches2[0].reset_count, 1);
    assert_eq!(caches2[0].clear_count, 0);
}

// ---- 005619e0 ----
#[test]
fn face_builder_paths() {
    let inp = FaceInput {
        is_player_npc: false, has_npc: true, gender: 1, geometry_ok: true,
        geometry_loads: true, texture_gate: true, texture_key_found: false,
        models: vec![Some(10), Some(11)], face_model_created: true,
        texture_after_build: true, cache_probe_hit: false,
    };
    let mut src = Some(99);
    let mut tex: Option<u32> = None;
    let mut fx = FaceEffects::default();
    assert!(build_face_texture(&inp, 0, false, &mut src, &mut tex, &mut fx));
    assert_eq!(src, Some(1));
    assert!(fx.default_texture_set);
    // canon: default texture is non-null, so the build branch is NOT entered
    assert!(!fx.texture_finalised);
    assert_eq!(tex, Some(0));
    // player npc: no default texture -> build branch entered and finalised
    let inp_b = FaceInput { is_player_npc: true, ..FaceInput {
        is_player_npc: true, has_npc: true, gender: 1, geometry_ok: true,
        geometry_loads: true, texture_gate: true, texture_key_found: false,
        models: vec![Some(10), Some(11)], face_model_created: true,
        texture_after_build: true, cache_probe_hit: false } };
    let mut fx_b = FaceEffects::default();
    let mut tex_b: Option<u32> = None;
    let mut src_b = None;
    assert!(build_face_texture(&inp_b, 0, false, &mut src_b, &mut tex_b, &mut fx_b));
    assert!(fx_b.texture_finalised);
    assert_eq!(tex_b, Some(4));
    // gate off -> early true after geometry
    let inp2 = FaceInput { texture_gate: false, ..FaceInput {
        is_player_npc: true, has_npc: true, gender: 0, geometry_ok: true,
        geometry_loads: true, texture_gate: false, texture_key_found: false,
        models: vec![], face_model_created: false, texture_after_build: false, cache_probe_hit: false } };
    let mut fx2 = FaceEffects::default();
    let mut tex2: Option<u32> = None;
    let mut src2 = None;
    assert!(build_face_texture(&inp2, 0, false, &mut src2, &mut tex2, &mut fx2));
    // missing model -> false
    let inp3 = FaceInput { models: vec![], ..FaceInput {
        is_player_npc: true, has_npc: false, gender: 0, geometry_ok: true,
        geometry_loads: true, texture_gate: true, texture_key_found: false,
        models: vec![], face_model_created: true, texture_after_build: true, cache_probe_hit: false } };
    let mut fx3 = FaceEffects::default();
    let mut tex3: Option<u32> = None;
    let mut src3 = None;
    assert!(!build_face_texture(&inp3, 0, false, &mut src3, &mut tex3, &mut fx3));
}
