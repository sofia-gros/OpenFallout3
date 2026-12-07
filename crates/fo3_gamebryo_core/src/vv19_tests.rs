//! VV-19 で実装した影まわり関数のテスト。

use std::cell::RefCell;

use crate::b055_shadow_light::TypeChain;
use crate::vv19_add_geometry::{add_geometry, GeometryItem, GeometryList, GeometryProperty};
use crate::vv19_render_faces::{render_faces, FaceAccumulator, RenderFacesSeams, RenderFacesState};
use crate::vv19_shadow_misc::{
    clear_shader_prop_refs, ensure_fence, teardown_shadow_light, FenceState, ShaderItem,
    ShaderListNode, ShaderProperty, ShadowLightTeardownState, SimpleArrayState,
};
use crate::vv19_shadow_pass::{run_shadow_pass, ShadowPassSeams, ShadowPassState};
use crate::vv19_shadow_update::{update_shadow_light, CullPlane, ShadowUpdateSeams, ShadowUpdateState, StripGeometry};
use crate::vv19_shadow_walk::{add_object, add_shadow_object, process_shadow_object, ShadowWalkState, WalkBound, WalkObject, WalkSeams};

#[test]
fn clear_refs_walks_and_clears_in_range_only() {
    let nodes = [
        ShaderListNode { next: Some(1), item: Some(0) },
        ShaderListNode { next: Some(2), item: Some(1) },
        ShaderListNode { next: None, item: None },
    ];
    let items = [ShaderItem { property: Some(0) }, ShaderItem { property: Some(1) }];
    let mut properties = [
        ShaderProperty { type_value: 11, referenced_object: Some(7) },
        ShaderProperty { type_value: 12, referenced_object: Some(8) },
    ];
    let mut head = Some(0);
    clear_shader_prop_refs(&nodes, &items, &mut properties, &mut head);
    assert_eq!(properties[0].referenced_object, None);
    assert_eq!(properties[1].referenced_object, Some(8));
    assert_eq!(head, None);
}

#[test]
fn fence_creates_only_when_missing() {
    let log = RefCell::new(Vec::new());
    let mut state = FenceState { fence: None, list_head_word: 3, copied_word: 0 };
    ensure_fence(
        &mut state,
        || { log.borrow_mut().push("create"); 42 },
        |id, name| { log.borrow_mut().push(if id == 42 && name == "fence" { "name" } else { "bad" }); },
        |head, id| { log.borrow_mut().push(if id == 42 { "register" } else { "bad" }); *head = 9; },
    );
    assert_eq!(state.fence, Some(42));
    assert_eq!(state.copied_word, 9);
    assert_eq!(*log.borrow(), vec!["create", "name", "register"]);
    let mut state2 = FenceState { fence: Some(5), list_head_word: 1, copied_word: 0 };
    ensure_fence(&mut state2, || panic!("must not create"), |_, _| panic!("must not name"), |head, _| { *head = 2; });
    assert_eq!(state2.copied_word, 2);
}

#[test]
fn teardown_order_and_fields() {
    let log = RefCell::new(Vec::new());
    let mut state = ShadowLightTeardownState {
        shadow_texture: Some(1),
        menu_light: Some(2),
        light_rendered_texture: Some(3),
        enabled_state: 7,
        scene_object: Some(4),
        camera: Some(5),
        light_node: Some(6),
        shadow_shader_accumulator: Some(7),
        shadow_data: Some(8),
        shadow_geometry: Some(9),
        multi_bound_nodes: SimpleArrayState { buffer: Some(10), storage: 5, size: 2 },
        shadow_light_data1: SimpleArrayState { buffer: None, storage: 0, size: 0 },
        shadow_light_data2: SimpleArrayState { buffer: Some(11), storage: 6, size: 3 },
    };
    teardown_shadow_light(
        &mut state,
        || log.borrow_mut().push("base"),
        |t| log.borrow_mut().push(if t == 3 { "release" } else { "bad" }),
        |b| log.borrow_mut().push(if b == 10 { "free10" } else if b == 11 { "free11" } else { "bad" }),
    );
    assert_eq!(*log.borrow(), vec!["base", "release", "free10", "free11"]);
    assert_eq!(state.enabled_state, 0);
    assert_eq!(state.light_rendered_texture, None);
    assert_eq!(state.multi_bound_nodes, SimpleArrayState::default());
    assert_eq!(state.shadow_light_data2, SimpleArrayState::default());
}

static CHAIN_CHILD: TypeChain = TypeChain { id: 77, parent: None };
static CHAIN_PARENT: TypeChain = TypeChain { id: 1, parent: Some(&CHAIN_CHILD) };

#[test]
fn add_geometry_paths() {
    let geometries = [
        GeometryItem { shader_type_chain: Some(&CHAIN_PARENT), property: Some(GeometryProperty { type_value: 4, flag_12: true }), bound: None },
        GeometryItem { shader_type_chain: Some(&CHAIN_PARENT), property: Some(GeometryProperty { type_value: 5, flag_12: true }), bound: Some(3) },
        GeometryItem { shader_type_chain: None, property: None, bound: None },
    ];
    // 一致経路: 反復位置があり、対象が後方にある場合は前へ移して処理する。
    let mut list = GeometryList { order: vec![0, 1], iter: Some(0) };
    let log = RefCell::new(Vec::new());
    add_geometry(&mut list, &geometries, 1, 77, |g, b| log.borrow_mut().push(("process", g, b)), |g| log.borrow_mut().push(("append", g, 0)));
    assert_eq!(list.order, vec![1, 0]);
    assert_eq!(*log.borrow(), vec![("process", 1, 3)]);
    // 不一致経路: 種別 4 はフラグが立っても処理して追加する。
    let mut list2 = GeometryList { order: vec![1], iter: None };
    let log2 = RefCell::new(Vec::new());
    add_geometry(&mut list2, &geometries, 0, 77, |g, b| log2.borrow_mut().push(("process", g, b)), |g| log2.borrow_mut().push(("append", g, 0)));
    assert_eq!(*log2.borrow(), vec![("process", 0, usize::MAX), ("append", 0, 0)]);
    // シェーダなしは無処理。
    let mut list3 = GeometryList::default();
    add_geometry(&mut list3, &geometries, 2, 77, |_, _| panic!("must not process"), |_| panic!("must not append"));
}

struct WalkMock {
    frustum: bool,
    distance: bool,
    added: Vec<usize>,
}

impl WalkSeams for WalkMock {
    fn test_sphere_frustum(&mut self, _bound: &WalkBound) -> bool { self.frustum }
    fn test_light_distance(&mut self, _bound: &WalkBound, _light: usize, _scale: f32) -> bool { self.distance }
    fn add_geometry(&mut self, object: usize) { self.added.push(object); }
}

fn walk_objects() -> Vec<WalkObject> {
    vec![
        WalkObject { flags: 0, is_node: true, children: vec![1, 2], has_geometry: false, world_bound: Some(WalkBound { center: [0.0; 3], radius: 1.0 }) },
        WalkObject { flags: 0, is_node: false, children: vec![], has_geometry: true, world_bound: Some(WalkBound { center: [0.0; 3], radius: 2.0 }) },
        WalkObject { flags: 1, is_node: false, children: vec![], has_geometry: true, world_bound: Some(WalkBound { center: [0.0; 3], radius: 2.0 }) },
    ]
}

#[test]
fn walk_recursion_and_dispatch() {
    let objects = walk_objects();
    let mut state = ShadowWalkState { skip_light_object: false, light_node: None, menu_light: 9, active_plane_mask: 0, default_bound: WalkBound::default() };
    let mut seams = WalkMock { frustum: true, distance: true, added: Vec::new() };
    // 追加対象走査: 子 1 は形状追加、子 2 は第 0 ビットで除外。
    add_shadow_object(&mut state, &objects, 0, &mut seams);
    assert_eq!(seams.added, vec![1]);
    // 距離テスト失敗で全体が止まる。
    let mut seams2 = WalkMock { frustum: true, distance: false, added: Vec::new() };
    add_shadow_object(&mut state, &objects, 0, &mut seams2);
    assert!(seams2.added.is_empty());
    // 対象追加: ノード＋バウンドありで追加対象走査へ振り分ける。
    let mut seams3 = WalkMock { frustum: true, distance: true, added: Vec::new() };
    add_object(&mut state, &objects, Some(0), &mut seams3);
    assert_eq!(seams3.added, vec![1]);
    // 処理対象走査: 光源ノード自身は飛ばす。
    state.light_node = Some(0);
    let mut seams4 = WalkMock { frustum: true, distance: true, added: Vec::new() };
    process_shadow_object(&mut state, &objects, 0, &mut seams4);
    assert!(seams4.added.is_empty());
}

struct PassMock {
    ops: Vec<&'static str>,
}

impl ShadowPassSeams for PassMock {
    fn begin_pass(&mut self, one: i32, p: i32) { assert_eq!((one, p), (1, 20)); self.ops.push("begin"); }
    fn get_color(&mut self, color: &mut [f32; 4]) { *color = [0.5; 4]; self.ops.push("get"); }
    fn set_color(&mut self, color: &[f32; 4]) { self.ops.push(if color == &[1.0; 4] { "set_white" } else { "set_prev" }); }
    fn texture_group(&mut self, _t: usize) -> usize { self.ops.push("group"); 4 }
    fn bind_render_target(&mut self, seven: u32, group: usize) { assert_eq!((seven, group), (7, 4)); self.ops.push("bind"); }
    fn render_with_accumulator(&mut self, _c: usize, _a: usize, _z: i32) { self.ops.push("render"); }
    fn dec_ref(&mut self, _o: usize) { self.ops.push("dec"); }
    fn set_from_camera(&mut self, _c: usize) { self.ops.push("setcam"); }
    fn renderer_view(&mut self) -> [[f32; 4]; 4] { let mut m = [[0.0; 4]; 4]; m[0][0] = 1.0; m }
    fn renderer_proj(&mut self) -> [[f32; 4]; 4] { [[2.0; 4]; 4] }
    fn matrix_multiply(&mut self, l: &[[f32; 4]; 4], _r: &[[f32; 4]; 4]) -> [[f32; 4]; 4] { self.ops.push("mul"); *l }
    fn finish_render(&mut self) { self.ops.push("finish"); }
    fn activate_pending_texture(&mut self) -> Option<usize> { self.ops.push("activate"); Some(8) }
    fn apply_image_space(&mut self, _t: Option<usize>, _r: Option<usize>) { self.ops.push("apply"); }
    fn release_texture(&mut self, _t: Option<usize>) { self.ops.push("release"); }
    fn debug_texture(&mut self, _t: usize) -> usize { self.ops.push("debugget"); 6 }
    fn add_debug_texture(&mut self, _t: usize) { self.ops.push("debugadd"); }
}

#[test]
fn shadow_pass_order() {
    let mut state = ShadowPassState {
        light_rendered_texture: Some(1),
        accumulator: Some(2),
        accumulator_target: Some(3),
        camera: Some(4),
        camera_rotate: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        menu_light_translate: [1.0, 2.0, 3.0],
        flag4: true,
        frustum_initialized: true,
        ..Default::default()
    };
    let mut seams = PassMock { ops: Vec::new() };
    run_shadow_pass(&mut state, [0.0; 4], true, 3, &mut seams);
    assert_eq!(seams.ops, vec!["begin", "get", "set_white", "group", "bind", "set_prev", "render", "dec", "dec", "setcam", "mul", "finish", "activate", "apply", "release", "debugget", "debugadd"]);
    assert_eq!(state.shadow_matrix2[3], [-3.0, -2.0, -1.0, 0.0]);
    assert!(!state.frustum_initialized);
    assert_eq!(state.context_accumulator, None);
}

struct UpdateMock {
    released: Vec<usize>,
}

impl ShadowUpdateSeams for UpdateMock {
    fn cull_with_shadow_camera(&mut self) -> bool { true }
    fn cube_face_visible(&mut self, _face: u16) -> bool { true }
    fn release_rendered_texture(&mut self, texture: usize) { self.released.push(texture); }
}

#[test]
fn shadow_update_fade_and_dirty() {
    let mut state = ShadowUpdateState {
        light_position: [3.0, 4.0, 0.0],
        light_radius: 1.0,
        camera_position: [0.0; 3],
        dimmer: 0.0,
        shadow: 0.0,
        fade_near: 2.0,
        fade_far: 6.0,
        param2: 1.0,
        time_step: 0.5,
        blend_divisor: 1.0,
        strip: vec![Some(StripGeometry { shader_type: Some(5), dirty: false }), Some(StripGeometry { shader_type: Some(12), dirty: false }), None],
        light_rendered_texture: Some(9),
        ..Default::default()
    };
    let mut seams = UpdateMock { released: Vec::new() };
    update_shadow_light(&mut state, &mut seams);
    // 距離 = 5 - 1 = 4。減衰 = 1 - (4-2)/(6-2) = 0.5。影は落とさないので 0 のまま。
    assert_eq!(state.dimmer, 0.5);
    assert_eq!(state.shadow, 0.0);
    assert_eq!(state.param1, 0.5);
    // 状態変化（減衰 0→0.5）で種別 5 のみ汚染。旧影係数が 0 で
    // テクスチャがあるため、状態変化ブロック内で解放される。
    assert!(state.strip[0].unwrap().dirty);
    assert!(!state.strip[1].unwrap().dirty);
    assert_eq!(seams.released, vec![9]);
    assert_eq!(state.light_rendered_texture, None);
}

#[test]
fn shadow_update_plane_cull() {
    let mut planes = [CullPlane::default(); 6];
    planes[0] = CullPlane { normal: [1.0, 0.0, 0.0], constant: 10.0 };
    let mut state = ShadowUpdateState {
        light_position: [0.0; 3],
        light_radius: 1.0,
        frustum_planes: planes,
        frustum_mask: 1,
        dimmer: 0.25,
        shadow: 0.75,
        ..Default::default()
    };
    let mut seams = UpdateMock { released: Vec::new() };
    update_shadow_light(&mut state, &mut seams);
    // 距離 = -10 <= -半径 なのでマスク 255。減衰計算は行われない。
    assert_eq!(state.cull_mask, 255);
    assert_eq!(state.enabled_state, 255);
    assert_eq!(state.dimmer, 0.25);
    assert_eq!(state.shadow, 0.75);
}

struct FacesMock {
    ops: Vec<&'static str>,
}

impl RenderFacesSeams for FacesMock {
    fn renderer_slot45(&mut self, _c: &[f32; 4]) { self.ops.push("s45"); }
    fn renderer_slot43(&mut self, _c: &[f32; 4]) { self.ops.push("s43"); }
    fn set_face_index(&mut self, _f: i32) { self.ops.push("face"); }
    fn bind_group(&mut self, _s: u32, _g: usize) { self.ops.push("bind"); }
    fn update_scene(&mut self) { self.ops.push("update"); }
    fn inc_ref(&mut self, _o: usize) { self.ops.push("inc"); }
    fn dec_ref(&mut self, _o: usize) { self.ops.push("dec"); }
    fn accumulator_register(&mut self, _t: usize) { self.ops.push("register"); }
    fn culling_setup_list(&mut self, _t: usize) { self.ops.push("setup"); }
    fn cull_scene_graph(&mut self, _t: usize, _s: usize) { self.ops.push("cull"); }
    fn render_accumulator(&mut self, _t: usize, _a: usize, _z: i32) { self.ops.push("render"); }
    fn prepare_water(&mut self, _z: u32, _o: f32) { self.ops.push("water"); }
    fn cull_water_scene(&mut self) { self.ops.push("watercull"); }
    fn finish_face(&mut self) { self.ops.push("finish"); }
}

#[test]
fn render_faces_scene_path() {
    let mut state = RenderFacesState {
        this_id: 1,
        cube_texture: Some(2),
        texture_group: 3,
        scene: Some(4),
        accumulator: Some(FaceAccumulator { ref_count: 1, finished_flag: false }),
        accumulator_id: 5,
        ..Default::default()
    };
    let mut seams = FacesMock { ops: Vec::new() };
    render_faces(&mut state, [0.0; 4], 0.25, 0, &mut seams);
    // 先頭に s45、末尾に s43、各面は face/bind/update/inc/register/setup/inc/cull/render/dec/finish。
    assert_eq!(seams.ops.first(), Some(&"s45"));
    assert_eq!(seams.ops.last(), Some(&"s43"));
    assert_eq!(seams.ops.iter().filter(|op| **op == "finish").count(), 6);
    assert_eq!(seams.ops.iter().filter(|op| **op == "render").count(), 6);
    assert!(state.accumulator.unwrap().finished_flag);
}

#[test]
fn render_faces_mode7_mask_skips() {
    let mut state = RenderFacesState {
        has_water: true,
        water_face_mask: 0b111111,
        water_cube_texture: Some(8),
        cube_texture: Some(2),
        ..Default::default()
    };
    let mut seams = FacesMock { ops: Vec::new() };
    render_faces(&mut state, [0.0; 4], 0.25, 7, &mut seams);
    // 全面マスクで覆われるため水面経路は一度も通らない。
    assert_eq!(seams.ops.iter().filter(|op| **op == "water").count(), 0);
    assert_eq!(seams.ops.iter().filter(|op| **op == "finish").count(), 6);
    assert_eq!(seams.ops.iter().filter(|op| **op == "s43").count(), 2);
}
