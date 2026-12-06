//! 四元数トランスフォームの下書き（回転四元数・平行移動・均等スケール）。
//!
//! 有効性はセンチネル比較で判定する: スケールは値そのもの、回転は
//! ベクトル Y 成分、平行移動は X 成分が無効値センチネルと一致すれば無効。
//! 四元数積の成分式はトレースの代入順そのままに写す。

use crate::b027_anim_common::{Point3, ViewerStrings, INVALID_FLOAT, ZERO_POINT};

/// 回転四元数（ベクトル部 x/y/z とスカラー部）。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Quaternion {
    /// ベクトル部 X。
    pub vector_x: f32,
    /// ベクトル部 Y（無効判定に使う成分）。
    pub vector_y: f32,
    /// ベクトル部 Z。
    pub vector_z: f32,
    /// スカラー部。
    pub scalar: f32,
}

impl Quaternion {
    /// 全成分を 0 にするトレース。
    pub fn set_zero(&mut self) {
        self.vector_x = 0.0;
        self.vector_y = 0.0;
        self.vector_z = 0.0;
        self.scalar = 0.0;
    }

    /// 四元数積トレース: 成分ごとの代入式と順序をトレース通りに写す。
    pub fn multiply(&self, q: &Quaternion) -> Quaternion {
        let mut r = Quaternion::default();
        r.vector_x = self.vector_x * q.vector_x - self.vector_y * q.vector_y - self.vector_z * q.vector_z - self.scalar * q.scalar;
        r.vector_y = self.vector_y * q.vector_x + self.vector_x * q.vector_y + self.vector_z * q.scalar - self.scalar * q.vector_z;
        r.vector_z = self.vector_z * q.vector_x + self.vector_x * q.vector_z + self.scalar * q.vector_y - self.vector_y * q.scalar;
        r.scalar = self.scalar * q.vector_x + self.vector_x * q.scalar + self.vector_y * q.vector_z - self.vector_z * q.vector_y;
        r
    }
}

/// 四元数トランスフォームのモデル。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuatTransform {
    /// 平行移動。
    pub translate: Point3,
    /// 回転。
    pub rotate: Quaternion,
    /// 均等スケール。
    pub scale: f32,
}

impl Default for QuatTransform {
    fn default() -> Self {
        Self { translate: ZERO_POINT, rotate: Quaternion::default(), scale: 1.0 }
    }
}

impl QuatTransform {
    /// スケール有効判定（センチネルでなければ有効）。
    pub fn is_scale_valid(&self) -> bool {
        self.scale != INVALID_FLOAT
    }

    /// 回転有効判定（ベクトル Y がセンチネルでなければ有効）。
    pub fn is_rotate_valid(&self) -> bool {
        self.rotate.vector_y != INVALID_FLOAT
    }

    /// 平行移動有効判定（X がセンチネルでなければ有効）。
    pub fn is_translate_valid(&self) -> bool {
        self.translate[0] != INVALID_FLOAT
    }

    /// スケールを無効化する。
    pub fn make_scale_invalid(&mut self) {
        self.scale = INVALID_FLOAT;
    }

    /// 回転を無効化する（ベクトル Y へセンチネルを書く）。
    pub fn make_rotate_invalid(&mut self) {
        self.rotate.vector_y = INVALID_FLOAT;
    }

    /// 平行移動を無効化する（X へセンチネルを書く）。
    pub fn make_translate_invalid(&mut self) {
        self.translate[0] = INVALID_FLOAT;
    }

    /// 逆変換トレース（一部シーム）。
    ///
    /// スケール: 無効なら出力も無効、そうでなければ逆数を出力し保持する。
    /// 回転: 無効なら出力の Y へセンチネル、そうでなければ共役シーム→
    /// 行列化シームで回転行列を得る。平行移動: 無効なら出力 X へセンチネル、
    /// そうでなければ -(移動) を行列で回し逆スケールを掛ける。
    pub fn inverse(
        &self,
        dest: &mut QuatTransform,
        conjugate: &mut dyn FnMut(&Quaternion) -> Quaternion,
        rotate_matrix: &mut dyn FnMut(&Quaternion) -> [Point3; 3],
        apply_matrix: &mut dyn FnMut(&[Point3; 3], Point3) -> Point3,
    ) {
        let mut inv_scale = 1.0f32;
        if !self.is_scale_valid() {
            dest.scale = INVALID_FLOAT;
        } else {
            dest.scale = 1.0 / self.scale;
            inv_scale = dest.scale;
        }
        let identity: [Point3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let mut matrix = identity;
        if !self.is_rotate_valid() {
            dest.rotate.vector_y = INVALID_FLOAT;
        } else {
            dest.rotate = conjugate(&self.rotate);
            matrix = rotate_matrix(&dest.rotate);
        }
        if !self.is_translate_valid() {
            dest.translate[0] = INVALID_FLOAT;
        } else {
            let neg = [-self.translate[0], -self.translate[1], -self.translate[2]];
            let rotated = apply_matrix(&matrix, neg);
            dest.translate = [rotated[0] * inv_scale, rotated[1] * inv_scale, rotated[2] * inv_scale];
        }
    }

    /// 合成トレース（行列経由版）。
    ///
    /// スケールは積（結果のスケールを平行移動の拡大にも使う）、回転は
    /// 四元数積の後に正規化シーム、平行移動は相手の移動を自回転行列で
    /// 回して結果スケールで拡大し自移動へ加える。無効な要素は無効化する。
    pub fn compose_with_matrix(
        &self,
        other: &QuatTransform,
        normalize: &mut dyn FnMut(&mut Quaternion),
        rotation_matrix: &mut dyn FnMut(&Quaternion) -> [Point3; 3],
        apply_matrix: &mut dyn FnMut(&[Point3; 3], Point3) -> Point3,
    ) -> QuatTransform {
        let mut res = QuatTransform::default();
        let mut scale = 1.0f32;
        if self.is_scale_valid() && other.is_scale_valid() {
            let new_scale = self.scale * other.scale;
            res.scale = new_scale;
            scale = new_scale;
        } else {
            res.scale = INVALID_FLOAT;
        }
        let mut matrix: [Point3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        if self.is_rotate_valid() && other.is_rotate_valid() {
            let mut q = self.rotate.multiply(&other.rotate);
            normalize(&mut q);
            res.rotate = q;
            matrix = rotation_matrix(&self.rotate);
        } else {
            res.rotate.vector_y = INVALID_FLOAT;
        }
        if self.is_translate_valid() && other.is_translate_valid() {
            let rotated = apply_matrix(&matrix, other.translate);
            res.translate = [
                self.translate[0] + rotated[0] * scale,
                self.translate[1] + rotated[1] * scale,
                self.translate[2] + rotated[2] * scale,
            ];
        } else {
            res.translate[0] = INVALID_FLOAT;
        }
        res
    }

    /// 合成トレース（単純加算版）。
    ///
    /// スケールは相手×自分の順で積、回転は四元数積＋正規化シーム、
    /// 平行移動は回転も拡大もせず単純に加える。無効な要素は無効化する。
    pub fn compose_simple(&self, other: &QuatTransform, normalize: &mut dyn FnMut(&mut Quaternion)) -> QuatTransform {
        let mut res = QuatTransform::default();
        if self.is_scale_valid() && other.is_scale_valid() {
            res.scale = other.scale * self.scale;
        } else {
            res.make_scale_invalid();
        }
        if self.is_rotate_valid() && other.is_rotate_valid() {
            let mut q = self.rotate.multiply(&other.rotate);
            normalize(&mut q);
            res.rotate = q;
        } else {
            res.make_rotate_invalid();
        }
        if self.is_translate_valid() && other.is_translate_valid() {
            res.translate = [
                other.translate[0] + self.translate[0],
                other.translate[1] + self.translate[1],
                other.translate[2] + self.translate[2],
            ];
        } else {
            res.make_translate_invalid();
        }
        res
    }

    /// 保存トレース: 基底保存シーム→制御点保存シーム→現在値保存シーム。
    pub fn save_binary(&self, base_save: &mut dyn FnMut(), control_point_save: &mut dyn FnMut(), value_save: &mut dyn FnMut(f32)) {
        base_save();
        control_point_save();
        value_save(self.scale);
    }

    /// ビューア文字列トレース: クラス名→有効な要素だけ書式化して追記
    /// （平行移動→回転→スケールの順）。
    pub fn append_viewer_strings(&self, strings: &mut ViewerStrings) {
        strings.push("NiQuatTransform".to_string());
        if self.is_translate_valid() {
            strings.push(format!("m_kTranslate = ({}, {}, {})", self.translate[0], self.translate[1], self.translate[2]));
        }
        if self.is_rotate_valid() {
            strings.push(format!(
                "m_kRotate = ({}, {}, {}, {})",
                self.rotate.vector_x, self.rotate.vector_y, self.rotate.vector_z, self.rotate.scalar
            ));
        }
        if self.is_scale_valid() {
            strings.push(format!("m_fScale = {}", self.scale));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quaternion_multiply_identity() {
        // スカラー部のみ 1 の四元数はトレース式でも恒等元になる。
        let identity = Quaternion { vector_x: 1.0, vector_y: 0.0, vector_z: 0.0, scalar: 0.0 };
        let q = Quaternion { vector_x: 0.0, vector_y: 1.0, vector_z: 0.0, scalar: 0.0 };
        assert_eq!(identity.multiply(&q), q);
    }

    #[test]
    fn quaternion_multiply_trace_formula() {
        let a = Quaternion { vector_x: 1.0, vector_y: 2.0, vector_z: 3.0, scalar: 4.0 };
        let b = Quaternion { vector_x: 5.0, vector_y: 6.0, vector_z: 7.0, scalar: 8.0 };
        let r = a.multiply(&b);
        // トレース式の手計算: x=5-12-21-32=-60, y=10+6+24-28=12, z=15+7+24-16=30, w=20+8+14-18=24
        assert_eq!(r, Quaternion { vector_x: -60.0, vector_y: 12.0, vector_z: 30.0, scalar: 24.0 });
    }

    #[test]
    fn compose_simple_adds_translations() {
        let mut a = QuatTransform::default();
        a.translate = [1.0, 2.0, 3.0];
        a.scale = 2.0;
        let mut b = QuatTransform::default();
        b.translate = [10.0, 20.0, 30.0];
        b.scale = 3.0;
        let res = a.compose_simple(&b, &mut |_| {});
        assert_eq!(res.translate, [11.0, 22.0, 33.0]);
        assert_eq!(res.scale, 6.0);
    }

    #[test]
    fn compose_invalid_propagates() {
        let mut a = QuatTransform::default();
        a.make_scale_invalid();
        let b = QuatTransform::default();
        let res = a.compose_simple(&b, &mut |_| {});
        assert!(!res.is_scale_valid());
        assert!(res.is_translate_valid());
    }

    #[test]
    fn inverse_of_invalid_scale() {
        let mut a = QuatTransform::default();
        a.make_scale_invalid();
        let mut dest = QuatTransform::default();
        a.inverse(&mut dest, &mut |q| *q, &mut |_| [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], &mut |_, p| p);
        assert_eq!(dest.scale, INVALID_FLOAT);
    }

    #[test]
    fn viewer_strings_skip_invalid() {
        let mut t = QuatTransform::default();
        t.make_rotate_invalid();
        let mut strings = Vec::new();
        t.append_viewer_strings(&mut strings);
        assert_eq!(strings.len(), 3);
        assert!(strings[1].starts_with("m_kTranslate"));
        assert!(strings[2].starts_with("m_fScale"));
    }
}
