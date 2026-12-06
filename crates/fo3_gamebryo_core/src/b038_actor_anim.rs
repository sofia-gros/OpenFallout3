//! B038 下書き: アクターアニメーション系の計算トレース移植。
//!
//! 変換の QS 形式化、パーティクル表の構築、ブレンドコントローラの
//! 更新を扱う。スケルトン／ポーズ操作は名前つきシームとして明示する。

/// 4 成分ベクトル／クォータニオン。
pub type Vec4 = [f32; 4];

/// 行列からクォータニオンを作るシームの結果（x, y, z, w 順）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuatParts {
    /// x 成分。
    pub vector_x: f32,
    /// y 成分。
    pub vector_y: f32,
    /// z 成分。
    pub vector_z: f32,
    /// スカラー部。
    pub scalar: f32,
}

/// QS 変換。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QsTransform {
    /// 回転（y, z, w, x の並べ替え済み）。
    pub rotation: Vec4,
    /// 平行移動。
    pub translation: Vec4,
    /// 一様スケール（全成分同値）。
    pub scale: Vec4,
}

/// 通常変換から QS 変換へ: クォータニオン成分を (y, z, w, x) へ
/// 並べ替えて正規化シームを通し、平行移動へ単位係数を掛け、
/// スケールを全成分へ広げる。
pub fn to_qs_transform(
    orientation: &[[f32; 3]; 3],
    quat_from_matrix: &dyn Fn(&[[f32; 3]; 3]) -> QuatParts,
    normalize: &mut dyn FnMut(&mut Vec4),
    translate: [f32; 3],
    unit_scale: f32,
    scale: f32,
) -> QsTransform {
    let q = quat_from_matrix(orientation);
    let mut rotation = [q.vector_y, q.vector_z, q.scalar, q.vector_x];
    normalize(&mut rotation);
    QsTransform {
        rotation,
        translation: [
            translate[0] * unit_scale,
            translate[1] * unit_scale,
            translate[2] * unit_scale,
            0.0,
        ],
        scale: [scale; 4],
    }
}

/// パーティクル表のスクラッチ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntryScratch {
    /// 所有者 ID。
    pub owner: i32,
    /// 軸 C。
    pub axis_c: Vec4,
    /// 軸 D。
    pub axis_d: Vec4,
    /// 強さ。
    pub strength: f32,
    /// 閾値。
    pub threshold: f32,
    /// 半径。
    pub radius: f32,
    /// 第 1 添字。
    pub first: i32,
    /// 第 2 添字。
    pub second: i32,
    /// 第 3 添字。
    pub third: i32,
}

impl Default for EntryScratch {
    fn default() -> Self {
        EntryScratch {
            owner: 0,
            axis_c: [0.0; 4],
            axis_d: [0.0; 4],
            strength: 0.0,
            threshold: 0.0,
            radius: 0.0,
            first: -1,
            second: -1,
            third: -1,
        }
    }
}

/// 表のエントリ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TableEntry {
    /// 生成されたレコード（スクラッチの写し）。
    pub record: Option<EntryScratch>,
    /// マッピング先。
    pub mapped: Option<i32>,
}

/// パーティクル表構築のシーム群。
pub struct ParticleSeams<'a> {
    /// 準備シーム: スクラッチを整え成否を返す。
    pub prepare: &'a mut dyn FnMut(&mut EntryScratch, usize) -> bool,
    /// 名前からフォームを解決するシーム（actor, linked, nested の ID 群）。
    pub resolve_chain: &'a mut dyn FnMut(usize) -> (Option<usize>, Option<usize>, Option<usize>),
    /// フォームからリソース ID を得るシーム。
    pub resource_of: &'a mut dyn FnMut(usize) -> usize,
    /// ジオメトリ拡張量シーム。
    pub expansion_of: &'a mut dyn FnMut(Option<usize>) -> f32,
    /// リソースから素材名 ID を得るシーム。
    pub material_name: &'a mut dyn FnMut(usize) -> i32,
    /// キーで添字を探すシーム。
    pub find_index: &'a mut dyn FnMut(i32, i32) -> i32,
    /// レコード解放シーム。
    pub release_record: &'a mut dyn FnMut(&EntryScratch),
}

/// パーティクル表構築: 件数が 0 か無効なら即リターン。準備が失敗したら
/// リターン。各要素について 3 段の解決を行い、3 リソースが互いに
/// 異なるときだけ添字を引き、全部揃えばレコードを作る。マッピングが
/// あれば第 3 添字の一致で行き先を書く。最後に全件揃わなければ
/// 全レコードを解放して件数を 0 にし、成否を complete へ書く。
#[allow(clippy::too_many_arguments)]
pub fn build_particle_table(
    count: usize,
    enabled: bool,
    owner: i32,
    strength_const: f32,
    radius_const: f32,
    mapping: &[(i32, i32)],
    seams: &mut ParticleSeams,
    complete: &mut bool,
) -> Vec<TableEntry> {
    let mut entries: Vec<TableEntry> = Vec::new();
    if count == 0 || !enabled {
        return entries;
    }
    let mut scratch = EntryScratch { strength: strength_const, ..Default::default() };
    let ready = (seams.prepare)(&mut scratch, count);
    if !ready {
        return entries;
    }
    scratch.owner = owner;
    scratch.axis_c = [0.0, 0.0, 1.0, 0.0];
    scratch.axis_d = [0.0, 0.0, 1.0, 0.0];
    scratch.strength = strength_const;
    entries.resize(count, TableEntry { record: None, mapped: None });
    for i in 0..count {
        let (actor, linked, nested) = (seams.resolve_chain)(i);
        let res_a = actor.map(|a| (seams.resource_of)(a)).unwrap_or(0);
        let res_l = linked.map(|a| (seams.resource_of)(a)).unwrap_or(0);
        let res_n = nested.map(|a| (seams.resource_of)(a)).unwrap_or(0);
        let expansion = (seams.expansion_of)(nested);
        scratch.threshold = expansion + 4.0;
        scratch.radius = expansion + radius_const;
        let first = (seams.material_name)(res_a);
        let second = (seams.material_name)(res_l);
        let third = (seams.material_name)(res_n);
        if second != 0 && third != 0 && res_a != res_l && res_a != res_n && res_n != res_l {
            scratch.first = (seams.find_index)(owner, first);
            scratch.second = (seams.find_index)(owner, second);
            scratch.third = (seams.find_index)(owner, third);
            if scratch.first != -1 && scratch.second != -1 && scratch.third != -1 {
                entries[i].record = Some(scratch);
            }
        }
        for &(source, target) in mapping {
            if source == scratch.third {
                entries[i].mapped = Some(target);
            }
        }
    }
    let success = entries.iter().all(|e| e.record.is_some());
    if !success {
        for e in entries.iter_mut() {
            if let Some(record) = e.record.take() {
                (seams.release_record)(&record);
            }
        }
        entries.clear();
    }
    *complete = success;
    entries
}

/// ブレンドコントローラ更新のシーム群。
pub struct BlendSeams<'a> {
    /// 終了シーム。
    pub finish: &'a mut dyn FnMut(i32),
    /// ローカルポーズ取得シーム。
    pub get_local_pose: &'a mut dyn FnMut(&mut [Vec4]),
    /// モデル空間化シーム。
    pub to_model_space: &'a mut dyn FnMut(&[i16], &[Vec4], &mut [Vec4]),
    /// マッピング適用シーム。
    pub apply_mapping: &'a mut dyn FnMut(&[i16], &mut [Vec4]),
    /// 値コピーシーム (方向, 対象)。
    pub copy_values: &'a mut dyn FnMut(i32, &[Vec4], &mut [Vec4]),
    /// クォータニオン補間シーム。
    pub slerp: &'a mut dyn FnMut(Vec4, Vec4, f32) -> Vec4,
    /// 後処理シーム。
    pub finalize: &'a mut dyn FnMut(),
}

/// ブレンド更新: 経過時間が期間を超えたら終了シームのみ。
/// それ以外は元ポーズとマッピング済みポーズをモデル空間で用意し、
/// ラグドールに一致する関節だけ回転を補間して、行き先へ書き戻す。
#[allow(clippy::too_many_arguments)]
pub fn update_blend_controller(
    elapsed: i64,
    duration: i64,
    joint_count: usize,
    pose_joint_count: usize,
    parent_indices: &[i16],
    ragdoll_matches: &[i32],
    blend: f32,
    seams: &mut BlendSeams,
) {
    if elapsed > duration {
        (seams.finish)(0);
        return;
    }
    let mut original = vec![[0.0; 4]; joint_count];
    let mut local = vec![[0.0; 4]; joint_count];
    (seams.get_local_pose)(&mut local);
    (seams.to_model_space)(parent_indices, &local, &mut original);
    let mut result = vec![[0.0; 4]; joint_count];
    let mut mapped = vec![[0.0; 4]; joint_count];
    (seams.apply_mapping)(parent_indices, &mut mapped);
    let source = mapped.clone();
    (seams.copy_values)(2, &source, &mut mapped);
    (seams.to_model_space)(parent_indices, &mapped, &mut result);
    for joint in 0..pose_joint_count {
        if ragdoll_matches[joint] != -1 {
            result[joint] = (seams.slerp)(original[joint], result[joint], blend);
        }
    }
    (seams.apply_mapping)(parent_indices, &mut result);
    let mut destination = vec![[0.0; 4]; joint_count];
    (seams.copy_values)(2, &result, &mut destination);
    (seams.finalize)();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qs_transform_reorders_and_scales() {
        let m = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let out = to_qs_transform(
            &m,
            &|_| QuatParts { vector_x: 0.1, vector_y: 0.2, vector_z: 0.3, scalar: 0.4 },
            &mut |_| {},
            [1.0, 2.0, 3.0],
            0.5,
            2.0,
        );
        assert_eq!(out.rotation, [0.2, 0.3, 0.4, 0.1]);
        assert_eq!(out.translation, [0.5, 1.0, 1.5, 0.0]);
        assert_eq!(out.scale, [2.0; 4]);
    }

    #[test]
    fn blend_expired_only_finishes() {
        let mut finished = false;
        let mut seams = BlendSeams {
            finish: &mut |code| {
                assert_eq!(code, 0);
                finished = true;
            },
            get_local_pose: &mut |_| panic!("unused"),
            to_model_space: &mut |_, _, _| panic!("unused"),
            apply_mapping: &mut |_, _| panic!("unused"),
            copy_values: &mut |_, _, _| panic!("unused"),
            slerp: &mut |a, _, _| a,
            finalize: &mut || panic!("unused"),
        };
        update_blend_controller(200, 100, 0, 0, &[], &[], 0.5, &mut seams);
        assert!(finished);
    }
}
