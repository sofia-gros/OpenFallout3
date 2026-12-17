//! プレイヤーのカメラノード姿勢合成と補助関数。
//! `actor.rs` から分離した自由関数群 (ファイル行数上限対応)。

use crate::camera::CameraNodePose;
use fo3_gamebryo_core::NiTransform;
use fo3_nif::NifFile;
use fo3_render::animation::SkeletonPose;
use fo3_render::scene::bones::recompute_bone_world_maps_with_pose;
use glam::{Mat3, Quat, Vec3};
use std::collections::HashMap;

/// スケルトン NIF とポーズから、指定名ノードのワールド変換を合成する。
///
/// 合成はレンダラの FK 再計算 ([`recompute_bone_world_maps_with_pose`])
/// をそのまま使い、基準変換 (アクターのワールド変換) を前から掛ける。
/// Gamebryo のノード・ワールド変換の読み出し (原典 FUN_0076f560 の
/// Find + GetWorldTranslate、FUN_0077d670 の視点決定) に対応する。
pub fn camera_node_pose(
    skeleton: &NifFile,
    pose: &SkeletonPose,
    root: &NiTransform,
    node_name: &str,
) -> Option<CameraNodePose> {
    let mut by_index = HashMap::new();
    let mut by_name = HashMap::new();
    recompute_bone_world_maps_with_pose(skeleton, pose, &mut by_index, &mut by_name);
    let local = by_name.get(node_name)?;
    let world = root.to_mat4() * *local;
    Some(CameraNodePose {
        world_position: world.col(3).truncate(),
        world_rotation: Mat3::from_cols(
            world.x_axis.truncate().normalize(),
            world.y_axis.truncate().normalize(),
            world.z_axis.truncate().normalize(),
        ),
    })
}

/// 昇順の除去インデックス一覧に対して生インデックスを再マップする。
/// 除去された要素自身は None、そうでなければ前方に詰めた位置を返す。
pub fn remap_index(idx: usize, removed: &[usize]) -> Option<usize> {
    match removed.binary_search(&idx) {
        Ok(_) => None,
        Err(pos) => Some(idx - pos),
    }
}

/// 一人称腕スケルトンのワールド回転。モデルの正面 (+Y) をカメラ視線方向へ
/// 合わせる: まず -90° オフセット付きの Yaw 回転で水平視線に合わせ、
/// カメラの右軸まわりの Pitch 回転を合成する。
///
/// かつて腕アクターの描画配置に使った回転だが、原典の一人称モデルは
/// アクター従属であり目位置へは置かない (Step 17 スライス2 で配置を
/// アクター基準へ是正)。本関数は Camera1st ノード回転の導出約束事
/// (camera.rs) と単体テストが参照する数学として残す。
#[allow(dead_code)]
pub fn first_person_arms_rotation(yaw: f32, pitch: f32) -> Quat {
    let right = Vec3::new(yaw.sin(), -yaw.cos(), 0.0);
    Quat::from_axis_angle(right, pitch)
        * Quat::from_rotation_z(yaw - std::f32::consts::FRAC_PI_2)
}
