//! B092 ドラフト (ラグドール補助 / スケルトンマッパー構築系)。
//! 根拠: 台帳 ledger-G028 のトレース (正典 f3blk_00960000_o2.cpp)。

use crate::nw_b092_pose::SkeletonPoseInput;
use crate::nw_b092_types::*;

/// VA 00961b50 の剛体モーションシーム。
#[derive(Clone, Copy, Debug, Default)]
pub struct HelperBodySink {
    pub set_position_rotation_calls: u32,
    pub linear_velocity: V4,
    pub angular_velocity: V4,
}

/// VA 00961b50: ポーズ列を走査し、骨写像が有効で剛体がある骨について
/// 位置・回転の適用シームを呼び、線形/角速度をゼロ (原典の大域ゼロ
/// ベクトル) に設定する。適用そのものはシーム (applied カウンタ)。
pub fn ragdoll_helper_apply_pose(
    bone_map: &[i32],
    bodies: &mut [Option<HelperBodySink>],
    pose: &[QsTransform],
    mut apply_transform: impl FnMut(&QsTransform),
) {
    let num_bones = bone_map.len();
    let mut i = 0usize;
    if num_bones > 0 {
        loop {
            let rb_index = bone_map[i];
            if rb_index >= 0 {
                if let Some(body) = &mut bodies[rb_index as usize] {
                    apply_transform(&pose[i]);
                    body.set_position_rotation_calls += 1;
                    let zero = V4::new(0.0, 0.0, 0.0, 0.0);
                    body.linear_velocity = zero;
                    body.angular_velocity = zero;
                }
            }
            i += 1;
            if i >= num_bones {
                break;
            }
        }
    }
}

/// VA 00961be0 の対象コレクション。
#[derive(Clone, Debug, Default)]
pub struct CollectSet {
    /// arr08 相当: 要素への参照 ID 列 (0 は空き)。
    pub items: Vec<u32>,
    /// arr14 相当: 追加対象 ID 列。
    pub extra: Vec<u32>,
    /// setThing 済みフラグ列 (items と同長)。
    pub flagged: Vec<bool>,
}

/// VA 00961be0: 先頭要素が有効 (非 0 かつその unk08 が非 0) なら 1 を
/// 返して終わる。そうでなければ items を 1 件拡張 (シーム: 呼び出し側が
/// 拡張後の列を渡す前提で長さだけ進める)、extra の全要素を登録シームへ
/// 渡し、flag が真なら items の全要素へ setThing(1, 0) 相当の印を付けて
/// 0 を返す。unk08 の判定はシーム (unk08_of)。
pub fn collect_register(
    set: &mut CollectSet,
    flag: bool,
    unk08_of: impl Fn(u32) -> u32,
    mut add_obj: impl FnMut(u32),
) -> i32 {
    let first = set.items.first().copied().unwrap_or(0);
    if first != 0 && unk08_of(first) != 0 {
        return 1;
    }
    set.items.push(0);
    set.flagged.push(false);
    for j in 0..set.extra.len() {
        let v = set.extra[j];
        add_obj(v);
    }
    if flag {
        let n = set.items.len();
        for j in 0..n {
            set.flagged[j] = true;
        }
    }
    0
}

/// VA 00961cd0: 骨 1 本のモデル空間ポーズを再帰的に求める。ノードがある
/// 骨はノード変換シームで確定し、無い骨は親を再帰で求めて (ルートは
/// 単位変換) ローカル骨ポーズと掛ける。
pub fn bone_pose_recursive(
    input: &SkeletonPoseInput,
    bone: usize,
    node_pose: &mut impl FnMut(usize, &mut QsTransform) -> bool,
    out: &mut QsTransform,
) {
    let idx = input.node_ids[bone];
    if idx >= 0 && input.node_present[idx as usize] {
        if node_pose(bone, out) {
            return;
        }
    }
    let p = input.parents[bone];
    let mut parent = QsTransform::identity();
    if p >= 0 {
        bone_pose_recursive(input, p as usize, node_pose, &mut parent);
    }
    out.set_mul(&parent, &input.bones[bone]);
}

/// VA 00961f20 のシーム: 時刻における近似変換とモデル空間スケール。
pub struct BoneWorldSeams<'a> {
    /// 剛体がある骨の近似変換 (approxTransformAt 相当)。
    pub approx_transform: &'a dyn Fn(i32) -> Option<Transform>,
    /// モデル空間スケール取得シーム。
    pub model_space_scale: &'a dyn Fn(usize, &mut V4),
}

/// VA 00961f20: 骨のワールド変換を求める。剛体がある骨は近似変換を
/// スケールなし変換へ写しモデル空間スケールを設定する。無い骨は親を
/// 再帰で求め (ルートの親は単位変換)、参照ポーズと掛ける。
/// bodies は骨ごとの剛体有無。
pub fn bone_world_transform(
    parents: &[i32],
    reference_pose: &[QsTransform],
    bodies: &[bool],
    seams: &BoneWorldSeams,
    i: usize,
    out: &mut QsTransform,
) {
    if bodies[i] {
        if let Some(t) = (seams.approx_transform)(i as i32) {
            out.translation = t.translation;
            out.rotation = quat_from_rot(t.rotation);
            (seams.model_space_scale)(i, &mut out.scale);
        }
        return;
    }
    let parent_idx = parents[i];
    let mut world_from_parent = QsTransform::identity();
    if parent_idx >= 0 {
        bone_world_transform(
            parents,
            reference_pose,
            bodies,
            seams,
            parent_idx as usize,
            &mut world_from_parent,
        );
    }
    let parent_from_bone = reference_pose[i];
    out.set_mul(&world_from_parent, &parent_from_bone);
}

/// VA 00962190 の参照オブジェクト。
#[derive(Clone, Copy, Debug, Default)]
pub struct RefCountedPart {
    pub present: bool,
    pub add_ref_calls: u32,
    pub refs: i32,
}

/// VA 00962190: スケルトン参照を保持し、パーツ列と参照列をコピーした後、
/// 存在するパーツへ初期化シームを、存在する参照へ addReference を呼ぶ。
pub fn assemble_skeleton_parts(
    skeleton: usize,
    parts_in: &[bool],
    refs_in: &[bool],
    stored_skeleton: &mut usize,
    parts: &mut Vec<RefCountedPart>,
    refs: &mut Vec<RefCountedPart>,
    mut init_part: impl FnMut(usize),
) {
    *stored_skeleton = skeleton;
    parts.clear();
    parts.extend(parts_in.iter().map(|&p| RefCountedPart {
        present: p,
        ..Default::default()
    }));
    refs.clear();
    refs.extend(refs_in.iter().map(|&p| RefCountedPart {
        present: p,
        ..Default::default()
    }));
    for i in 0..parts.len() {
        if parts[i].present {
            init_part(i);
        }
    }
    for i in 0..refs.len() {
        if refs[i].present {
            refs[i].add_ref_calls += 1;
            refs[i].refs += 1;
        }
    }
}

/// VA 00962570 の構築シーム。
pub struct BuilderSeams<'a> {
    /// ソースの v18() 相当: アイテム ID を返す。
    pub make_item: &'a dyn Fn(usize) -> usize,
    /// リンクの構築 (child, parent, arg) → 結果 ID。
    pub build_link: &'a dyn Fn(usize, usize, usize) -> usize,
    /// 結果オブジェクトの構築 (items, made, skeleton, unk20) → 結果 ID。
    pub build_result: &'a dyn Fn(&[usize], &[usize], usize, usize) -> usize,
}

/// VA 00962570: ソース数 obj・リンク数 a の作業列を作り、各ソースの
/// アイテム化、各リンクの構築 (items[i+1] と items[parents[i+1]])、
/// 結果構築、後片付け (アイテム解放シーム・参照解放シーム) の順に行う。
pub fn build_skeleton_mapper_result(
    sources_len: usize,
    links_len: usize,
    parents: &[i32],
    skeleton: usize,
    unk20: usize,
    arg: usize,
    seams: &BuilderSeams,
    mut release_item: impl FnMut(usize),
    mut release_ref: impl FnMut(usize),
) -> usize {
    let obj = sources_len;
    let a = links_len;
    let mut items = vec![0usize; obj];
    let mut made = vec![0usize; a];
    for i in 0..obj {
        items[i] = (seams.make_item)(i);
    }
    for i in 0..a {
        let child = items[i + 1];
        let parent_item = items[parents[i + 1] as usize];
        made[i] = (seams.build_link)(child, parent_item, arg);
    }
    let result = (seams.build_result)(&items, &made, skeleton, unk20);
    for i in 0..obj {
        release_item(i);
    }
    for i in 0..a {
        release_ref(i);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nw_b092_pose::SkeletonPoseInput;

    #[test]
    fn collect_register_paths() {
        let mut set = CollectSet {
            items: vec![7],
            extra: vec![1, 2],
            flagged: vec![false],
        };
        // 先頭が有効なら即 1。
        assert_eq!(collect_register(&mut set, false, |_| 3, |_| {}), 1);
        // 先頭の unk08 が 0 なら登録して 0、flag で印が付く。
        let mut added = Vec::new();
        let r = collect_register(&mut set, true, |_| 0, |v| added.push(v));
        assert_eq!(r, 0);
        assert_eq!(added, vec![1, 2]);
        assert_eq!(set.items.len(), 2);
        assert!(set.flagged.iter().all(|&f| f));
    }

    #[test]
    fn bone_pose_recursive_chain() {
        let parents = [-1i32, 0];
        let bones = vec![
            QsTransform {
                translation: V4::new(1.0, 0.0, 0.0, 0.0),
                ..Default::default()
            },
            QsTransform {
                translation: V4::new(0.0, 1.0, 0.0, 0.0),
                ..Default::default()
            },
        ];
        let ids = [-1i32, -1];
        let present = [false];
        let input = SkeletonPoseInput {
            parents: &parents,
            bones: &bones,
            node_ids: &ids,
            node_present: &present,
        };
        let mut out = QsTransform::default();
        bone_pose_recursive(&input, 1, &mut |_, _| false, &mut out);
        assert_eq!(out.translation, V4::new(1.0, 1.0, 0.0, 0.0));
    }

    #[test]
    fn build_result_order() {
        let parents = [-1i32, 0, 0];
        let seams = BuilderSeams {
            make_item: &|i| i + 100,
            build_link: &|child, parent, _arg| child * 1000 + parent,
            build_result: &|items, made, _s, _u| items.len() * 10 + made.len(),
        };
        let mut released = Vec::new();
        let mut unref = Vec::new();
        let r = build_skeleton_mapper_result(
            3,
            2,
            &parents,
            5,
            6,
            7,
            &seams,
            |i| released.push(i),
            |i| unref.push(i),
        );
        assert_eq!(r, 32);
        assert_eq!(released, vec![0, 1, 2]);
        assert_eq!(unref, vec![0, 1]);
    }
}
