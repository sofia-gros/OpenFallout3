//! Expectations written from the canon traces before/alongside the drafts.
use fo3_combat::reatk_b1_580000d::m01::*;

// ---------- 0059e5a0 ----------
fn water(mode: i32, info: Option<(i32, i32)>) -> WaterGeomIn {
    WaterGeomIn { has_controller: true, mode, has_holder: true, alpha_present: true, prop_flags_initial: 0, shader_info: info }
}
#[test]
fn water_guard_blocks_mode2_and_missing_parts() {
    let o = build_water_geom(&water(2, None));
    assert!(!o.geom_created && o.log == vec!["state_ctor", "state_dtor"]);
    let mut w = water(0, None);
    w.has_holder = false;
    assert!(!build_water_geom(&w).geom_created);
}
#[test]
fn water_full_path_flags_and_renderer() {
    let o = build_water_geom(&water(0, Some((5, 77))));
    assert!(o.geom_created && o.src_bytes == (0x11, 1));
    assert_eq!(o.prop_flags, 0x2000 | 0x400000);
    assert_eq!(o.prop_field38_zeroings, 2); // both bits initially unset
    assert_eq!(o.renderer_arg, Some(77));
    assert_eq!(o.log.last(), Some(&"state_dtor"));
    assert_eq!(o.log.first(), Some(&"state_ctor"));
}
#[test]
fn water_renderer_range_excludes_0_and_6_and_preset_bit_not_zeroed() {
    assert_eq!(build_water_geom(&water(0, Some((0, 9)))).renderer_arg, None);
    assert_eq!(build_water_geom(&water(0, Some((6, 9)))).renderer_arg, None);
    let mut w = water(0, None);
    w.prop_flags_initial = 0x2000;
    let o = build_water_geom(&w);
    assert_eq!(o.prop_field38_zeroings, 1); // only 0x400000 was unset
}

// ---------- 0059ce80 ----------
fn card(shade_word: u32) -> LeafCard {
    LeafCard { pos: [1.0, 2.0, 3.0], dir: [0.0, 1.0, 0.0], shade_word, uv: [0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7], slot_byte: 2, a_value: 0.5, b_byte: 3 }
}
fn leaf_in(names: Vec<String>, lods: Vec<Vec<LeafCard>>) -> LeafBuildIn {
    LeafBuildIn { runtime_present: true, runtime_data_present: true, initialized: 0, has_old_arrays: true, map_names: names, self_3c: 9.0, owner: Some((8.0, 7.0)), source_floats: Some((6.0, 5.0)), runtime_lod_values: vec![0.25, 0.5], lods }
}
#[test]
fn leaf_guard_and_empty_returns() {
    let mut i = leaf_in(vec!["a".into()], vec![vec![card(0)]]);
    i.initialized = 2;
    assert_eq!(build_leaf_lods(&i).returned_early, "guard");
    let e = leaf_in(vec!["a".into()], vec![]);
    assert_eq!(build_leaf_lods(&e).returned_early, "no_lods");
    let e2 = leaf_in(vec![], vec![vec![card(0)]]);
    assert_eq!(build_leaf_lods(&e2).returned_early, "no_maps");
}
#[test]
fn leaf_card_expansion_mixed_uv_and_shade_clamp() {
    // shade byte 0xff -> 1.0 -> clamped to 0.99; names differ -> mixed UVs
    let o = build_leaf_lods(&leaf_in(vec!["a".into(), "b".into()], vec![vec![card(0xff00)]]));
    assert!(o.mixed);
    assert_eq!(o.shared, [9.0, 8.0, 7.0, 6.0, 5.0]);
    let l = o.lods[0].as_ref().unwrap();
    assert_eq!(l.points, vec![[1.0, 2.0, 3.0]; 4]);
    assert_eq!(l.triangles, vec![3, 1, 2, 0, 1, 3]);
    // mixed: k=0 -> (uv[0], uv[7]) ; k=1 -> (uv[2], uv[5])
    assert_eq!(l.uvs[0], [0.0, 0.7]);
    assert_eq!(l.uvs[1], [0.2, 0.5]);
    // slot base = 2*4 + (k+2)%4 ; k=0 -> 8+2=10, +0.99 shade
    assert!((l.extras[0][2] - 10.99).abs() < 1e-6);
    assert_eq!(l.extras[0][0], 0.5);
    assert_eq!(l.extras[0][1], 12.0); // b_byte 3 * 4
    assert_eq!(l.extras[0][3], 0.25); // runtime lod value
    assert_eq!(l.consistency, 0x4000);
    assert_eq!(l.bytes, (0x11, 1));
}
#[test]
fn leaf_shade_division_formed_in_double() {
    // 0059ce80: shade = ((word & 0xff00) >> 8) / 255.0 は double 除算
    // → float 化。正典形で slot 値のビットを固定する (byte 128 ->
    // shade = (128.0/255.0) を double で計算し float 化した値)。
    let o = build_leaf_lods(&leaf_in(vec!["a".into()], vec![vec![card(0x8000)]]));
    let l = o.lods[0].as_ref().unwrap();
    let shade = ((128.0f64 / 255.0) as f32).to_bits();
    // k=0: slot = 2*4 + (0+2)%4 = 10, slot += shade (f32 加算)
    let expected = (10.0f32 + f32::from_bits(shade)).to_bits();
    assert_eq!(l.extras[0][2].to_bits(), expected);
}
#[test]
fn leaf_unmixed_uv_and_zero_card_lod_skipped() {
    let o = build_leaf_lods(&leaf_in(vec!["a".into(), "a".into()], vec![vec![], vec![card(0)]]));
    assert!(!o.mixed);
    assert!(o.lods[0].is_none());
    let l = o.lods[1].as_ref().unwrap();
    assert_eq!(l.uvs[0], [0.0, 0.1]); // unmixed: (uv[0], uv[1])
    assert_eq!(l.extras[0][3], 0.5); // lod index 1 value
}

// ---------- 00590860 ----------
#[test]
fn sibling_name_rules() {
    let with = |b: &str, s: &str| format!("{b}|{s}");
    let plain = |b: &str| format!("{b}|plain");
    let suffixes = ["s0", "s1"];
    assert_eq!(derive_sibling_name(None, 0, &suffixes, &with, &plain), None);
    assert_eq!(derive_sibling_name(Some("noext"), 0, &suffixes, &with, &plain), None);
    assert_eq!(derive_sibling_name(Some("a.b.nif"), 1, &suffixes, &with, &plain).as_deref(), Some("a.b|s1"));
    assert_eq!(derive_sibling_name(Some("a.nif"), -1, &suffixes, &with, &plain).as_deref(), Some("a|plain"));
}
fn eye(present: bool) -> EyeIn {
    EyeIn { model_path: present.then(|| "Heads\\Eye.nif".to_string()), name_key_present: true, cache_hit: false, load_ok: true, morph_ok: true, has_skin: false, texture_present: true, property_type: Some(9) }
}
fn eyes_in(left: EyeIn, right: EyeIn) -> EyesIn {
    EyesIn { left, right, cache_exists_before: false, has_eyes_form: false, eyes_texture: String::new(), reset: false }
}
#[test]
fn eyes_default_texture_and_attach_node_without_skin() {
    let o = attach_eyes(&eyes_in(eye(true), eye(false)));
    assert!(o.cache_created); // first eye created the cache
    assert_eq!(o.left.attached, "node");
    assert_eq!(o.left.name, "FaceGenEyeLeft");
    assert_eq!(o.left.texture_path.as_deref(), Some("Textures\\Characters\\Eyes\\EyeDefault.dds"));
    assert!(o.left.texture_set); // type 9 in 7..=11
    let rot = o.left.rotate.unwrap();
    assert!(rot[0][0].abs() < 1e-6 && (rot[2][0] + 1.0).abs() < 1e-6); // cos~0, sin~-1
    assert_eq!(o.right.attached, "none"); // no model form
}
#[test]
fn eyes_skin_reset_vs_other_node_and_shader_type_range() {
    let mut l = eye(true);
    l.has_skin = true;
    l.property_type = Some(6); // outside 7..=11
    let mut inp = eyes_in(l, eye(false));
    inp.has_eyes_form = true;
    inp.eyes_texture = "Eyes\\Blue.dds".to_string();
    inp.reset = false;
    let o = attach_eyes(&inp);
    assert_eq!(o.left.attached, "other");
    assert!(!o.left.texture_set);
    assert_eq!(o.left.texture_path.as_deref(), Some("Textures\\Eyes\\Blue.dds"));
    assert!(o.left.rotate.is_none()); // untouched on the other-node path
    inp.reset = true;
    let o2 = attach_eyes(&inp);
    assert_eq!(o2.left.attached, "node");
    assert!(o2.left.skin_cleared && o2.left.translate_set_to_origin);
}
#[test]
fn eyes_cache_hit_and_load_failure() {
    let mut l = eye(true);
    l.cache_hit = true;
    let o = attach_eyes(&eyes_in(l, eye(false)));
    assert!(!o.cache_created && o.log.iter().any(|s| s == "cache_hit"));
    let mut l2 = eye(true);
    l2.load_ok = false;
    let o2 = attach_eyes(&eyes_in(l2, eye(false)));
    assert_eq!(o2.left.attached, "none");
    let mut l3 = eye(true);
    l3.name_key_present = false; // null key + null fallback -> null model
    assert_eq!(attach_eyes(&eyes_in(l3, eye(false))).left.attached, "none");
}

// ---------- m02 ----------
use fo3_combat::reatk_b1_580000d::m02::*;
fn face_child(name: &str) -> FaceChild {
    FaceChild { name: name.to_string(), sample_file: Some("face.nif".into()), present: true, translate: [0.0; 3], rotate: [[0.0; 3]; 3], scale: -2.0, skin: 7 }
}
fn face_in(lod: i32) -> FaceLodIn {
    FaceLodIn { children: vec![face_child("Other"), face_child("FaceGenFace")], lod, base_name: Some("b".into()), hi_name: Some("hi".into()), lo_name: Some("lo".into()), file_exists: true, model_present: true, morph_ok: true, shape_present: true, data_locks: true, iter_present: true, mat_shine: Some(0.5) }
}
#[test]
fn face_lod0_replaces_and_sets_low1() {
    let o = replace_face_lod(&face_in(0));
    assert_eq!(o.replaced, vec![false, true]);
    assert_eq!(o.scale_applied[1], Some(2.0)); // SetScale takes the absolute value
    assert_eq!(o.shine_after, Some(4.0)); // 0.5 < 1.0 -> 4.0
    assert_eq!(o.low_lod, Some(1));
    assert!(o.log.iter().any(|l| l == &"recompute_bounds"));
}
#[test]
fn face_lod1_sets_low0_and_lod2_aborts_on_name() {
    assert_eq!(replace_face_lod(&face_in(1)).low_lod, Some(0));
    let o = replace_face_lod(&face_in(2));
    assert_eq!(o.aborted, "name_or_file"); // other LOD leaves the name null
    assert_eq!(o.replaced, vec![false, false]);
}
#[test]
fn face_missing_file_returns_and_shine_kept_when_high() {
    let mut i = face_in(0);
    i.file_exists = false;
    assert_eq!(replace_face_lod(&i).aborted, "name_or_file");
    let mut j = face_in(0);
    j.mat_shine = Some(1.0); // not < 1.0
    assert_eq!(replace_face_lod(&j).shine_after, Some(1.0));
    let mut k = face_in(0);
    k.morph_ok = false;
    assert_eq!(replace_face_lod(&k).aborted, "morph");
}
fn anim_in() -> AnimUpdateIn {
    AnimUpdateIn { flags: 2, e1: false, ec: false, pending: false, dirty: false, animation_mode: true, rotate: true, days: 3, update_enabled: true, update_time: 0.5, global_flag: false, global_pause: false, time_scale_global: 2.0, frame_global: 0.25, anim_present: true, anim_needs_update: false, anim_dead: false, anim_tracking: true, update_anim_result: true, update_morphs_result: false, track_result: false, has_actor: true, has_process: true, has_package: true, list_byte_zero: true, list_check_result: false, actor_is_player: false, global_check_result: false, actor_field_nonzero: true, arrested: false, combat_target_is_player: false }
}
#[test]
fn anim_hidden_returns_immediately() {
    let mut i = anim_in();
    i.flags = 1;
    let o = node_anim_update(&i);
    assert!(o.log.is_empty() && o.time_field.is_none());
}
#[test]
fn anim_full_path_args_and_apply() {
    let o = node_anim_update(&anim_in());
    assert_eq!(o.anim_arg, Some(0.5)); // 2.0 * 0.25
    assert_eq!(o.track_arg, Some(2.0)); // time-scale global alone
    assert!(o.changed);
    assert!(o.pending && o.dirty); // no update condition met -> deferred
    assert!(o.tracking_after);
}
#[test]
fn anim_list_check_triggers_apply() {
    let mut i = anim_in();
    i.list_check_result = true; // count-10 list check passes under active
    let o = node_anim_update(&i);
    assert!(o.log.iter().any(|l| l == &"apply_update"));
    assert!(!o.pending);
}
#[test]
fn anim_pause_zero_args_and_morph_mode() {
    let mut i = anim_in();
    i.global_pause = true;
    let o = node_anim_update(&i);
    assert_eq!(o.anim_arg, Some(0.0));
    assert_eq!(o.track_arg, Some(0.0));
    let mut m = anim_in();
    m.animation_mode = false;
    m.update_morphs_result = true;
    let o2 = node_anim_update(&m);
    assert!(o2.anim_arg.is_none() && o2.track_arg.is_none() && o2.changed);
}
#[test]
fn anim_disabled_without_need_returns_after_refresh() {
    let mut i = anim_in();
    i.update_enabled = false;
    i.anim_needs_update = false;
    i.global_flag = true;
    let o = node_anim_update(&i);
    assert_eq!(o.log, vec!["is_dead_unused", "refresh_neg1"]);
    assert!(o.time_field.is_none());
}
fn side(n: usize) -> TreeSide {
    TreeSide { geom_present: vec![true; n], prop_present: vec![true; n], no_vertex_shader: vec![true; n], no_pixel_shader: vec![true; n] }
}
fn tree_in() -> TreeBuildIn {
    TreeBuildIn { model_present: true, runtime_present: true, radius: 100.0, height: 50.0, scale: 2.0, height_factor: 0.5, is_lod2: false, collision_present: true, branches: Some(side(2)), leaves: Some(side(1)), alpha_present: true, billboard_present: true }
}
#[test]
fn tree_no_model_returns_after_scope() {
    let mut i = tree_in();
    i.model_present = false;
    let o = build_tree(&i);
    assert!(!o.tree_created && o.log == vec!["scope30"]);
}
#[test]
fn tree_scaled_shape_args() {
    let o = build_tree(&tree_in());
    assert_eq!(o.shape_kind, "scaled");
    assert_eq!(o.scaled_args, Some((200.0, 50.0))); // 2*100 ; (2*50 as f64 * 0.5) as f32
    assert_eq!(o.branches_built, vec![true, true]);
    assert_eq!(o.leaves_built, vec![true]);
    assert!(o.second_pass_ran);
}
#[test]
fn tree_leaf_alpha_attach_logged() {
    // leaves attach the alpha property when present (without the branch
    // side's no-sorter call)
    let o = build_tree(&tree_in());
    let leaf_pos = o.log.iter().position(|l| *l == "leaf_geom").unwrap();
    assert_eq!(o.log[leaf_pos + 1], "alpha_attach");
    // branch side keeps its own alpha sequence
    let branch_pos = o.log.iter().position(|l| *l == "branch_geom").unwrap();
    assert_eq!(o.log[branch_pos + 1], "alpha_no_sorter0");
    // no alpha anywhere when absent
    let mut i = tree_in();
    i.alpha_present = false;
    let o = build_tree(&i);
    assert!(!o.log.contains(&"alpha_attach"));
    assert!(!o.log.contains(&"alpha_no_sorter0"));
}
#[test]
fn tree_scale1_reuses_collision_and_lod2_skips_second_pass() {
    let mut i = tree_in();
    i.scale = 1.0;
    i.is_lod2 = true;
    let o = build_tree(&i);
    assert_eq!(o.shape_kind, "collision");
    assert!(!o.second_pass_ran);
    let mut j = tree_in();
    j.radius = 64.0; // not > 64.0
    assert_eq!(build_tree(&j).shape_kind, "none");
}

// ---------- m03 ----------
use fo3_combat::reatk_b1_580000d::m03::*;
fn grad_in(mode: u32) -> GradientIn {
    GradientIn { cached: None, colors: vec![[0.5, 1.5, -0.5, 0.25]], width: 1, height: 1, lower: 0.0, upper: 1.0, scale: 255.0, mode, pixel_offset: 0, convert_flag: false, post_flag: false, image_texture: 42, alt_texture: Some(99) }
}
#[test]
fn gradient_mode0_three_bytes_clamped() {
    let o = build_gradient_texture(&grad_in(0), &|v| v as f64);
    assert_eq!(o.bytes, vec![127, 255, 0]); // 0.5*255 trunc, clamp 1.0, clamp 0.0
    assert_eq!(o.bytes_per_pixel, 3);
    assert_eq!(o.cached_after, Some(42));
}
#[test]
fn gradient_mode1_four_bytes_and_mode2_alt_cache() {
    let o = build_gradient_texture(&grad_in(1), &|v| v as f64);
    assert_eq!(o.bytes, vec![127, 255, 0, 63]); // alpha 0.25*255 = 63.75 trunc
    assert_eq!(o.cached_after, Some(42)); // mode 1 caches directly
    let o2 = build_gradient_texture(&grad_in(2), &|v| v as f64);
    assert_eq!(o2.bytes_per_pixel, 4);
    assert_eq!(o2.cached_after, Some(99)); // other modes use the alt transform
    let mut g = grad_in(2);
    g.alt_texture = None;
    assert_eq!(build_gradient_texture(&g, &|v| v as f64).cached_after, Some(42)); // fallback
}
#[test]
fn gradient_guards_and_convert_path() {
    let mut g = grad_in(0);
    g.cached = Some(7);
    let o = build_gradient_texture(&g, &|v| v as f64);
    assert_eq!(o.cached_after, Some(7));
    assert!(o.bytes.is_empty());
    let mut h = grad_in(0);
    h.lower = 1.0;
    h.upper = 1.0; // lower < upper fails
    assert!(build_gradient_texture(&h, &|v| v as f64).bytes.is_empty());
    let mut c = grad_in(0);
    c.convert_flag = true;
    c.post_flag = true;
    let oc = build_gradient_texture(&c, &|v| v as f64);
    assert!(oc.converted_used);
    assert!(oc.log.iter().any(|l| l == &"post_process_converted"));
}
#[test]
fn scoped_delegates_tags_and_guards() {
    assert_eq!(scoped_service_call(false, true, &|_| true, 5), (false, 56));
    assert_eq!(scoped_service_call(true, false, &|_| true, 5), (false, 56));
    assert_eq!(scoped_service_call(true, true, &|a| a > 3, 5), (true, 56));
    assert_eq!(scoped_target_call(true, true, &|a| a > 3, 2), (false, 57));
    assert_eq!(scoped_target_call(false, true, &|_| true, 5), (false, 57));
}

// ---------- m04 ----------
use fo3_combat::reatk_b1_580000d::m04::*;
#[test]
fn ensure_manager_creates_only_when_missing() {
    assert_eq!(ensure_manager(false), (true, 55));
    assert_eq!(ensure_manager(true), (false, 55));
}
fn ctor_in(first_ok: bool) -> ManagerCtorIn {
    ManagerCtorIn { load_results: [first_ok, true], ctl_sizes: [[1, 0], [2, 0]], ctl_dims: [[(3, 4), (0, 0)], [(5, 6), (0, 0)]] }
}
#[test]
fn manager_ctor_retry_swap_and_alpha() {
    let o = manager_ctor(&ctor_in(false));
    assert_eq!(o.load_calls, 2); // failure retries once, result ignored
    assert_eq!(manager_ctor(&ctor_in(true)).load_calls, 1);
    // swap: setter(rows = column count, columns = row count)
    assert_eq!(o.coord_dims[0][0], (3, 4));
    assert_eq!(o.coord_dims[0][1], (0, 0)); // empty table
    assert_eq!(o.coord_dims[1][0], (5, 6));
    assert_eq!(o.alpha_flags, 0x12ec); // 0xec | 0x200, then (4 << 10) in bits 10..12
    assert_eq!(o.alpha_test_ref, 100);
    assert_eq!(o.base_bytes.len(), 4096);
    assert!(o.base_bytes.iter().all(|b| *b == 128));
    assert_eq!(&o.detail_bytes[0..8], &[62, 65, 62, 64, 62, 65, 62, 64]);
    assert_eq!(o.detail_bytes.len(), 4096);
    assert!(o.ready && o.tag_during == 55);
}
fn load_in() -> CachedLoadIn {
    CachedLoadIn { key: Some(11), fallback: Some(22), create: true, manager_present: true, cache_present: true, lookup_key: Lookup::Miss, lookup_fallback: Lookup::Miss, load_ok: true, model_id: 77 }
}
#[test]
fn cached_load_null_keys_return() {
    let mut i = load_in();
    i.key = None;
    i.fallback = None;
    let o = cached_model_load(&i);
    assert_eq!(o.model, None);
    assert_eq!(o.log, vec!["mem_context37"]);
}
#[test]
fn cached_load_hit_registers_fallback_only_when_handle_empty() {
    let mut i = load_in();
    i.lookup_key = Lookup::Hit { handle_null: true, handle_zero: false };
    let o = cached_model_load(&i);
    assert_eq!(o.model, Some(77));
    assert!(o.fallback_registered);
    let mut j = load_in();
    j.lookup_key = Lookup::Hit { handle_null: false, handle_zero: false };
    assert!(!cached_model_load(&j).fallback_registered);
}
#[test]
fn cached_load_miss_create_store_and_fail_clear() {
    let o = cached_model_load(&load_in());
    assert_eq!(o.model, Some(77));
    assert_eq!(o.stored_key, Some(11)); // key wins over fallback
    let mut f = load_in();
    f.load_ok = false;
    let of = cached_model_load(&f);
    assert_eq!(of.model, None);
    assert_eq!(of.stored_key, None);
    // fallback-only path: hit returns, miss stores under the fallback
    let mut g = load_in();
    g.key = None;
    g.lookup_fallback = Lookup::Hit { handle_null: false, handle_zero: false };
    assert_eq!(cached_model_load(&g).model, Some(77));
    let mut h = load_in();
    h.key = None;
    assert_eq!(cached_model_load(&h).stored_key, Some(22));
    // cache creation precedes lookup
    let mut c = load_in();
    c.cache_present = false;
    let oc = cached_model_load(&c);
    assert!(oc.cache_created);
}
