//! プレビュー系カメラ: 0069d980 / 0069c6f0 / 0069bde0。

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frustum {
    pub left: f32,
    pub right: f32,
    pub bottom: f32,
    pub top: f32,
    pub near: f32,
    pub far: f32,
    pub ratio: f32,
    pub ortho: bool,
}

/// 0069d980 / 0069c6f0 共通形: trig 値（sin / tan は呼び出し側 seam）に 0.75 を掛け、
/// 上下は aspect を掛ける。near/far 比も返す。
pub fn frustum_from_trig(trig: f32, aspect: f32, far: f32, near: f32) -> Frustum {
    Frustum {
        left: -trig * 0.75,
        right: trig * 0.75,
        bottom: -trig * aspect * 0.75,
        top: trig * aspect * 0.75,
        near,
        far,
        ratio: far / near,
        ortho: false,
    }
}

/// 0069bde0 の frustum: 0.75 倍も aspect も無く、上下左右とも同じ trig 値。
pub fn char_frustum_from_trig(trig: f32, far: f32, near: f32) -> Frustum {
    Frustum {
        left: -trig,
        right: trig,
        bottom: -trig,
        top: trig,
        near,
        far,
        ratio: far / near,
        ortho: false,
    }
}

/// 非ワイド画面では x スケールを 0.75 倍する（0069d980 / 0069c6f0 共通）。
pub fn scaled_translate_x(x: f32, wide_a: bool, wide_b: bool) -> f32 {
    if !wide_a && !wide_b {
        x * 0.75
    } else {
        x
    }
}

/// 角度換算: 度→ラジアン係数 × スケール（0069d980 / 0069c6f0 / 0069bde0 共通の定数列）。
/// 正典: 係数は double リテラルで積は double 計算され、代入時に float へ丸まる。
pub fn fov_angle(fov_deg: f32, scale: f32) -> f32 {
    ((fov_deg as f64 * 0.01745329238474369) * scale as f64) as f32
}

/// 0x0069bde0: キャラ表示セットアップの呼び出し順。unk28 が無ければ先行2件で戻る。
pub fn char_setup_events(unk28_set: bool, menu_node_present: bool) -> Vec<&'static str> {
    let mut ev = vec!["reset_state", "flag_off"];
    if !unk28_set {
        return ev;
    }
    ev.push("frustum_update");
    // 正典: メニューノードのカリング解除は対象が存在するときだけ
    if menu_node_present {
        ev.push("uncull_menu");
    }
    ev.extend([
        "show_menu",
        "attach_frustum",
        "be9c30",
        "set_state0",
        "f5b30",
        "flag400",
        "anim20",
        "anim23",
        "anim_0_1",
        "angle0",
        "save_position",
        "save_rotation",
        "save_head",
        "save_tile",
        "save_cull",
        "create_scene",
        "attach_scene",
        "load_light",
        "attach_root",
        "attach_light",
        "register_light",
        "rotate_scene_pi",
        "root_pos:0,-5,0",
        "root_rotation",
        "scene_update",
        "set_scene",
        "create_camera",
        "camera_port",
        "camera_scale1",
        "camera_look",
        "camera_ratio",
        "camera_frustum",
        "camera_update",
        "root_uncull",
        "angle:0.5235987901687622",
        "angle0_b3b0",
        "ba10",
    ]);
    ev
}

/// プレビューセットアップ共通の本体入力。
#[derive(Clone, Debug, Default)]
pub struct PreviewIn {
    pub now: u32,
    pub rand_mod: u32,
    pub rand_val: u32,
    /// モデル読み込みの成否とスケール絶対値
    pub model_loaded: bool,
    /// 半径×3 の登録の成否 (失敗時に点光源/フォールバック生成)
    pub register_ok: bool,
    pub geometry_is_node: bool,
}

/// 0x0069c6f0 本体 (種族・性別プレビューのセットアップ全体):
/// 時刻印と乱数印、矩形取得、モデル読み込みとスケール、ボタン/グロー
/// 8件の名前取得、回転行列の合成、カメラ生成と frustum、形状分岐、
/// プロパティ付与、登録失敗時の点光源生成一式、末尾呼び出し。
/// 共有ヘルパ (scaled_translate_x / frustum_from_trig / fov_angle) を使う。
pub fn race_preview_setup(inp: &PreviewIn) -> Vec<&'static str> {
    let mut ev = vec!["clear_unk158", "set_time_rand", "set_unk164", "get_rect", "store_rect"];
    if inp.model_loaded {
        ev.push("load_model");
    }
    // モデルスケールは読み込み有無によらず無条件に適用される
    ev.push("apply_scale_abs");
    // 画面オブジェクトの取得は形状分岐より前に行われる
    ev.push("get_screen_object");
    ev.push("call_699c10_0");
    ev.push("clear_flags_94_fc_104");
    for _ in 0..8 {
        ev.push("get_button_name");
    }
    ev.push("clear_150_154_a4");
    ev.push("compose_rotation");
    ev.push("set_model_translate");
    ev.push("model_update");
    ev.push("create_camera");
    ev.push("set_frustum");
    ev.push(if inp.geometry_is_node { "shape_via_node" } else { "shape_direct" });
    // 形状の無効化呼び出しと ZBuffer プロパティ付与は別の呼び出し
    ev.push("geometry_deactivate");
    ev.push("attach_zbuffer");
    if !inp.register_ok {
        ev.extend([
            "create_point_light", "attach_light_child", "light_counter_add3",
            "light_translate", "light_diffuse", "light_specular",
            "light_dimmer", "light_update", "register_light_fallback", "call_69b6e0",
        ]);
    }
    ev.push("call_69a4b0");
    ev
}

/// 0x0069d980 本体 (パワーメニュービューのセットアップ全体):
/// 印2件、ルート読み込み (無ければ生成して保持)、画面とボタンの
/// 名前取得と形状解決、回転合成、移動と更新、カメラ生成、形状への
/// プロパティ付与、保持対象の退避と移動、登録失敗時のフォールバック、
/// 印の解除、矩形取得。
pub fn power_menu_setup(inp: &PreviewIn, root_present: bool) -> Vec<&'static str> {
    let mut ev = vec!["set_unk048", "set_unk04c"];
    if root_present {
        ev.push("load_root");
    } else {
        ev.push("create_root");
        ev.push("store_root");
    }
    ev.extend([
        "get_screen_name", "resolve_geometry", "get_power_button_name", "resolve_button_shape",
        "compose_rotation_root", "set_translate", "update_root", "create_camera",
        "camera_port", "camera_rotation", "camera_lod", "camera_frustum",
        "process_geometry", "attach_geometry_props", "call_69a4b0",
        "save_translate", "move_far", "check_register",
    ]);
    if !inp.register_ok {
        ev.push("fallback_69d5b0");
    }
    // 登録結果によらず無条件に呼ばれる
    ev.push("call_699c10_0");
    ev.extend(["clear_unk094", "call_ad2840_8", "get_rect", "store_rect_c0"]);
    ev
}
