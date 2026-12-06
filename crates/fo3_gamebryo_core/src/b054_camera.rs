//! B054: カメラ (台帳 G067)。一致基準は計算トレース。
//! 基底クラスの処理やレンダラ参照など未移植部分は名前付きシームとして明示する。

use glam::{Mat3, Vec3};

/// 視錐台: 左右上下の境界、近遠平面、正射影フラグ。
#[derive(Clone, Copy, Default, PartialEq)]
pub struct CameraFrustum {
    pub left: f32, pub right: f32, pub top: f32, pub bottom: f32,
    pub near: f32, pub far: f32, pub orthographic: bool,
}

/// 表示ポート矩形 (U/V の最小最大)。
#[derive(Clone, Copy, Default, PartialEq)]
pub struct CameraPort { pub min_u: f32, pub max_u: f32, pub min_v: f32, pub max_v: f32 }

/// カメラ本体: ワールド変換、視錐台、ポート、ワールド→カメラ行列を持つ。
#[derive(Clone, Copy)]
pub struct CameraState {
    pub world_translation: Vec3,
    /// 列 0 = 前方、列 1 = 上、列 2 = 右。
    pub world_rotation: Mat3,
    pub view_frustum: CameraFrustum,
    pub port: CameraPort,
    pub min_near_plane_dist: f32,
    pub max_far_near_ratio: f32,
    pub trailing_value: f32,
    pub world_to_camera: [[f32; 4]; 4],
    pub world_bound: Option<(Vec3, f32)>,
}
impl Default for CameraState {
    fn default() -> Self {
        Self { world_translation: Vec3::ZERO, world_rotation: Mat3::IDENTITY,
            view_frustum: CameraFrustum::default(), port: CameraPort::default(),
            min_near_plane_dist: 0.1, max_far_near_ratio: 1.0, trailing_value: 1.0,
            world_to_camera: [[0.0; 4]; 4], world_bound: None }
    }
}

/// 既定値でカメラを構築する (G067-229)。
pub fn new_camera(default_max_far_near_ratio: f32) -> CameraState {
    let mut cam = CameraState {
        view_frustum: CameraFrustum { orthographic: false, near: 1.0, far: 2.0,
            top: 0.5, bottom: -0.5, left: -0.5, right: 0.5 },
        min_near_plane_dist: 0.1,
        max_far_near_ratio: default_max_far_near_ratio,
        port: CameraPort { min_v: 1.0, max_u: 1.0, max_v: 0.0, min_u: 0.0 },
        trailing_value: 1.0,
        ..Default::default()
    };
    update_world_frustum(&mut cam);
    cam
}

/// ワールド視錐台の再計算シーム (G067-213 の後段 / 229 の構築後段)。
/// 基底のワールドデータ更新後に呼ばれる。
pub fn update_world_frustum(cam: &mut CameraState) {
    update_world_to_camera(cam);
}

/// ワールドデータ更新 (G067-213): 基底更新シームの後にワールド視錐台を更新する。
pub fn camera_update_world_data(cam: &mut CameraState, base_update: impl FnOnce(&mut CameraState)) {
    base_update(cam);
    update_world_frustum(cam);
}

/// 視錐台を設定する (G067-215)。近平面は far/比率 と最小近距離で下限を掛ける。
pub fn update_view_frustum(cam: &mut CameraState, frustum: &CameraFrustum) {
    cam.view_frustum.near = frustum.near;
    let minimum_near = frustum.far / cam.max_far_near_ratio;
    if cam.view_frustum.near < minimum_near { cam.view_frustum.near = minimum_near; }
    if cam.view_frustum.near < cam.min_near_plane_dist { cam.view_frustum.near = cam.min_near_plane_dist; }
    cam.view_frustum.left = frustum.left;
    cam.view_frustum.right = frustum.right;
    cam.view_frustum.top = frustum.top;
    cam.view_frustum.bottom = frustum.bottom;
    cam.view_frustum.far = frustum.far;
    cam.view_frustum.orthographic = frustum.orthographic;
}

fn row_dot(m: &[[f32; 4]; 4], row: usize, p: Vec3) -> f32 {
    p.x * m[row][0] + p.y * m[row][1] + p.z * m[row][2] + m[row][3]
}

/// 点を画面へ射影する (G067-216、符号付き W)。
pub fn project_to_screen(cam: &CameraState, pt: Vec3, zero_tolerance: f32) -> Option<(f32, f32)> {
    let w = row_dot(&cam.world_to_camera, 3, pt);
    if w > zero_tolerance {
        let inv_w = 1.0 / w;
        let mut bx = row_dot(&cam.world_to_camera, 0, pt) * inv_w;
        let mut by = row_dot(&cam.world_to_camera, 1, pt) * inv_w;
        if (-1.0..=1.0).contains(&bx) && (-1.0..=1.0).contains(&by) {
            bx = (cam.port.max_u - cam.port.min_u) * 0.5 * bx;
            by = (cam.port.min_v - cam.port.max_v) * 0.5 * by;
            bx += (cam.port.max_u + cam.port.min_u) * 0.5;
            by += (cam.port.max_v + cam.port.min_v) * 0.5;
            return Some((bx, by));
        }
    }
    None
}

/// 点を画面へ射影する (G067-217、W は絶対値、Z も返す)。
pub fn project_point_to_screen(cam: &CameraState, pt: Vec3, zero_tolerance: f32) -> Option<(f32, f32, f32)> {
    let w = row_dot(&cam.world_to_camera, 3, pt).abs();
    if w > zero_tolerance {
        let inv_w = 1.0 / w;
        let mut bx = row_dot(&cam.world_to_camera, 0, pt) * inv_w;
        let mut by = row_dot(&cam.world_to_camera, 1, pt) * inv_w;
        bx *= (cam.port.max_u - cam.port.min_u) * 0.5;
        by *= (cam.port.min_v - cam.port.max_v) * 0.5;
        bx += (cam.port.max_u + cam.port.min_u) * 0.5;
        by += (cam.port.max_v + cam.port.min_v) * 0.5;
        let bz = row_dot(&cam.world_to_camera, 2, pt) * inv_w;
        return Some((bx, by, bz));
    }
    None
}

/// カメラ同士の等価判定 (G067-218)。基底判定シームと全フィールド比較。
pub fn camera_is_equal(base_equal: bool, a: &CameraState, b: &CameraState) -> bool {
    base_equal
        && a.view_frustum.left == b.view_frustum.left
        && a.view_frustum.right == b.view_frustum.right
        && a.view_frustum.top == b.view_frustum.top
        && a.view_frustum.bottom == b.view_frustum.bottom
        && a.view_frustum.near == b.view_frustum.near
        && a.view_frustum.far == b.view_frustum.far
        && a.port.min_u == b.port.min_u && a.port.max_u == b.port.max_u
        && a.port.min_v == b.port.min_v && a.port.max_v == b.port.max_v
        && a.trailing_value == b.trailing_value
}

/// 境界に合わせて近遠平面を調整する (G067-220)。
pub fn camera_adjust_frustum_to_bound(cam: &mut CameraState, bound_center: Vec3, bound_radius: f32) -> bool {
    let w_dir = cam.world_rotation.x_axis;
    let diff = bound_center - cam.world_translation;
    let projection = diff.dot(w_dir);
    let mut near = projection - bound_radius;
    let far = projection + bound_radius;
    if far <= 0.0 { return false; }
    let minimum = far / cam.max_far_near_ratio;
    if near < minimum { near = minimum; }
    if near < cam.min_near_plane_dist { near = cam.min_near_plane_dist; }
    cam.view_frustum.near = near;
    cam.view_frustum.far = far;
    true
}

/// 注視点へ向ける (G067-221)。距離・直交性の下限を満たさなければ失敗する。
pub fn camera_look_at(cam: &mut CameraState, point: Vec3, world_up: Vec3,
    parent_rotation: Option<Mat3>) -> bool {
    let mut dir = cam.world_translation - point;
    if dir.length_squared() < 1e-10 { return false; }
    dir = dir.normalize();
    let right = world_up.cross(dir);
    if right.length_squared() < 0.5 { return false; }
    let up = dir.cross(right);
    if up.length_squared() < 0.5 { return false; }
    let mut rot = Mat3::from_cols(-dir, up, right);
    if let Some(parent) = parent_rotation { rot = parent * rot; }
    cam.world_rotation = rot;
    true
}

/// 画面点からレイを作る (G067-223 相当の ScreenPointToRay、G067-222)。
/// 戻り値: (原点, 方向)。方向は正規化する。
pub fn screen_point_to_ray(cam: &CameraState, x: f32, y: f32) -> (Vec3, Vec3) {
    let dir_col = cam.world_rotation.x_axis;
    let up_col = cam.world_rotation.y_axis;
    let right_col = cam.world_rotation.z_axis;
    if cam.view_frustum.orthographic {
        let direction = dir_col.normalize();
        let origin = cam.world_translation + right_col * x + up_col * y;
        (origin, direction)
    } else {
        let direction = (dir_col + right_col * x + up_col * y).normalize();
        (cam.world_translation, direction)
    }
}

/// ワールド境界を更新する (G067-223)。境界が無ければ原点・半径 0 で作り、中心を移動する。
pub fn camera_update_world_bound(cam: &mut CameraState) {
    if cam.world_bound.is_none() { cam.world_bound = Some((Vec3::ZERO, 0.0)); }
    if let Some(bound) = &mut cam.world_bound { bound.0 = cam.world_translation; }
}

/// ワールド→カメラ行列を構築する (G067-224)。正射影／透視で分岐する。
pub fn update_world_to_camera(cam: &mut CameraState) {
    let dir = cam.world_rotation.x_axis;
    let loc = cam.world_translation;
    let up = cam.world_rotation.y_axis;
    let right = cam.world_rotation.z_axis;
    let f_right_dot = -loc.dot(right);
    let f_up_dot = -loc.dot(up);
    let f_dir_dot = -loc.dot(dir);
    let f = &cam.view_frustum;
    let f_rpl = f.right + f.left;
    let f_bpt = f.bottom + f.top;
    let inv_rml = 1.0 / (f.right - f.left);
    let inv_tmb = 1.0 / (f.top - f.bottom);
    let inv_fmn = 1.0 / (f.far - f.near);
    let m = &mut cam.world_to_camera;
    if f.orthographic {
        let f2_rml = 2.0 * inv_rml;
        let f2_tmb = 2.0 * inv_tmb;
        m[0] = [right.x * f2_rml, right.y * f2_rml, right.z * f2_rml, f_rpl * inv_rml + f_right_dot * f2_rml];
        m[1] = [up.x * f2_tmb, up.y * f2_tmb, up.z * f2_tmb, f_bpt * inv_tmb + f_up_dot * f2_tmb];
        m[2] = [dir.x * inv_fmn, dir.y * inv_fmn, dir.z * inv_fmn, f_dir_dot * inv_fmn - f.near * inv_fmn];
        m[3] = [0.0, 0.0, 0.0, 1.0];
    } else {
        let f2_rml = 2.0 * inv_rml;
        let fa = -f_rpl * inv_rml;
        let f2_tmb = 2.0 * inv_tmb;
        let fb = -f_bpt * inv_tmb;
        let ff = f.far * inv_fmn;
        let r0 = fa * dir + f2_rml * right;
        let r1 = fb * dir + f2_tmb * up;
        let r2 = ff * dir;
        m[0] = [r0.x, r0.y, r0.z, fa * f_dir_dot + f2_rml * f_right_dot];
        m[1] = [r1.x, r1.y, r1.z, fb * f_dir_dot + f2_tmb * f_up_dot];
        m[2] = [r2.x, r2.y, r2.z, ff * f_dir_dot - f.near * ff];
        m[3] = [dir.x, dir.y, dir.z, f_dir_dot];
    }
}

/// カメラを複写する (G067-225)。基底複写シームの後に行列・変換・視錐台・ポート等を写す。
pub fn copy_camera(dst: &mut CameraState, src: &CameraState, base_copy: impl FnOnce(&mut CameraState)) {
    base_copy(dst);
    dst.world_to_camera = src.world_to_camera;
    dst.world_translation = src.world_translation;
    dst.view_frustum = src.view_frustum;
    dst.port = src.port;
    dst.min_near_plane_dist = src.min_near_plane_dist;
    dst.max_far_near_ratio = src.max_far_near_ratio;
    dst.trailing_value = src.trailing_value;
}

/// ポート矩形の文字列化 (G067-226)。書式はトレースの書式文字列通り。
pub fn rect_to_string(prefix: &str, port: &CameraPort) -> String {
    format!("{} = (L={},R={},T={},B={})", prefix, port.min_u, port.max_u, port.min_v, port.max_v)
}

/// 画面座標からレイへ変換する (G067-227)。レンダラでの座標変換はシーム。
pub fn map_screen_to_ray(cam: &CameraState, screen_x: i32, screen_y: i32,
    mut map_coordinates: impl FnMut(i32, i32) -> Option<(f32, f32)>) -> Option<(Vec3, Vec3)> {
    let (mapped_x, mapped_y) = map_coordinates(screen_x, screen_y)?;
    if mapped_x > cam.port.max_u || mapped_x < cam.port.min_u
        || mapped_y > cam.port.min_v || mapped_y < cam.port.max_v {
        return None;
    }
    let fx = cam.view_frustum.left + (cam.view_frustum.right - cam.view_frustum.left)
        * ((mapped_x - cam.port.min_u) / (cam.port.max_u - cam.port.min_u));
    let fy = cam.view_frustum.bottom + (cam.view_frustum.top - cam.view_frustum.bottom)
        * ((mapped_y - cam.port.max_v) / (cam.port.min_v - cam.port.max_v));
    Some(screen_point_to_ray(cam, fx, fy))
}

/// リンク処理 (G067-228)。バージョン帯ごとに読み捨てる個数を数える。
/// 戻り値: (旧シーンとして消費した数, 第2群の数, 第3群の数)。
pub fn camera_link_object_counts(nif_version: u32, counts: [u32; 3]) -> (u32, u32, u32) {
    let first = 1 + counts[0];
    let mut second = 0;
    let mut third = 0;
    if nif_version >= 0x0401_0004 {
        second = counts[1];
        if (0x0a00_0107..0x0a00_010f).contains(&nif_version) { third = counts[2]; }
    }
    (first, second, third)
}

/// 複製オブジェクト生成 (G067-230): 既定構築してから複写する。
pub fn create_camera_clone(src: &CameraState, ratio: f32) -> CameraState {
    let mut obj = new_camera(ratio);
    copy_camera(&mut obj, src, |_| {});
    obj
}

/// ビューア文字列群 (G067-234)。基底文字列シームの後に 8 件を追加する。
pub fn camera_viewer_strings(cam: &CameraState, base: Vec<String>) -> Vec<String> {
    let mut out = base;
    out.push("NiCamera".to_string());
    out.push(format!("m_kViewFrustum = (L={},R={},T={},B={},N={},F={})",
        cam.view_frustum.left, cam.view_frustum.right, cam.view_frustum.top,
        cam.view_frustum.bottom, cam.view_frustum.near, cam.view_frustum.far));
    out.push(rect_to_string("m_kPort", &cam.port));
    out.push(format!("m_kWorldDir = {}", cam.world_rotation.x_axis));
    out.push(format!("m_kWorldUp = {}", cam.world_rotation.y_axis));
    out.push(format!("m_kWorldRight = {}", cam.world_rotation.z_axis));
    out.push(format!("m_fMinNearPlaneDist = {}", cam.min_near_plane_dist));
    out.push(format!("m_fMaxFarNearRatio = {}", cam.max_far_near_ratio));
    out
}
