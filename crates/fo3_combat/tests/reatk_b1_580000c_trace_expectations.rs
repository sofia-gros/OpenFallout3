//! Expectations written from the canon traces before/alongside the drafts.
use fo3_combat::reatk_b1_580000c::{m01::*, m02::*, m03::*, m04::*};

#[test]
fn singleton_kept_when_flag_false() {
    let (exists, log) = recreate_singleton(true, false);
    assert!(exists);
    assert_eq!(log, vec!["guard_tag31", "guard_restore"]);
}
#[test]
fn singleton_recreated_when_flag_true_or_absent() {
    let (e1, l1) = recreate_singleton(true, true);
    assert!(e1 && l1.contains(&"delete_object") && l1.contains(&"create_object"));
    let (e2, l2) = recreate_singleton(false, false);
    assert!(e2 && !l2.contains(&"delete_object"));
}
#[test]
fn quantities_dead_resets_without_apply() {
    let (reset, applied, _) = apply_quantities(true, Some(&[1.0; 15]), [0.0; 15], true);
    assert!(reset && !applied);
    let (reset2, applied2, stored) = apply_quantities(false, Some(&[2.0; 15]), [0.0; 15], false);
    assert!(reset2 && applied2 && stored == [2.0; 15]);
}
#[test]
fn anim_clone_preserves_lists_and_order() {
    let input = AnimDataIn { keyframes: [1; 12], offset: [1.0, 2.0, 3.0], bytes: [9; 5], keyframe00c: None, lists: [vec![Some(1), None], vec![], vec![Some(3)]] };
    let out = clone_anim_data(&input);
    assert_eq!(out.copy_order.len(), 12);
    assert_eq!(out.lists[0], vec![Some(1), None]);
    assert_eq!(out.keyframe00c, None);
}
fn globals() -> WeaponFormulaGlobals {
    WeaponFormulaGlobals { rating_scale: 2.0, cond_a_mul: 0.5, cond_a_add: 0.25, bonus_const: 0.0, slope_setting: 0.5, intercept_setting: 0.5, cond_d_mul: 0.5, cond_d_add: 0.25, factor_mul: 1.0, factor_add: 0.0, skill_default: 3.0, skill_mul: 0.0, skill_f: 1.0, skill_add: 1.0, final_scale_global: 1.0, global_flag: 1 }
}
#[test]
fn weapon_no_weapon_no_owner() {
    // rating=1, base=2, factor=1, skill=default; kind absent -> result (0+2)*1+0=2
    let w = WeaponIn { present: false, kind: 0, rating_raw: 0, actor_value_index: 0x2d, flags: 0, is_global_weapon: false, has_effect: false };
    let v = weapon_value(None, &w, 0.5, 1.0, true, 0.0, &globals());
    assert_eq!(v, 2.0);
}
#[test]
fn tree_model_guard_rejects_initialized2() {
    let m = TreeModelIn { present: true, has_runtime: true, initialized: 2, clone_runtime_ok: true, fields: [0; 4], scalars: [0.0; 3], unk3c: 0.0, unk40: 0, unk48: 0.0, unk4c: 0.0, has_collision: false, branch_count: 0, branch_geom_present: false, branch_nodes_present: false, branch_nodes: vec![], leaf_count: 0, leaf_geom_present: false, leaf_nodes_present: false, leaf_nodes: vec![], has_billboard: false };
    let out = tree_model_init(0, &m);
    assert!(!out.ok && out.log.last() == Some(&"leave_cs"));
}
#[test]
fn tree_params_fallback_and_dds_rewrite() {
    let i = TreeParamsIn { tree_present: true, has_target: true, state: 0, g0: 2.0, tree_f0: 0.5, g1: 0.25, tree_f1: 0.0, g_scale: -1.0, tree_scale: 4.0, g_angle: 10.0, g_high: 20.0, tree_angle: 0.0, tree_high: 0.0, has_branch: false, info_path: "tex.nif".into(), has_leaf: true, model_flag: false, model_string: String::new(), has_extra: true };
    let out = tree_params_apply(&i);
    assert_eq!(out.branch_path.as_deref(), Some("PREFIX:tex.dds"));
    assert_eq!(out.unk3c, Some(4.0));
    assert!(out.log.iter().any(|l| l == "set0:0.5"));
}
#[test]
fn bone_remap_warn_and_root_parent() {
    let i = BoneRemapIn { map_present: true, warn: true, children: vec![Some(Some(vec![("a".into(), true), ("b".into(), false)])), None] };
    assert_eq!(bone_remap(&i), vec!["set_bone:0".to_string(), "warn:b".to_string(), "set_root_parent".to_string()]);
    let none = BoneRemapIn { map_present: false, warn: true, children: vec![] };
    assert!(bone_remap(&none).is_empty());
}
#[test]
fn wind_skip_still_writes_outputs_and_clamps() {
    let i = WindIn { skip: true, time_acc: 5.0, time_step: 1.0, transform: None, manager_present: false, env_present: false, interior: false, env_magnitude: 0.0, params_present: false, coords: None, updates: 0, global_int: 7, global_f: 2.0 };
    let out = wind_tick(&i);
    assert_eq!(out.time_acc, 5.0);
    assert_eq!(out.out1, 7.0);
    assert_eq!(out.out2, 1.0);
}
#[test]
fn wind_transform_basis_is_negated_diag() {
    let i = WindIn { skip: true, time_acc: 0.0, time_step: 0.0, transform: Some(([1.0, 2.0, 3.0], [4.0, 5.0, 6.0])), manager_present: false, env_present: false, interior: false, env_magnitude: 0.0, params_present: false, coords: None, updates: 0, global_int: 0, global_f: 0.5 };
    assert_eq!(wind_tick(&i).basis, Some([-4.0, -5.0, -6.0]));
}
fn ctrl_base() -> CtrlIn {
    CtrlIn { obj_present: true, obj_v100: true, ctrl_present: true, global_ptr: true, enabled: true, mode: true, weight_after_reset: 0.0, state: CtrlState { ff0: false, ffc: 0, f38: 65, f78: false, f80: 0, f7c: 0, fb4: false, fbc: 0, fb8: 0 }, branch_count: 2, current_index: 1, global_check: false, leaf_count: 0, output_present: false, alt_present: false, get_value: 0 }
}
#[test]
fn controller_branch_marks_current_only() {
    let log = controller_apply(&ctrl_base());
    assert!(log.contains(&"v134:0:255".to_string()));
    assert!(log.contains(&"v134:1:65".to_string()));
    assert!(log.contains(&"v128:true".to_string()));
    assert_eq!(log.last().unwrap(), "v12c:false");
}
#[test]
fn controller_disabled_is_noop() {
    let mut i = ctrl_base();
    i.enabled = false;
    assert!(controller_apply(&i).is_empty());
}
fn load_base() -> LoadIn {
    LoadIn { input_present: true, name: Some("x".into()), active: false, load_ok: true, info_b: 2, w: 10.0, h: 20.0, scale_global: 0.5, pair_a: 2.0, pair_b: 3.0, pair_global: 4.0, start_ok: true }
}
#[test]
fn load_mode2_for_small_b_and_start_sequence() {
    let (ok, log) = load_resource(&load_base());
    assert!(ok && log.contains(&"set_mode:2".to_string()));
    assert!(log.contains(&"scale:5:10".to_string()));
}
#[test]
fn load_failure_deletes_and_returns_false() {
    let mut i = load_base();
    i.load_ok = false;
    let (ok, log) = load_resource(&i);
    assert!(!ok && log.last().unwrap() == "delete_resource");
    let mut j = load_base();
    j.active = true;
    assert_eq!(load_resource(&j).0, true);
}
#[test]
fn tick_near_far_runs_all_steps() {
    let e = TickEntry { present: true, actor: true, controller: true, helper: true, keyword: true, check_ok: true, active: true, list_value: None, available: false };
    let i = TickIn { force: false, reset: false, reload: false, blocked: false, disabled: false, global_check: false, quarter: false, near_thr: 100.0, far_thr: 200.0, distance: 50.0, entries: vec![e] };
    let (log, _, reload_after) = actor_anim_tick(&i);
    assert!(log.contains(&"step4".to_string()) && !reload_after);
}
#[test]
fn face_age_bounces_at_bounds() {
    let i = FaceApplyIn { dir_flag: true, age_base: 9.95, children: [vec![], vec![]], female_check: false };
    let (_, flag, age) = face_morph_apply(&i);
    assert!(!flag && age >= 10.0);
}
#[test]
fn face_age_step_formed_in_double() {
    // 0058f5c0: age の加減算は (double)0.1f で行い float へ戻し、
    // 反転判定は double 比較。正典形で期待値を固定する。
    let i = FaceApplyIn { dir_flag: true, age_base: 9.95, children: [vec![], vec![]], female_check: false };
    let (_, flag, age) = face_morph_apply(&i);
    assert_eq!(age.to_bits(), (((9.95f32 as f64) + (0.1f32 as f64)) as f32).to_bits());
    assert!(!flag);
    let j = FaceApplyIn { dir_flag: false, age_base: -9.95, children: [vec![], vec![]], female_check: false };
    let (_, flag2, age2) = face_morph_apply(&j);
    assert_eq!(age2.to_bits(), (((-9.95f32 as f64) - (0.1f32 as f64)) as f32).to_bits());
    assert!(flag2);
}
#[test]
fn morph_apply_ensure_success_skips_data_gate() {
    // 00596070: 正典では model->data の再チェックは ensure 失敗時の
    // ブロック内側にだけある。ensure 成功時は has_data=false でも
    // ゲートを通らず先へ進む (括弧対応で正典本文を確認済み)。
    let mut i = MorphApplyIn { model_present: true, coordinate_present: true, default_coord_ok: false, ensure_ok: true, has_data: false, filename_ok: false, data_created: false, geometry_present: true, geom_data_present: true, lock_ok: true, stream_present: true, include_zero: false, modes: [vec![(2.0, 3.0)], vec![]], vertex_count: 4, has_extra: false, extra_total: 0, additional: false, consistency: 0x4000 };
    assert!(morph_geometry_apply(&i).0);
    // ensure 失敗 + データ無し + 生成失敗では正典通り false。
    i.ensure_ok = false;
    i.filename_ok = true;
    assert!(!morph_geometry_apply(&i).0);
}
fn names() -> MorphNames {
    MorphNames { expression: vec!["Happy".into()], modifier: vec!["Brow".into()], phoneme: vec!["Ah".into()], custom: vec!["Only".into()] }
}
#[test]
fn morph_tables_category_order_and_alloc_sizes() {
    let diff = vec![MorphRow { name: "happy".into(), vertices: 3, indices: 0 }, MorphRow { name: "AH".into(), vertices: 1, indices: 0 }];
    let out = build_morph_tables(true, &diff, &[], &names());
    assert_eq!(out.diff_assigned, vec![(0, 0), (2, 0)]);
    assert_eq!(out.allocs, vec![60, 64]);
    let none = build_morph_tables(false, &diff, &[], &names());
    assert!(none.diff_assigned.is_empty());
}
#[test]
fn morph_stat_replacement_warns() {
    let rows = vec![MorphRow { name: "Happy".into(), vertices: 1, indices: 2 }];
    let out = build_morph_tables(true, &rows, &rows, &names());
    assert_eq!(out.warns, vec![0]);
}
fn sun_base() -> SunIn {
    SunIn { mode: 2, day: 12.0, dt: 0.1, source_present: false, bit5_04: false, rise: [6.0, 6.0], set: [18.0, 18.0], half_src: 2.0, mix: 0.5, primary_bc: None, secondary_bc: None, prop10: false, prop14: false, off_global: 10.0, y_global: 0.0, z2_global: 0.0, manager: false, manager_flag: false, step_global: 1.0, visibility: 0.0, global_byte: false, threshold: 0.0, unk20: 0.0, bit5_0c: true, sky_flags: 4, blend_result: [0.0, 0.0] }
}
#[test]
fn sun_midday_fade_one_and_offset_zero() {
    let out = sun_update(&sun_base());
    assert_eq!(out.fade, 1.0);
    assert_eq!(out.offset, 0.0);
    assert!(out.culled_08);
}
#[test]
fn sun_night_fade_zero() {
    let mut i = sun_base();
    i.day = 0.0;
    assert_eq!(sun_update(&i).fade, 0.0);
}
#[test]
fn sun_offset_formed_in_double() {
    // day >= setEnd branch: r = (21.271995544433594 - 20.80052375793457) /
    // (24 - (20.80052375793457 - 2.2601046562194824)) as float; the offset
    // (2r - 1) * global is formed in double (all-float gives
    // -20.320810317993164).
    let mut i = sun_base();
    i.rise = [2.2601046562194824, 2.2601046562194824];
    i.set = [20.80052375793457, 20.80052375793457];
    i.half_src = 0.0;
    i.day = 21.271995544433594;
    i.off_global = 24.563207626342773;
    assert_eq!(sun_update(&i).offset, -20.32080841064453);
}
#[test]
fn tick_threshold_compare_in_double() {
    // far threshold + 10.0 in double is 33554446.0; in float it rounds to
    // 33554448.0, which would wrongly admit distance == 33554448.0.
    let e = TickEntry { present: true, actor: true, controller: true, helper: true, keyword: true, check_ok: true, active: false, list_value: None, available: false };
    let i = TickIn { force: false, reset: false, reload: false, blocked: false, disabled: false, global_check: false, quarter: false, near_thr: 0.0, far_thr: 33554436.0, distance: 33554448.0, entries: vec![e] };
    let (log, _, _) = actor_anim_tick(&i);
    assert!(!log.contains(&"step1".to_string()));
    assert!(log.contains(&"stop".to_string()));
}
#[test]
fn morph_apply_zero_weight_skipped_unless_included() {
    let mut i = MorphApplyIn { model_present: true, coordinate_present: true, default_coord_ok: false, ensure_ok: true, has_data: true, filename_ok: true, data_created: true, geometry_present: true, geom_data_present: true, lock_ok: true, stream_present: true, include_zero: false, modes: [vec![(0.0, 5.0), (2.0, 3.0)], vec![]], vertex_count: 4, has_extra: false, extra_total: 0, additional: false, consistency: 0x4000 };
    let (ok, _, applied) = morph_geometry_apply(&i);
    assert!(ok && applied == 4);
    i.include_zero = true;
    assert_eq!(morph_geometry_apply(&i).2, 8);
}
#[test]
fn morph_apply_no_model_fails_immediately() {
    let mut i = MorphApplyIn { model_present: false, coordinate_present: true, default_coord_ok: false, ensure_ok: true, has_data: true, filename_ok: true, data_created: true, geometry_present: true, geom_data_present: true, lock_ok: true, stream_present: true, include_zero: false, modes: [vec![], vec![]], vertex_count: 0, has_extra: false, extra_total: 0, additional: false, consistency: 0 };
    assert!(!morph_geometry_apply(&i).0);
}
