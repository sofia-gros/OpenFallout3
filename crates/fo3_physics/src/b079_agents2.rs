//! B079 エージェント系 (後半): BVツリー問い合わせ・ハイトフィールド衝突・マルチレイ。
//!
//! 形状問い合わせや球衝突など外部処理は名前つきシームとし、
//! AABB 拡張・接触点生成・レイ走査の計算順序を着地させる。

use crate::b079_agents::ShapeAabbSource;
use crate::b079_core::{Aabb, ContactPoint, MonitorLog, Transform, Vec4};

/// モーション状態 (BVツリー問い合わせ用)。
#[derive(Clone, Copy, Debug, Default)]
pub struct CdMotionState {
    /// 回転角変化 (w 成分が大きさ)。
    pub delta_angle: Vec4,
    /// オブジェクト半径。
    pub object_radius: f32,
    /// スイープ重心 (ワールド)。
    pub center_of_mass1: Vec4,
    /// ローカル重心。
    pub center_of_mass_local: Vec4,
    /// スイープ逆経過時間。
    pub inv_delta_time: f32,
}

/// CD ボディ (シーム)。
#[derive(Clone, Copy, Debug, Default)]
pub struct CdBody {
    /// 識別子。
    pub id: usize,
    /// 変換。
    pub transform: Transform,
    /// モーション状態。
    pub motion_state: CdMotionState,
}

/// BVツリー形状シーム。
pub trait BvTreeShapeSource: ShapeAabbSource {
    /// AABB 問い合わせでヒットキーを返す。
    fn query_aabb(&self, aabb: &Aabb, hit_list: &mut [u32]) -> i32;
}

/// 衝突入力 (BVツリー問い合わせ用)。
#[derive(Clone, Copy, Debug, Default)]
pub struct ProcessCollisionInput {
    /// 連続物理を使うか。
    pub use_continuous_physics: bool,
    /// 許容誤差。
    pub tolerance: f32,
    /// ステップ経過時間。
    pub step_delta_time: f32,
}

/// BVツリーエージェントの問い合わせ (ledger-G029:142)。
///
/// 戻り値: ヒット数。キャッシュ AABB が今回の AABB を含めば -1。
/// `limit_breached` はフィルタの上限超過通知シーム。
pub fn bv_tree_agent_query<S: BvTreeShapeSource>(
    body_a: &CdBody,
    body_b: &CdBody,
    shape_a: &S,
    shape_b: &S,
    b_ta: &Transform,
    linear_tim_info: &Vec4,
    input: &ProcessCollisionInput,
    cached_aabb: Option<&mut Aabb>,
    hit_list: &mut [u32],
    limit_breached: &mut dyn FnMut(&Aabb, &mut [u32]) -> i32,
) -> i32 {
    let ms_a = &body_a.motion_state;
    let ms_b = &body_b.motion_state;
    let mut tim_info = body_b.transform.rotated_inverse_dir(linear_tim_info);
    let mut aabb = Aabb::default();
    let aabb_extents;
    if input.use_continuous_physics {
        let sec_ord_err_a = (ms_a.delta_angle.w() + ms_b.delta_angle.w()) * ms_a.object_radius;
        let sec_ord_err_b = ms_b.delta_angle.w() * ms_b.delta_angle.w() * ms_b.object_radius;
        let check_epsilon = input.tolerance * 0.5 + (sec_ord_err_a + sec_ord_err_b);
        shape_a.get_aabb(b_ta, check_epsilon, &mut aabb);
        let radius4 = Vec4::all(ms_a.object_radius + input.tolerance * 0.5 + sec_ord_err_b);
        let mass_center_a_in_b = body_b.transform.transformed_inverse_pos(&ms_a.center_of_mass1);
        let max_r = mass_center_a_in_b.add(&radius4);
        let min_r = mass_center_a_in_b.sub(&radius4);
        aabb.min = aabb.min.max4(&min_r);
        aabb.max = aabb.max.min4(&max_r);
        aabb_extents = aabb.max.sub(&aabb.min);
        if ms_b.delta_angle.w() > 0.0 {
            let rel_pos = mass_center_a_in_b.sub(&ms_b.center_of_mass_local);
            let offset_out = rel_pos.cross(&ms_b.delta_angle);
            let f = input.step_delta_time * ms_b.inv_delta_time;
            tim_info = tim_info.add_mul(&offset_out, f);
        }
        let zero = Vec4::zero();
        let min_path = zero.min4(&tim_info);
        let max_path = zero.max4(&tim_info);
        aabb.min = aabb.min.add(&min_path);
        aabb.max = aabb.max.add(&max_path);
    } else {
        let check_epsilon = input.tolerance * 0.5;
        shape_a.get_aabb(b_ta, check_epsilon, &mut aabb);
        aabb_extents = aabb.max.sub(&aabb.min);
    }
    if let Some(cached) = cached_aabb {
        if cached.contains(&aabb) {
            return -1;
        }
        let zero = Vec4::zero();
        let min_path = zero.min4(&tim_info);
        let max_path = zero.max4(&tim_info);
        let expand4 = Vec4::all(input.tolerance * 0.5);
        aabb.min = aabb.min.sub(&expand4);
        aabb.max = aabb.max.add(&expand4);
        let max_expand = 0.4f32;
        let frames_look_ahead = -2.0f32;
        let mut min_extent_path = max_path.mul_scalar(frames_look_ahead);
        let mut max_extent_path = min_path.mul_scalar(frames_look_ahead);
        let max_expand4 = aabb_extents.mul_scalar(max_expand);
        max_extent_path = max_extent_path.min4(&max_expand4);
        let min_expand4 = max_expand4.neg4();
        min_extent_path = min_extent_path.max4(&min_expand4);
        aabb.min = aabb.min.add(&min_extent_path);
        aabb.max = aabb.max.add(&max_extent_path);
        *cached = aabb;
    }
    let capacity = hit_list.len() as i32;
    let mut num_hits = shape_b.query_aabb(&aabb, hit_list);
    if num_hits >= capacity {
        num_hits = limit_breached(&aabb, hit_list);
        num_hits = num_hits.min(capacity - 1);
    }
    let n = num_hits.max(0) as usize;
    hit_list[..n].sort_unstable();
    hit_list[n] = 0xffff_ffff;
    num_hits
}

/// 球表現形状シーム。
pub trait SphereRepShapeSource {
    /// 球の数。
    fn num_collision_spheres(&self) -> usize;
    /// 球列 (中心 + w=半径) を返す。
    fn collision_spheres(&self) -> Vec<Vec4>;
}

/// ハイトフィールド球衝突シーム: 入力球列に対し球ごとの結果ベクトル列を返す。
pub trait HeightFieldCollideSource {
    /// 球衝突を実行する (結果の w 成分が分離量)。
    fn collide_spheres(&self, spheres: &[Vec4], tolerance: f32) -> Vec<Vec4>;
}

/// 変換で球列の中心を移す。
fn transform_spheres(b_ta: &Transform, spheres: &[Vec4]) -> Vec<Vec4> {
    spheres.iter().map(|s| b_ta.transformed_pos(s)).collect()
}

/// ハイトフィールド×球のペア判定 (ledger-G029:179)。
/// いずれかの球の結果 w が負ならペアを1回追加する。
pub fn height_field_pair_agent<SR: SphereRepShapeSource, HF: HeightFieldCollideSource>(
    cs_body: &CdBody,
    hf_body: &CdBody,
    cs_shape: &SR,
    hf_shape: &HF,
    tolerance: f32,
    monitor: &mut MonitorLog,
    add_pair: &mut dyn FnMut(usize, usize),
) {
    monitor.timer("HeightField");
    let b_ta = Transform::set_mul_inverse_mul(&cs_body.transform, &hf_body.transform);
    let num_spheres = cs_shape.num_collision_spheres();
    let spheres = cs_shape.collision_spheres();
    let transformed = transform_spheres(&b_ta, &spheres);
    monitor.timer("Collide");
    let outputs = hf_shape.collide_spheres(&transformed, tolerance);
    monitor.timer("Examine");
    for i in 0..num_spheres {
        if outputs[i].w() < 0.0 {
            add_pair(cs_body.id, hf_body.id);
            break;
        }
    }
    monitor.timer("end");
}

/// ハイトフィールド×球の点収集 (ledger-G029:180)。
/// 結果 w が許容誤差以下の球ごとに接触点を生成してコレクタシームへ渡す。
pub fn height_field_point_agent<SR: SphereRepShapeSource, HF: HeightFieldCollideSource>(
    cs_body: &CdBody,
    hf_body: &CdBody,
    cs_shape: &SR,
    hf_shape: &HF,
    tolerance: f32,
    monitor: &mut MonitorLog,
    add_point: &mut dyn FnMut(usize, usize, &ContactPoint),
) {
    monitor.timer("HeightField");
    let b_ta = Transform::set_mul_inverse_mul(&cs_body.transform, &hf_body.transform);
    let num_spheres = cs_shape.num_collision_spheres();
    let mut sphere_buffer = cs_shape.collision_spheres();
    monitor.timer("getSpheres");
    monitor.timer("transform");
    sphere_buffer = transform_spheres(&b_ta, &sphere_buffer);
    monitor.timer("collide");
    let outputs = hf_shape.collide_spheres(&sphere_buffer, tolerance);
    monitor.timer("examine");
    for i in 0..num_spheres {
        let out = &outputs[i];
        if out.w() <= tolerance {
            let sphere = &sphere_buffer[i];
            let position = sphere.add_mul(out, -sphere.w() - out.w());
            let mut point = ContactPoint::default();
            point.position = hf_body.transform.transformed_pos(&position);
            point.separating_normal = hf_body.transform.rotated_dir(out);
            point.set_distance(out.w());
            add_point(cs_body.id, hf_body.id, &point);
        }
    }
    monitor.timer("end");
}

/// 最接近点エージェント (ledger-G029:181) の球キャスト用コレクタ。
#[derive(Clone, Copy, Debug, Default)]
pub struct ClosestPointCollector {
    /// 許容誤差。
    pub tolerance: f32,
    /// 方向。
    pub dir: Vec4,
    /// ボディA識別子。
    pub body_a: usize,
    /// 追加パラメータ識別子。
    pub param: usize,
    /// 位置。
    pub pos: Vec4,
    /// 半径。
    pub radius: f32,
}

/// 最接近点エージェント (ledger-G029:181)。
/// param5 がある場合は先に点収集エージェント (ledger-G029:180) を呼び、
/// その後 A の球を B へキャストする。キャストは `cast_sphere` シーム。
#[allow(clippy::too_many_arguments)]
pub fn height_field_closest_points_agent<SR: SphereRepShapeSource, HF: HeightFieldCollideSource>(
    body_a: &CdBody,
    body_b: &CdBody,
    shape_a: &SR,
    shape_b: &HF,
    vec_path: &Vec4,
    tolerance_input: f32,
    param4: usize,
    has_param5: bool,
    monitor: &mut MonitorLog,
    add_point: &mut dyn FnMut(usize, usize, &ContactPoint),
    cast_sphere: &mut dyn FnMut(&ClosestInfo, &ClosestPointCollector),
) {
    monitor.timer("HeightField");
    if has_param5 {
        height_field_point_agent(body_a, body_b, shape_a, shape_b, tolerance_input, monitor, add_point);
    }
    monitor.timer("GetSpheres");
    let a_tb = Transform::set_mul_inverse_mul(&body_b.transform, &body_a.transform);
    let num_spheres = shape_a.num_collision_spheres();
    let verts = shape_a.collision_spheres();
    let dir = body_b.transform.rotated_inverse_dir(vec_path);
    monitor.timer("CastSpheres");
    let mut info = ClosestInfo { tolerance: tolerance_input, pos: Vec4::zero(), radius: 0.0, vel: Vec4::zero() };
    let mut collector = ClosestPointCollector { tolerance: 1.0, dir: *vec_path, body_a: body_a.id, param: param4, pos: Vec4::zero(), radius: 0.0 };
    for vert in verts.iter().take(num_spheres) {
        info.pos = a_tb.transformed_pos(vert);
        info.radius = vert.w();
        info.vel = Vec4::new(dir.x() + info.pos.x(), info.pos.y() + dir.y(), info.pos.z() + dir.z(), info.pos.w() + dir.w());
        collector.pos = body_a.transform.transformed_pos(vert);
        collector.radius = vert.w();
        cast_sphere(&info, &collector);
    }
    monitor.timer("end");
}

/// 最接近キャスト情報。
#[derive(Clone, Copy, Debug, Default)]
pub struct ClosestInfo {
    /// 許容誤差。
    pub tolerance: f32,
    /// 位置。
    pub pos: Vec4,
    /// 半径。
    pub radius: f32,
    /// 速度 (位置 + 方向)。
    pub vel: Vec4,
}
