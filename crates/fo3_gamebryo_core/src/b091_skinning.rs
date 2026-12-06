//! スキニング変形（ledger-G345:234）の下書き。
//! 3 分岐（法線+接線あり / 法線のみ / 位置のみ）とも、出力ゼロ化 →
//! ボーンごとの加重加算 → 法線系の正規化シーム、の順序を再現する。
//! 部分着地: 行列合成と MulAdd 系の細部は行列モデルで近似し、
//! 正規化は名前つきシームとして分離する（行別表に明記）。

/// 3 次元点。
pub type Point3 = [f32; 3];

/// 変換（回転 3x3 行優先、平行移動、均等スケール）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkinTransform {
    /// 回転（行優先 [行][列]）。
    pub rotate: [[f32; 3]; 3],
    /// 平行移動。
    pub translate: Point3,
    /// スケール。
    pub scale: f32,
}

impl SkinTransform {
    /// 単位変換。
    pub fn identity() -> Self {
        Self {
            rotate: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            translate: [0.0, 0.0, 0.0],
            scale: 1.0,
        }
    }
    /// 合成: self * other（回転積、スケール積、平行移動は
    /// 回転 * (スケール * 相手平行移動) + 自平行移動）。
    pub fn mul(&self, other: &Self) -> Self {
        let mut rotate = [[0.0f32; 3]; 3];
        for r in 0..3 {
            for c in 0..3 {
                rotate[r][c] = self.rotate[r][0] * other.rotate[0][c]
                    + self.rotate[r][1] * other.rotate[1][c]
                    + self.rotate[r][2] * other.rotate[2][c];
            }
        }
        let scaled = [
            other.translate[0] * self.scale,
            other.translate[1] * self.scale,
            other.translate[2] * self.scale,
        ];
        let mut translate = [0.0f32; 3];
        for r in 0..3 {
            translate[r] = self.rotate[r][0] * scaled[0]
                + self.rotate[r][1] * scaled[1]
                + self.rotate[r][2] * scaled[2]
                + self.translate[r];
        }
        Self { rotate, translate, scale: self.scale * other.scale }
    }
    /// 回転のみを点へ適用する。
    pub fn apply_rotate(&self, p: Point3) -> Point3 {
        let mut out = [0.0f32; 3];
        for r in 0..3 {
            out[r] = self.rotate[r][0] * p[0]
                + self.rotate[r][1] * p[1]
                + self.rotate[r][2] * p[2];
        }
        out
    }
    /// スケール付き回転と平行移動で点を変換する。
    pub fn apply_scaled(&self, p: Point3) -> Point3 {
        let r = self.apply_rotate(p);
        [
            r[0] * self.scale + self.translate[0],
            r[1] * self.scale + self.translate[1],
            r[2] * self.scale + self.translate[2],
        ]
    }
}

/// ボーンの頂点重み。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VertexWeight {
    /// 頂点添字。
    pub vertex: u32,
    /// 重み。
    pub weight: f32,
}

/// ボーン情報。
#[derive(Clone, Debug)]
pub struct BoneInfo {
    /// ワールド変換。
    pub world: SkinTransform,
    /// スキン→ボーン変換。
    pub skin_to_bone: SkinTransform,
    /// 重み列。
    pub weights: Vec<VertexWeight>,
}

/// スキニング入力一式。
pub struct SkinInput<'a> {
    /// ルートのワールド変換。
    pub root_world: SkinTransform,
    /// ルート→スキン変換。
    pub root_to_skin: SkinTransform,
    /// ボーン列。
    pub bones: &'a [BoneInfo],
    /// 位置列。
    pub positions: &'a [Point3],
    /// 法線列（接線・双接線はこの後に続く列として扱う）。
    pub normals: Option<&'a [Point3]>,
}

/// スキニング出力（stride は要素単位でモデル化する）。
pub struct SkinOutput<'a> {
    /// 出力位置。
    pub dst_pos: &'a mut [Point3],
    /// 出力法線。
    pub dst_norm: Option<&'a mut [Point3]>,
    /// 出力接線。
    pub dst_tan: Option<&'a mut [Point3]>,
    /// 出力双接線。
    pub dst_bin: Option<&'a mut [Point3]>,
}

fn zero_all(points: &mut [Point3]) {
    for p in points.iter_mut() {
        *p = [0.0, 0.0, 0.0];
    }
}

fn add_weighted(dst: &mut Point3, value: Point3, weight: f32) {
    for i in 0..3 {
        dst[i] += value[i] * weight;
    }
}

/// スキニング本体。正規化は `normalize(points)` シーム。
/// 法線があり接線出力もある場合は第 1 分岐、法線のみなら第 2 分岐、
/// 法線がなければ第 3 分岐（位置のみ）。
pub fn skin_vertices(
    input: &SkinInput,
    out: &mut SkinOutput,
    mut normalize: impl FnMut(&mut [Point3]),
) {
    let root_transform = input.root_to_skin.mul(&input.root_world);
    let count = input.positions.len();
    let has_normals = input.normals.is_some() && out.dst_norm.is_some();
    let has_tangents = has_normals && out.dst_tan.is_some() && out.dst_bin.is_some();

    if has_tangents {
        let normals = input.normals.unwrap();
        let tangents = &normals[count..count * 2];
        let binormals = &normals[count * 2..count * 3];
        zero_all(out.dst_pos);
        zero_all(out.dst_norm.as_deref_mut().unwrap());
        zero_all(out.dst_tan.as_deref_mut().unwrap());
        zero_all(out.dst_bin.as_deref_mut().unwrap());
        for bone in input.bones {
            let bone_transform = root_transform.mul(&bone.world).mul(&bone.skin_to_bone);
            for w in &bone.weights {
                let vi = w.vertex as usize;
                let p = bone_transform.apply_scaled(input.positions[vi]);
                add_weighted(&mut out.dst_pos[vi], p, w.weight);
                let n = bone_transform.apply_rotate(normals[vi]);
                add_weighted(&mut out.dst_norm.as_deref_mut().unwrap()[vi], n, w.weight);
                let t = bone_transform.apply_rotate(tangents[vi]);
                add_weighted(&mut out.dst_tan.as_deref_mut().unwrap()[vi], t, w.weight);
                let b = bone_transform.apply_rotate(binormals[vi]);
                add_weighted(&mut out.dst_bin.as_deref_mut().unwrap()[vi], b, w.weight);
            }
        }
        normalize(out.dst_norm.as_deref_mut().unwrap());
        normalize(out.dst_tan.as_deref_mut().unwrap());
        normalize(out.dst_bin.as_deref_mut().unwrap());
    } else if has_normals {
        let normals = input.normals.unwrap();
        zero_all(out.dst_pos);
        zero_all(out.dst_norm.as_deref_mut().unwrap());
        for bone in input.bones {
            let bone_transform = root_transform.mul(&bone.world).mul(&bone.skin_to_bone);
            for w in &bone.weights {
                let vi = w.vertex as usize;
                let p = bone_transform.apply_scaled(input.positions[vi]);
                add_weighted(&mut out.dst_pos[vi], p, w.weight);
                let n = bone_transform.apply_rotate(normals[vi]);
                add_weighted(&mut out.dst_norm.as_deref_mut().unwrap()[vi], n, w.weight);
            }
        }
        normalize(out.dst_norm.as_deref_mut().unwrap());
    } else {
        zero_all(out.dst_pos);
        for bone in input.bones {
            let bone_transform = root_transform.mul(&bone.world).mul(&bone.skin_to_bone);
            for w in &bone.weights {
                let vi = w.vertex as usize;
                let p = bone_transform.apply_scaled(input.positions[vi]);
                add_weighted(&mut out.dst_pos[vi], p, w.weight);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bone(tx: f32, weights: Vec<VertexWeight>) -> BoneInfo {
        let mut world = SkinTransform::identity();
        world.translate = [tx, 0.0, 0.0];
        BoneInfo { world, skin_to_bone: SkinTransform::identity(), weights }
    }

    #[test]
    fn position_only_translation() {
        let positions = [[1.0, 2.0, 3.0]];
        let bones = [bone(10.0, vec![VertexWeight { vertex: 0, weight: 1.0 }])];
        let input = SkinInput {
            root_world: SkinTransform::identity(),
            root_to_skin: SkinTransform::identity(),
            bones: &bones,
            positions: &positions,
            normals: None,
        };
        let mut dst = [[0.0; 3]];
        let mut out = SkinOutput { dst_pos: &mut dst, dst_norm: None, dst_tan: None, dst_bin: None };
        skin_vertices(&input, &mut out, |_| {});
        assert_eq!(dst, [[11.0, 2.0, 3.0]]);
    }

    #[test]
    fn two_bone_blend() {
        let positions = [[0.0, 0.0, 0.0]];
        let bones = [
            bone(10.0, vec![VertexWeight { vertex: 0, weight: 0.5 }]),
            bone(20.0, vec![VertexWeight { vertex: 0, weight: 0.5 }]),
        ];
        let input = SkinInput {
            root_world: SkinTransform::identity(),
            root_to_skin: SkinTransform::identity(),
            bones: &bones,
            positions: &positions,
            normals: None,
        };
        let mut dst = [[9.0; 3]];
        let mut out = SkinOutput { dst_pos: &mut dst, dst_norm: None, dst_tan: None, dst_bin: None };
        skin_vertices(&input, &mut out, |_| {});
        assert_eq!(dst, [[15.0, 0.0, 0.0]]);
    }

    #[test]
    fn normals_branch_normalizes() {
        let positions = [[0.0, 0.0, 0.0]];
        let normals = [[0.0, 1.0, 0.0]];
        let bones = [bone(0.0, vec![VertexWeight { vertex: 0, weight: 1.0 }])];
        let input = SkinInput {
            root_world: SkinTransform::identity(),
            root_to_skin: SkinTransform::identity(),
            bones: &bones,
            positions: &positions,
            normals: Some(&normals),
        };
        let mut dst = [[0.0; 3]];
        let mut dn = [[0.0; 3]];
        let mut calls = 0;
        let mut out = SkinOutput {
            dst_pos: &mut dst,
            dst_norm: Some(&mut dn),
            dst_tan: None,
            dst_bin: None,
        };
        skin_vertices(&input, &mut out, |_| calls += 1);
        assert_eq!(calls, 1);
        drop(out);
        assert_eq!(dn, [[0.0, 1.0, 0.0]]);
    }
}
