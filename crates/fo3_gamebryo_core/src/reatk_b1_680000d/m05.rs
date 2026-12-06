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
pub fn fov_angle(fov_deg: f32, scale: f32) -> f32 {
    (fov_deg * 0.01745329238474369) * scale
}

/// 0x0069bde0: キャラ表示セットアップの呼び出し順。unk28 が無ければ先行2件で戻る。
pub fn char_setup_events(unk28_set: bool) -> Vec<&'static str> {
    let mut ev = vec!["reset_state", "flag_off"];
    if !unk28_set {
        return ev;
    }
    ev.extend([
        "frustum_update",
        "uncull_menu",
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
