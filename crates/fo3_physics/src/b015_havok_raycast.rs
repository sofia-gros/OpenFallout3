//! Havok 系のベクトル・行列演算と、単純なワールドレイキャスト処理。
//!
//! 4 成分ベクトルの行列積・回転方向変換・逆平行移動つき座標変換は、
//! 成分の読み取り順序と代入順序まで含めて原典の計算手順を再現する。
//! レイキャスト本体は「形状があるか → フィルタ判定 → ローカル空間へ
//! 変換 → 形状レイキャスト → 法線をワールド回転」という評価順序を持つ。

/// 4 成分ベクトル（x, y, z, w の順）。
pub type Vec4 = [f32; 4];

/// 3 列で表す 3x3 行列。各列が 4 成分ベクトル。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matrix3 {
    /// 列 0。
    pub col0: Vec4,
    /// 列 1。
    pub col1: Vec4,
    /// 列 2。
    pub col2: Vec4,
}

impl Matrix3 {
    /// 列を取り出す（列インデックスで選択）。
    pub fn column(&self, index: usize) -> Vec4 {
        match index {
            0 => self.col0,
            1 => self.col1,
            _ => self.col2,
        }
    }

    /// (行, 列) 成分。列ベクトルの行成分として読む。
    pub fn element(&self, row: usize, col: usize) -> f32 {
        self.column(col)[row]
    }
}

/// 回転と平行移動からなる変換。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    /// 回転行列。
    pub rotation: Matrix3,
    /// 平行移動ベクトル。
    pub translation: Vec4,
}

/// 行列とベクトルの積を代入する。第 4 成分は常に 0 になる。
pub fn set_mul3(out: &mut Vec4, matrix: &Matrix3, v: Vec4) {
    let v0 = v[0];
    let v1 = v[1];
    let v2 = v[2];
    let mut t = *out;
    t[0] = matrix.element(0, 0) * v0 + matrix.element(0, 1) * v1 + matrix.element(0, 2) * v2;
    t[1] = matrix.element(1, 0) * v0 + matrix.element(1, 1) * v1 + matrix.element(1, 2) * v2;
    t[2] = matrix.element(2, 0) * v0 + matrix.element(2, 1) * v1 + matrix.element(2, 2) * v2;
    t[3] = 0.0;
    *out = t;
}

/// 回転のみで方向ベクトルを変換する（行列積と同一）。
pub fn set_rotated_dir(out: &mut Vec4, rotation: &Matrix3, v: Vec4) {
    set_mul3(out, rotation, v);
}

/// 変換の逆向きに位置を変換する。先に平行移動を引き、
/// 転置した回転（列と行を入れ替えた成分参照）で回す。第 4 成分は 0.0。
pub fn set_transformed_inverse_pos(out: &mut Vec4, transform: &Transform, v: Vec4) {
    let v0 = v[0] - transform.element(0, 3);
    let v1 = v[1] - transform.element(1, 3);
    let v2 = v[2] - transform.element(2, 3);
    let mut d = *out;
    d[0] = transform.element(0, 0) * v0 + transform.element(1, 0) * v1 + transform.element(2, 0) * v2;
    d[1] = transform.element(0, 1) * v0 + transform.element(1, 1) * v1 + transform.element(2, 1) * v2;
    d[2] = transform.element(0, 2) * v0 + transform.element(1, 2) * v1 + transform.element(2, 2) * v2;
    d[3] = 0.0;
    *out = d;
}

impl Transform {
    /// (行, 列) 成分。列 3 は平行移動ベクトルを指す。
    pub fn element(&self, row: usize, col: usize) -> f32 {
        if col == 3 {
            self.translation[row]
        } else {
            self.rotation.element(row, col)
        }
    }
}

/// 形状に対するレイ入力。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapeRayCastInput {
    /// 始点。
    pub from: Vec4,
    /// 終点。
    pub to: Vec4,
    /// 衝突フィルタ情報。
    pub filter_info: u32,
}

/// レイキャスト結果。法線・ヒット割合・根本の衝突体番号を持つ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapeRayCastOutput {
    /// ヒット法線。
    pub normal: Vec4,
    /// ヒット割合。
    pub hit_fraction: f32,
    /// 根本の衝突体番号（未設定は None）。
    pub root_collidable: Option<usize>,
}

/// 形状側レイキャストのシーム（形状ごとの実装が後段で接続される）。
pub trait RayCastShape {
    /// 形状ローカル空間でレイを判定し、当たれば true を返す。
    fn cast_ray(&self, input: &ShapeRayCastInput, output: &mut ShapeRayCastOutput) -> bool;
}

/// 衝突可否フィルタのシーム。
pub trait RayCollidableFilter {
    /// 指定キャスト入力と衝突体の組み合わせが有効かどうか。
    fn is_collision_enabled(&self, cast_index: usize, collidable: usize) -> bool;
}

/// 単純ワールドレイキャスタの状態。
pub struct SimpleWorldRayCaster<'a> {
    /// キャストごとのワールド空間入力。
    pub inputs: &'a [ShapeRayCastInput],
    /// 衝突フィルタ。
    pub filter: &'a dyn RayCollidableFilter,
    /// 結果の書き込み先。
    pub result: &'a mut ShapeRayCastOutput,
    /// 形状ローカル空間入力の作業領域。
    pub shape_input: ShapeRayCastInput,
}

impl SimpleWorldRayCaster<'_> {
    /// 1 件のブロードフェーズハンドルに対してレイを cast する。
    ///
    /// 手順: 衝突体を取り出し、形状が無ければ素通りする。フィルタが
    /// 有効な場合のみ、入力を形状ローカル空間へ変換して形状レイを
    /// 判定し、当たれば根本衝突体を記録して法線をワールド回転する。
    /// 戻り値は常に結果のヒット割合。
    pub fn cast_one(
        &mut self,
        cast_index: usize,
        collidable: usize,
        shape: Option<&dyn RayCastShape>,
        transform: &Transform,
    ) -> f32 {
        if let Some(shape) = shape {
            if self.filter.is_collision_enabled(cast_index, collidable) {
                let input = self.inputs[cast_index];
                set_transformed_inverse_pos(&mut self.shape_input.from, transform, input.from);
                set_transformed_inverse_pos(&mut self.shape_input.to, transform, input.to);
                self.shape_input.filter_info = input.filter_info;
                if shape.cast_ray(&self.shape_input, self.result) {
                    self.result.root_collidable = Some(collidable);
                    let normal = self.result.normal;
                    set_rotated_dir(&mut self.result.normal, &transform.rotation, normal);
                }
            }
        }
        self.result.hit_fraction
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity() -> Matrix3 {
        Matrix3 {
            col0: [1.0, 0.0, 0.0, 0.0],
            col1: [0.0, 1.0, 0.0, 0.0],
            col2: [0.0, 0.0, 1.0, 0.0],
        }
    }

    #[test]
    fn mul3_uses_row_major_combination_and_zeroes_w() {
        // 列ごとに (1,2,3) (4,5,6) (7,8,9) を置く行列 × (1, 0.5, -1)
        let m = Matrix3 {
            col0: [1.0, 2.0, 3.0, 0.0],
            col1: [4.0, 5.0, 6.0, 0.0],
            col2: [7.0, 8.0, 9.0, 0.0],
        };
        let mut out = [9.0; 4];
        set_mul3(&mut out, &m, [1.0, 0.5, -1.0, 7.0]);
        assert_eq!(out, [-4.0, -3.5, -3.0, 0.0]);
    }

    #[test]
    fn inverse_pos_subtracts_translation_then_applies_transpose() {
        let t = Transform {
            rotation: identity(),
            translation: [10.0, 20.0, 30.0, 0.0],
        };
        let mut out = [0.0; 4];
        set_transformed_inverse_pos(&mut out, &t, [11.0, 22.0, 33.0, 5.0]);
        assert_eq!(out, [1.0, 2.0, 3.0, 0.0]);
    }

    struct AlwaysHit;
    impl RayCastShape for AlwaysHit {
        fn cast_ray(&self, _i: &ShapeRayCastInput, o: &mut ShapeRayCastOutput) -> bool {
            o.normal = [0.0, 0.0, 1.0, 0.0];
            o.hit_fraction = 0.25;
            true
        }
    }
    struct AllowAll;
    impl RayCollidableFilter for AllowAll {
        fn is_collision_enabled(&self, _c: usize, _o: usize) -> bool {
            true
        }
    }

    #[test]
    fn cast_one_records_root_and_returns_fraction() {
        let inputs = [ShapeRayCastInput {
            from: [0.0; 4],
            to: [1.0, 0.0, 0.0, 0.0],
            filter_info: 3,
        }];
        let mut result = ShapeRayCastOutput {
            normal: [0.0; 4],
            hit_fraction: 1.0,
            root_collidable: None,
        };
        let t = Transform {
            rotation: identity(),
            translation: [0.0; 4],
        };
        let mut caster = SimpleWorldRayCaster {
            inputs: &inputs,
            filter: &AllowAll,
            result: &mut result,
            shape_input: ShapeRayCastInput {
                from: [0.0; 4],
                to: [0.0; 4],
                filter_info: 0,
            },
        };
        let fraction = caster.cast_one(0, 0, Some(&AlwaysHit), &t);
        assert_eq!(fraction, 0.25);
        assert_eq!(caster.result.root_collidable, Some(0));
        assert_eq!(caster.result.normal, [0.0, 0.0, 1.0, 0.0]);
    }
}
