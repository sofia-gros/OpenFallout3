//! B054: GJK 系 (GSK) 距離計算・マニフォールド変換・箱同士衝突 (台帳 G031 後半)。
//! 一致基準は計算トレース。形状の支持点取得など未移植部分は名前付きシームとして明示する。

use glam::{Mat3, Vec3, Vec4};

/// 平面までの符号付き距離 (G031-100)。法線は三角形の辺から作り、向きを参照方向へ合わせる。
pub fn triangle_plane_distance(p: Vec4, v: &[Vec4; 3], q: Vec4) -> f32 {
    let e1 = v[2] - v[1];
    let e2 = v[0] - v[2];
    let mut out = e1.truncate().cross(e2.truncate());
    let inv = 1.0 / out.length();
    if Vec3::from(out).dot(q.truncate()) < 0.0 { out = -out; }
    out *= inv;
    let delta = p - v[0];
    delta.x * out.x + delta.y * out.y + delta.z * out.z
}

/// 次元ペアから最近接点と法線を求める (G031-106)。
/// 対応する次元組合せ (1x1 / 1x2 相当 / 三角形-点) を実装し、それ以外は
/// 前回法線をそのまま返すシーム分岐とする。法線の w には符号付き距離を入れる。
pub fn gsk_closest_point_normal(
    vertices_a: &[Vec4], vertices_b: &[Vec4], dim_a: i32, dim_b: i32, last_normal: Vec4,
) -> (Vec4, Vec4) {
    let sw = (dim_a << 3) | dim_b;
    match sw {
        0x09 => {
            let mut normal = vertices_a[0] - vertices_b[0];
            let dot = normal.truncate().dot(last_normal.truncate());
            let len_sq = normal.truncate().length_squared();
            let w = if dot * 1000.0 < len_sq {
                normal = last_normal;
                last_normal.truncate().dot(normal.truncate())
            } else {
                let len = normal.truncate().length();
                normal *= 1.0 / len;
                len
            };
            normal.w = w;
            (vertices_a[0], normal)
        }
        0x0a => {
            let diff = vertices_a[0] - vertices_b[0];
            let mut normal = last_normal;
            normal.w = diff.truncate().dot(normal.truncate());
            (vertices_a[0], normal)
        }
        0x11 => {
            let diff = vertices_b[0] - vertices_a[0];
            let normal_base = last_normal;
            let d = diff.truncate().dot(normal_base.truncate());
            let mut point = vertices_b[0];
            point -= normal_base * d;
            let mut normal = normal_base;
            normal.w = -d;
            (point, normal)
        }
        0x19 | 0x0b => {
            let (tri, pt) = if sw == 0x19 { (vertices_a, vertices_b) } else { (vertices_b, vertices_a) };
            let e1 = tri[2] - tri[1];
            let e0 = tri[0] - tri[2];
            let mut normal = Vec4::from((e1.truncate().cross(e0.truncate()), 0.0));
            let len_sq = normal.truncate().length_squared();
            let inv = if len_sq != 0.0 { 1.0 / len_sq.sqrt() } else { 0.0 };
            if normal.truncate().dot(last_normal.truncate()) < 0.0 { normal = -normal; }
            normal *= inv;
            let diff = pt[0] - tri[0];
            let d = diff.truncate().dot(normal.truncate());
            let mut point = pt[0];
            if sw == 0x0b { normal.w = d; } else { point -= normal * d; normal.w = -d; }
            (point, normal)
        }
        _ => (vertices_a[0], last_normal),
    }
}

/// GSK 状態: 単純形の頂点集合と次元、特徴変化フラグ。
#[derive(Clone)]
pub struct GskState {
    pub vertices_a: [Vec4; 4],
    pub vertices_b_in_a: [Vec4; 4],
    pub dim_a: usize,
    pub dim_b: usize,
    pub max_dim_a: usize,
    pub max_dim_b: usize,
    pub feature_change: u32,
    pub do_not_handle_penetration: bool,
    pub support: Vec4,
    pub support_state: u8,
}
impl Default for GskState {
    fn default() -> Self {
        Self { vertices_a: [Vec4::ZERO; 4], vertices_b_in_a: [Vec4::ZERO; 4], dim_a: 0, dim_b: 0,
            max_dim_a: 4, max_dim_b: 4, feature_change: 0, do_not_handle_penetration: false,
            support: Vec4::ZERO, support_state: 0 }
    }
}

/// GSK 終了状態。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GskStatus { Penetrating, Separated, Undetermined }

/// GSK 本体ループ (G031-112)。次元削減・支持点取得・侵入処理はシーム。
/// 終了条件の計算 (許容誤差の倍化、距離と支持長さの比較) はトレース通り着地させる。
pub fn gsk_get_closest_points(
    state: &mut GskState,
    mut reduce_dimension: impl FnMut(&mut GskState) -> bool,
    mut get_support_a: impl FnMut(&mut GskState) -> bool,
    mut get_support_b: impl FnMut(&mut GskState) -> bool,
    mut handle_penetration: impl FnMut(&mut GskState),
) -> GskStatus {
    let mut loop_counter = 0u32;
    let mut termination_eps_squared = 1e-10f32;
    loop {
        loop_counter += 1;
        termination_eps_squared *= 2.0;
        let dim = state.dim_a + state.dim_b;
        let result_ok = reduce_dimension(state);
        let support_length_squared = state.support.truncate().length_squared();
        state.feature_change |= (state.dim_a + state.dim_b).abs_diff(dim) as u32;
        let diff = state.vertices_a[0] - state.vertices_b_in_a[0];
        let dist_unscaled = diff.truncate().dot(state.support.truncate());
        if !result_ok
            || dist_unscaled * dist_unscaled.abs() <= termination_eps_squared * support_length_squared
            || support_length_squared < termination_eps_squared
        {
            if !state.do_not_handle_penetration {
                handle_penetration(state);
                return GskStatus::Undetermined;
            }
            if state.dim_a + state.dim_b > 4 {
                if state.dim_a > state.dim_b { state.dim_a = 3; state.dim_b = 1; }
                else { state.dim_a = 1; state.dim_b = 3; }
            }
            return GskStatus::Penetrating;
        }
        let eps = termination_eps_squared * support_length_squared;
        let _ = eps;
        if loop_counter & 1 == 1 {
            if state.dim_a != state.max_dim_a && state.support_state != 1 && get_support_a(state) {
                state.dim_a += 1;
                state.feature_change = 1;
                continue;
            }
        }
        if state.dim_b != state.max_dim_b && state.support_state != 2 && get_support_b(state) {
            state.dim_b += 1;
            state.feature_change = 1;
            continue;
        }
        return GskStatus::Separated;
    }
}

/// 拡張 GSK エージェント入口 (G031-115)。キャッシュ読みと GSK 本体はシーム、
/// 法線のワールド変換と距離・接触点の補正はトレース通り着地させる。
pub struct ExtendedGskOutput {
    pub normal_in_a: Vec4,
    pub normal_in_world: Vec4,
    pub distance: f32,
    pub point_a_in_a: Vec4,
    pub point_b_in_b: Vec4,
}
pub fn extended_gsk_process(
    motion_a_cols: [Vec3; 3],
    rel_translation: Vec3,
    rel_cols: [Vec3; 3],
    radius_a: f32,
    radius_b: f32,
    tolerance: f32,
    cache_counts: (usize, usize, u8),
    mut run_gsk: impl FnMut(&mut GskState) -> (GskStatus, Vec4),
    mut write_cache: impl FnMut(&GskState),
    initial_output: ExtendedGskOutput,
) -> ExtendedGskOutput {
    let (count_b, count_a, flags) = (cache_counts.0, cache_counts.1, cache_counts.2);
    let mut gsk = GskState { dim_b: count_b, dim_a: count_a, max_dim_a: (flags & 0xf) as usize,
        max_dim_b: (flags >> 4) as usize, feature_change: 0, do_not_handle_penetration: false, ..Default::default() };
    let (_status, separating_normal) = run_gsk(&mut gsk);
    if gsk.feature_change != 0 { write_cache(&gsk); }
    let mut output = initial_output;
    let n = output.normal_in_a;
    output.normal_in_world = Vec4::new(
        motion_a_cols[0].x * n.x + motion_a_cols[1].x * n.y + motion_a_cols[2].x * n.z,
        motion_a_cols[0].y * n.x + motion_a_cols[1].y * n.y + motion_a_cols[2].y * n.z,
        motion_a_cols[0].z * n.x + motion_a_cols[1].z * n.y + motion_a_cols[2].z * n.z, 0.0);
    let mut dist = output.distance - radius_a - radius_b;
    output.distance = dist;
    if dist < tolerance {
        output.point_a_in_a -= output.normal_in_a * radius_a;
        let sep = output.point_a_in_a + output.normal_in_a * (-dist);
        let d = sep.truncate() - rel_translation;
        output.point_b_in_b = Vec4::new(
            rel_cols[0].x * d.x + rel_cols[0].y * d.y + rel_cols[0].z * d.z,
            rel_cols[1].x * d.x + rel_cols[1].y * d.y + rel_cols[1].z * d.z,
            rel_cols[2].x * d.x + rel_cols[2].y * d.y + rel_cols[2].z * d.z, sep.w);
        dist = output.distance;
        let _ = dist;
    }
    let _ = separating_normal;
    output
}

/// 特徴の次元ペアから変換種別を選ぶ (G031-123)。戻り値は変換結果コード。
pub fn gsk_manifold_convert_feature(dim_a: i32, dim_b: i32, mut convert: impl FnMut(u8) -> i32) -> i32 {
    match dim_a * 4 + dim_b {
        0 => 1,
        5 => convert(0),
        6 => convert(1),
        7 => convert(2),
        9 => convert(3),
        10 => convert(4),
        13 => convert(5),
        _ => 1,
    }
}

/// マニフォールドの特徴を接触点列へ変換する (G031-124)。
/// 変換に失敗した特徴は末尾と入れ替えて除去し、識別子があれば接触管理へ削除を通知する。
pub struct ManifoldFeature { pub dim_a: i32, pub dim_b: i32, pub id: u16 }
pub struct ConvertedFeature { pub normal: Vec4, pub a_minus_b: Vec4, pub point_on_a: Vec4 }
pub fn gsk_manifold_to_contact_points(
    features: &mut Vec<ManifoldFeature>,
    first_point_index: usize,
    radius_a: f32, radius_b: f32, keep_contact: f32,
    mut convert: impl FnMut(&ManifoldFeature) -> Option<ConvertedFeature>,
    mut remove_contact: impl FnMut(u16),
    mut commit_point: impl FnMut(Vec4, Vec4, f32, u16),
) -> usize {
    let old_num = features.len();
    let mut num_points = old_num;
    let mut i = first_point_index;
    while i < num_points {
        let converted = convert(&features[i]);
        let mut kept = false;
        if let Some(c) = converted {
            let mut dist = c.normal.truncate().dot(c.a_minus_b.truncate());
            let dist_a = radius_b - dist;
            dist -= radius_a + radius_b;
            if dist < keep_contact {
                let position = c.point_on_a + c.normal * dist_a;
                commit_point(position, c.normal, dist, features[i].id);
                kept = true;
            }
        }
        if kept { i += 1; continue; }
        if features[i].id != 0xffff { remove_contact(features[i].id); }
        num_points -= 1;
        features.swap(i, num_points);
    }
    features.truncate(num_points);
    let _ = old_num;
    num_points
}

/// 箱同士の分離軸検査の結果。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BoxBoxResult { Success, Failure }

/// 箱同士衝突検出 (G031-136)。面軸 2 組の検査はトレース通り着地させ、
/// 辺同士の軸検査は edge_test シームへ委ねる。
pub fn box_box_check_intersection(
    abs_rot_cols: [Vec3; 3],
    radius_a: Vec3, radius_b: Vec3,
    d_in_a: Vec3, d_in_b: Vec3,
    tolerance: Vec4,
    sep_dist: &mut [Vec4; 5],
    mut edge_test: impl FnMut(&mut [Vec4; 5]) -> BoxBoxResult,
) -> BoxBoxResult {
    // A の面法線方向: 回転した B の幅と A の半径から分離量を求める。
    let width_a = Vec3::new(
        abs_rot_cols[0].dot(radius_b), abs_rot_cols[1].dot(radius_b), abs_rot_cols[2].dot(radius_b));
    // 注: 原典は回転行列の各列の絶対値と半径のドットで幅を作る。
    let proj_a = d_in_a.abs() - (width_a + radius_a);
    if proj_a.x > tolerance.x || proj_a.y > tolerance.y || proj_a.z > tolerance.z {
        return BoxBoxResult::Failure;
    }
    sep_dist[0] = Vec4::from((proj_a, 0.0));
    let width_b = Vec3::new(
        abs_rot_cols[0].x * radius_a.x + abs_rot_cols[1].x * radius_a.y + abs_rot_cols[2].x * radius_a.z,
        abs_rot_cols[0].y * radius_a.x + abs_rot_cols[1].y * radius_a.y + abs_rot_cols[2].y * radius_a.z,
        abs_rot_cols[0].z * radius_a.x + abs_rot_cols[1].z * radius_a.y + abs_rot_cols[2].z * radius_a.z);
    let proj_b = d_in_b.abs() - (width_b + radius_b);
    if proj_b.x > tolerance.x || proj_b.y > tolerance.y || proj_b.z > tolerance.z {
        return BoxBoxResult::Failure;
    }
    sep_dist[1] = Vec4::from((proj_b, 0.0));
    edge_test(sep_dist)
}

/// マニフォールドへ辺-辺の追加点を条件付きで加える (G031-138)。
pub fn box_box_add_additional_edge(
    in_manifold: bool,
    is_valid: bool,
    distance: f32,
    closest_point_dist: f32,
    mut add_point: impl FnMut(),
) {
    if !in_manifold && is_valid && distance >= closest_point_dist * 0.999 {
        add_point();
    }
}

/// 辺同士の特徴から 4 通りの符号反転バリエーションを追加する (G031-139)。
/// 小端エンディアン側の軸シフト (X=3, Y=2, Z=1) を使う。
pub fn box_box_add_additional_edges(
    base_feature_a: u32, base_feature_b: u32,
    next_vert_a: i32, next_vert_b: i32,
    mut add_helper: impl FnMut(u32, u32),
) {
    fn shift(next_vert: i32) -> u32 { match next_vert { 0 => 3, 1 => 2, _ => 1 } }
    let (mut fa, mut fb) = (base_feature_a, base_feature_b);
    add_helper(fa, fb);
    let sign_flip_a = 1u32 << (shift(next_vert_a) + 4);
    let sign_flip_b = 1u32 << (shift(next_vert_b) + 4);
    fa ^= sign_flip_a;
    add_helper(fa, fb);
    fb ^= sign_flip_b;
    add_helper(fa, fb);
    fa ^= sign_flip_a;
    add_helper(fa, fb);
}

/// 最も分離量の大きい特徴を探す走査 (G031-140 の中核)。
/// 検証データ生成はシームとし、走査と比較はトレース通り着地させる。
pub fn box_box_best_sep_feature(sep_dist: &[Vec4; 5]) -> (i32, f32) {
    let mut sep_feature = 0i32;
    let mut best_dist = sep_dist[0].x;
    for i in 0..5 {
        if sep_dist[i].x > best_dist { sep_feature = (i << 2) as i32; best_dist = sep_dist[i].x; }
        if sep_dist[i].y > best_dist { sep_feature = (i << 2) as i32 + 1; best_dist = sep_dist[i].y; }
        if sep_dist[i].z > best_dist { sep_feature = (i << 2) as i32 + 2; best_dist = sep_dist[i].z; }
    }
    (sep_feature, best_dist)
}

/// 特徴種別の分類: 0..=2 面A、3..=5 面B 相当 (sepFeature と定数境界の比較に対応)。
pub fn box_box_feature_kind(sep_feature: i32) -> u8 {
    if sep_feature <= 2 { 0 } else if sep_feature <= 5 { 1 } else { 2 }
}

/// 箱マニフォールドの更新ドライバ (G031-142)。各段はシーム、制御フローはトレース通り。
pub fn box_box_refresh_manifold(
    num_points: usize,
    point_distances: &[f32],
    tolerance0: f32,
    is_complete: bool,
    mut query_normal_consistency: impl FnMut() -> bool,
    mut check_intersection: impl FnMut(Vec4) -> BoxBoxResult,
    mut find_closest: impl FnMut() -> i32,
    mut calc_normal: impl FnMut(i32, bool),
    mut normal_initialized_and_consistent: impl FnMut() -> bool,
    mut add_point: impl FnMut() -> BoxBoxResult,
    mut find_additional: impl FnMut(),
) {
    let request_normal = query_normal_consistency();
    if !request_normal && is_complete { return; }
    let points_available = if num_points > 0 {
        let mut min_dist = point_distances[point_distances.len() - 1];
        for i in (0..num_points - 1).rev() {
            min_dist = min_dist.min(point_distances[i]);
        }
        min_dist -= tolerance0 * 0.05;
        check_intersection(Vec4::splat(min_dist))
    } else {
        check_intersection(Vec4::splat(tolerance0))
    };
    if points_available == BoxBoxResult::Success {
        let valid = find_closest();
        if request_normal && valid != 0 {
            calc_normal(valid, valid == 1);
            if normal_initialized_and_consistent() {}
        }
        if valid == 1 && add_point() == BoxBoxResult::Success {
            find_additional();
        }
    }
}

/// GSK レイキャストの反復中核 (G031-110)。支持点取得はシーム、
/// ループ終了条件 (距離二乗と (半径+eps) 二乗の比較) はトレース通り。
pub fn gsk_raycast_loop(
    radius_a: f32, radius_b: Option<f32>,
    mut get_support: impl FnMut(Vec4) -> Vec4,
    initial_support: Vec4,
) -> (f32, usize) {
    let eps = 0.001f32;
    let radius_ab = match radius_b { Some(rb) => radius_a + rb, None => radius_a };
    let radius_eps_sq = (radius_ab + eps) * (radius_ab + eps);
    let mut support = initial_support;
    let mut dist = 1e7f32;
    let mut loop_count = 0usize;
    while dist * dist > radius_eps_sq {
        loop_count += 1;
        let vertex = get_support(support);
        dist = vertex.truncate().length();
        support = vertex;
        if loop_count > 1024 { break; }
    }
    (dist, loop_count)
}
