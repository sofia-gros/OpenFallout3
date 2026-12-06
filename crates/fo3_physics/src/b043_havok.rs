//! B043: Havok 系ブロードフェーズ／モーション／操作キューの計算（台帳 G028 行群）。
//!
//! 一致基準は計算トレース。ジョブキューやワールド実体への委譲は名前つきシームとする。
//! 物理の現代化層（Rapier 等）とは独立に、原典の計算だけを写す。

use glam::{Mat3, Quat, Vec3, Vec4};

/// 型付きブロードフェーズハンドル。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TypedBroadPhaseHandle {
    /// 種別（i8）。
    pub handle_type: i8,
    /// 所有者オフセット。
    pub owner_offset: i8,
    /// オブジェクト品質種別。
    pub object_quality_type: u16,
    /// 衝突フィルタ情報。
    pub collision_filter_info: u32,
}

impl TypedBroadPhaseHandle {
    /// 種別を設定する（i8 へのキャスト）。
    pub fn set_type(&mut self, ty: i32) {
        self.handle_type = ty as i8;
    }
}

/// 点インパルスの適用結果を保持するモーション状態。
#[derive(Clone, Copy, Debug, Default)]
pub struct MotionState {
    /// 速度（4成分）。
    pub velocity: Vec4,
    /// 角速度（4成分、w は加算で 0 が足される）。
    pub angular_velocity: Vec4,
    /// 位置。
    pub position: Vec3,
    /// 質量逆数スカラ。
    pub inv_mass: f32,
    /// 回転行列。
    pub rotation: Mat3,
    /// 慣性逆数の対角成分。
    pub inv_inertia_diag: Vec3,
}

impl MotionState {
    /// 点インパルスを適用する。
    ///
    /// 順序: 速度 += 質量逆数 × インパルス、トルク = r × インパルス、
    /// 回転→慣性逆数スケール→逆回転を角速度へ加える。
    pub fn apply_point_impulse(&mut self, impulse: Vec4, point: Vec3) {
        self.velocity += self.inv_mass * impulse;
        let r = point - self.position;
        let imp3 = Vec3::new(impulse.x, impulse.y, impulse.z);
        let torque = Vec3::new(
            r.y * imp3.z - r.z * imp3.y,
            r.z * imp3.x - r.x * imp3.z,
            r.x * imp3.y - r.y * imp3.x,
        );
        let a = self.rotation * torque;
        let scaled = self.inv_inertia_diag * a;
        let back = self.rotation.transpose() * scaled;
        self.angular_velocity += Vec4::new(back.x, back.y, back.z, 0.0);
    }

    /// 角インパルスを適用する: 逆回転方向へ写し、慣性と質量の逆数を掛け、
    /// 回転方向へ戻して角速度へ加える。
    pub fn apply_angular_impulse(&mut self, impulse: Vec4, rotation: Quat, inertia_and_mass_inv: Vec4) {
        // 4成分ベクトルの回転は xyz 成分のみが対象で w は不変
        let local3 = rotation.inverse() * Vec3::new(impulse.x, impulse.y, impulse.z);
        let local = Vec4::new(local3.x, local3.y, local3.z, impulse.w);
        let dw = inertia_and_mass_inv * local;
        let dw3 = rotation * Vec3::new(dw.x, dw.y, dw.z);
        let dw_world = Vec4::new(dw3.x, dw3.y, dw3.z, dw.w);
        self.angular_velocity += dw_world;
    }
}

/// 32ビット整数化された AABB ノード。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BpNode {
    /// 最小 x。
    pub min_x: i32,
    /// 最大 x。
    pub max_x: i32,
    /// 最小 y。
    pub min_y: i32,
    /// 最大 y。
    pub max_y: i32,
    /// 最小 z。
    pub min_z: i32,
    /// 最大 z。
    pub max_z: i32,
}

fn adjust_axis(value: i32, mi: i32, ma: i32) -> i32 {
    let add = (((mi as u32).wrapping_sub(value as u32)) >> 31) as i32
        + (((ma as u32).wrapping_sub(value as u32)) >> 31) as i32;
    value.wrapping_add(add)
}

/// 新規ノード範囲に合わせて既存ノード群の各軸を広げる。
///
/// 下限側は (新規最小 − 1)、上限側は (新規最大 − 2) を基準に、
/// 符号ビットによる 0/1 加算で各値を寄せる。
pub fn adjust_nodes_for_new(nodes: &mut [BpNode], new_node: &BpNode) {
    let mi = BpNode {
        min_x: new_node.min_x - 1,
        max_x: new_node.min_x - 1,
        min_y: new_node.min_y - 1,
        max_y: new_node.min_y - 1,
        min_z: new_node.min_z - 1,
        max_z: new_node.min_z - 1,
    };
    let ma = BpNode {
        min_x: new_node.max_x - 2,
        max_x: new_node.max_x - 2,
        min_y: new_node.max_y - 2,
        max_y: new_node.max_y - 2,
        min_z: new_node.max_z - 2,
        max_z: new_node.max_z - 2,
    };
    for n in nodes.iter_mut() {
        n.min_x = adjust_axis(n.min_x, mi.min_x, ma.min_x);
        n.min_y = adjust_axis(n.min_y, mi.min_y, ma.min_y);
        n.max_x = adjust_axis(n.max_x, mi.max_x, ma.max_x);
        n.max_y = adjust_axis(n.max_y, mi.max_y, ma.max_y);
        n.min_z = adjust_axis(n.min_z, mi.min_z, ma.min_z);
        n.max_z = adjust_axis(n.max_z, mi.max_z, ma.max_z);
    }
}

/// 32ビット AABB。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AabbUint32 {
    /// 最小 (x, y, z)。
    pub min: [u32; 3],
    /// 最大 (x, y, z)。
    pub max: [u32; 3],
}

/// 16ビット化された AABB。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AabbUint16 {
    /// 最小 (x, y, z)。
    pub min: [u16; 3],
    /// 最大 (x, y, z)。
    pub max: [u16; 3],
}

/// AABB の変換: 最小は >>15、最大は >>15 して 0xffff でなければ +1 し bit0 を立て、
/// 最小は bit0 を落とす。
pub fn convert_aabb_u32_to_u16(aabb: &AabbUint32) -> AabbUint16 {
    let mut out = AabbUint16::default();
    for i in 0..3 {
        out.min[i] = (aabb.min[i] >> 15) as u16;
    }
    for i in 0..3 {
        let mut m = aabb.max[i] >> 15;
        if m != 0xffff {
            m += 1;
        }
        out.max[i] = (m | 1) as u16;
    }
    for i in 0..3 {
        out.min[i] &= 0xfffe;
    }
    out
}

/// 一括追加の計画。
#[derive(Clone, Debug, PartialEq)]
pub struct BatchAddPlan {
    /// 追加開始ノード番号。
    pub new_index: usize,
    /// 軸ごとの端点列（(値, ノード番号) を最小・最大の順に並べたもの）。
    pub endpoints: [Vec<(u16, u16)>; 3],
}

/// 一括追加: 追加 AABB が無ければ None。
/// 各オブジェクトに連番のノード番号を割り当て、軸ごとの端点を生成する。
pub fn plan_batch_add(
    existing_nodes: usize,
    add_aabbs: &[AabbUint16],
) -> Option<BatchAddPlan> {
    if add_aabbs.is_empty() {
        return None;
    }
    let mut endpoints: [Vec<(u16, u16)>; 3] = Default::default();
    for (i, aabb) in add_aabbs.iter().enumerate() {
        let node_idx = (existing_nodes + i) as u16;
        for axis in 0..3 {
            endpoints[axis].push((aabb.min[axis], node_idx));
            endpoints[axis].push((aabb.max[axis], node_idx));
        }
    }
    Some(BatchAddPlan { new_index: existing_nodes, endpoints })
}

/// 単一 AABB 問い合わせ: レポートコレクタ種別・引数 0/0 で内部問い合わせシームへ委譲する。
pub fn query_single_aabb(
    aabb_min: Vec3,
    aabb_max: Vec3,
    query: &mut dyn FnMut(Vec3, Vec3, u32, u32, u32),
) {
    // 種別 1 = レポートコレクタ（原典の定数シーム）
    query(aabb_min, aabb_max, 1, 0, 0);
}

/// エージェント項目処理の委譲: タイム数カウンタを 0 に初期化して処理機械シームを呼ぶ。
pub fn process_agent_entry(entry_id: u32, machine: &mut dyn FnMut(u32, u32)) -> u32 {
    let num_tim = 0u32;
    machine(entry_id, num_tim);
    num_tim
}

/// AABB キャストの入力範囲: 中心 ± 半径で最小・最大を作る。
pub fn cast_aabb_bounds(from: Vec4, half_extents: Vec4) -> (Vec4, Vec4) {
    (from - half_extents, from + half_extents)
}

/// マルチスレッド処理の分岐判定。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentProcessingRoute {
    /// ジョブキュー経路（タスク数を伴う）。
    JobQueue(usize),
    /// 連続シミュレーション経路へのフォールバック。
    ContinuousFallback,
}

/// エージェント項目処理の経路を決める。
///
/// 条件: ワールドの TOI マルチスレッド有効 かつ ジョブキューが SPU を解放しない。
/// タスク数 = (項目数 − 1) / 最大項目数 + 1（項目数が 0 のときは 0）。
pub fn agent_processing_route(
    tois_multithreaded: bool,
    dont_release_spus: bool,
    num_entries: usize,
    max_entries_per_task: usize,
) -> AgentProcessingRoute {
    if tois_multithreaded && dont_release_spus {
        let num_tasks = if num_entries > 0 {
            (num_entries - 1) / max_entries_per_task + 1
        } else {
            0
        };
        AgentProcessingRoute::JobQueue(num_tasks)
    } else {
        AgentProcessingRoute::ContinuousFallback
    }
}

pub use crate::b043_world_ops::{
    continuous_process_entries, WorldOperationKind, WorldOperationQueue,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handle_set_type_casts() {
        let mut h = TypedBroadPhaseHandle::default();
        h.set_type(0x1ff);
        assert_eq!(h.handle_type, -1);
        h.set_type(5);
        assert_eq!(h.handle_type, 5);
    }

    #[test]
    fn point_impulse_math() {
        let mut m = MotionState {
            inv_mass: 0.5,
            rotation: Mat3::IDENTITY,
            inv_inertia_diag: Vec3::ONE,
            ..Default::default()
        };
        m.apply_point_impulse(Vec4::new(2.0, 0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        assert_eq!(m.velocity, Vec4::new(1.0, 0.0, 0.0, 0.0));
        // r=(0,1,0), imp=(2,0,0) → torque = (0*0-0*0, 0*2-0*0, 0*0-1*2) = (0,0,-2)
        assert_eq!(m.angular_velocity, Vec4::new(0.0, 0.0, -2.0, 0.0));
    }

    #[test]
    fn angular_impulse_identity_rotation() {
        let mut m = MotionState::default();
        m.apply_angular_impulse(
            Vec4::new(1.0, 2.0, 3.0, 4.0),
            Quat::IDENTITY,
            Vec4::new(0.5, 0.5, 0.5, 0.5),
        );
        assert_eq!(m.angular_velocity, Vec4::new(0.5, 1.0, 1.5, 2.0));
    }

    #[test]
    fn node_adjustment() {
        let mut nodes = vec![BpNode { min_x: 10, max_x: 20, min_y: 0, max_y: 0, min_z: 0, max_z: 0 }];
        let new_node = BpNode { min_x: 5, max_x: 30, min_y: 0, max_y: 0, min_z: 0, max_z: 0 };
        adjust_nodes_for_new(&mut nodes, &new_node);
        // mi.min_x = 4: (4-10)>>31 = 1（u32 wrap で符号ビット）, ma.min_x = 28: (28-10)>>31 = 0 → 10+1 = 11
        assert_eq!(nodes[0].min_x, 11);
        // max_x: mi.max_x = 4 → (4-20)>>31 = 1, ma.max_x = 28 → (28-20)>>31 = 0 → 21
        assert_eq!(nodes[0].max_x, 21);
    }

    #[test]
    fn aabb_conversion() {
        let a = AabbUint32 { min: [0x8000, 0, 0], max: [0x8000, 0xffff_0000, 0] };
        let out = convert_aabb_u32_to_u16(&a);
        assert_eq!(out.min[0], 0);
        assert_eq!(out.max[0], 3);
        assert_eq!(out.max[1], 0xffff);
    }

    #[test]
    fn batch_add_plan() {
        assert!(plan_batch_add(0, &[]).is_none());
        let plan = plan_batch_add(5, &[AabbUint16 { min: [1, 2, 3], max: [4, 5, 6] }]).unwrap();
        assert_eq!(plan.new_index, 5);
        assert_eq!(plan.endpoints[0], vec![(1, 5), (4, 5)]);
        assert_eq!(plan.endpoints[2], vec![(3, 5), (6, 5)]);
    }

    #[test]
    fn route_and_tasks() {
        assert_eq!(
            agent_processing_route(true, true, 10, 4),
            AgentProcessingRoute::JobQueue(3)
        );
        assert_eq!(
            agent_processing_route(true, true, 0, 4),
            AgentProcessingRoute::JobQueue(0)
        );
        assert_eq!(
            agent_processing_route(false, true, 10, 4),
            AgentProcessingRoute::ContinuousFallback
        );
    }

}
