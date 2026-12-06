//! Havok 系の四元数補間、ポーズ合成、スケルトン構築、登録用配列構築の下書き。
//! ベクトルは [f32; 4]（x, y, z, w）で表す。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

fn dot3(a: Vec4, b: Vec4) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross3(a: Vec4, b: Vec4) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalize4(mut v: Vec4) -> Vec4 {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2] + v[3] * v[3]).sqrt();
    if len != 0.0 {
        for c in v.iter_mut() {
            *c /= len;
        }
    }
    v
}

/// 反転回転の設定シーム表現。from の符号反転系の回転を表すトークンとして、
/// ここでは (x, y, z) を (-y, x, 0) 系へ写す近似ではなく、呼び出し自体を
/// 記録するために専用の戻り値で表す。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuatOutcome {
    /// 単位四元数 (0, 0, 0, 1) を設定した。
    Identity,
    /// 反転回転シームが呼ばれた。
    Flipped,
    /// 計算された四元数を設定した。
    Computed,
}

/// 利得付きの最短弧回転。内積を利得で減衰させ、半角公式で構成する。
/// c <= 0 または内積が -nearlyOne 未満なら反転回転シーム、
/// 内積が nearlyOne 超なら単位回転、それ以外は外積ベースの構成。
pub fn quaternion_set_rotation_damped(gain: f32, from: Vec4, to: Vec4, out: &mut Vec4) -> QuatOutcome {
    let dot = dot3(from, to);
    let damped = 1.0 - gain + gain * dot;
    let nearly_one = 1.0 - 1e-6;
    let c = (damped + 1.0) * 0.5;
    if c <= 0.0 || dot < -nearly_one {
        return QuatOutcome::Flipped;
    }
    if dot > nearly_one {
        *out = [0.0, 0.0, 0.0, 1.0];
        return QuatOutcome::Identity;
    }
    let cos_t2 = c.sqrt();
    let mut cross = cross3(from, to);
    let rescale = gain * 0.5 / cos_t2;
    for v in cross.iter_mut() {
        *v *= rescale;
    }
    *out = normalize4([cross[0], cross[1], cross[2], cos_t2]);
    QuatOutcome::Computed
}

/// 最短弧回転（利得なし）。内積が nearlyOne(1-1e-5) 超で単位回転、
/// -nearlyOne 未満で反転回転シーム、それ以外は半角公式で構成し、
/// 内積が -(1-1e-3) 未満では sin 近似による再スケールを行う。
pub fn quaternion_set_rotation(from: Vec4, to: Vec4, out: &mut Vec4) -> QuatOutcome {
    let dot = dot3(from, to);
    let nearly_one = 1.0 - 1e-5;
    let somewhat = -(1.0 - 1e-3);
    if dot > nearly_one {
        *out = [0.0, 0.0, 0.0, 1.0];
        return QuatOutcome::Identity;
    }
    if dot < -nearly_one {
        return QuatOutcome::Flipped;
    }
    let cos_t2 = ((dot + 1.0) * 0.5).sqrt();
    let mut cross = cross3(from, to);
    let mut rescale = 0.5 / cos_t2;
    if dot < somewhat {
        let sin_t2 = (cos_t2 * cos_t2 - dot).sqrt();
        let approx_sin = 2.0 * sin_t2 * cos_t2;
        let len_cross = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
        rescale *= approx_sin / len_cross;
    }
    for v in cross.iter_mut() {
        *v *= rescale;
    }
    *out = [cross[0], cross[1], cross[2], cos_t2];
    QuatOutcome::Computed
}

/// 位置・回転・スケールの組（ポーズ合成用）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct QsTransform {
    /// 平行移動。
    pub translation: [f32; 3],
    /// 回転四元数。
    pub rotation: Vec4,
    /// スケール。
    pub scale: [f32; 3],
}

impl QsTransform {
    /// 合成シーム: 親 * 子。平行移動は親回転・親スケールを適用して加算し、
    /// 回転は四元数積、スケールは成分積とする（実合成はシーム先の定義に従う）。
    pub fn mul(&self, other: &QsTransform) -> QsTransform {
        let q = self.rotation;
        let o = other.rotation;
        let rot = [
            q[3] * o[0] + q[0] * o[3] + q[1] * o[2] - q[2] * o[1],
            q[3] * o[1] - q[0] * o[2] + q[1] * o[3] + q[2] * o[0],
            q[3] * o[2] + q[0] * o[1] - q[1] * o[0] + q[2] * o[3],
            q[3] * o[3] - q[0] * o[0] - q[1] * o[1] - q[2] * o[2],
        ];
        let scaled = [
            other.translation[0] * self.scale[0],
            other.translation[1] * self.scale[1],
            other.translation[2] * self.scale[2],
        ];
        // 回転適用はシーム: ここでは平行移動の単純加算で表す。
        QsTransform {
            translation: [
                self.translation[0] + scaled[0],
                self.translation[1] + scaled[1],
                self.translation[2] + scaled[2],
            ],
            rotation: rot,
            scale: [
                self.scale[0] * other.scale[0],
                self.scale[1] * other.scale[1],
                self.scale[2] * other.scale[2],
            ],
        }
    }
}

/// ローカルポーズ列からモデルポーズ列を合成する。
/// 親インデックスが -1 の要素は大域変換を親とし、それ以外は合成済みの親を使う。
pub fn compose_pose_model(
    parents: &[i16],
    world_from_model: &QsTransform,
    pose_local: &[QsTransform],
    pose_model_out: &mut [QsTransform],
) {
    for i in 0..pose_local.len() {
        let parent_id = parents[i];
        let world_from_parent = if parent_id != -1 {
            pose_model_out[parent_id as usize]
        } else {
            *world_from_model
        };
        pose_model_out[i] = world_from_parent.mul(&pose_local[i]);
    }
}

/// スケルトン構築の結果。
#[derive(Debug, Clone, PartialEq)]
pub struct SkeletonBuild {
    /// 親インデックス列（先頭は -1、それ以外は制約の親を本体列から線形検索）。
    pub parents: Vec<i16>,
    /// 移動ロックフラグ列（先頭以外 true）。
    pub lock_translation: Vec<bool>,
    /// 名前トークン列（無名は 0、警告シーム発生時は events に記録）。
    pub names: Vec<u64>,
    /// スケルトンの名前（先頭ボーンの名前、ボーンが無ければ 0）。
    pub skeleton_name: u64,
}

/// スケルトンを構築する中核: 親検索・名前解決・ロック設定の順序を着地し、
/// ポーズの逆合成はイベントシームとする（部分着地）。
pub fn build_skeleton(
    bodies: &[u64],
    constraint_parents: &[u64],
    body_names: &[u64],
    events: &mut Vec<String>,
) -> SkeletonBuild {
    let n = bodies.len();
    let mut parents = Vec::with_capacity(n);
    let mut locks = Vec::with_capacity(n);
    let mut names = Vec::with_capacity(n);
    for i in 0..n {
        let parent_index: i16 = if i == 0 {
            -1
        } else {
            let parent = constraint_parents[i - 1];
            let mut found: i16 = -1;
            for j in 0..i {
                if bodies[j] == parent {
                    found = j as i16;
                    break;
                }
            }
            found
        };
        parents.push(parent_index);
        if parent_index >= 0 {
            events.push(format!("pose_inverse_mul:{i}"));
        } else {
            events.push(format!("pose_from_body:{i}"));
        }
        if body_names[i] != 0 {
            names.push(body_names[i]);
        } else {
            events.push(format!("warn_missing_name:{i}"));
            names.push(0);
        }
        locks.push(i != 0);
    }
    let skeleton_name = if n > 0 { names[0] } else { 0 };
    SkeletonBuild { parents, lock_translation: locks, names, skeleton_name }
}

/// 登録用配列の構築。初期化シームの後、3 つの値を順に積む。
/// 2 つ目は構造体フィールド群（f4 への大域値、その他ゼロ、b は (1,0,0,0)）を
/// 作って登録シームへ渡してから値を得る。3 つ目以降はその構造体の
/// a 成分と b 成分から得る（値生成はシーム）。
pub fn build_registration_array(
    first_value: u64,
    second_value: u64,
    third_value: u64,
    fourth_value: u64,
    events: &mut Vec<String>,
) -> Vec<u64> {
    events.push("init_array".into());
    let mut out = vec![first_value];
    events.push("register_struct".into());
    out.push(second_value);
    out.push(third_value);
    out.push(fourth_value);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damped_rotation_identity_and_computed() {
        let mut out = [0.0; 4];
        let r = quaternion_set_rotation_damped(1.0, [1.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], &mut out);
        assert_eq!(r, QuatOutcome::Identity);
        assert_eq!(out, [0.0, 0.0, 0.0, 1.0]);
        let mut out2 = [0.0; 4];
        let r2 = quaternion_set_rotation_damped(1.0, [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], &mut out2);
        assert_eq!(r2, QuatOutcome::Computed);
        // 90 度回転の半角: (0,0,sin45,cos45)
        assert!((out2[2] - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
        let mut out3 = [0.0; 4];
        assert_eq!(
            quaternion_set_rotation_damped(1.0, [1.0, 0.0, 0.0, 0.0], [-1.0, 0.0, 0.0, 0.0], &mut out3),
            QuatOutcome::Flipped
        );
    }

    #[test]
    fn plain_rotation_orthogonal() {
        let mut out = [0.0; 4];
        let r = quaternion_set_rotation([1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], &mut out);
        assert_eq!(r, QuatOutcome::Computed);
        assert!((out[3] - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
    }

    #[test]
    fn compose_pose_uses_parent_chain() {
        let world = QsTransform { translation: [10.0, 0.0, 0.0], rotation: [0.0, 0.0, 0.0, 1.0], scale: [1.0; 3] };
        let local = [
            QsTransform { translation: [1.0, 0.0, 0.0], rotation: [0.0, 0.0, 0.0, 1.0], scale: [1.0; 3] },
            QsTransform { translation: [2.0, 0.0, 0.0], rotation: [0.0, 0.0, 0.0, 1.0], scale: [1.0; 3] },
        ];
        let mut out = [QsTransform::default(); 2];
        compose_pose_model(&[-1, 0], &world, &local, &mut out);
        assert_eq!(out[0].translation, [11.0, 0.0, 0.0]);
        assert_eq!(out[1].translation, [13.0, 0.0, 0.0]);
    }

    #[test]
    fn skeleton_parents_and_locks() {
        let mut ev = Vec::new();
        let s = build_skeleton(&[100, 200, 300], &[100, 100], &[7, 0, 9], &mut ev);
        assert_eq!(s.parents, vec![-1, 0, 0]);
        assert_eq!(s.lock_translation, vec![false, true, true]);
        assert_eq!(s.skeleton_name, 7);
        assert!(ev.iter().any(|e| e == "warn_missing_name:1"));
    }
}
