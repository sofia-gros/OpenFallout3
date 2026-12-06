//! 四元数トランスフォーム（平行移動・回転・均等スケール）の合成と無効値の扱い。
//!
//! 根拠: 台帳要素トレース（四元数トランスフォーム本体ファイルの各行）。
//! 無効センチネルは -3.4028234663852886e+38（単精度最大値の負値）で、
//! 平行移動 x・回転 x・スケールの各成分に個別に置かれる。

use crate::b047_quaternion::Quaternion;

/// 無効センチネルの値。
pub const INVALID_VALUE: f32 = -3.4028234663852886e38f32;

/// 四元数トランスフォーム。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuatTransform {
    /// 平行移動。
    pub translate: [f32; 3],
    /// 回転。
    pub rotate: Quaternion,
    /// 均等スケール。
    pub scale: f32,
}

impl Default for QuatTransform {
    /// 既定構築: 平行移動ゼロ・回転は単位・スケールは無効センチネル。
    fn default() -> Self {
        QuatTransform { translate: [0.0, 0.0, 0.0], rotate: Quaternion::IDENTITY, scale: INVALID_VALUE }
    }
}

impl QuatTransform {
    /// 恒等トランスフォーム（平行移動ゼロ・単位回転・スケール 1）。
    pub fn identity() -> Self {
        QuatTransform { translate: [0.0, 0.0, 0.0], rotate: Quaternion::IDENTITY, scale: 1.0 }
    }

    /// スケールが有効か。
    pub fn is_scale_valid(&self) -> bool {
        self.scale != INVALID_VALUE
    }

    /// 回転が有効か（回転 x 成分で判定）。
    pub fn is_rotate_valid(&self) -> bool {
        self.rotate.x != INVALID_VALUE
    }

    /// 平行移動が有効か（平行移動 x 成分で判定）。
    pub fn is_translate_valid(&self) -> bool {
        self.translate[0] != INVALID_VALUE
    }

    /// 全成分が無効か（スケール・回転 x・平行移動 x の三点判定）。
    pub fn is_invalid(&self) -> bool {
        self.scale == INVALID_VALUE && self.rotate.x == INVALID_VALUE && self.translate[0] == INVALID_VALUE
    }

    /// 無効マーク済みか。三点判定と同一に扱う（下書き段階の注記:
    /// 原典の二つの判定の区別は検証フェーズで再確認する）。
    pub fn is_marked_invalid(&self) -> bool {
        self.is_invalid()
    }

    /// スケールを無効化する。
    pub fn make_scale_invalid(&mut self) {
        self.scale = INVALID_VALUE;
    }

    /// 回転を無効化する（x 成分へセンチネル）。
    pub fn make_rotate_invalid(&mut self) {
        self.rotate.x = INVALID_VALUE;
    }

    /// 平行移動を無効化する（x 成分へセンチネル）。
    pub fn make_translate_invalid(&mut self) {
        self.translate[0] = INVALID_VALUE;
    }

    /// 平行移動と回転だけを恒等へ戻す（スケールは触らない）。
    pub fn set_translate_rotate_identity(&mut self) {
        self.translate = [0.0, 0.0, 0.0];
        self.rotate = Quaternion::IDENTITY;
    }

    /// 全成分の完全一致（平行移動 3 成分・回転 4 成分・スケール）。
    pub fn equals(&self, other: &QuatTransform) -> bool {
        self.translate[0] == other.translate[0]
            && self.translate[1] == other.translate[1]
            && self.translate[2] == other.translate[2]
            && self.rotate.components_equal(&other.rotate)
            && self.scale == other.scale
    }

    /// 蓄積用の合成: スケールは積、回転は積を作って単位長化、
    /// 平行移動は回転させず単純加算。無効成分は結果も無効になる。
    pub fn combine_transforms(&self, other: &QuatTransform) -> QuatTransform {
        let mut result = QuatTransform::default();
        if self.is_scale_valid() && other.is_scale_valid() {
            result.scale = other.scale * self.scale;
        } else {
            result.make_scale_invalid();
        }
        if self.is_rotate_valid() && other.is_rotate_valid() {
            let mut rotate = self.rotate.multiply(&other.rotate);
            rotate.make_unit_length();
            result.rotate = rotate;
        } else {
            result.make_rotate_invalid();
        }
        if self.is_translate_valid() && other.is_translate_valid() {
            result.translate = [
                other.translate[0] + self.translate[0],
                other.translate[1] + self.translate[1],
                other.translate[2] + self.translate[2],
            ];
        } else {
            result.make_translate_invalid();
        }
        result
    }

    /// 逆トランスフォームを dest へ書き出す。
    /// スケールは逆数、回転は共役、平行移動は共役回転で戻して逆スケールを掛ける。
    /// 無効成分は dest 側も無効になる（回転行列は単位行列のまま使う）。
    pub fn inverse_transform(&self, dest: &mut QuatTransform) {
        let mut inv_scale = 1.0f32;
        if self.scale == INVALID_VALUE {
            dest.scale = INVALID_VALUE;
        } else {
            dest.scale = 1.0f32 / self.scale;
            inv_scale = dest.scale;
        }
        let mut rotation = [[1.0f32, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        if self.rotate.x == INVALID_VALUE {
            dest.rotate.x = INVALID_VALUE;
        } else {
            dest.rotate = self.rotate.conjugate();
            rotation = quat_to_matrix(&dest.rotate);
        }
        if self.translate[0] == INVALID_VALUE {
            dest.translate[0] = INVALID_VALUE;
        } else {
            let negated = [-self.translate[0], -self.translate[1], -self.translate[2]];
            let rotated = matrix_mul_point(&rotation, &negated);
            dest.translate = [rotated[0] * inv_scale, rotated[1] * inv_scale, rotated[2] * inv_scale];
        }
    }

    /// 表示用文字列の列: クラス名と、有効な成分だけの整形文字列。
    /// （名前つきシーム: 基底の表示列生成へ委譲する部分は呼び出し側で前置する）
    pub fn viewer_strings(&self) -> Vec<String> {
        let mut out = vec!["NiQuatTransform".to_string()];
        if self.is_translate_valid() {
            out.push(format!(
                "m_kTranslate: ({}, {}, {})",
                crate::b047_quaternion::g_format(self.translate[0]),
                crate::b047_quaternion::g_format(self.translate[1]),
                crate::b047_quaternion::g_format(self.translate[2])
            ));
        }
        if self.is_rotate_valid() {
            out.push(self.rotate.to_formatted_string("m_kRotate"));
        }
        if self.is_scale_valid() {
            out.push(format!("m_fScale: {}", crate::b047_quaternion::g_format(self.scale)));
        }
        out
    }
}

/// 四元数から 3x3 回転行列（行優先）を作る。
pub fn quat_to_matrix(q: &Quaternion) -> [[f32; 3]; 3] {
    let (w, x, y, z) = (q.w, q.x, q.y, q.z);
    let (xs, ys, zs) = (x + x, y + y, z + z);
    let (wx, wy, wz) = (w * xs, w * ys, w * zs);
    let (xx, xy, xz) = (x * xs, x * ys, x * zs);
    let (yy, yz, zz) = (y * ys, y * zs, z * zs);
    [
        [1.0 - (yy + zz), xy - wz, xz + wy],
        [xy + wz, 1.0 - (xx + zz), yz - wx],
        [xz - wy, yz + wx, 1.0 - (xx + yy)],
    ]
}

/// 行優先 3x3 行列と点の積。
pub fn matrix_mul_point(m: &[[f32; 3]; 3], p: &[f32; 3]) -> [f32; 3] {
    [
        m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2],
        m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2],
        m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_has_invalid_scale_only() {
        let t = QuatTransform::default();
        assert!(!t.is_scale_valid());
        assert!(t.is_rotate_valid());
        assert!(t.is_translate_valid());
        assert!(!t.is_invalid());
    }

    #[test]
    fn combine_identity_is_identity() {
        let t = QuatTransform::identity().combine_transforms(&QuatTransform::identity());
        assert!(t.equals(&QuatTransform::identity()));
    }

    #[test]
    fn combine_translates_add_without_rotation() {
        let a = QuatTransform { translate: [1.0, 2.0, 3.0], ..QuatTransform::identity() };
        let b = QuatTransform { translate: [10.0, 20.0, 30.0], ..QuatTransform::identity() };
        let r = a.combine_transforms(&b);
        assert_eq!(r.translate, [11.0, 22.0, 33.0]);
        assert_eq!(r.scale, 1.0);
    }

    #[test]
    fn combine_with_invalid_scale_propagates() {
        let a = QuatTransform::default();
        let r = a.combine_transforms(&QuatTransform::identity());
        assert!(!r.is_scale_valid());
    }

    #[test]
    fn inverse_of_identity_is_identity() {
        let mut dest = QuatTransform::default();
        QuatTransform::identity().inverse_transform(&mut dest);
        assert!(dest.equals(&QuatTransform::identity()));
    }

    #[test]
    fn inverse_undoes_translation_for_pure_translate() {
        let t = QuatTransform { translate: [3.0, -2.0, 5.0], ..QuatTransform::identity() };
        let mut dest = QuatTransform::default();
        t.inverse_transform(&mut dest);
        assert_eq!(dest.translate, [-3.0, 2.0, -5.0]);
        assert_eq!(dest.scale, 1.0);
    }

    #[test]
    fn equals_detects_difference() {
        let a = QuatTransform::identity();
        let mut b = QuatTransform::identity();
        assert!(a.equals(&b));
        b.scale = 2.0;
        assert!(!a.equals(&b));
    }

    #[test]
    fn quat_to_matrix_identity() {
        assert_eq!(
            quat_to_matrix(&Quaternion::IDENTITY),
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
        );
    }
}
