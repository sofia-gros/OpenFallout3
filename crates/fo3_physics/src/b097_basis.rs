//! 基底・コピー・初期化系の小関数群。
use crate::b097_vec4::V4;

/// 基底ペア（009e0630）。
#[derive(Clone, Copy, Debug, Default)]
pub struct BasisPair {
    pub first_a: V4,
    pub first_b: V4,
    pub first_c: V4,
    pub second_a: V4,
    pub second_b: V4,
    pub second_c: V4,
}

/// VA 009e0630: a,c から第一基底、b,d から第二基底を作る。外積は正規化前の入力で取る。
pub fn f009e0630(p: &mut BasisPair, a: V4, b: V4, c: V4, d: V4) {
    p.first_a = a.normalize3();
    p.first_b = c.normalize3();
    p.first_c = V4::cross3(a, c);
    p.second_a = b.normalize3();
    p.second_b = d.normalize3();
    p.second_c = V4::cross3(b, d);
}

/// 回転ペア（単位行列化は恒等基底で表現）。
#[derive(Clone, Copy, Debug)]
pub struct TwistInit {
    pub rot_a_identity: bool,
    pub rot_b_identity: bool,
    pub friction_enabled: u8,
    pub min_angle: f32,
    pub twist_axis: i32,
    pub max_angle: f32,
    pub tau_factor: f32,
}

/// VA 009e09b0: 既定値で初期化する。min_angle の原典定数は値が特定できないため引数シーム。
pub fn f009e09b0(min_angle_seam: f32) -> TwistInit {
    TwistInit {
        rot_a_identity: true,
        rot_b_identity: true,
        friction_enabled: 0,
        min_angle: min_angle_seam,
        twist_axis: 0,
        max_angle: 3.14159265,
        tau_factor: 1.0,
    }
}

/// VA 009e1b50: type=3, m40=5、2 ベクトルを零化した初期状態。
pub fn f009e1b50() -> (i32, i32, V4, V4) {
    (3, 5, V4::default(), V4::default())
}

/// VA 009e1aa0: 2 つの float4 を 8 フィールドへ順にコピーする。
pub fn f009e1aa0(first: &[f32; 4], second: &[f32; 4]) -> [f32; 8] {
    [
        first[0], first[1], first[2], first[3], second[0], second[1], second[2], second[3],
    ]
}

/// VA 009e28a0 / 009e3370 / 009e5ac0 / 009e8000 と同形のベクトルコピー。
pub fn copy_v4(s: V4) -> V4 {
    V4::new(s.x, s.y, s.z, s.w)
}

/// VA 009e52e0: 端点基底。direction=second-first を正規化し、垂直ベクトル生成シーム→正規化→外積。
pub fn f009e52e0(
    first: V4,
    second: V4,
    make_perp: &dyn Fn(V4) -> V4,
) -> (V4, V4, V4) {
    let direction = V4::sub(second, first).normalize3();
    let perpendicular = make_perp(direction).normalize3();
    let normal = V4::cross3(direction, perpendicular);
    (direction, perpendicular, normal)
}

/// VA 009e5a70: (a+b) の各成分を 0.5 倍する。
pub fn f009e5a70(a: V4, b: V4) -> V4 {
    V4::add(a, b).mul_scalar(0.5)
}

/// VA 009e2df0: 形状初期化。halfExtents=(max-min)*0.5、center=(max*0.5+min*0.5)。
#[derive(Clone, Copy, Debug)]
pub struct Shape2df0 {
    pub shape_type: i32,
    pub v: V4,
    pub half_extents: V4,
    pub center: V4,
}

/// VA 009e2df0 本体。
pub fn f009e2df0(v: V4, min: V4, max: V4) -> Shape2df0 {
    let mut half = V4::sub(max, min);
    half = half.mul_scalar(0.5);
    let center = V4::new(
        max.x * 0.5 + min.x * 0.5,
        max.y * 0.5 + min.y * 0.5,
        max.z * 0.5 + min.z * 0.5,
        max.w * 0.5 + min.w * 0.5,
    );
    Shape2df0 { shape_type: 0x1b, v, half_extents: half, center }
}

/// VA 009e2ec0: 平面集合の初期化。v0.w は a・b の xyz 内積の符号反転。
#[derive(Clone, Copy, Debug)]
pub struct Planes2ec0 {
    pub unk06: u8,
    pub unk08: i32,
    pub unk0c: i32,
    pub v0: [f32; 4],
    pub v1: [f32; 4],
    pub v2: [f32; 4],
}

/// VA 009e2ec0 本体。
pub fn f009e2ec0(a: &[f32; 4], b: &[f32; 4], c: &[f32; 4]) -> Planes2ec0 {
    let d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let mut v0 = *a;
    v0[3] = -d;
    Planes2ec0 { unk06: 1, unk08: 0, unk0c: 0x1b, v0, v1: *b, v2: *c }
}

/// VA 009e8910: 境界から halfExtents と center を作る。
pub fn f009e8910(min: V4, max: V4) -> (V4, V4) {
    let half = V4::sub(max, min).mul_scalar(0.5);
    let center = V4::add(min, max).mul_scalar(0.5);
    (half, center)
}

/// VA 009e8750 の初期化済みフィールド（assign と整列呼び出しはシーム）。
#[derive(Clone, Copy, Debug)]
pub struct Shape8750 {
    pub radius: f32,
    pub ref_count: i32,
    pub user_data: i32,
    pub shape_type: i32,
    pub unk5c: i32,
}

/// VA 009e8750 本体（スカラー初期化部分）。
pub fn f009e8750(r: f32) -> Shape8750 {
    Shape8750 { radius: r, ref_count: 1, user_data: 0, shape_type: 7, unk5c: 0 }
}

/// VA 009e2850 の初期化レコード。unk10/unk14 は値が特定できないためシーム引数。
#[derive(Clone, Copy, Debug)]
pub struct Init2850 {
    pub unk00: f32,
    pub unk04: f32,
    pub unk08: f32,
    pub unk0c: f32,
    pub unk10: f32,
    pub unk14: f32,
    pub unk18: f32,
    pub unk1c: bool,
    pub unk1d: bool,
    pub unk1e: bool,
    pub unk1f: bool,
    pub unk20: bool,
}

/// VA 009e2850 本体。
pub fn f009e2850(unk10_seam: f32, unk14_seam: f32) -> Init2850 {
    Init2850 {
        unk00: 0.05,
        unk04: 0.05,
        unk08: 0.05,
        unk0c: 0.0,
        unk10: unk10_seam,
        unk14: unk14_seam,
        unk18: 0.3,
        unk1c: true,
        unk1d: true,
        unk1e: false,
        unk1f: true,
        unk20: false,
    }
}
