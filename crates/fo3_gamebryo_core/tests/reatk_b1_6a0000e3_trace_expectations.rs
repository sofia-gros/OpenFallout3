//! テスト期待値: 実装を書く前に、原典本体（0x006b61b0、1,535行）の
//! 計算トレースだけから作成した。イベント列は seam 呼び出しの順序を表す。
use fo3_gamebryo_core::reatk_b1_6a0000e3::common::*;
use fo3_gamebryo_core::reatk_b1_6a0000e3::f01::*;
use fo3_gamebryo_core::reatk_b1_6a0000e3::f02::*;

fn collect() -> (std::rc::Rc<std::cell::RefCell<Vec<String>>>, impl FnMut(String)) {
    let log = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let l2 = log.clone();
    (log, move |s: String| l2.borrow_mut().push(s))
}

/// シーン取得が成功する最小入力（対象あり・ノードあり・シェーダあり）。
fn base() -> HitInput {
    HitInput {
        has_target: true,
        target_id: 5,
        target_node: Some(50),
        has_shader: true,
        shader: ShaderInfo { flag1: true, ..Default::default() },
        ..Default::default()
    }
}

// ---- 効果情報の取り込み ----
#[test]
fn effect_sets_age_was_playing_and_scale100() {
    let (log, ev) = collect();
    let mut inp = base();
    inp.effect = Some(EffectInfo { age: 2.5, setting_flag400: false, flag10: true });
    let mut st = HitState::default();
    let r = start_hit_effect(&inp, &mut st, ev);
    assert!(!r); // 粒子もテクスチャデータも無いので false
    assert_eq!(st.first_float, 2.5);
    assert!(st.was_playing); // flag400 が立っていない反転
    assert_eq!(st.shader_scale, 100.0);
    // 粒子節はプロパティが無くてもノード生成と仮想呼び出しまで進む
    assert_eq!(
        *log.borrow(),
        vec!["particle_node:create", "particle_node:set_name", "particle_node:set_rotate", "self:v_cc"]
    );
}

#[test]
fn effect_flag400_and_no_flag10() {
    let (_log, ev) = collect();
    let mut inp = base();
    inp.effect = Some(EffectInfo { age: 1.0, setting_flag400: true, flag10: false });
    let mut st = HitState { shader_scale: 3.0, ..Default::default() };
    start_hit_effect(&inp, &mut st, ev);
    assert!(!st.was_playing);
    assert_eq!(st.shader_scale, 3.0); // flag10 無しでは上書きしない
}

#[test]
fn no_effect_leaves_fields() {
    let (_log, ev) = collect();
    let inp = base();
    let mut st = HitState { first_float: 9.0, was_playing: true, shader_scale: 4.0, ..Default::default() };
    start_hit_effect(&inp, &mut st, ev);
    assert_eq!(st.first_float, 9.0);
    assert!(st.was_playing);
    assert_eq!(st.shader_scale, 4.0);
}

// ---- GetSceneGraphData（f01） ----
#[test]
fn scene_nonplayer_actor_gets_biped_anim() {
    let (log, ev) = collect();
    let mut inp = base();
    inp.target_actor = Some(5);
    let out = scene_graph_data(&inp, false, ev);
    assert_eq!(out.object, Some(50));
    assert_eq!(*log.borrow(), vec!["biped_anim:get:5"]);
}

#[test]
fn scene_player_biped_animation_short_circuit() {
    // アクティブ効果なし → 短絡でアニメーション取得
    let (log, ev) = collect();
    let mut inp = base();
    inp.target_actor = Some(5);
    inp.target_is_player = true;
    inp.player_has_active_effect = false;
    scene_graph_data(&inp, true, ev);
    assert_eq!(log.borrow()[0], "player:biped_animation:false"); // !b3rdPerson = false
    // アクティブ効果あり＋フィールドが自身 → 取得しない
    let (log, ev) = collect();
    inp.player_has_active_effect = true;
    inp.player_field_is_this = true;
    scene_graph_data(&inp, true, ev);
    assert!(!log.borrow().iter().any(|s| s.starts_with("player:biped_animation")));
    // アクティブ効果あり＋フィールドが自身でない → 取得する
    let (log, ev) = collect();
    inp.player_field_is_this = false;
    scene_graph_data(&inp, false, ev);
    assert_eq!(log.borrow()[0], "player:biped_animation:true");
}

#[test]
fn scene_actor_player_node_override() {
    let (log, ev) = collect();
    let mut inp = base();
    inp.target_is_actor = true;
    inp.target_is_player = true;
    inp.player_node_persp = Some(77);
    let out = scene_graph_data(&inp, false, ev);
    assert!(out.is_actor);
    assert_eq!(out.object, Some(77));
    assert!(log.borrow().iter().any(|s| s == "player:get_node:true"));
}

#[test]
fn scene_weapon_extent_and_update() {
    // 半径 <= 0 → 更新してから extent
    let (log, ev) = collect();
    let mut inp = base();
    inp.target_base_is_weapon = true;
    inp.node_world_radius = 0.0;
    inp.node_extent = 12.5;
    let out = scene_graph_data(&inp, false, ev);
    assert!(out.is_weapon);
    assert_eq!(out.extent, 12.5);
    let l = log.borrow();
    let iu = l.iter().position(|s| s == "node:update:50").unwrap();
    let ie = l.iter().position(|s| s == "node:compute_extent:50").unwrap();
    assert!(iu < ie);
    // 半径 > 0 → 更新なし
    let (log, ev) = collect();
    inp.node_world_radius = 3.0;
    scene_graph_data(&inp, false, ev);
    assert!(!log.borrow().iter().any(|s| s.starts_with("node:update")));
}

#[test]
fn scene_use_actor_particles_process_only() {
    let (log, ev) = collect();
    let mut inp = base();
    inp.use_actor_particles = true;
    inp.target_is_actor = true;
    inp.target_process_present = true;
    let out = scene_graph_data(&inp, false, ev);
    assert_eq!(out.object, None); // この分岐では object は設定されない
    assert_eq!(*log.borrow(), vec!["process:v148"]);
}

// ---- 早期リターン ----
#[test]
fn early_return_no_object_or_no_shader() {
    let (_log, ev) = collect();
    let mut inp = base();
    inp.target_node = None;
    let mut st = HitState::default();
    assert!(!start_hit_effect(&inp, &mut st, ev));
    let (_log, ev) = collect();
    let mut inp = base();
    inp.has_shader = false;
    let mut st = HitState::default();
    assert!(!start_hit_effect(&inp, &mut st, ev));
    // use_actor 粒子経路は object が無いため常にここで false
    let (_log, ev) = collect();
    let mut inp = base();
    inp.use_actor_particles = true;
    inp.target_is_actor = true;
    inp.target_process_present = true;
    let mut st = HitState::default();
    assert!(!start_hit_effect(&inp, &mut st, ev));
}

// ---- サウンド（formID 一致時のみ） ----
#[test]
fn sound_only_for_two_form_ids() {
    for (form, expect) in [(0x852fe_u32, true), (0x84a51, true), (0x12345, false)] {
        let (log, ev) = collect();
        let mut inp = base();
        inp.shader.form_id = form;
        inp.target_pos = [1.0, 2.0, 3.0];
        let mut st = HitState::default();
        start_hit_effect(&inp, &mut st, ev);
        let l = log.borrow();
        if expect {
            assert_eq!(
                *l,
                vec![
                    "sound:get:0x12", "sound:set_pos:1,2,3", "sound:set_volume:1", "sound:play:true", "sound:follow:50",
                    "particle_node:create", "particle_node:set_name", "particle_node:set_rotate", "self:v_cc"
                ]
            );
        } else {
            assert!(!l.iter().any(|s| s.starts_with("sound:")), "form={form:#x}");
        }
    }
}

// ---- 粒子生成ループ ----
#[test]
fn particle_creation_loop_counts() {
    // total=10, per=3 → i=0,1,2,3 の4個（i*3<10）
    let (_log, ev) = collect();
    let mut inp = base();
    inp.particle_texture_model_len = 5;
    inp.particle_texture_name = "p.dds".to_string();
    inp.particle_total = 10;
    inp.per_shader_count = 3;
    let mut st = HitState::default();
    let r = start_hit_effect(&inp, &mut st, ev);
    assert!(r); // 粒子プロパティが残るので true
    assert_eq!(st.properties.len(), 4);
    assert!(st.particle_node_present);
    // total=9, per=3 → 3個
    let (_log, ev) = collect();
    inp.particle_total = 9;
    let mut st = HitState::default();
    start_hit_effect(&inp, &mut st, ev);
    assert_eq!(st.properties.len(), 3);
    // テクスチャ長0 → 生成ブロック自体に入らない
    let (_log, ev) = collect();
    inp.particle_texture_model_len = 0;
    let mut st = HitState::default();
    let r = start_hit_effect(&inp, &mut st, ev);
    assert_eq!(st.properties.len(), 0);
    assert!(!r);
}

#[test]
fn particle_node_created_once() {
    let (log, ev) = collect();
    let inp = base();
    let mut st = HitState { particle_node_present: true, properties: vec![PropertyState::default()], ..Default::default() };
    start_hit_effect(&inp, &mut st, ev);
    assert!(!log.borrow().iter().any(|s| s == "particle_node:create"));
    let (log, ev) = collect();
    let mut st = HitState { properties: vec![PropertyState::default()], ..Default::default() };
    start_hit_effect(&inp, &mut st, ev);
    let l = log.borrow();
    assert_eq!(l[0], "particle_node:create");
    assert_eq!(l[1], "particle_node:set_name");
    assert_eq!(l[2], "particle_node:set_rotate");
}

// ---- プロパティへの適用 ----
#[test]
fn property_weapon_and_actor_modes() {
    // 武器: extent と mode=2
    let (_log, ev) = collect();
    let mut inp = base();
    inp.target_base_is_weapon = true;
    inp.node_world_radius = 1.0;
    inp.node_extent = 7.5;
    let mut st = HitState { properties: vec![PropertyState::default()], ..Default::default() };
    start_hit_effect(&inp, &mut st, ev);
    assert_eq!(st.properties[0].mode, 2); // SetWeaponExtent がモードを 2 にする（actor 側の上書きは無し）
    assert_eq!(st.properties[0].extent, 7.5);
    // actor 対象（player でない）: mode=1
    let (_log, ev) = collect();
    let mut inp = base();
    inp.target_is_actor = true;
    let mut st = HitState { properties: vec![PropertyState::default()], ..Default::default() };
    start_hit_effect(&inp, &mut st, ev);
    assert_eq!(st.properties[0].mode, 1);
    // activator 対象: mode=1
    let (_log, ev) = collect();
    let mut inp = base();
    inp.target_base_is_activator = true;
    let mut st = HitState { properties: vec![PropertyState::default()], ..Default::default() };
    start_hit_effect(&inp, &mut st, ev);
    assert_eq!(st.properties[0].mode, 1);
    // player かつ一人称（third_person=false）: mode=0 にクリア
    let (_log, ev) = collect();
    let mut inp = base();
    inp.target_is_actor = true;
    inp.target_is_player = true;
    inp.player_node_persp = Some(50);
    let mut st = HitState { properties: vec![PropertyState { mode: 9, ..Default::default() }], ..Default::default() };
    start_hit_effect(&inp, &mut st, ev);
    assert_eq!(st.properties[0].mode, 0);
    // player かつ三人称: mode=1
    let (_log, ev) = collect();
    let mut st = HitState { third_person: true, properties: vec![PropertyState::default()], ..Default::default() };
    start_hit_effect(&inp, &mut st, ev);
    assert_eq!(st.properties[0].mode, 1);
}

// ---- 三人称切替とリセット ----
#[test]
fn third_person_switch_sets_reset() {
    // first_float>0 かつ cull 状態が変わる → リセット更新イベント
    let (log, ev) = collect();
    let mut inp = base();
    inp.target_is_player = true;
    inp.player_node_present = true;
    inp.player_node_persp = Some(50);
    inp.player_node_culled = false; // 三人称になる
    inp.reset_time_offset = 0.25;
    let mut st = HitState {
        first_float: 1.0,
        shader_scale: 2.0,
        third_person: false,
        properties: vec![PropertyState::default()],
        ..Default::default()
    };
    start_hit_effect(&inp, &mut st, ev);
    assert!(st.third_person);
    let l = log.borrow();
    assert!(l.iter().any(|s| s == "property:set_time:0:0"));
    assert!(l.iter().any(|s| s == "property:update:0:1.75:false,true")); // (float)(2.0-0.25)
    assert!(l.iter().any(|s| s == "property:update:0:2:false,true"));
    // first_float==0 → 切替は記録されるがリセットはしない
    let (log, ev) = collect();
    let mut st = HitState { first_float: 0.0, third_person: false, properties: vec![PropertyState::default()], ..Default::default() };
    start_hit_effect(&inp, &mut st, ev);
    assert!(st.third_person);
    assert!(!log.borrow().iter().any(|s| s.starts_with("property:set_time")));
    // プレイヤーノード無し → 三人称状態は不変
    let (_log, ev) = collect();
    inp.player_node_present = false;
    let mut st = HitState { third_person: false, properties: vec![PropertyState::default()], ..Default::default() };
    start_hit_effect(&inp, &mut st, ev);
    assert!(!st.third_person);
}

// ---- クリーンアップ分岐（flag8） ----
#[test]
fn cleanup_branch_removes_properties() {
    let (log, ev) = collect();
    let mut inp = base();
    inp.shader.flag8 = true;
    let mut st = HitState {
        particle_node_present: true,
        properties: vec![PropertyState::default(), PropertyState::default()],
        ..Default::default()
    };
    let r = start_hit_effect(&inp, &mut st, ev);
    assert!(!r);
    assert!(st.properties.is_empty());
    assert!(!st.particle_node_present);
    assert_eq!(
        *log.borrow(),
        vec!["shader:remove_property:0", "shader:remove_property:1", "particle_node:assign_parent_null"]
    );
}

// ---- テクスチャ効果分岐 ----
fn tex_base() -> HitInput {
    let mut inp = base();
    inp.shader.flag1 = false;
    inp
}

#[test]
fn tex_create_and_light_check() {
    let (log, ev) = collect();
    let mut inp = tex_base();
    inp.fill_texture_len = 4;
    inp.fill_texture_name = "f.dds".to_string();
    inp.holes_texture_len = 0;
    inp.created_tex_present = true;
    inp.created_tex_has_texture = true;
    inp.target_is_actor = true;
    inp.target_light_value = 0.991;
    let mut st = HitState::default();
    let r = start_hit_effect(&inp, &mut st, ev);
    assert!(r); // テクスチャデータが残るので true
    assert_eq!(st.tex_data, Some(true));
    let l = log.borrow();
    assert!(l.iter().any(|s| s == "texture:create:fill:f.dds"));
    assert!(!l.iter().any(|s| s.starts_with("texture:create:holes")));
    assert!(l.iter().any(|s| s == "actor:get_light:0.99"));
    assert!(l.iter().any(|s| s == "actor:update_presentation"));
    assert_eq!(l[l.len() - 1], "shader:apply_to_tree:50:data");
    // 光量が閾値以下 → ライト処理なし
    let (log, ev) = collect();
    inp.target_light_value = 0.99;
    let mut st = HitState::default();
    start_hit_effect(&inp, &mut st, ev);
    assert!(!log.borrow().iter().any(|s| s.starts_with("actor:get_light")));
    // 既存データあり → 生成せず適用のみ
    let (log, ev) = collect();
    let mut st = HitState { tex_data: Some(false), ..Default::default() };
    start_hit_effect(&inp, &mut st, ev);
    let l = log.borrow();
    assert!(!l.iter().any(|s| s.starts_with("tex_data:create")));
    assert_eq!(l[l.len() - 1], "shader:apply_to_tree:50:data");
}

#[test]
fn tex_flag1_skips_branch() {
    let (log, ev) = collect();
    let inp = base(); // flag1 = true
    let mut st = HitState::default();
    start_hit_effect(&inp, &mut st, ev);
    assert!(!log.borrow().iter().any(|s| s.starts_with("shader:apply_to_tree")));
}

// ---- アドオンモデル分岐 ----
fn addon_base() -> HitInput {
    let mut inp = base();
    inp.shader.has_addon_models = true;
    inp.addon_entries = vec![
        AddonEntry { filename: "a.nif".to_string(), chance: 3, empty: false },
        AddonEntry { filename: String::new(), chance: 0, empty: true },
        AddonEntry { filename: "never.nif".to_string(), chance: 9, empty: false },
    ];
    inp.addon_objects = vec![SceneObj { id: 60, scene_node: Some(61) }];
    inp.weighted_pick = "a.nif".to_string();
    inp.model_present = true;
    inp.model_controllers = Some(70);
    inp.clone_obj = Some(71);
    inp.addon_scale_result = -0.5;
    inp
}

#[test]
fn addon_clone_queue_path() {
    let (log, ev) = collect();
    let mut inp = addon_base();
    inp.condition_met = true;
    let mut st = HitState { properties: vec![PropertyState::default()], ..Default::default() };
    let r = start_hit_effect(&inp, &mut st, ev);
    assert!(r);
    assert_eq!(st.addon_objects, vec![71]);
    assert_eq!(st.addon_timer, 0.0);
    assert_eq!(st.addon_scale, -0.5); // フィールドには生の結果
    let l = log.borrow();
    assert!(l.iter().any(|s| s == "loader:load_file:a.nif"));
    assert!(!l.iter().any(|s| s == "loader:load_file:never.nif")); // 空エントリで停止
    assert!(l.iter().any(|s| s == "weighted:add:a.nif:3"));
    assert!(l.iter().any(|s| s == "queue:queue_task:71:61:true,false"));
    assert!(l.iter().any(|s| s == "clone:set_scale:0.5")); // SetScale は fabs
    assert!(l.iter().any(|s| s == "controllers:update:71"));
}

#[test]
fn addon_clone_attach_path_and_blockers() {
    let (log, ev) = collect();
    let mut inp = addon_base();
    inp.condition_met = false;
    let mut st = HitState { properties: vec![PropertyState::default()], ..Default::default() };
    start_hit_effect(&inp, &mut st, ev);
    assert!(log.borrow().iter().any(|s| s == "scene_node:attach_child:61:71:true"));
    // プロパティ無し → 分岐に入らない
    let (log, ev) = collect();
    let mut st = HitState::default();
    start_hit_effect(&inp, &mut st, ev);
    assert!(!log.borrow().iter().any(|s| s.starts_with("loader:load_file")));
    // 既存アドオンあり → 入らない
    let (log, ev) = collect();
    let mut st = HitState { properties: vec![PropertyState::default()], addon_objects: vec![1], ..Default::default() };
    start_hit_effect(&inp, &mut st, ev);
    assert!(!log.borrow().iter().any(|s| s.starts_with("loader:load_file")));
    // シーンノードでない object → load_model しない
    let (log, ev) = collect();
    inp.addon_objects = vec![SceneObj { id: 60, scene_node: None }];
    let mut st = HitState { properties: vec![PropertyState::default()], ..Default::default() };
    start_hit_effect(&inp, &mut st, ev);
    assert!(log.borrow().iter().any(|s| s.starts_with("loader:load_file")));
    assert!(!log.borrow().iter().any(|s| s.starts_with("loader:load_model")));
}
