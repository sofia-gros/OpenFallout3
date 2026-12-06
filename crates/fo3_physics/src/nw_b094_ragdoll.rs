//! ラグドール/スケルトンのポーズ同期の下書き。
use crate::nw_b094_vec::V4;

/// 008e2480 の 1 骨分の入出力。
#[derive(Clone, Debug, PartialEq)]
pub struct RagdollBone {
    pub translate: V4,
    pub rotate: [f32; 4],
    pub has_collision: bool,
    pub is_blend_collision: bool,
    pub blend_dirty: bool,
}
/// 008e2480: 局所ポーズ（シーム列）を逆スケールで平行移動に反映し回転を写す。
/// 衝突がブレンド型なら dirty を立てる。
pub fn sync_ragdoll_pose(bones: &mut [RagdollBone], locals: &[V4], scale: f32) {
    let inv = 1.0 / scale;
    for (i, b) in bones.iter_mut().enumerate() {
        let mut t = locals[i];
        t = t.mul4(inv);
        b.translate = t;
        if b.has_collision && b.is_blend_collision {
            b.blend_dirty = true;
        }
    }
}

/// 008e1dd0: 全骨について変換（シーム）を scale 倍した平行移動で局所ポーズへ書く。
pub fn fill_pose_from_attachments(attachments: &[V4], scale: f32) -> Vec<V4> {
    attachments
        .iter()
        .map(|t| {
            let mut v = *t;
            v.x *= scale;
            v.y *= scale;
            v.z *= scale;
            v.w *= scale;
            v
        })
        .collect()
}

/// 008e2bb0 のマッピング 1 件。
#[derive(Clone, Copy, Debug)]
pub struct Mapping {
    pub bone_a: i32,
    pub bone_b: i32,
    pub lock_translation_b: bool,
    pub has_rigid_body_user: bool,
    pub a_from_b_translation: V4,
}
/// 008e2bb0: ソース/マッパが欠ければ即 true。
/// それ以外は、平行移動ロック骨に対応する物理オブジェクトが無い骨について
/// 変換平行移動の長さが 0.01 を超えたら true（警告シームを呼ぶ）。
pub fn validate_mappings(
    has_source: bool,
    mappers: &[Vec<Mapping>; 2],
    warn: &mut dyn FnMut(f32),
) -> bool {
    if !has_source || mappers[0].is_empty() && mappers[1].is_empty() && !has_source {
        return true;
    }
    if !has_source {
        return true;
    }
    let mut ret = false;
    for mapper in mappers.iter() {
        for m in mapper.iter() {
            if m.lock_translation_b && !m.has_rigid_body_user {
                let err = m.a_from_b_translation.len3();
                if err > 0.01 {
                    warn(err);
                }
                ret = true;
            }
        }
    }
    ret
}

/// 008e2af0: 3 要素へ hidden を順に設定し、対象（シーム）がある場合、
/// 全て表示なら対象へ渡し、そうでなければ group 番号が 0 の時だけ登録する。
#[derive(Default)]
pub struct HiddenGroup {
    pub hidden: [bool; 3],
    pub group_id: i32,
    pub passed_to_target: bool,
    pub registered: bool,
}
pub fn set_hidden_trio(g: &mut HiddenGroup, a: bool, b: bool, c: bool, has_target: bool) {
    g.hidden = [a, b, c];
    if has_target {
        if !a && !b && !c {
            g.passed_to_target = true;
        } else if g.group_id == 0 {
            g.registered = true;
        }
    }
}

/// 008e7130: レコード列から骨配列・変換・親配列を同数で組み立てる骨格生成の核。
pub fn build_skeleton_records(records: &[(i32, V4, i16)]) -> (Vec<i32>, Vec<V4>, Vec<i16>) {
    let n = records.len();
    let mut bones = Vec::with_capacity(n);
    let mut transforms = Vec::with_capacity(n);
    let mut parents = Vec::with_capacity(n);
    for (name, t, p) in records {
        bones.push(*name);
        transforms.push(*t);
        parents.push(*p);
    }
    (bones, transforms, parents)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sync_scales_and_dirties() {
        let mut bones = vec![RagdollBone { translate: V4::default(), rotate: [0.0; 4], has_collision: true, is_blend_collision: true, blend_dirty: false }];
        sync_ragdoll_pose(&mut bones, &[V4::new(2.0, 0.0, 0.0, 0.0)], 2.0);
        assert_eq!(bones[0].translate.x, 1.0);
        assert!(bones[0].blend_dirty);
    }
    #[test]
    fn fill_scales_translation() {
        let out = fill_pose_from_attachments(&[V4::new(1.0, 2.0, 3.0, 4.0)], 2.0);
        assert_eq!(out[0], V4::new(2.0, 4.0, 6.0, 8.0));
    }
    #[test]
    fn validate_locks() {
        let m = [vec![Mapping { bone_a: 0, bone_b: 1, lock_translation_b: true, has_rigid_body_user: false, a_from_b_translation: V4::new(0.02, 0.0, 0.0, 0.0) }], vec![]];
        let mut warned = 0.0;
        assert!(validate_mappings(true, &m, &mut |e| warned = e));
        assert!((warned - 0.02).abs() < 1e-6);
        assert!(validate_mappings(false, &m, &mut |_| {}));
    }
    #[test]
    fn hidden_trio_paths() {
        let mut g = HiddenGroup::default();
        set_hidden_trio(&mut g, false, false, false, true);
        assert!(g.passed_to_target);
        let mut g2 = HiddenGroup::default();
        set_hidden_trio(&mut g2, true, false, false, true);
        assert!(g2.registered);
    }
}
