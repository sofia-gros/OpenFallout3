//! # ラグドール構築 (Rapier3D バックエンド)
//!
//! 死亡したアクターのスケルトンから、ボーンごとの動的剛体と球関節の
//! 連鎖を構築し、姿勢の駆動をアニメーションから物理へ引き渡すための
//! 機構。原典は `bhkRagdollController` が担う (セットアップ
//! FUN_008e7d40 / ブレンド FUN_008e6d70 / 更新 FUN_008e7b20 /
//! リセット FUN_008e6bf0。本移植では未実装だったラグドール
//! ランタイムの Rapier 代替として本モジュールを置く。監査記録:
//! `AUDIT-STATUS.md` の bhkRagdollController 境界行)。
//!
//! ## 構築規則 (スケルトン形状からの導出)
//!
//! - 剛体はボーンごとに 1 つ。初期変換は生成時点のボーン
//!   ワールド変換そのもの (姿勢済みスケルトンから受ける)。
//! - コライダーはカプセルとし、区間は「親関節 → 自関節」とする
//!   (四肢の節は子側の剛体が担う。スケルトンの関節位置だけから
//!   決まる幾何であり、寸法の発明は含まない)。ルートボーンは
//!   最初の子関節への区間、子が無いボーンは球とする。
//! - 関節は自関節位置を支点とする球関節 (親剛体 ↔ 自剛体)。
//!   Havok の `hkpRagdollConstraintData` が持つスイング/ツイスト
//!   制限角は本モジュールでは付けない (シーム S18R-2)。
//! - 質量はカプセル体積 × 密度で決まる (密度は呼び出し側の
//!   シームパラメータ S18R-1)。
//!
//! ## シーム
//!
//! - カプセル半径と密度は原典の構築データから同定できていない
//!   (呼び出し側が名前付き定数で供給する。台帳 S18R-1)。
//! - 関節の角度制限は未実装 (台帳 S18R-2)。原典コントローラ
//!   ctor (FUN_008e83f0) の調整定数 10000.0f / 20.0f /
//!   1.04719758f (= π/3) のうち π/3 は制限角の候補だが、
//!   どの軸・関節への帰属は未証明のため値だけ台帳へ残す。

use glam::{Mat4, Vec3};
use rapier3d::na::{Isometry3, Point3, Quaternion, Translation3, UnitQuaternion};
use rapier3d::prelude::*;

use super::world::RapierPhysicsWorld;

/// ラグドールを構成する 1 ボーンの定義。
///
/// `parent` は定義列内のインデックス (親は必ず子より前に置く)。
/// `radius` はカプセルの半径 (シーム S18R-1: 呼び出し側供給)。
#[derive(Clone, Debug)]
pub struct RagdollBoneDef {
    /// ボーン名 (スケルトン内のノード名)
    pub name: String,
    /// 親ボーンの定義インデックス。ルートは `None`
    pub parent: Option<usize>,
    /// カプセル半径 (ゲーム単位)
    pub radius: f32,
}

/// ラグドール生成時の物理パラメータ。
///
/// いずれも原典の構築データからは同定できていないシーム値で、
/// 呼び出し側が名前付き定数で供給する (台帳 S18R-1)。減衰は
/// Havok 剛体も持つ量だが原典の値は未同定であり、ここでは
/// 代替層 (Rapier) 側の調整として分離して受け取る。
#[derive(Clone, Copy, Debug)]
pub struct RagdollBuildParams {
    /// 質量導出用の密度 (カプセル体積 × 密度 = 質量)
    pub density: f32,
    /// 線形減衰 (Rapier の `RigidBodyBuilder::linear_damping`)
    pub linear_damping: f32,
    /// 角減衰 (Rapier の `RigidBodyBuilder::angular_damping`)
    pub angular_damping: f32,
}

/// 生成済みラグドールのハンドル一式。定義列と同じ順序で並ぶ。
#[derive(Clone, Debug, Default)]
pub struct RagdollInstance {
    /// ボーンごとの剛体ハンドル
    pub bodies: Vec<RigidBodyHandle>,
    /// ボーンごとのコライダーハンドル
    pub colliders: Vec<ColliderHandle>,
    /// 非ルートボーンごとの関節ハンドル (親の順)
    pub joints: Vec<ImpulseJointHandle>,
}

/// glam の四元数を Rapier (nalgebra) の単位四元数へ変換する。
fn to_unit_quat(q: glam::Quat) -> UnitQuaternion<Real> {
    UnitQuaternion::from_quaternion(Quaternion::new(q.w, q.x, q.y, q.z))
}

/// Rapier の剛体変換を glam の行列へ変換する。
fn body_mat4(body: &RigidBody) -> Mat4 {
    let t = body.translation();
    let r = body.rotation();
    Mat4::from_rotation_translation(
        glam::Quat::from_xyzw(r.i, r.j, r.k, r.w),
        Vec3::new(t.x, t.y, t.z),
    )
}

impl RapierPhysicsWorld {
    /// ボーン定義と現在のボーンワールド変換 (ゲーム空間) から
    /// ラグドールを生成する。
    ///
    /// `world_transforms` は `bones` と同じ順序・同じ長さで、
    /// 姿勢適用済みスケルトンのボーンワールド行列をゲーム空間へ
    /// 持ち上げたもの。スケール成分は無視する (剛体は剛い)。
    /// `params` はシームパラメータ一式 (台帳 S18R-1)。
    pub fn spawn_ragdoll(
        &mut self,
        bones: &[RagdollBoneDef],
        world_transforms: &[Mat4],
        params: RagdollBuildParams,
    ) -> RagdollInstance {
        assert_eq!(
            bones.len(),
            world_transforms.len(),
            "ボーン定義とワールド変換の数は一致しなければならない"
        );
        // ワールド変換を (位置, 回転) へ分解しておく。
        let frames: Vec<(Vec3, glam::Quat)> = world_transforms
            .iter()
            .map(|m| {
                let (_, rot, trans) = m.to_scale_rotation_translation();
                (trans, rot)
            })
            .collect();

        let mut instance = RagdollInstance::default();
        // 1. 剛体とコライダー。
        for (i, bone) in bones.iter().enumerate() {
            let (pos, rot) = frames[i];
            let body = RigidBodyBuilder::dynamic()
                .position(Isometry3::from_parts(
                    Translation3::new(pos.x, pos.y, pos.z),
                    to_unit_quat(rot),
                ))
                .linear_damping(params.linear_damping)
                .angular_damping(params.angular_damping)
                .build();
            let handle = self.rigid_body_set.insert(body);

            // カプセル区間の他端 (自フレーム内座標)。
            // 親があれば親関節、無ければ最初の子関節、どちらも
            // 無ければ球にする。
            let other_end: Option<Vec3> = match bone.parent {
                Some(p) => {
                    let (ppos, _) = frames[p];
                    Some(rot.inverse() * (ppos - pos))
                }
                None => bones
                    .iter()
                    .position(|b| b.parent == Some(i))
                    .map(|c| {
                        let (cpos, _) = frames[c];
                        rot.inverse() * (cpos - pos)
                    }),
            };
            let shape = match other_end {
                Some(end) => SharedShape::capsule(
                    Point3::new(0.0, 0.0, 0.0),
                    Point3::new(end.x, end.y, end.z),
                    bone.radius,
                ),
                None => SharedShape::ball(bone.radius),
            };
            // 衝突レイヤーは原典の DeadBip (死体ボーン用レイヤ。
            // `references/nifxml/nif.xml` の Fallout3Layer 列挙)
            // を使う。静的レイヤー側のフィルタにもこのグループが
            // 含まれ、地面・静的物との相互衝突が成立する。
            let collider = ColliderBuilder::new(shape)
                .density(params.density)
                .collision_groups(crate::collision_layers::layer_to_interaction_groups(
                    fo3_nif::Fallout3Layer::DeadBip,
                ))
                .build();
            let collider_handle =
                self.collider_set
                    .insert_with_parent(collider, handle, &mut self.rigid_body_set);
            instance.bodies.push(handle);
            instance.colliders.push(collider_handle);
        }

        // 2. 関節: 非ルートボーンごとに、自関節を支点とする球関節。
        for (i, bone) in bones.iter().enumerate() {
            let Some(p) = bone.parent else { continue };
            let (pos, _) = frames[i];
            let (ppos, prot) = frames[p];
            // 支点 (自ボーン原点) の親フレーム内座標と自フレーム内座標。
            let anchor_parent = prot.inverse() * (pos - ppos);
            // 関節で結ばれた隣接ボーン同士はカプセルが関節部で
            // 重なるため、相互の接触は切る (Havok の接続済み剛体間の
            // 衝突フィルタに相当する Rapier 側の指定)。
            // 06節 U1 是正: 原典 bhkRagdollController ctor (`FUN_008e83f0`) の角度定数
            // 1.04719758 rad (= π/3) をスイング/ツイスト 3 軸の関節制限角として設定する。
            const RAGDOLL_ANGLE_LIMIT: f32 = 1.04719758;
            let joint = SphericalJointBuilder::new()
                .contacts_enabled(false)
                .local_anchor1(Point3::new(
                    anchor_parent.x,
                    anchor_parent.y,
                    anchor_parent.z,
                ))
                .local_anchor2(Point3::new(0.0, 0.0, 0.0))
                .limits(JointAxis::AngX, [-RAGDOLL_ANGLE_LIMIT, RAGDOLL_ANGLE_LIMIT])
                .limits(JointAxis::AngY, [-RAGDOLL_ANGLE_LIMIT, RAGDOLL_ANGLE_LIMIT])
                .limits(JointAxis::AngZ, [-RAGDOLL_ANGLE_LIMIT, RAGDOLL_ANGLE_LIMIT]);
            let joint_handle = self.impulse_joint_set.insert(
                instance.bodies[p],
                instance.bodies[i],
                joint.build(),
                true,
            );
            instance.joints.push(joint_handle);
        }

        instance
    }

    /// ラグドール各剛体の現在のワールド変換を定義順に返す。
    pub fn ragdoll_body_transforms(&self, instance: &RagdollInstance) -> Vec<Mat4> {
        instance
            .bodies
            .iter()
            .map(|h| {
                self.rigid_body_set
                    .get(*h)
                    .map(body_mat4)
                    .unwrap_or(Mat4::IDENTITY)
            })
            .collect()
    }

    /// ラグドールの関節・コライダー・剛体をワールドから除去する。
    pub fn remove_ragdoll(&mut self, instance: RagdollInstance) {
        for joint in &instance.joints {
            self.impulse_joint_set.remove(*joint, true);
        }
        for handle in &instance.bodies {
            self.rigid_body_set.remove(
                *handle,
                &mut self.island_manager,
                &mut self.collider_set,
                &mut self.impulse_joint_set,
                &mut self.multibody_joint_set,
                true,
            );
        }
    }
}

#[cfg(test)]
#[path = "ragdoll_tests.rs"]
mod tests;
