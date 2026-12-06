//! B070 下書き: 衝突情報・変換・四元数モーター等のコピーと基本計算。
//!
//! いずれも台帳要素トレースの計算順序 (条件評価・代入・呼び出し順) をそのまま写す。
//! 検証 (原典との差分証明) は後段フェーズで行う。本モジュールは下書きである。

/// 4成分ベクトル (x, y, z, w)。
pub type Vec4 = [f32; 4];

/// 3成分ベクトル。
pub type Vec3 = [f32; 3];

/// 成分ごとの減算。
pub fn vec4_sub(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

/// 成分ごとの加算。
pub fn vec4_add(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

/// スカラー倍。
pub fn vec4_scale(a: Vec4, s: f32) -> Vec4 {
    [a[0] * s, a[1] * s, a[2] * s, a[3] * s]
}

/// a + b * s (成分ごと)。
pub fn vec4_add_scaled(a: Vec4, b: Vec4, s: f32) -> Vec4 {
    [
        a[0] + b[0] * s,
        a[1] + b[1] * s,
        a[2] + b[2] * s,
        a[3] + b[3] * s,
    ]
}

/// 先頭3成分の内積。
pub fn vec4_dot3(a: Vec4, b: Vec4) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// 先頭3成分の外積 (w は 0)。
pub fn vec4_cross3(a: Vec4, b: Vec4) -> Vec4 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
        0.0,
    ]
}

/// 先頭3成分の二乗長。
pub fn vec4_len_sq3(a: Vec4) -> f32 {
    vec4_dot3(a, a)
}

/// 先頭3成分を正規化する (w は不変)。
pub fn vec4_normalize3(a: Vec4) -> Vec4 {
    let inv = 1.0 / vec4_len_sq3(a).sqrt();
    [a[0] * inv, a[1] * inv, a[2] * inv, a[3]]
}

// ---------------------------------------------------------------------------
// G030:250 衝突情報レコードのコピー代入
// ---------------------------------------------------------------------------

/// 衝突情報レコード。種別・フラグ・形状参照・16成分変換・3つの補助値を持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ContactInfoRecord {
    /// 種別。
    pub kind: u32,
    /// フラグ群。
    pub flags: u32,
    /// 形状への参照識別子。
    pub shape: u64,
    /// 変換の16成分 (m00, m04, ... m3c の順)。
    pub transform: [f32; 16],
    /// 補助値 a。
    pub a: f32,
    /// 補助値 b。
    pub b: f32,
    /// 補助値 c。
    pub c: f32,
}

impl ContactInfoRecord {
    /// 元レコードの全フィールドをトレース順にコピーする。
    pub fn assign_from(&mut self, other: &ContactInfoRecord) {
        self.kind = other.kind;
        self.flags = other.flags;
        self.shape = other.shape;
        for i in 0..16 {
            self.transform[i] = other.transform[i];
        }
        self.a = other.a;
        self.b = other.b;
        self.c = other.c;
    }
}

// ---------------------------------------------------------------------------
// G030:251 2フラグ + 整数 + 28浮動小数のレコード生成コピー
// ---------------------------------------------------------------------------

/// 先頭に2つのバイトフラグと整数を持ち、続いて28個の浮動小数を並べたレコード。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlaggedFloatRecord {
    /// バイトフラグ 0。
    pub flag00: u8,
    /// バイトフラグ 1。
    pub flag01: u8,
    /// 整数値。
    pub value04: i32,
    /// オフセット 0x10 から 0x7c までの浮動小数列。
    pub floats: [f32; 28],
}

impl FlaggedFloatRecord {
    /// 元レコードから全フィールドをトレース順にコピーして新規生成する。
    pub fn copy_new(src: &FlaggedFloatRecord) -> FlaggedFloatRecord {
        let mut out = FlaggedFloatRecord::default();
        out.flag00 = src.flag00;
        out.flag01 = src.flag01;
        out.value04 = src.value04;
        for i in 0..28 {
            out.floats[i] = src.floats[i];
        }
        out
    }
}

// ---------------------------------------------------------------------------
// G030:252 四元数モーター差分 (2倍化し内積の符号で反転する)
// ---------------------------------------------------------------------------

/// 四元数 (x, y, z, w)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MotorQuat {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
    /// w 成分。
    pub w: f32,
}

/// 自分と相手の四元数からモーター差分を計算し out へ書く。
///
/// 手順: まず回転部分の外積的差分を作り、相手の w で引いて自分の w で足し、
/// 全成分を2倍化した後、内積が負なら全成分を反転する。
pub fn quat_motor_difference(a: &MotorQuat, b: &MotorQuat, out: &mut MotorQuat) {
    let temp_y = a.z * b.x - a.x * b.z;
    let temp_z = b.y * a.x - b.x * a.y;
    out.x = a.y * b.z - a.z * b.y;
    out.y = temp_y;
    out.z = temp_z;
    out.w = 0.0;
    let b_w = b.w;
    out.x -= a.x * b_w;
    out.y -= a.y * b_w;
    out.z -= a.z * b_w;
    out.w -= a.w * b_w;
    let a_w = a.w;
    out.x += b.x * a_w;
    out.y += b.y * a_w;
    out.z += b.z * a_w;
    out.w += b.w * a_w;
    out.x += out.x;
    out.y += out.y;
    out.z += out.z;
    out.w += out.w;
    let dot = b.x * a.x + b.y * a.y + a.z * b.z + a.w * b.w;
    if dot < 0.0 {
        out.x = -out.x;
        out.y = -out.y;
        out.z = -out.z;
        out.w = -out.w;
    }
}

// ---------------------------------------------------------------------------
// G030:253 コンテキスト配列から16成分ずつ集めるギャザー
// ---------------------------------------------------------------------------

/// ギャザー元要素。2つの8成分ブロックを持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GatherItem {
    /// 前半ブロック (元オフセット 0x130..0x15c、間引きあり)。
    pub block_a: [f32; 8],
    /// 後半ブロック (元オフセット 0x1a0..0x1bc)。
    pub block_b: [f32; 8],
}

/// 要素ごとに 前半8成分→後半8成分 の順で out へ16成分ずつ書き並べる。
///
/// 個数が 0 以下なら何もしない (out の長さは 16 * 個数 以上を前提とする)。
pub fn gather_context_block(items: &[GatherItem], out: &mut [f32]) {
    if items.is_empty() {
        return;
    }
    let mut o = 0usize;
    for item in items {
        for j in 0..8 {
            out[o + j] = item.block_a[j];
        }
        for j in 0..8 {
            out[o + 8 + j] = item.block_b[j];
        }
        o += 16;
    }
}

#[cfg(test)]
    #[test]
    fn contact_info_assign_copies_all() {
        let src = ContactInfoRecord {
            kind: 7,
            flags: 3,
            shape: 42,
            transform: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0],
            a: 0.5,
            b: -1.5,
            c: 2.25,
        };
        let mut dst = ContactInfoRecord::default();
        dst.assign_from(&src);
        assert_eq!(dst, src);
    }

    #[test]
    fn quat_motor_identity_pair_gives_zero() {
        // 恒等四元数同士: 差分は全て 0 になるはず (独立計算による期待値)。
        let q = MotorQuat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
        let mut out = MotorQuat::default();
        quat_motor_difference(&q, &q, &mut out);
        assert_eq!(out, MotorQuat { x: 0.0, y: 0.0, z: 0.0, w: 0.0 });
    }

    #[test]
    fn quat_motor_z90_against_identity() {
        // a = z軸90度 (0,0,√2/2,√2/2), b = 恒等。
        // 手計算: out=(0,0,0,0) から b.w=1 で out.z -= a.z, out.w -= a.w、
        // a.w で out.w += a.w*1 → out=(0,0,-√2/2, 0)、2倍で (0,0,-√2,0)。
        // 内積 = a.w*b.w = √2/2 > 0 なので反転なし。
        let s = std::f32::consts::FRAC_1_SQRT_2;
        let a = MotorQuat { x: 0.0, y: 0.0, z: s, w: s };
        let b = MotorQuat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
        let mut out = MotorQuat::default();
        quat_motor_difference(&a, &b, &mut out);
        assert!((out.z - (-std::f32::consts::SQRT_2)).abs() < 1e-6);
        assert_eq!(out.x, 0.0);
        assert_eq!(out.y, 0.0);
        assert!(out.w.abs() < 1e-6);
    }

    #[test]
    fn gather_writes_blocks_in_order() {
        let items = [
            GatherItem { block_a: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0], block_b: [9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0] },
            GatherItem { block_a: [17.0; 8], block_b: [18.0; 8] },
        ];
        let mut out = [0.0f32; 32];
        gather_context_block(&items, &mut out);
        assert_eq!(out[0], 1.0);
        assert_eq!(out[8], 9.0);
        assert_eq!(out[15], 16.0);
        assert_eq!(out[16], 17.0);
        assert_eq!(out[24], 18.0);
    }
