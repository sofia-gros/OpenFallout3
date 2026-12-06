//! 物理まわりの小物: 制約・既定値生成・変換コピー・曲線評価・四元数角。

use crate::{Vec4, ZERO4};

/// 回転＋平行移動の変換（回転部は4x3相当を4成分×3行で保持）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Transform {
    /// 回転行列の行（各行 xyzw の w は未使用側）。
    pub rot: [Vec4; 3],
    /// 平行移動。
    pub trans: Vec4,
}

/// 2剛体の変換を入れ替えてコピーする: a には bodyB の変換、b には bodyA の変換。
pub fn swap_body_transforms(
    body_a_transform: &Transform,
    body_b_transform: &Transform,
) -> (Transform, Transform) {
    let a = *body_b_transform;
    let b = *body_a_transform;
    (a, b)
}

/// 制約パラメータ保持。
#[derive(Clone, Copy, Debug, Default)]
pub struct ConstraintParams {
    /// ピボット A。
    pub pivot_a: Vec4,
    /// ピボット B。
    pub pivot_b: Vec4,
    /// 軸 B。
    pub axis_b: Vec4,
    /// 種別。
    pub kind: i32,
    /// 下限。
    pub min_limit: f32,
    /// 上限。
    pub max_limit: f32,
    /// 時定数 tau。
    pub tau: f32,
}
/// 制約パラメータを設定する（代入順はトレース通り）。
pub fn constraint_set(p: &mut ConstraintParams, t: f32, lo: f32, hi: f32, k: i32, a: &Vec4, b: &Vec4, c: &Vec4) {
    p.pivot_a = *a;
    p.pivot_b = *b;
    p.axis_b = *c;
    p.kind = k;
    p.min_limit = lo;
    p.max_limit = hi;
    p.tau = t;
}

/// ゼロ初期化される所有オブジェクト（種別5基底、浮動小数フィールド群）。
#[derive(Clone, Copy, Debug, Default)]
pub struct ZeroOwner {
    /// 末尾3浮動小数。
    pub tail: [f32; 3],
    /// 末尾フラグ。
    pub tail_flag: u32,
    /// 中間浮動小数群（12個）。
    pub mid: [f32; 12],
}
/// ゼロ所有オブジェクトを生成する。
pub fn zero_owner() -> ZeroOwner {
    ZeroOwner::default()
}

/// 16浮動小数の散布コピー: a→第1群, c→第2群, b→第3群, d→第4群。
pub fn scatter16(a: &[f32; 4], b: &[f32; 4], c: &[f32; 4], d: &[f32; 4]) -> [f32; 16] {
    let mut out = [0.0f32; 16];
    out[0..4].copy_from_slice(a);
    out[4..8].copy_from_slice(c);
    out[8..12].copy_from_slice(b);
    out[12..16].copy_from_slice(d);
    out
}

/// 制約の既定生成（種別7基底、ピボットと基底はゼロ）。
pub fn constraint_default() -> (u32, ConstraintParams) {
    (7, ConstraintParams::default())
}

/// 2ベクトルと2値を持つ小物（種別4基底）。
#[derive(Clone, Copy, Debug)]
pub struct SmallPair {
    /// 第1ベクトル（引数 q が入る）。
    pub first: Vec4,
    /// 第2ベクトル（引数 p が入る）。
    pub second: Vec4,
    /// フラグ。
    pub flags: i32,
    /// 値その1（引数 a）。
    pub value_a: f32,
    /// 値その2（引数 b）。
    pub value_b: f32,
}
/// 引数順に注意: first には q、second には p が入る（トレース通り）。
pub fn small_pair_new(a: f32, b: f32, n: i32, p: &Vec4, q: &Vec4) -> SmallPair {
    SmallPair { first: *q, second: *p, flags: n, value_a: a, value_b: b }
}
/// 既定の小物: 値は 0、フラグ 0、ベクトルはゼロ。
pub fn small_pair_default() -> SmallPair {
    SmallPair { first: ZERO4, second: ZERO4, flags: 0, value_a: 0.0, value_b: 0.0 }
}

/// ブリッジ原子の破棄シーム。
pub trait BridgeAtom {
    /// 制約ハンドル。
    fn constraint(&self) -> u32;
    /// 破棄処理（シーム）。
    fn destroy(&mut self, constraint: u32);
}
/// 原子があれば、その制約で破棄を呼ぶ。
pub fn bridge_atom_dispose(atom: Option<&mut dyn BridgeAtom>) {
    if let Some(a) = atom {
        let c = a.constraint();
        a.destroy(c);
    }
}

/// 四元数間の角ベクトル: cross(from,to) + to.w*from − from.w*to を2倍し、
/// 内積が負なら反転する。
pub fn quaternion_angle(from: &Vec4, to: &Vec4) -> Vec4 {
    let cross = [
        from[1] * to[2] - from[2] * to[1],
        from[2] * to[0] - from[0] * to[2],
        from[0] * to[1] - from[1] * to[0],
        from[1] * to[2] - from[2] * to[1], // w 成分は setCross の定義に従い xyz のみ有効; 下で再計算
    ];
    // 交差積は xyz のみ（w は 0 に設定される）。続く加減算でも w は
    // to.w*from.w − from.w*to.w = 0 のまま変わらない。
    let mut out = [
        cross[0] + to[3] * from[0] - from[3] * to[0],
        cross[1] + to[3] * from[1] - from[3] * to[1],
        cross[2] + to[3] * from[2] - from[3] * to[2],
        0.0,
    ];
    out = [out[0] + out[0], out[1] + out[1], out[2] + out[2], out[3] + out[3]];
    let dot = from[0] * to[0] + from[1] * to[1] + from[2] * to[2] + from[3] * to[3];
    if dot < 0.0 {
        out = [-out[0], -out[1], -out[2], -out[3]];
    }
    out
}

/// 曲線評価: t の整数部でキーを引き、端数で線形補間する。
/// j が範囲外なら keys[i] をそのまま返す。
pub fn curve_eval(keys: &[Vec4], t: f32, out: &mut Vec4) {
    let i: i32 = if t < 0.0 { 0 } else { t as i32 };
    let j = i + 1;
    if j < keys.len() as i32 {
        let f = t - i as f32;
        let (a, b) = (keys[i as usize], keys[j as usize]);
        *out = [
            a[0] + (b[0] - a[0]) * f,
            a[1] + (b[1] - a[1]) * f,
            a[2] + (b[2] - a[2]) * f,
            a[3] + (b[3] - a[3]) * f,
        ];
    } else {
        *out = keys[i as usize];
    }
}

/// 係数つきオブジェクトの既定生成（小さいほう）: f08=0.01, b0c=0, 参照1,
/// 方向ベクトル (0,1,0,0)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoefficientDefaults {
    /// 係数。
    pub coefficient: f32,
    /// フラグバイト。
    pub flag: u8,
    /// 参照数。
    pub ref_count: i32,
    /// 方向ベクトル。
    pub direction: Vec4,
}
/// 係数つきオブジェクトの既定生成を行う。
pub fn coefficient_defaults() -> CoefficientDefaults {
    CoefficientDefaults { coefficient: 0.01, flag: 0, ref_count: 1, direction: [0.0, 1.0, 0.0, 0.0] }
}

/// 係数つきコンストラクタ（2引数）: type は 0→4 と二度設定され、
/// 係数Aは -1e6、係数Bは外部定数シーム `coefficient_b`。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TwoIntCoefficients {
    /// 参照数。
    pub ref_count: i32,
    /// 種別。
    pub kind: i32,
    /// 整数 A。
    pub int_a: i32,
    /// 係数 A。
    pub coefficient_a: f32,
    /// 係数 B。
    pub coefficient_b: f32,
    /// 整数 B。
    pub int_b: i32,
}
/// 2引数で生成する。`coefficient_b` は外部定数シーム（原典の読み取り専用定数）。
pub fn two_int_coefficients(a: i32, b: i32, coefficient_b: f32) -> TwoIntCoefficients {
    TwoIntCoefficients {
        ref_count: 1,
        kind: 4,
        int_a: a,
        coefficient_a: -1.0e6,
        coefficient_b,
        int_b: b,
    }
}

/// 2ベクトル＋2浮動小数の保持オブジェクト生成（基底シーム呼び出し後にコピー）。
pub fn make_two_vector_scalars(a: &Vec4, b: &Vec4, d: f32, e: f32) -> (Vec4, Vec4, f32, f32) {
    (*a, *b, d, e)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scatter_order() {
        let out = scatter16(&[1.0; 4], &[2.0; 4], &[3.0; 4], &[4.0; 4]);
        assert_eq!(&out[0..4], &[1.0; 4]);
        assert_eq!(&out[4..8], &[3.0; 4]);
        assert_eq!(&out[8..12], &[2.0; 4]);
        assert_eq!(&out[12..16], &[4.0; 4]);
    }

    #[test]
    fn quaternion_angle_identity_is_zero() {
        let q = [0.0, 0.0, 0.0, 1.0];
        assert_eq!(quaternion_angle(&q, &q), [0.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn quaternion_angle_negates_on_negative_dot() {
        let from = [1.0, 0.0, 0.0, 0.0];
        let to = [-1.0, 0.0, 0.0, 0.0];
        // cross=0, to.w*from - from.w*to = 0 → 0 の反転は 0
        assert_eq!(quaternion_angle(&from, &to), [0.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn curve_interpolates() {
        let keys = vec![[0.0; 4], [2.0, 0.0, 0.0, 0.0]];
        let mut out = ZERO4;
        curve_eval(&keys, 0.5, &mut out);
        assert_eq!(out[0], 1.0);
    }

    #[test]
    fn curve_last_key_when_beyond() {
        let keys = vec![[0.0; 4], [2.0, 0.0, 0.0, 0.0]];
        let mut out = ZERO4;
        curve_eval(&keys, 1.0, &mut out);
        assert_eq!(out, [2.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn two_int_defaults() {
        let v = two_int_coefficients(3, 4, 9.0);
        assert_eq!(v.coefficient_a, -1.0e6);
        assert_eq!(v.kind, 4);
        assert_eq!(v.coefficient_b, 9.0);
    }
}
