//! B080 拘束・形状・曲線系: チェーンソルバ中核、平面基底、AABB、マルチレイ、
//! パス曲線の最近点・接線・長さ、形状コレクション AABB。
//! 拘束スキーマ生成等の外部作用は名前つきシームとして明示する。

use crate::b080_core::*;

/// チェーンリンク (ピボット対と静止長)。
#[derive(Clone, Copy, Debug, Default)]
pub struct ChainLink {
    /// ピボットA (ローカル)。
    pub pivot_a: Vec4,
    /// ピボットB (ローカル)。
    pub pivot_b: Vec4,
    /// 静止長。
    pub rest_length: f32,
}

/// チェーンソルバのシーム (スキーマ生成側)。
pub trait ChainSchemaSink {
    /// イベント前処理 (種別値つき) を受ける。
    fn event(&mut self, kind: i32);
    /// リンク毎の事前設定を受ける。
    fn begin_link(&mut self);
    /// リンク毎の拘束生成 (方向, 長さ誤差) を受ける。
    fn add_link(&mut self, direction: &Vec4, error: f32);
    /// 仕上げ (本数, tau, damping, max_error, オフセット列)。
    fn finish(&mut self, count: i32, tau: f32, damping: f32, max_error: f32, offsets: &[u32]);
}

/// チェーンソルバ中核 (G032:144)。
///
/// オフセット列は各剛体の速度オフセットそのもの (蓄積器アドレスから
/// 基準を引いた値) で、最初に第0剛体分を入れ、反復ごとに次の剛体分を
/// 成長確認の後に追加する。各リンクでは軸・ばね長を求め、事前設定
/// シームを挟んで拘束生成シームへ渡す。仕上げに tau 等と列を渡す。
pub fn solve_chain_core(
    transforms: &[Transform], links: &[ChainLink], velocity_offsets: &[u32],
    tau: f32, damping: f32, max_error: f32,
    sink: &mut dyn ChainSchemaSink,
) -> Vec<u32> {
    sink.event(8);
    let num_constraints = if transforms.is_empty() { 0 } else { transforms.len() - 1 };
    let mut offsets: Vec<u32> = Vec::new();
    if !transforms.is_empty() && !velocity_offsets.is_empty() {
        offsets.push(velocity_offsets[0]);
    }
    for i in 0..num_constraints {
        offsets.push(velocity_offsets[i + 1]);
        let pa = transforms[i].transform_pos(&links[i].pivot_a);
        let pb = transforms[i + 1].transform_pos(&links[i].pivot_b);
        let mut axis = pa.sub4(&pb);
        let spring_length_raw = axis.length3();
        let (direction, spring_length) = if spring_length_raw > 0.0 {
            axis = axis.normalize3();
            (axis, spring_length_raw)
        } else {
            (Vec4::new(1.0, 0.0, 0.0, 0.0), 0.0)
        };
        sink.begin_link();
        sink.add_link(&direction, links[i].rest_length - spring_length);
    }
    sink.finish(num_constraints as i32, tau, damping, max_error, &offsets);
    offsets
}

/// 点-平面の基底を構築する (G032:157)。
pub fn build_point_to_plane_basis(pivot_a: &Vec4, pivot_b: &Vec4, normal_b: &Vec4, axis_index: usize) -> (Transform, Transform) {
    let mut ta = Transform::identity();
    ta.translation = *pivot_a;
    let mut tb = Transform::identity();
    tb.translation = *pivot_b;
    tb.rotation.cols[axis_index] = *normal_b;
    let i1 = (axis_index + 1) % 3;
    let mut perp = calculate_perpendicular_vector(&tb.rotation.cols[axis_index]);
    perp = perp.normalize3();
    tb.rotation.cols[i1] = perp;
    let i2 = (axis_index + 2) % 3;
    let c = tb.rotation.cols[axis_index].cross(&tb.rotation.cols[i1]);
    tb.rotation.cols[i2] = c;
    (ta, tb)
}

/// 平面拘束の基底を構築する (G032:158)。
pub fn build_plane_basis(
    a: &Transform, b: &Transform, pivot: &Vec4, normal: &Vec4, axis: usize,
) -> (Vec4, Vec4, Rotation) {
    let pivot_a = a.inverse_transform_pos(pivot);
    let pivot_b = b.inverse_transform_pos(pivot);
    let mut rot = Rotation::identity();
    rot.cols[axis] = b.rotation.rotate_dir(normal);
    let i1 = (axis + 1) % 3;
    let mut perp = calculate_perpendicular_vector(&rot.cols[axis]);
    perp = perp.normalize3();
    rot.cols[i1] = perp;
    let i2 = (axis + 2) % 3;
    rot.cols[i2] = rot.cols[axis].cross(&rot.cols[i1]);
    (pivot_a, pivot_b, rot)
}

/// 頂点群の AABB を膨らみ付きで求める (G032:161)。
pub fn get_aabb_from_vertices(vertices: &[Vec4], transform: &Transform, radius: f32, tolerance: f32) -> Aabb {
    let mut out = Aabb {
        min: Vec4::new(3.40282e38, 3.40282e38, 3.40282e38, 0.0),
        max: Vec4::new(-3.40282e38, -3.40282e38, -3.40282e38, 0.0),
    };
    for v in vertices {
        let t = transform.transform_pos(v);
        out.min = out.min.min4(&t);
        out.max = out.max.max4(&t);
    }
    let s = radius + tolerance;
    out.min = out.min.sub4(&Vec4::new(s, s, s, s));
    out.max = out.max.add4(&Vec4::new(s, s, s, s));
    out
}

/// マルチレイ形状のレイ。
#[derive(Clone, Copy, Debug, Default)]
pub struct MultiRay {
    /// 始点 (w は元の長さ)。
    pub start: Vec4,
    /// 終点 (侵入距離分延長済み)。
    pub end: Vec4,
}

/// マルチレイ形状を構築する (G032:165)。入力は末尾から処理されるが結果順は入力順。
pub fn build_multi_ray_shape(rays: &[(Vec4, Vec4)], penetration: f32) -> Vec<MultiRay> {
    let mut out = vec![MultiRay::default(); rays.len()];
    for i in (0..rays.len()).rev() {
        let (start, end) = rays[i];
        let mut ray = MultiRay { start, end };
        let diff = end.sub4(&start);
        ray.start.v[3] = diff.length3();
        let mut d = diff.normalize3();
        d = d.mul4(penetration);
        ray.end = ray.end.add4(&d);
        out[i] = ray;
    }
    out
}

/// パス曲線シーム。
pub trait ParametricCurve {
    /// 参照を増やす。
    fn add_reference(&mut self);
    /// 参照を減らす。
    fn remove_reference(&mut self);
    /// 最近点を返し point を更新する。
    fn nearest_point(&self, t: f32, point: &mut Vec4) -> f32;
    /// 接線。
    fn tangent(&self, t: f32) -> Vec4;
    /// 副法線。
    fn binormal(&self, t: f32) -> Vec4;
    /// 始点からの長さ。
    fn length_from_start(&self, t: f32) -> f32;
    /// 閉ループか。
    fn is_closed_loop(&self) -> bool;
    /// 始点パラメータ。
    fn start(&self) -> f32;
    /// 終点パラメータ。
    fn end(&self) -> f32;
}

/// 点-パス拘束データへパスを設定する (G032:177・部分)。
///
/// 変換合成の中核順序はトレース通り。曲線自体はシーム。
pub fn set_point_to_path(
    sliding: &Transform, reference: &Transform, pivot_ws: &Vec4,
    mut new_path: Option<&mut dyn ParametricCurve>, old_path: Option<&mut dyn ParametricCurve>,
    path_to_ref: &Transform, stored: &mut [Transform; 2],
) {
    if let Some(p) = new_path.as_deref_mut() { p.add_reference(); }
    if let Some(p) = old_path { p.remove_reference(); }
    stored[1] = *path_to_ref;
    if let Some(p) = new_path {
        let path_to_world = reference.mul_tf(path_to_ref);
        let mut pivot_in_path = path_to_world.inverse_transform_pos(pivot_ws);
        let t = p.nearest_point(0.0, &mut pivot_in_path);
        let tangent = p.tangent(t);
        let binormal = p.binormal(t);
        let normal = tangent.cross(&binormal);
        let mut constraint_to_path = Transform::identity();
        constraint_to_path.rotation.cols = [tangent, binormal, normal];
        constraint_to_path.translation = pivot_in_path;
        let constraint_to_ref = path_to_ref.mul_tf(&constraint_to_path);
        let ptw2 = reference.mul_tf(&constraint_to_ref);
        let constraint_to_sliding = sliding.inverse_mul(&ptw2);
        stored[0] = constraint_to_sliding;
    }
}

/// 拘束生成シーム (摩擦・線形・角度・リミット)。
pub trait ConstraintEmitSink {
    /// イベント記録 (種別値つき) を受ける。
    fn event(&mut self, kind: i32);
    /// 摩擦拘束。
    fn friction(&mut self, direction: &Vec4, pivot: &Vec4, max_force: f32);
    /// 線形拘束。
    fn linear(&mut self, pivot_a: &Vec4, pivot_b: &Vec4, dof: &Vec4);
    /// 角度拘束。
    fn angular(&mut self, zero_axis_a: &Vec4, dof: &Vec4, perp_b: &Vec4);
    /// リミット拘束。
    fn limit(&mut self, pivot_a: &Vec4, pivot_b: &Vec4, min: f32, max: f32, dof: &Vec4);
}

/// 点-パス拘束のクエリを構築する (G032:178・部分)。
#[allow(clippy::too_many_arguments)]
pub fn build_point_to_path_query(
    path: &dyn ParametricCurve, transforms_os_ks: &[Transform; 2],
    transform_a: &Transform, transform_b: &Transform,
    parametric_position: &mut f32, max_friction_force: f32, orientation_type: i32,
    sink: &mut dyn ConstraintEmitSink,
) {
    sink.event(8);
    let path_to_world = transform_b.mul_tf(&transforms_os_ks[1]);
    let body_to_world = transform_a.mul_tf(&transforms_os_ks[0]);
    let body_axis0 = body_to_world.rotation.column(0);
    let mut pivot_local = path_to_world.inverse_transform_pos(&body_to_world.translation);
    *parametric_position = path.nearest_point(*parametric_position, &mut pivot_local);
    let path_point_ws = path_to_world.transform_pos(&pivot_local);
    let tangent_local = path.tangent(*parametric_position);
    let tangent_ws = path_to_world.rotation.rotate_dir(&tangent_local);
    let mut perp1 = calculate_perpendicular_vector(&tangent_ws);
    perp1 = perp1.normalize3();
    let perp2 = tangent_ws.cross(&perp1);
    let distance = -path.length_from_start(*parametric_position);
    let pivot_on_axis = body_to_world.translation.add_mul4(&tangent_ws, distance);
    if max_friction_force > 0.0 {
        sink.friction(&tangent_ws, &pivot_on_axis, max_friction_force);
    }
    sink.linear(&body_to_world.translation, &path_point_ws, &perp1);
    sink.linear(&body_to_world.translation, &path_point_ws, &perp2);
    if 1 < orientation_type {
        sink.angular(&tangent_ws, &body_to_world.rotation.column(2), &body_to_world.rotation.column(1));
        sink.angular(&tangent_ws, &body_to_world.rotation.column(1), &body_to_world.rotation.column(2).neg4());
        if orientation_type == 3 {
            let binormal = path.binormal(*parametric_position);
            let binormal_ws = path_to_world.rotation.rotate_dir(&binormal);
            sink.angular(&body_to_world.rotation.column(2), &binormal_ws.neg4(), &body_axis0);
        }
    }
    if !path.is_closed_loop() {
        let min = path.length_from_start(path.start());
        let max = path.length_from_start(path.end());
        sink.limit(&body_to_world.translation, &pivot_on_axis, min, max, &tangent_ws);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn multi_ray_extend() {
        let rays = vec![(Vec4::zero(), Vec4::new(2.0,0.0,0.0,0.0))];
        let out = build_multi_ray_shape(&rays, 0.5);
        assert_eq!(out[0].start.w(), 2.0);
        assert!((out[0].end.x() - 2.5).abs() < 1e-6);
    }
    #[test]
    fn aabb_expand() {
        let a = get_aabb_from_vertices(&[Vec4::new(1.0,0.0,0.0,0.0)], &Transform::identity(), 0.5, 0.25);
        assert!((a.min.x() - 0.25).abs() < 1e-6);
        assert!((a.max.x() - 1.75).abs() < 1e-6);
    }
}
