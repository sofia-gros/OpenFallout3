//! 物理ステージング領域その 1 の下書き（ボディ位置設定、AABB
//! 変換列の構築、拘束アトム互換変換の記録骨格、車輪配列の変換）。
//!
//! 未モデル化の呼び出し先は名前つきシーム（クロージャ引数）として
//! 明示し、呼び出し順序は原典の計算トレースどおりに保つ。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];
/// 回転（クォータニオン x, y, z, w）。
pub type Quat = [f32; 4];

/// クォータニオンで方向ベクトルを回す（原典の setRotatedDir の
/// インライン展開どおりの計算順序）。
pub fn rotated_dir(q: Quat, dir: Vec4) -> Vec4 {
    let qreal = q[3];
    let q2minus1 = qreal * qreal - 0.5;
    let imag = [q[0], q[1], q[2], 0.0];
    let imag_dot_dir = imag[0] * dir[0] + imag[1] * dir[1] + imag[2] * dir[2];
    let cross = [
        imag[1] * dir[2] - imag[2] * dir[1],
        imag[2] * dir[0] - imag[0] * dir[2],
        imag[0] * dir[1] - imag[1] * dir[0],
        0.0,
    ];
    // 最後に ret を ret 自身へ加える（全成分が 2 倍になる）。
    let mut ret = [0.0f32; 4];
    for i in 0..4 {
        ret[i] = 2.0 * (q2minus1 * dir[i] + imag_dot_dir * imag[i] + qreal * cross[i]);
    }
    ret
}

/// ボディのモデル。
#[derive(Debug, Clone, Copy)]
pub struct BodyView {
    /// オフセット有効フラグ。
    pub has_offset: bool,
    /// 回転。
    pub rotation: Quat,
    /// オフセットベクトル。
    pub offset: Vec4,
    /// 現在位置。
    pub position: Vec4,
}

/// ボディ位置を設定する。
///
/// オフセットが有効な場合だけ、回転したオフセットへ引数位置を
/// 加えたものを新しい位置とする。
pub fn body_set_position(body: &mut BodyView, pos: Vec4) {
    if body.has_offset {
        let v = rotated_dir(body.rotation, body.offset);
        for i in 0..4 {
            body.position[i] = v[i] + pos[i];
        }
    }
}

/// 変換のモデル（回転の 3 列＋平行移動）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Transform {
    /// 回転列 0。
    pub col0: Vec4,
    /// 回転列 1。
    pub col1: Vec4,
    /// 回転列 2。
    pub col2: Vec4,
    /// 平行移動（第 4 成分は原典の都合で使う）。
    pub translation: Vec4,
}

/// 回転の逆変換を作る（転置＋平行移動の反転）。
pub fn inverse_transform(t: &Transform) -> Transform {
    let mut inv = Transform {
        col0: [t.col0[0], t.col1[0], t.col2[0], 0.0],
        col1: [t.col0[1], t.col1[1], t.col2[1], 0.0],
        col2: [t.col0[2], t.col1[2], t.col2[2], 0.0],
        translation: [0.0; 4],
    };
    let tr = t.translation;
    inv.translation = [
        -(inv.col0[0] * tr[0] + inv.col0[1] * tr[1] + inv.col0[2] * tr[2]),
        -(inv.col1[0] * tr[0] + inv.col1[1] * tr[1] + inv.col1[2] * tr[2]),
        -(inv.col2[0] * tr[0] + inv.col2[1] * tr[1] + inv.col2[2] * tr[2]),
        tr[3],
    ];
    inv
}

/// AABB 変換列入力のモデル。
#[derive(Debug, Clone, Default)]
pub struct AabbInput {
    /// 開始変換。
    pub start_transform: Transform,
    /// 終端変換の逆変換。
    pub end_transform_inv: Transform,
    /// 構築された変換列。
    pub transforms: Vec<Transform>,
}

/// AABB 用の変換列を構築する。
///
/// 終端逆変換と開始変換（近似シーム）を用意し、逆時間刻みが 0 なら
/// 変換列は空。そうでなければ角変位の大きさで分岐する:
/// π/8 以下は開始変換 1 個（平行移動 w に 1/cos 近似）、π/4 以下は
/// 中間時刻の近似 1 個、それより大きい場合は π/8 刻みで複数個
/// （w は 1.0824 固定）。
pub fn build_aabb_transforms<Approx>(
    input: &mut AabbInput,
    motion_transform: &Transform,
    delta_angle_w: f32,
    base_time: f32,
    inv_delta_time: f32,
    approx: Approx,
) where
    Approx: Fn(f32) -> Transform,
{
    input.end_transform_inv = inverse_transform(motion_transform);
    input.start_transform = approx(base_time);
    input.transforms.clear();
    if inv_delta_time != 0.0 {
        let delta_time = 1.0 / inv_delta_time;
        let delta_angle = delta_angle_w;
        let pi = 3.14159265358979f32;
        if delta_angle <= pi * 0.125 {
            let cos_approx = 1.0 - delta_angle * delta_angle * 0.5;
            let mut t = input.start_transform;
            t.translation[3] = 1.0 / cos_approx;
            input.transforms.push(t);
            return;
        }
        if delta_angle <= pi * 0.25 {
            let time = base_time + delta_time * 0.5;
            let mut t = approx(time);
            let cos_approx = 1.0 - delta_angle * delta_angle * 0.25 * 0.5;
            t.translation[3] = 1.0 / cos_approx;
            input.transforms.push(t);
            return;
        }
        let parts = (delta_angle + pi * 0.125) / (pi * 0.125);
        let parts_inv = 1.0 / parts;
        let mut p = 1.0f32;
        while p < parts {
            let time = base_time + p * parts_inv * delta_time;
            let mut t = approx(time);
            t.translation[3] = 1.0824;
            input.transforms.push(t);
            p += 2.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotated_dir_identity_and_half_turn() {
        // 単位クォータニオンではそのまま。
        let v = rotated_dir([0.0, 0.0, 0.0, 1.0], [1.0, 2.0, 3.0, 0.0]);
        assert_eq!(v, [1.0, 2.0, 3.0, 0.0]);
        // z 軸まわり 180 度: (1,0,0) → (-1,0,0)。
        let v2 = rotated_dir([0.0, 0.0, 1.0, 0.0], [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(v2, [-1.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn aabb_small_angle_single_transform() {
        let mut input = AabbInput::default();
        let motion = Transform::default();
        build_aabb_transforms(&mut input, &motion, 0.1, 0.0, 2.0, |_| Transform::default());
        assert_eq!(input.transforms.len(), 1);
        // cos 近似 = 1 - 0.1^2 * 0.5 = 0.995、w = 1/0.995。
        assert!((input.transforms[0].translation[3] - 1.0 / 0.995).abs() < 1e-6);
    }

    #[test]
    fn aabb_zero_inv_delta_empty() {
        let mut input = AabbInput::default();
        build_aabb_transforms(&mut input, &Transform::default(), 1.0, 0.0, 0.0, |_| {
            Transform::default()
        });
        assert!(input.transforms.is_empty());
    }

    #[test]
    fn aabb_large_angle_multiple() {
        let mut input = AabbInput::default();
        // 角変位 3.0 ラジアン: parts = (3 + π/8)/(π/8) ≈ 8.64、
        // p = 1, 3, 5, 7 の 4 個。
        build_aabb_transforms(&mut input, &Transform::default(), 3.0, 0.0, 1.0, |_| {
            Transform::default()
        });
        assert_eq!(input.transforms.len(), 4);
        assert_eq!(input.transforms[0].translation[3], 1.0824);
    }
}
