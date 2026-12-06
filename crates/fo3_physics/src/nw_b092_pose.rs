//! B092 ドラフト (ポーズマッチング / ラグドール変換系)。
//! 根拠: 台帳 ledger-G028 のトレース (正典 f3blk_00960000_o2.cpp)。
//! 未モデル化の callee は名前つきシーム (クロージャ引数) として分離する。

use crate::nw_b092_types::*;

/// ポーズマッチングユーティリティの骨インデックス (VA 00960090)。
#[derive(Clone, Copy, Debug, Default)]
pub struct PoseMatchingUtility {
    pub root_bone_idx: usize,
    pub other_bone_idx: usize,
    pub another_bone_idx: usize,
}

/// VA 00960090: 3 骨の平行移動から基準フレームのクォータニオンを作る。
/// トレース順: bodyAxis = other - root を正規化、otherAxis = another - root
/// を正規化、up = otherAxis × bodyAxis を正規化、right = up × bodyAxis を
/// 正規化、up = bodyAxis × right で組み直し、列 (right, up, bodyAxis) の
/// 回転をクォータニオン化する。
pub fn pose_frame_quaternion(util: &PoseMatchingUtility, pose_model_space: &[QsTransform]) -> V4 {
    let root = pose_model_space[util.root_bone_idx].translation;
    let other = pose_model_space[util.other_bone_idx].translation;
    let another = pose_model_space[util.another_bone_idx].translation;
    let body_axis = V4::sub4(other, root).normalize3();
    let other_axis = V4::sub4(another, root).normalize3();
    let up0 = V4::cross(other_axis, body_axis).normalize3();
    let right = V4::cross(up0, body_axis).normalize3();
    let up = V4::cross(body_axis, right);
    quat_from_rot(Rot3::from_cols(right, up, body_axis))
}

/// VA 00960820 のシーム: モデル上方向と姿勢回転から得るベクトル列。
/// 第 2 引数は姿勢回転クォータニオンで、戻り値は候補ベクトル列。
pub struct PoseDirectionSet {
    pub directions: Vec<V4>,
}

/// VA 00960820: 候補方向のうち姿勢回転ベクトルとの内積が最も 1 に近い
/// もののインデックスを返す。out_dist は初期値 (原典の大域定数シーム)
/// から 1 - |dot| の最小値へ更新される。
pub fn find_best_pose_direction(
    pose: &[QsTransform],
    util: &PoseMatchingUtility,
    model_up: V4,
    initial_best: f32,
    directions_for_up: impl Fn(V4, V4) -> Vec<V4>,
    out_dist: &mut f32,
) -> i32 {
    let pose_rotation = pose_frame_quaternion(util, pose);
    let candidates = directions_for_up(model_up, pose_rotation);
    *out_dist = initial_best;
    let mut best: i32 = -1;
    for (i, p) in candidates.iter().enumerate() {
        let mut d = pose_rotation.dot4(*p);
        d = d.abs();
        d = 1.0 - d;
        if d < *out_dist {
            *out_dist = d;
            best = i as i32;
        }
    }
    best
}

/// VA 009608e0 の出力: ツイスト変換と全体変換。
#[derive(Clone, Copy, Debug, Default)]
pub struct PoseMatchResult {
    pub twist: QsTransform,
    pub full: QsTransform,
}

/// VA 009608e0: ソース/ターゲット両ポーズのフレーム回転差から全体変換を
/// 組み、ツイスト変換へコピーした後、モデル上方向まわりのツイスト成分を
/// 差し引く。回転差 (q1 と q0 の逆積) と軸・角の抽出、軸まわり回転の
/// 構築はシーム。
pub fn match_pose(
    root_index: usize,
    model_up: V4,
    source_pose: &[QsTransform],
    target_pose: &[QsTransform],
    util: &PoseMatchingUtility,
    rotation_between: impl Fn(V4, V4) -> V4,
    swing_axis_angle: impl Fn(V4, V4) -> (V4, f32),
    rotation_about_axis: impl Fn(V4, f32) -> V4,
) -> PoseMatchResult {
    let q0 = pose_frame_quaternion(util, source_pose);
    let q1 = pose_frame_quaternion(util, target_pose);
    let mut full = QsTransform::identity();
    full.translation = target_pose[root_index].translation;
    full.rotation = rotation_between(q1, q0);
    let rotated = rot_from_quat(full.rotation).rotate_dir(source_pose[root_index].translation);
    full.translation = V4::sub4(full.translation, rotated);
    let mut twist = full;
    let (axis, angle) = swing_axis_angle(full.rotation, model_up);
    let _ = axis;
    twist.rotation = rotation_about_axis(model_up, angle);
    PoseMatchResult { twist, full }
}

/// VA 00960b80: 3 つの u16 と Vec4 を保持するレコードの構築。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoneTripleRecord {
    pub a: u16,
    pub b: u16,
    pub c: u16,
    pub v: V4,
}

pub fn bone_triple_record_new(a: u16, b: u16, c: u16, v: V4) -> BoneTripleRecord {
    BoneTripleRecord { a, b, c, v }
}

/// VA 00960c70 / 00961cd0 共通のスケルトン入力。
pub struct SkeletonPoseInput<'a> {
    /// 骨ごとの親インデックス (-1 でルート)。
    pub parents: &'a [i32],
    /// 骨ごとのローカルポーズ。
    pub bones: &'a [QsTransform],
    /// ノードインデックスへの写像 (-1 で無し)。
    pub node_ids: &'a [i32],
    /// ノードが存在するか (None 要素が該当)。
    pub node_present: &'a [bool],
}

/// VA 00960c70: スキンからモデル空間ポーズを組み立てる。ノードがある骨は
/// ノード変換の取得シーム (node_pose) で確定し次へ進み、無い骨は親の
/// ポーズ (ルートは単位変換) とローカル骨ポーズの積にする。
/// node_pose は (骨番号, 出力先) を受け取り確定したかを返すシーム。
pub fn build_pose_model_space(
    input: &SkeletonPoseInput,
    poses: &mut [QsTransform],
    mut node_pose: impl FnMut(usize, &mut QsTransform) -> bool,
) {
    let count = input.parents.len();
    for i in 0..count {
        let id = input.node_ids[i];
        if id >= 0 && input.node_present[id as usize] {
            if node_pose(i, &mut poses[i]) {
                continue;
            }
        }
        let parent = input.parents[i];
        let mut src = QsTransform::identity();
        if parent >= 0 {
            src = poses[parent as usize];
        }
        let mut out = QsTransform::identity();
        out.set_mul(&src, &input.bones[i]);
        poses[i] = out;
    }
}

/// VA 00960f40: モデル空間ポーズを組み立て (00960c70)、ワールド→モデル
/// 逆変換を各骨へ左から掛ける。
pub fn ragdoll_pose_to_model_space(
    input: &SkeletonPoseInput,
    pose_out: &mut [QsTransform],
    world_from_model: &QsTransform,
    node_pose: impl FnMut(usize, &mut QsTransform) -> bool,
) {
    build_pose_model_space(input, pose_out, node_pose);
    let mut model_from_world = QsTransform::identity();
    model_from_world.set_inverse(world_from_model);
    let num_bones = pose_out.len();
    for i in 0..num_bones {
        let mut next = QsTransform::identity();
        next.set_mul(&model_from_world, &pose_out[i]);
        pose_out[i] = next;
    }
}

/// 剛体への適用シーム (VA 00961300 / 00961550 共通)。
#[derive(Clone, Copy, Debug, Default)]
pub struct RigidBodySink {
    pub position: V4,
    pub rotation: V4,
    pub linear_velocity: V4,
    pub angular_velocity: V4,
    pub present: bool,
}

/// VA 00961300: ポーズを剛体へ適用する。骨ごとに剛体があれば
/// ワールド変換との積を作り回転を正規化し、位置・回転を設定して
/// 線形/角速度をゼロにする。剛体の取得はシーム (bodies の Some/None)。
pub fn apply_pose_to_rigid_bodies(
    num_bones: usize,
    pose_in: &[QsTransform],
    world_from_model: &QsTransform,
    bodies: &mut [Option<RigidBodySink>],
) {
    for b in 0..num_bones {
        if let Some(body) = &mut bodies[b] {
            let mut rb_transform = QsTransform::identity();
            rb_transform.set_mul(world_from_model, &pose_in[b]);
            rb_transform.rotation = quat_normalize(rb_transform.rotation);
            body.position = rb_transform.translation;
            body.rotation = rb_transform.rotation;
            body.linear_velocity = V4::new(0.0, 0.0, 0.0, 0.0);
            body.angular_velocity = V4::new(0.0, 0.0, 0.0, 0.0);
            body.present = true;
        }
    }
}

/// VA 00961550: 2 ポーズ間の差分から剛体の位置・回転と線形/角速度を設定。
/// 角速度は回転差クォータニオンの軸・角 × (1/timestep)、軸が無効なら 0。
pub fn apply_pose_pair_to_rigid_bodies(
    num_bones: usize,
    pose_a: &[QsTransform],
    world_a: &QsTransform,
    pose_b: &[QsTransform],
    world_b: &QsTransform,
    timestep: f32,
    bodies: &mut [Option<RigidBodySink>],
) {
    let inv_timestep = 1.0 / timestep;
    for b in 0..num_bones {
        if let Some(body) = &mut bodies[b] {
            let mut ta = QsTransform::identity();
            ta.set_mul(world_a, &pose_a[b]);
            ta.rotation = quat_normalize(ta.rotation);
            let mut tb = QsTransform::identity();
            tb.set_mul(world_b, &pose_b[b]);
            tb.rotation = quat_normalize(tb.rotation);
            body.position = tb.translation;
            body.rotation = tb.rotation;
            let lin = V4::sub4(tb.translation, ta.translation).mul4(inv_timestep);
            body.linear_velocity = lin;
            let quat_dif = quat_normalize(quat_mul(tb.rotation, quat_conj(ta.rotation)));
            let angular = if !quat_has_valid_axis(quat_dif) {
                V4::new(0.0, 0.0, 0.0, 0.0)
            } else {
                let angle = quat_angle(quat_dif);
                quat_axis(quat_dif).mul4(angle * inv_timestep)
            };
            body.angular_velocity = angular;
            body.present = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose_at(x: f32, y: f32, z: f32) -> QsTransform {
        QsTransform {
            translation: V4::new(x, y, z, 0.0),
            ..Default::default()
        }
    }

    #[test]
    fn frame_quaternion_identity_axes() {
        // root=(0,0,0), other=(1,0,0), another=(0,0,1):
        // bodyAxis=(1,0,0), otherAxis=(0,0,1), up=cross(other,body)=(0,1,0),
        // right=cross(up,body)=(0,0,-1)... 列 (right,up,body) の回転。
        let util = PoseMatchingUtility {
            root_bone_idx: 0,
            other_bone_idx: 1,
            another_bone_idx: 2,
        };
        let pose = vec![pose_at(0.0, 0.0, 0.0), pose_at(1.0, 0.0, 0.0), pose_at(0.0, 0.0, 1.0)];
        let q = pose_frame_quaternion(&util, &pose);
        // right=(0,0,-1), up=(0,1,0), body=(1,0,0) は直交系でトレース 1。
        let len = q.dot4(q).sqrt();
        assert!((len - 1.0).abs() < 1e-5);
        let r = rot_from_quat(q);
        assert!((r.col0.z + 1.0).abs() < 1e-5);
        assert!((r.col1.y - 1.0).abs() < 1e-5);
        assert!((r.col2.x - 1.0).abs() < 1e-5);
    }

    #[test]
    fn best_direction_picks_closest() {
        let util = PoseMatchingUtility {
            root_bone_idx: 0,
            other_bone_idx: 1,
            another_bone_idx: 2,
        };
        let pose = vec![pose_at(0.0, 0.0, 0.0), pose_at(1.0, 0.0, 0.0), pose_at(0.0, 1.0, 0.0)];
        let mut out = 0.0f32;
        let best = find_best_pose_direction(
            &pose,
            &util,
            V4::new(0.0, 1.0, 0.0, 0.0),
            1.0e30,
            |_up, q| vec![V4::new(0.0, 0.0, 0.0, 0.0), q],
            &mut out,
        );
        assert_eq!(best, 1);
        assert!(out.abs() < 1e-5);
    }

    #[test]
    fn build_pose_parent_chain() {
        let parents = [-1i32, 0, 1];
        let bones = vec![
            pose_at(1.0, 0.0, 0.0),
            pose_at(0.0, 2.0, 0.0),
            pose_at(0.0, 0.0, 3.0),
        ];
        let ids = [-1i32, -1, -1];
        let present = [false];
        let input = SkeletonPoseInput {
            parents: &parents,
            bones: &bones,
            node_ids: &ids,
            node_present: &present,
        };
        let mut poses = vec![QsTransform::default(); 3];
        build_pose_model_space(&input, &mut poses, |_, _| false);
        assert_eq!(poses[0].translation, V4::new(1.0, 0.0, 0.0, 0.0));
        assert_eq!(poses[1].translation, V4::new(1.0, 2.0, 0.0, 0.0));
        assert_eq!(poses[2].translation, V4::new(1.0, 2.0, 3.0, 0.0));
    }

    #[test]
    fn apply_pose_pair_velocity() {
        let mut bodies = vec![Some(RigidBodySink::default())];
        let pa = vec![pose_at(0.0, 0.0, 0.0)];
        let pb = vec![pose_at(2.0, 0.0, 0.0)];
        let id = QsTransform::identity();
        apply_pose_pair_to_rigid_bodies(1, &pa, &id, &pb, &id, 0.5, &mut bodies);
        let b = bodies[0].unwrap();
        assert_eq!(b.position, V4::new(2.0, 0.0, 0.0, 0.0));
        assert_eq!(b.linear_velocity, V4::new(4.0, 0.0, 0.0, 0.0));
        assert_eq!(b.angular_velocity, V4::new(0.0, 0.0, 0.0, 0.0));
    }
}
