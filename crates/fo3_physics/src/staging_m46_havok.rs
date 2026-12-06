//! Havok 系の小物コンストラクタとポーズ向き計算の下書き。

/// 4 成分ベクトル。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Vec4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Vec4 {
    /// 4 成分すべての引き算。
    pub fn sub4(a: &Vec4, b: &Vec4) -> Vec4 {
        Vec4 { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z, w: a.w - b.w }
    }
    /// 外積（w は 0 をセットする形）。
    pub fn cross(a: &Vec4, b: &Vec4) -> Vec4 {
        Vec4 {
            x: a.y * b.z - a.z * b.y,
            y: a.z * b.x - a.x * b.z,
            z: a.x * b.y - a.y * b.x,
            w: 0.0,
        }
    }
    /// 4 成分すべてへのスカラー倍。
    pub fn mul4(&mut self, s: f32) {
        self.x *= s;
        self.y *= s;
        self.z *= s;
        self.w *= s;
    }
    /// 3 成分長の逆数（長さ二乗が 0 のときは 0）。
    pub fn length_inverse3(&self) -> f32 {
        let l2 = self.x * self.x + self.y * self.y + self.z * self.z;
        if l2 != 0.0 {
            1.0 / l2.sqrt()
        } else {
            0.0
        }
    }
    /// 3 成分で正規化する。
    pub fn normalize3(&mut self) {
        let s = self.length_inverse3();
        self.mul4(s);
    }
}

/// 3 列の回転行列。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Rotation3 {
    pub col0: Vec4,
    pub col1: Vec4,
    pub col2: Vec4,
}

/// 位置・回転・スケールの組。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct QsTransform {
    pub translation: Vec4,
    pub rotation: [f32; 4],
    pub scale: Vec4,
}

/// 3 本の骨のモデル空間位置からポーズの向き（四元数）を計算する。
/// 回転から四元数への変換は未着地の callee のためシームとして受ける。
pub fn compute_pose_orientation<F: FnOnce(&Rotation3) -> [f32; 4]>(
    pose_model_space: &[QsTransform],
    root_bone: i16,
    other_bone: i16,
    another_bone: i16,
    quat_from_rotation: F,
) -> [f32; 4] {
    let root = pose_model_space[root_bone as usize].translation;
    let other = pose_model_space[other_bone as usize].translation;
    let another = pose_model_space[another_bone as usize].translation;

    let mut body_axis = Vec4::sub4(&other, &root);
    body_axis.normalize3();

    let mut other_axis = Vec4::sub4(&another, &root);
    other_axis.normalize3();

    let mut up = Vec4::cross(&other_axis, &body_axis);
    up.normalize3();

    let mut right = Vec4::cross(&up, &body_axis);
    right.normalize3();
    up = Vec4::cross(&body_axis, &right);

    let rotation = Rotation3 { col0: right, col1: up, col2: body_axis };
    quat_from_rotation(&rotation)
}

/// 配列ヘッダ（データ無し・件数 0・容量フラグは最上位ビット）を持つレコード。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PackedTripleRecord {
    pub array_data_present: bool,
    pub array_size: i32,
    pub array_capacity_and_flags: i32,
    pub vec: Vec4,
    pub first: u16,
    pub second: u16,
    pub third: u16,
}

/// 3 つの符号なし短整数とベクトルでレコードを構築する。
/// 配列ヘッダは既定構築（無し・0・0x80000000）され、ベクトルは成分ごとにコピーされる。
pub fn new_packed_triple_record(first: u16, second: u16, third: u16, v: &Vec4) -> PackedTripleRecord {
    PackedTripleRecord {
        array_data_present: false,
        array_size: 0,
        array_capacity_and_flags: 0x8000_0000u32 as i32,
        vec: Vec4 { x: v.x, y: v.y, z: v.z, w: v.w },
        first,
        second,
        third,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orientation_identity_like() {
        // root 原点、other が +X、another が +Y のとき、軸は X/Y/Z の右手系になる。
        let pose = [
            QsTransform { translation: Vec4 { x: 0.0, y: 0.0, z: 0.0, w: 0.0 }, ..Default::default() },
            QsTransform { translation: Vec4 { x: 2.0, y: 0.0, z: 0.0, w: 0.0 }, ..Default::default() },
            QsTransform { translation: Vec4 { x: 0.0, y: 3.0, z: 0.0, w: 0.0 }, ..Default::default() },
        ];
        let mut seen = Rotation3::default();
        let out = compute_pose_orientation(&pose, 0, 1, 2, |r| {
            seen = *r;
            [9.0, 8.0, 7.0, 6.0]
        });
        assert_eq!(out, [9.0, 8.0, 7.0, 6.0]);
        assert_eq!(seen.col0, Vec4 { x: 0.0, y: -1.0, z: 0.0, w: 0.0 }); // right = up x body
        assert_eq!(seen.col1, Vec4 { x: 0.0, y: 0.0, z: -1.0, w: 0.0 });
        assert_eq!(seen.col2, Vec4 { x: 1.0, y: 0.0, z: 0.0, w: 0.0 }); // body axis
    }
    #[test]
    fn triple_record_defaults() {
        let v = Vec4 { x: 1.0, y: 2.0, z: 3.0, w: 4.0 };
        let r = new_packed_triple_record(5, 6, 7, &v);
        assert_eq!(r.array_size, 0);
        assert_eq!(r.array_capacity_and_flags, i32::MIN);
        assert_eq!(r.vec, v);
        assert_eq!((r.first, r.second, r.third), (5, 6, 7));
    }
}
