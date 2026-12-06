//! 慣性テンソル計算ユーティリティ群の下書き。
//!
//! 箱の質量特性、平行軸の定理による慣性テンソルの加減算、
//! 面積分の中間量、積分結果の行列化を表す。

/// 対の出力（先頭2要素と4成分ベクトル部）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PairOutput {
    /// 要素00。
    pub m00: f32,
    /// 要素04。
    pub m04: f32,
    /// 4成分部（ゼロで初期化される）。
    pub vec: [f32; 4],
}

/// 積 `a*b` と和 `a+b` を持ち、4成分部をゼロ初期化した対を作る。
pub fn pair_output(a: f32, b: f32) -> PairOutput {
    PairOutput { m00: a * b, m04: a + b, vec: [0.0; 4] }
}

/// 質量特性（慣性テンソルは 4x4 の先頭 12 要素、重心、体積係数欄、質量欄）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MassProperties {
    /// 慣性テンソル要素（行優先、対角は 0, 5, 10）。
    pub inertia: [f32; 12],
    /// 重心。
    pub center: [f32; 4],
    /// 体積を入れる欄。
    pub buffer_size: f32,
    /// 質量を入れる欄。
    pub viscosity_friction: f32,
}

/// 箱の質量特性を求める。質量が正でなければ 1 を返して何もしない。
/// 体積係数は外部定数との積であり、係数を名前つきシームとして受ける。
/// 成功時は 0 を返す。テンソルは一旦ゼロ化し単位対角を置いてから対角を書く。
pub fn box_mass_properties(half: [f32; 3], mass: f32, volume_factor: f32, out: &mut MassProperties) -> i32 {
    if mass <= 0.0 {
        return 1;
    }
    let (x, y, z) = (half[0], half[1], half[2]);
    let k = mass * (1.0f32 / 3.0f32);
    for v in out.inertia.iter_mut() {
        *v = 0.0;
    }
    out.inertia[0] = 1.0;
    out.inertia[5] = 1.0;
    out.inertia[10] = 1.0;
    out.inertia[0] = (y * y + z * z) * k;
    out.inertia[5] = (x * x + z * z) * k;
    out.inertia[10] = (x * x + y * y) * k;
    out.center = [0.0; 4];
    out.buffer_size = x * y * z * volume_factor;
    out.viscosity_friction = mass;
    0
}

/// 元の値に倍率を掛けた結果を宛先シームへ渡す。
pub fn scale_and_forward(source: f32, scale: f32, forward: &mut dyn FnMut(f32, f32)) {
    let result = source * scale;
    forward(source, result);
}

/// ずれ位置の慣性を引く（対角は二乗和×倍率を減算、非対角は積×倍率を加算し対称位置へ複写）。
pub fn subtract_offset_inertia(offset: [f32; 3], scale: f32, m: &mut [f32; 16]) {
    m[0] -= scale * (offset[2] * offset[2] + offset[1] * offset[1]);
    m[5] -= scale * (offset[0] * offset[0] + offset[2] * offset[2]);
    m[10] -= scale * (offset[0] * offset[0] + offset[1] * offset[1]);
    let v = offset[0] * scale * offset[1] + m[1];
    m[1] = v;
    m[4] = v;
    let v = scale * offset[1] * offset[2] + m[6];
    m[6] = v;
    m[9] = v;
    let v = scale * offset[2] * offset[0] + m[8];
    m[8] = v;
    m[2] = v;
}

/// ずれ位置の慣性を加える（対角は二乗和×倍率を加算、非対角は積×倍率を減算し対称位置へ複写）。
pub fn add_offset_inertia(offset: [f32; 3], scale: f32, m: &mut [f32; 16]) {
    m[0] += scale * (offset[1] * offset[1] + offset[2] * offset[2]);
    m[5] = (offset[0] * offset[0] + offset[2] * offset[2]) * scale + m[5];
    m[10] = (offset[0] * offset[0] + offset[1] * offset[1]) * scale + m[10];
    let v = m[1] - offset[0] * scale * offset[1];
    m[1] = v;
    m[4] = v;
    let v = m[6] - offset[1] * scale * offset[2];
    m[6] = v;
    m[9] = v;
    let v = m[8] - offset[0] * (offset[2] * scale);
    m[8] = v;
    m[2] = v;
}

/// 面積分の基底量。積と第1成分を保持する。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceBase {
    /// 2成分の積。
    pub p1: f32,
    /// 第1成分そのもの。
    pub pa: f32,
    /// 第2成分そのもの。
    pub pb: f32,
}

/// 基底量を計算する（積 = v[a]*v[b]、pa = v[a]、pb = v[b]）。
pub fn face_base(v: &[f32], a: usize, b: usize) -> FaceBase {
    FaceBase { p1: v[a] * v[b], pa: v[a], pb: v[b] }
}

/// 面の積分中間量。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceIntegrals {
    /// 係数 a。
    pub fa: f32,
    /// 係数 b。
    pub fb: f32,
    /// 係数 c。
    pub fc: f32,
    /// 平面の定数項 w。
    pub w: f32,
}

/// 面の先頭中間量を求める。主軸成分インデックス c と副成分 a, b を受ける。
/// 頂点座標の詳細な射影成分は名前つきシームとして後段に残す（部分着地）。
pub fn face_integrals(base: FaceBase, verts: [f32; 3], normal: [f32; 3], a: usize, b: usize, c: usize) -> FaceIntegrals {
    let w = -normal[0] * verts[0] - verts[1] * normal[1] - verts[2] * normal[2];
    let k1 = 1.0f32 / normal[c];
    let k2 = k1 * k1;
    FaceIntegrals {
        fa: k1 * base.pa,
        fb: k1 * base.pb,
        fc: -k2 * (normal[a] * base.pa + normal[b] * base.pb + w * base.p1),
        w,
    }
}

/// 積分器の集計値（体積欄と各二乗・積和）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IntegratorSums {
    /// 体積欄（割当の分母）。
    pub volume_like: f32,
    /// 成分68。
    pub s68: f32,
    /// 成分6c。
    pub s6c: f32,
    /// 成分70。
    pub s70: f32,
    /// 成分74。
    pub s74: f32,
    /// 成分78。
    pub s78: f32,
    /// 成分7c。
    pub s7c: f32,
    /// 成分80。
    pub s80: f32,
    /// 成分84。
    pub s84: f32,
    /// 成分88。
    pub s88: f32,
}

/// 集計値から重心と慣性行列を仕上げる。重心は各和を体積欄で割り、
/// 対角は和の組の倍率倍、非対角は負の倍率倍を置いた後、平行軸補正を加える。
pub fn finalize_integrator(s: &IntegratorSums, a1: f32, scale: f32, center: &mut [f32; 3], m: &mut [f32; 16]) {
    center[0] = s.s68 / s.volume_like;
    center[1] = s.s6c / s.volume_like;
    center[2] = s.s70 / s.volume_like;
    m[0] = scale * (s.s7c + s.s78);
    m[5] = scale * (s.s7c + s.s74);
    m[10] = scale * (s.s78 + s.s74);
    let mut t = -scale * s.s80;
    m[1] = t;
    m[4] = t;
    t = -scale * s.s84;
    m[6] = t;
    m[9] = t;
    t = -scale * s.s88;
    m[8] = t;
    m[2] = t;
    m[0] -= a1 * (center[1] * center[1] + center[2] * center[2]);
    m[5] -= (center[2] * center[2] + center[0] * center[0]) * a1;
    m[10] -= (center[0] * center[0] + center[1] * center[1]) * a1;
    t = (a1 * center[0]) * center[1] + m[1];
    m[1] = t;
    m[4] = t;
    t = (a1 * center[1]) * center[2] + m[6];
    m[6] = t;
    m[9] = t;
    t = (a1 * center[2]) * center[0] + m[8];
    m[8] = t;
    m[2] = t;
}

/// フィルタ値を倍率倍して設定シームへ渡す。
pub fn scale_filter_value(current: u32, scale: u32, set: &mut dyn FnMut(u32)) {
    set(current * scale);
}

/// 三次式による区間特性の出力。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CubicSpanOutput {
    /// 先頭対1。
    pub first: PairOutput,
    /// 先頭対2。
    pub second: PairOutput,
    /// 差し引いた要素00。
    pub m00: f32,
    /// 差し引いた要素04。
    pub m04: f32,
}

/// 区間特性を求める。ガード（区間非正・開始<=t・t非正）では 1 を返す。
/// 三次係数は外部定数であり名前つきシームとして受ける。行列合成と最終拡縮は
/// 名前つきシーム（部分着地）として呼び出し側に残す。
pub fn cubic_span(start: f32, span: f32, t: f32, coeff: f64) -> Result<CubicSpanOutput, i32> {
    if span <= 0.0 {
        return Err(1);
    }
    if start <= t {
        return Err(1);
    }
    if t <= 0.0 {
        return Err(1);
    }
    let d = start - t;
    let a = (coeff * (start as f64) * (start as f64) * (start as f64)) as f32;
    let b = (coeff * (d as f64) * (d as f64) * (d as f64)) as f32;
    let first = pair_output(start, a);
    let second = pair_output(d, b);
    Ok(CubicSpanOutput { first, second, m00: first.m00 - second.m00, m04: first.m04 - second.m04 })
}

/// 対角の最大値で 3 成分を締める。各成分は divisor で割った最大値と比較される。
pub fn clamp_diagonals(divisor: f32, values: &mut [f32; 3]) {
    let mut a = values[0].max(values[1]);
    a = a.max(values[2]);
    a /= divisor;
    values[0] = values[0].max(a);
    values[1] = a.min(values[1]);
    values[2] = a.min(values[2]);
}

/// 行列全体をゼロ化し、3対角へ最大成分を置く。
pub fn set_diagonal_to_max(m: &mut [f32; 16]) {
    let selected = m[0].max(m[5]).max(m[10]);
    *m = [0.0; 16];
    m[0] = selected;
    m[5] = selected;
    m[10] = selected;
}

#[cfg(test)]
#[path = "b051_inertia_tests.rs"]
mod tests;
