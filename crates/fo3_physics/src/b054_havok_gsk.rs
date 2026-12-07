//! B054: GJK 系 (GSK) 距離計算・マニフォールド変換 (台帳 G031 後半)。
//! 一致基準は計算トレース。形状の支持点取得など別 VA の呼び出しは名前付きシームとして明示する。
//! VV-02 検証で正典本文と要素単位で再照合し、不一致箇所を正典トレース通りに修正した。

use glam::{Mat3, Vec3, Vec4};

/// 長さの逆数: 二乗長が 0 のとき 0 を返す (正典 invLength の要素)。
fn inv_length(v: Vec3) -> f32 {
    let sq = v.length_squared();
    if sq != 0.0 { 1.0 / sq.sqrt() } else { 0.0 }
}

/// 0 でない場合のみ正規化する (正典 normalize3 の要素: 零ベクトルは零のまま)。
fn normalize3_guarded(v: Vec4) -> Vec4 {
    let sq = v.truncate().length_squared();
    if sq != 0.0 { v * (1.0 / sq.sqrt()) } else { v }
}

/// 平面までの符号付き距離 (G031-00a2ea30)。法線は三角形の辺から作り、向きを参照方向へ合わせる。
pub fn triangle_plane_distance(p: Vec4, v: &[Vec4; 3], q: Vec4) -> f32 {
    let e1 = v[2] - v[1];
    let e2 = v[0] - v[2];
    let mut out = e1.truncate().cross(e2.truncate());
    let inv = inv_length(out);
    if out.dot(q.truncate()) < 0.0 { out = -out; }
    out *= inv;
    let delta = p - v[0];
    delta.x * out.x + delta.y * out.y + delta.z * out.z
}

/// 線分同士の最近接結果 (別 VA の最近接線分関数の戻り値モデル)。
#[derive(Clone, Copy, Default)]
pub struct ClosestSegSegResult {
    pub closest_point_a: Vec4,
}

/// 次元ペアから最近接点と法線を求める (G031-00a2f9e0)。
/// 引数 point_out / normal_out は正典の出力引数の現在値: どの分岐にも一致しない次元組合せでは
/// 正典は出力に触れないため、その場合は現在値をそのまま返す。
/// 0x12 (辺-辺) の最近接線分計算は別 VA の関数のためシームで受ける。
#[allow(clippy::too_many_arguments)]
pub fn gsk_closest_point_normal(
    vertices_a: &[Vec4], vertices_b: &[Vec4], dim_a: i32, dim_b: i32, last_normal: Vec4,
    point_out: Vec4, normal_out: Vec4,
    mut closest_seg_seg: impl FnMut(Vec4, Vec4, Vec4, Vec4) -> ClosestSegSegResult,
) -> (Vec4, Vec4) {
    let sw = (dim_a << 3) | dim_b;
    match sw {
        0x09 => {
            let mut normal = vertices_a[0] - vertices_b[0];
            let dot = normal.truncate().dot(last_normal.truncate());
            let len_sq = normal.truncate().length_squared();
            let w = if dot * 1000.0 < len_sq {
                // 正典: w は置き換え前の法線と前回法線の内積。
                let w = dot;
                normal = last_normal;
                w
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
        0x12 => {
            let d_a = vertices_a[1] - vertices_a[0];
            let d_b = vertices_b[1] - vertices_b[0];
            let result = closest_seg_seg(vertices_a[0], d_a, vertices_b[0], d_b);
            let nx = d_a.y * d_b.z - d_a.z * d_b.y;
            let ny = d_a.z * d_b.x - d_a.x * d_b.z;
            let nz = d_a.x * d_b.y - d_a.y * d_b.x;
            let mut normal = Vec4::new(nx, ny, nz, 0.0);
            let sq_a = Vec4::new(d_a.x * d_a.x, d_a.y * d_a.y, d_a.z * d_a.z, d_a.w * d_a.w);
            let sq_b = Vec4::new(d_b.x * d_b.x, d_b.y * d_b.y, d_b.z * d_b.z, d_b.w * d_b.w);
            let s = sq_b + sq_a;
            let sum = s.x + s.y + s.z;
            let len_sq = nx * nx + ny * ny + nz * nz;
            if len_sq * 0.001 > sum * sum {
                if normal.truncate().dot(last_normal.truncate()) < 0.0 { normal = -normal; }
                normal = normalize3_guarded(normal);
            } else {
                normal = last_normal;
            }
            let diff = vertices_a[0] - vertices_b[0];
            let d = diff.truncate().dot(normal.truncate());
            normal.w = d;
            (result.closest_point_a, normal)
        }
        _ => (point_out, normal_out),
    }
}

/// GSK 状態: 単純形の頂点集合と次元、特徴変化フラグ。
#[derive(Clone)]
pub struct GskState {
    pub vertices_a: [Vec4; 4],
    pub vertices_b_in_a: [Vec4; 4],
    pub vertices_b_in_b: [Vec4; 4],
    pub dim_a: usize,
    pub dim_b: usize,
    pub max_dim_a: usize,
    pub max_dim_b: usize,
    pub feature_change: u32,
    pub do_not_handle_penetration: bool,
    pub support: Vec4,
    /// 正典の SupportState: 拡大抑止値は A=8 / B=-8。
    pub support_state: i32,
}
impl Default for GskState {
    fn default() -> Self {
        Self { vertices_a: [Vec4::ZERO; 4], vertices_b_in_a: [Vec4::ZERO; 4], vertices_b_in_b: [Vec4::ZERO; 4],
            dim_a: 0, dim_b: 0, max_dim_a: 4, max_dim_b: 4, feature_change: 0,
            do_not_handle_penetration: false, support: Vec4::ZERO, support_state: 0 }
    }
}

/// GSK 終了状態 (正典の値: OK=0 / PENETRATING=4)。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GskStatus { Ok, Penetrating }

/// 支持方向に対する符号付き射影の二乗相当 (正典ローカル補助関数の逐語移植)。
fn gsk_calc_support_dist_squared(support: Vec4, new_point: Vec4, old_point: Vec4) -> f32 {
    let diff = new_point - old_point;
    let dot = diff.truncate().dot(support.truncate());
    dot * dot.abs()
}

/// 次元拡大の試行 (正典の switch 落下構造): 重複頂点があれば拡大せず false、
/// 拡大したら呼び出し側でループを継続するため true を返す。
fn try_expand(
    dim: usize, eps: f32, support_dir: Vec4, vertices: &[Vec4; 4],
) -> bool {
    if gsk_calc_support_dist_squared(support_dir, vertices[dim], vertices[0]) > eps {
        if dim == 3 && gsk_calc_support_dist_squared(support_dir, vertices[dim], vertices[2]) < eps {
            return false;
        }
        if (dim == 3 || dim == 2)
            && gsk_calc_support_dist_squared(support_dir, vertices[dim], vertices[1]) < eps {
            return false;
        }
        return true;
    }
    false
}

/// GSK 本体 (G031-00a32da0)。次元削減・侵入処理・支持点取得・点変換は別 VA / 仮想呼び出しのシーム。
/// 戻り値は (状態, 分離法線)。分離法線の w には符号付き距離が入る。
#[allow(clippy::too_many_arguments)]
pub fn gsk_get_closest_points(
    state: &mut GskState,
    a_tb: Mat3,
    a_tb_translation: Vec3,
    mut transform_points: impl FnMut(&mut GskState),
    mut reduce_dimension: impl FnMut(&mut GskState) -> bool,
    mut handle_penetration: impl FnMut(&mut GskState),
    mut get_support_a: impl FnMut(&mut GskState, Vec4),
    mut get_support_b: impl FnMut(&mut GskState, Vec4),
) -> (GskStatus, Vec4) {
    transform_points(state);
    let mut loop_counter = 0u32;
    let mut termination_eps_squared = 1e-10f32;
    let status;
    'outer: loop {
        loop_counter += 1;
        termination_eps_squared *= 2.0;
        let dim = state.dim_a + state.dim_b;
        let result_ok = reduce_dimension(state);
        let support_length_squared = state.support.truncate().length_squared();
        // 正典: 符号付き差分をそのまま OR する。
        state.feature_change |= (state.dim_a + state.dim_b).wrapping_sub(dim) as u32;
        let diff = state.vertices_a[0] - state.vertices_b_in_a[0];
        let dist_unscaled = diff.truncate().dot(state.support.truncate());
        if !result_ok
            || dist_unscaled * dist_unscaled.abs() <= termination_eps_squared * support_length_squared
            || support_length_squared < termination_eps_squared
        {
            if !state.do_not_handle_penetration {
                handle_penetration(state);
                status = GskStatus::Ok;
                break 'outer;
            }
            if state.dim_a + state.dim_b > 4 {
                if state.dim_a > state.dim_b { state.dim_a = 3; state.dim_b = 1; }
                else { state.dim_a = 1; state.dim_b = 3; }
            }
            return (GskStatus::Penetrating, Vec4::ZERO);
        }
        let eps = termination_eps_squared * support_length_squared;
        if loop_counter & 1 == 1 && state.dim_a != state.max_dim_a && state.support_state != 8 {
            let support_a = -state.support;
            get_support_a(state, support_a);
            if try_expand(state.dim_a, eps, support_a, &state.vertices_a) {
                state.dim_a += 1;
                state.feature_change = 1;
                continue 'outer;
            }
        }
        if state.dim_b != state.max_dim_b && state.support_state != -8 {
            let support_b = Vec4::from((a_tb.transpose() * state.support.truncate(), 0.0));
            get_support_b(state, support_b);
            if try_expand(state.dim_b, eps, support_b, &state.vertices_b_in_b) {
                // 正典: 拡大時に B 頂点を A 系へ変換して BinA 側へ置く。
                let v = state.vertices_b_in_b[state.dim_b];
                let t = a_tb * v.truncate() + a_tb_translation;
                state.vertices_b_in_a[state.dim_b] = Vec4::from((t, v.w));
                state.dim_b += 1;
                state.feature_change = 1;
                continue 'outer;
            }
        }
        if loop_counter & 1 == 0 && state.dim_a != state.max_dim_a && state.support_state != 8 {
            let support_a = -state.support;
            get_support_a(state, support_a);
            if try_expand(state.dim_a, eps, support_a, &state.vertices_a) {
                state.dim_a += 1;
                state.feature_change = 1;
                continue 'outer;
            }
        }
        status = GskStatus::Ok;
        break 'outer;
    }
    // 正典の最終ブロック: 法線を正規化して距離を w へ書く。
    let diff = state.vertices_a[0] - state.vertices_b_in_a[0];
    state.support = normalize3_guarded(state.support);
    let mut separating_normal = state.support;
    let dist = diff.truncate().dot(state.support.truncate());
    separating_normal.w = dist;
    state.support.w = dist;
    (status, separating_normal)
}

/// GSK 線形キャスト (G031-00a30fb0)。支持点取得・頂点変換・次元削減は別 VA / 仮想呼び出しのシーム。
/// 戻り値は (出力ヒット率, 出力法線) を書く場合に Some、それ以外は None (正典の bool 戻り値に対応)。
#[allow(clippy::too_many_arguments)]
pub fn gsk_linear_cast(
    state: &mut GskState,
    from: Vec4,
    to: Vec4,
    radius_a: f32,
    radius_b: Option<f32>,
    a_rb: Mat3,
    output_hit_fraction: f32,
    mut convert_first_vertex: impl FnMut() -> Vec4,
    mut get_support_a: impl FnMut(&mut GskState, Vec4) -> Vec4,
    mut get_support_b: impl FnMut(&mut GskState, Vec4) -> Vec4,
    mut reduce_dimension: impl FnMut(&mut GskState) -> bool,
) -> Option<(f32, Vec4)> {
    let ray = to - from;
    let eps = 0.001f32;
    let radius_ab = match radius_b { Some(rb) => radius_a + rb, None => radius_a };
    let radius_eps_sq = (radius_ab + eps) * (radius_ab + eps);
    let mut hit_fraction = 0.0f32;
    let mut normal = Vec4::ZERO;
    let mut point_on_ray = from;
    state.support = point_on_ray - convert_first_vertex();
    let mut support_normalized = normalize3_guarded(state.support);
    state.dim_a = 0;
    state.dim_b = 1;
    let mut dist = 1e7f32;
    let mut count = 0u32;
    let mut loop_count = 0u32;
    let mut goto_return_true = false;
    while dist * dist > radius_eps_sq {
        loop_count += 1;
        let _ = loop_count;
        let mut support_vertex = get_support_a(state, state.support);
        if radius_b.is_some() {
            let support_b_dir = Vec4::from((a_rb.transpose() * (-state.support).truncate(), 0.0));
            let support_vertex_b = get_support_b(state, support_b_dir);
            let rot_b = a_rb * support_vertex_b.truncate();
            support_vertex.x -= rot_b.x;
            support_vertex.y -= rot_b.y;
            support_vertex.z -= rot_b.z;
        }
        let mut add = true;
        for i in 0..state.dim_a {
            let v = state.vertices_a[i];
            if v.x == support_vertex.x && v.y == support_vertex.y && v.z == support_vertex.z {
                add = false;
                break;
            }
        }
        if add {
            state.vertices_a[state.dim_a] = support_vertex;
            state.dim_a += 1;
        }
        {
            let displace_p = support_vertex + support_normalized * radius_ab;
            let w = point_on_ray - displace_p;
            let dot_vw = state.support.truncate().dot(w.truncate());
            if dot_vw > 0.0 {
                let dot_vr = state.support.truncate().dot(ray.truncate());
                if dot_vr >= 0.0 { return None; }
                hit_fraction -= dot_vw / dot_vr;
                if hit_fraction >= 1.0 { return None; }
                point_on_ray = from + ray * hit_fraction;
                normal = support_normalized;
            }
        }
        let old_support = state.support;
        state.vertices_b_in_b[0] = point_on_ray;
        state.vertices_b_in_a[0] = state.vertices_b_in_b[0];
        if !reduce_dimension(state) {
            goto_return_true = true;
            break;
        }
        state.support = state.support * -1.0;
        support_normalized = normalize3_guarded(state.support);
        for _i in 0..state.dim_a {
            // 正典は毎回 verticesA[0] を引く (本文逐語)。
            let tmp = state.vertices_b_in_a[0] - state.vertices_a[0];
            let tmp_dist = support_normalized.truncate().dot(tmp.truncate()).abs();
            if tmp_dist < dist { dist = tmp_dist; }
        }
        let d_v = state.support - old_support;
        if d_v.truncate().length_squared() < 1e-10 && { count += 1; count } >= 3 {
            break;
        }
    }
    let _ = goto_return_true;
    if hit_fraction < output_hit_fraction {
        return Some((hit_fraction, normal));
    }
    None
}
