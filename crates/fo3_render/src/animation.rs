//! # アニメーション再生およびスケルトン姿勢更新
//!
//! Gamebryo 2.6 のシーケンス評価およびボーン階層更新を再現する。
//!
//! 参照元:
//! - Gamebryo 2.6 `NiControllerSequence::Update`
//! - Gamebryo 2.6 `NiTransformInterpolator::Update`
//! - Gamebryo 2.6 `NiAVObject::UpdateDownwardPass`

use fo3_gamebryo_core::NiTransform;
use fo3_nif::{
    KeyGroup, NiBSplineCompTransformInterpolator, NiQuatTransform, NiTransformInterpolator,
    NifBlock, NifFile, QuatKey,
};
use glam::{Mat3, Quat, Vec3};
use std::collections::HashMap;
use std::i16;

/// クォータニオンキーフレーム列から指定時刻の回転をサンプリング（Slerp 補間）する。
pub fn sample_quaternion(keys: &[QuatKey], time: f32) -> Option<Quat> {
    if keys.is_empty() {
        return None;
    }
    if keys.len() == 1 || time <= keys[0].time {
        return Some(keys[0].value.to_glam());
    }
    let last = keys.len() - 1;
    if time >= keys[last].time {
        return Some(keys[last].value.to_glam());
    }

    // 二分探索で区間 [idx, idx + 1] を特定。
    // 比較は NaN (キー時刻またはサンプリング時刻が非数の場合) で
    // partial_cmp が None を返すため、panic させず Equal として扱う
    // (有限値では従来と同一の結果になる)。
    let idx = match keys.binary_search_by(|k| k.time.partial_cmp(&time).unwrap_or(std::cmp::Ordering::Equal)) {
        Ok(exact) => return Some(keys[exact].value.to_glam()),
        Err(insert) => insert.saturating_sub(1),
    };
    let k0 = &keys[idx];
    let k1 = &keys[idx + 1];
    let span = k1.time - k0.time;
    let alpha = if span > 1e-6 {
        (time - k0.time) / span
    } else {
        0.0
    };

    let q0 = k0.value.to_glam();
    let q1 = k1.value.to_glam();
    Some(q0.slerp(q1, alpha))
}

/// 3次元ベクトルキーフレーム列から指定時刻の値をサンプリング（線形補間）する。
pub fn sample_vector3(group: &KeyGroup<fo3_nif::types::Vector3>, time: f32) -> Option<Vec3> {
    let keys = &group.keys;
    if keys.is_empty() {
        return None;
    }
    let to_vec3 = |v: &fo3_nif::types::Vector3| Vec3::new(v.x, v.y, v.z);

    if keys.len() == 1 || time <= keys[0].time {
        return Some(to_vec3(&keys[0].value));
    }
    let last = keys.len() - 1;
    if time >= keys[last].time {
        return Some(to_vec3(&keys[last].value));
    }

    let idx = match keys.binary_search_by(|k| k.time.partial_cmp(&time).unwrap_or(std::cmp::Ordering::Equal)) {
        Ok(exact) => return Some(to_vec3(&keys[exact].value)),
        Err(insert) => insert.saturating_sub(1),
    };
    let k0 = &keys[idx];
    let k1 = &keys[idx + 1];
    let span = k1.time - k0.time;
    let alpha = if span > 1e-6 {
        (time - k0.time) / span
    } else {
        0.0
    };

    let v0 = to_vec3(&k0.value);
    let v1 = to_vec3(&k1.value);
    Some(v0.lerp(v1, alpha))
}

/// 浮動小数点キーフレーム列から指定時刻の値をサンプリング（線形補間）する。
pub fn sample_float(group: &KeyGroup<f32>, time: f32) -> Option<f32> {
    let keys = &group.keys;
    if keys.is_empty() {
        return None;
    }
    if keys.len() == 1 || time <= keys[0].time {
        return Some(keys[0].value);
    }
    let last = keys.len() - 1;
    if time >= keys[last].time {
        return Some(keys[last].value);
    }

    let idx = match keys.binary_search_by(|k| k.time.partial_cmp(&time).unwrap_or(std::cmp::Ordering::Equal)) {
        Ok(exact) => return Some(keys[exact].value),
        Err(insert) => insert.saturating_sub(1),
    };
    let k0 = &keys[idx];
    let k1 = &keys[idx + 1];
    let span = k1.time - k0.time;
    let alpha = if span > 1e-6 {
        (time - k0.time) / span
    } else {
        0.0
    };

    Some(k0.value + (k1.value - k0.value) * alpha)
}

/// 三次 B-Spline 基底: 制御点数と前回時刻のキャッシュを持ち、閉形式で
/// 4 つの基底重みを計算する (原典の基底計算そのもの)。
/// 時刻は 0..1 に正規化された値で、ビット単位で前回時刻と比較され、
/// 一致すれば前回のスパン (first/last) と重みをそのまま再利用する。
#[derive(Debug, Clone)]
pub struct CubicSplineBasis {
    /// 制御点数
    pub count: i32,
    /// 基底重み (weight0..weight3)
    pub weights: [f32; 4],
    /// 前回計算した時刻 (ビットパターンで比較される)。
    /// 初期値は番兵 -1.0 で、正規化時刻 (0..=1) の初回計算を
    /// キャッシュヒットと誤判定させない (S17-7)。
    pub last_time: f32,
    /// 現在スパンの先頭制御点インデックス
    pub first: i32,
    /// 現在スパンの末尾制御点インデックス
    pub last: i32,
}

impl CubicSplineBasis {
    pub fn new(count: i32) -> Self {
        CubicSplineBasis {
            count,
            weights: [0.0; 4],
            // 番兵: 正規化時刻は 0..=1 の範囲しか取らないため、-1.0 は
            // 実時刻と決して一致しない。以前は初期値が 0.0 で、生成直後の
            // 最初の呼び出しが時刻 0.0 (スプライン区間の開始端) のときに
            // 「前回計算済み」と誤判定され、未計算の重み (全て 0) が
            // そのまま返った。その結果 t == start_time のサンプルは
            // 曲線値ではなく復元オフセットの複製になっていた (S17-7:
            // cg00playersection01 の Camera1st で実測、t=0 が
            // (-18.624554) x3、t=0.001 が正規値 (2.0996, -3.4943, -38.8743))。
            last_time: -1.0,
            first: 0,
            last: 0,
        }
    }

    /// 時刻 `time` (0..1) に対する基底重みを計算し、(start, end) を返す。
    /// 重みは self.weights に格納される。
    pub fn compute_basis_weights(&mut self, time: f32) -> (i32, i32) {
        if time.to_bits() == self.last_time.to_bits() {
            return (self.first, self.last);
        }
        self.last_time = f32::from_bits(time.to_bits());
        let span_count = self.count - 3;
        let span = if time < 1.0f32 {
            (time * span_count as f32) as i32 + 3
        } else {
            self.count - 1
        };
        self.first = span - 3;
        self.last = span;
        let time = time * span_count as f32;
        let third = 1.0f32 / 3.0f32;
        let count = self.count;
        if count >= 7 {
            let n1 = span_count + 1;
            let n2 = n1 + 1;
            let a = if span > 5 { (span - 5) as f32 } else { 0.0 };
            let b = if span > 4 { (span - 4) as f32 } else { 0.0 };
            let c = (span - 3) as f32;
            let d = (span - 2) as f32;
            let e = if span < n1 { (span - 1) as f32 } else { span_count as f32 };
            let f = if span < span_count { span as f32 } else { span_count as f32 };
            let inv_db = if span == 3 { 1.0 } else { 0.5 };
            let inv_ec = if span == n2 { 1.0 } else { 0.5 };
            let inv_da = if span == 3 { 1.0 } else if span == 4 { 0.5 } else { third };
            let inv_eb = if span == 3 || span == n2 { 0.5 } else { third };
            let inv_fc = if span == n2 { 1.0 } else if span == n1 { 0.5 } else { third };
            let tb = time - b;
            let tc = time - c;
            let dt = d - time;
            let et = e - time;
            let lower = dt * inv_db;
            let upper = tc * inv_ec;
            let left = dt * inv_da * lower;
            let middle = (lower * tb + upper * et) * inv_eb;
            let right = upper * (tc * inv_fc);
            self.weights[0] = dt * left;
            let ta = time - a;
            self.weights[1] = et * middle + left * ta;
            let ft = f - time;
            self.weights[2] = middle * tb + ft * right;
            self.weights[3] = tc * right;
        } else if count == 6 {
            if span == 3 {
                let dt = 1.0 - time;
                let et = 2.0 - time;
                let upper = time * 0.5;
                let left = dt * dt;
                let middle = 0.5 * (upper * et + dt * time);
                let right = upper * (time * third);
                self.weights[0] = dt * left;
                self.weights[1] = left * time + et * middle;
                let ft = 3.0 - time;
                self.weights[2] = middle * time + ft * right;
                self.weights[3] = time * right;
            } else if span == 4 {
                let tc = time - 1.0;
                let et = 3.0 - time;
                let half_time = time * 0.5;
                let lower = 1.0 - half_time;
                let upper = 0.5 * tc;
                let left = lower * lower;
                let middle = (lower * time + upper * et) * third;
                let right = upper * upper;
                let dt = 2.0 - time;
                self.weights[0] = dt * left;
                self.weights[1] = left * time + middle * et;
                self.weights[2] = time * middle + et * right;
                self.weights[3] = right * tc;
            } else {
                let tb = time - 1.0;
                let tc = time - 2.0;
                let dt = 3.0 - time;
                let lower = dt * 0.5;
                let right = tc * tc;
                let left = (dt * third) * lower;
                let middle = 0.5 * (lower * tb + dt * tc);
                self.weights[0] = left * dt;
                self.weights[1] = time * left + middle * dt;
                self.weights[2] = tb * middle + dt * right;
                self.weights[3] = right * tc;
            }
        } else if count == 5 {
            if span == 3 {
                let dt = 1.0 - time;
                let et = 2.0 - time;
                let upper = time * 0.5;
                let left = dt * dt;
                let middle = 0.5 * (upper * et + dt * time);
                let right = upper * upper;
                self.weights[0] = dt * left;
                self.weights[1] = left * time + middle * et;
                self.weights[2] = middle * time + et * right;
                self.weights[3] = time * right;
            } else {
                let tc = time - 1.0;
                let dt = 2.0 - time;
                let half_time = time * 0.5;
                let right = tc * tc;
                let lower = 1.0 - half_time;
                let left = lower * lower;
                let middle = (half_time + tc) * lower;
                self.weights[0] = left * dt;
                self.weights[1] = left * time + middle * dt;
                self.weights[2] = time * middle + dt * right;
                self.weights[3] = right * tc;
            }
        } else if count == 4 {
            let lower = 1.0 - time;
            let right = time * time;
            let left = lower * lower;
            self.weights[0] = left * lower;
            self.weights[1] = left * (time * 3.0);
            self.weights[2] = lower * (3.0 * right);
            self.weights[3] = time * right;
        }
        (self.first, self.last)
    }
}

/// Cox-de Boor 基底関数 (開一様 B-Spline) の評価。
///
/// 参照元:
/// - `references/nifskope/src/gl/glcontroller.cpp:L625` (`blend`)
/// - `references/nifskope/src/gl/glcontroller.cpp:L648` (`compute_intervals`)
#[inline]
fn bspline_blend(k: usize, t: usize, u: &[f32], v: f32) -> f32 {
    if t == 1 {
        // 基本ケース
        if u[k] <= v && v < u[k + 1] {
            1.0
        } else {
            0.0
        }
    } else {
        // 分母が 0 の分岐 (重複ノット)
        if (u[k + t - 1] == u[k]) && (u[k + t] == u[k + 1]) {
            0.0
        } else if u[k + t - 1] == u[k] {
            // 片方の項の分母が 0 なので他方のみ使用
            (u[k + t] - v) / (u[k + t] - u[k + 1]) * bspline_blend(k + 1, t - 1, u, v)
        } else if u[k + t] == u[k + 1] {
            (v - u[k]) / (u[k + t - 1] - u[k]) * bspline_blend(k, t - 1, u, v)
        } else {
            (v - u[k]) / (u[k + t - 1] - u[k]) * bspline_blend(k, t - 1, u, v)
                + (u[k + t] - v) / (u[k + t] - u[k + 1]) * bspline_blend(k + 1, t - 1, u, v)
        }
    }
}

/// 開一様ノット列 (open uniform knot vector) を構築する。
///
/// 参照元: `references/nifskope/src/gl/glcontroller.cpp:L648` (`compute_intervals`)
fn compute_knots(n: usize, t: usize) -> Vec<f32> {
    let mut u = vec![0.0f32; n + t + 1];
    for j in 0..=(n + t) {
        if j < t {
            u[j] = 0.0;
        } else if t <= j && j <= n {
            u[j] = (j - t + 1) as f32;
        } else {
            u[j] = (n - t + 2) as f32;
        }
    }
    u
}

/// 圧縮制御点の B-Spline 評価 (NifSkope `bsplineinterpolate` / `compute_point` 準拠)。
///
/// - `handle`: NiBSplineData.compact_control_points への開始オフセット (short 単位)
/// - `num_points`: 基底制御点数 = nCtrl (NiBSplineBasisData.Num Control Points)
/// - `components`: チャンネル要素数 (translation=3, rotation=4, scale=1)
/// - `half_range` / `offset`: 圧縮値の復元パラメータ
///
/// 参照元:
/// - `references/nifskope/src/gl/glcontroller.cpp:L660` (`compute_point`)
/// - `references/nifskope/src/gl/glcontroller.cpp:L676` (`bsplineinterpolate`)
fn evaluate_bspline_channel(
    compact: &[i16],
    handle: u32,
    degree: usize,
    interval: f32,
    num_points: u32,
    components: usize,
    half_range: f32,
    offset: f32,
) -> Option<Vec<f32>> {
    // ハンドル無効 (USHRT_MAX) の場合は None
    if handle == u16::MAX as u32 {
        return None;
    }
    let handle = handle as usize;
    let t = degree + 1;
    let n = num_points as usize - 1;
    let l = components;
    if interval >= (num_points as f32 - degree as f32) {
        // 端点: 最後の制御点セットをそのまま使用
        let mut out: Vec<f32> = vec![0.0; l];
        let base = handle + n * l;
        for i in 0..l {
            let c = compact.get(base + i).copied().unwrap_or(0) as f32 / i16::MAX as f32;
            out[i] = c;
        }
        out.iter_mut().for_each(|v| *v = *v * half_range + offset);
        return Some(out);
    }

    let mut out: Vec<f32> = vec![0.0; l];
    if degree == 3 && num_points >= 4 {
        let normalized = interval / (num_points as f32 - degree as f32);
        let mut basis = CubicSplineBasis::new(num_points as i32);
        let (start, _end) = basis.compute_basis_weights(normalized);
        for (j, &weight) in basis.weights.iter().enumerate() {
            let k = (start + j as i32) as usize;
            let base = handle + k * l;
            for i in 0..l {
                let c = compact.get(base + i).copied().unwrap_or(0) as f32 / i16::MAX as f32;
                out[i] += c * weight;
            }
        }
    } else {
        let u = compute_knots(n, t);
        for k in 0..=n {
            let weight = bspline_blend(k, t, &u, interval);
            let base = handle + k * l;
            for i in 0..l {
                let c = compact.get(base + i).copied().unwrap_or(0) as f32 / i16::MAX as f32;
                out[i] += c * weight;
            }
        }
    }
    out.iter_mut().for_each(|v| *v = *v * half_range + offset);
    Some(out)
}

/// `NiBSplineCompTransformInterpolator` から指定時刻のトランスフォームを B-Spline 評価する。
///
/// 参照元:
/// - `references/nifskope/src/gl/glcontroller.cpp:L789` (`updateTransform`)
/// 各ボーンのアニメーション上書きトランスフォーム（移動・回転・スケールの独立チャンネル）。
///
/// Gamebryo 2.6 では、アニメーションで指定されたチャンネルのみが上書きされ、
/// 未指定（キーなし、または無効値）のチャンネルは元のバインドポーズの値がそのまま保持される。
/// 参照元: Gamebryo 2.6 `NiTransformInterpolator::Update`, `NiBSplineCompTransformInterpolator::Update`
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoneTransformOverride {
    /// ローカル並進移動（キーが存在する場合のみ）
    pub translation: Option<Vec3>,
    /// ローカル回転四元数（キーが存在する場合のみ）
    pub rotation: Option<Quat>,
    /// ローカルスケール（キーが存在する場合のみ）
    pub scale: Option<f32>,
}

impl BoneTransformOverride {
    /// バインドポーズの `base` に対して、指定されているチャンネルのみを上書き適用する。
    pub fn apply_to(&self, mut base: NiTransform) -> NiTransform {
        if let Some(t) = self.translation {
            base.translation = t;
        }
        if let Some(r) = self.rotation {
            base.rotation = Mat3::from_quat(r);
        }
        if let Some(s) = self.scale {
            base.scale = s;
        }
        base
    }

    /// 完全な `NiTransform` から `BoneTransformOverride` を構築する。
    pub fn from_transform(t: NiTransform) -> Self {
        Self {
            translation: Some(t.translation),
            rotation: Some(Quat::from_mat3(&t.rotation)),
            scale: Some(t.scale),
        }
    }
}

impl From<NiTransform> for BoneTransformOverride {
    fn from(t: NiTransform) -> Self {
        Self::from_transform(t)
    }
}

/// B-Spline 圧縮トランスフォーム補間子 (`NiBSplineCompTransformInterpolator`) をサンプリングする。
///
/// 参照元:
/// - Gamebryo 2.6 `NiBSplineCompTransformInterpolator::Update`
/// - `references/nifskope/src/gl/glcontroller.cpp:L676` (`bsplineinterpolate`)
/// - `references/nifxml/nif.xml:L4141` (`NiBSplineCompTransformInterpolator`)
fn sample_bspline_transform_interpolator(
    bsp: &NiBSplineCompTransformInterpolator,
    time: f32,
    kf: &NifFile,
) -> Option<BoneTransformOverride> {
    // スプライン・基底データを解決
    let (spline_idx, basis_idx) = (bsp.spline_data, bsp.basis_data);
    if spline_idx < 0
        || basis_idx < 0
        || spline_idx as usize >= kf.blocks.len()
        || basis_idx as usize >= kf.blocks.len()
    {
        return None;
    }
    let spline = match &kf.blocks[spline_idx as usize] {
        NifBlock::NiBSplineData(d) => d,
        _ => return None,
    };
    let basis = match &kf.blocks[basis_idx as usize] {
        NifBlock::NiBSplineBasisData(d) => d,
        _ => return None,
    };

    let n_control = basis.num_control_points;
    if n_control == 0 {
        return None;
    }

    let degree = 3;
    let span = bsp.stop_time - bsp.start_time;
    let interval = if span > 1e-6 {
        ((time - bsp.start_time) / span) * (n_control as f32 - degree as f32)
    } else {
        0.0
    };

    // 並進移動チャンネル評価 (ハンドル有効時のみ B-Spline 評価、無効なら基礎姿勢から取得、いずれも無効なら None)
    let trans = if let Some(v) = evaluate_bspline_channel(
        &spline.compact_control_points,
        bsp.translation_handle,
        degree,
        interval,
        n_control,
        3,
        bsp.translation_half_range,
        bsp.translation_offset,
    ) {
        Some(Vec3::new(v[0], v[1], v[2]))
    } else if is_valid_float(bsp.transform.translation.x)
        && is_valid_float(bsp.transform.translation.y)
        && is_valid_float(bsp.transform.translation.z)
    {
        Some(Vec3::new(
            bsp.transform.translation.x,
            bsp.transform.translation.y,
            bsp.transform.translation.z,
        ))
    } else {
        None
    };

    // 回転チャンネル評価
    let rot = if let Some(q) = evaluate_bspline_channel(
        &spline.compact_control_points,
        bsp.rotation_handle,
        degree,
        interval,
        n_control,
        4,
        bsp.rotation_half_range,
        bsp.rotation_offset,
    ) {
        Some(Quat::from_xyzw(q[1], q[2], q[3], q[0])) // 制御点は (w,x,y,z) 順
    } else if is_valid_float(bsp.transform.rotation.w) {
        Some(bsp.transform.rotation.to_glam())
    } else {
        None
    };

    // スケールチャンネル評価
    let scale = if let Some(s) = evaluate_bspline_channel(
        &spline.compact_control_points,
        bsp.scale_handle,
        degree,
        interval,
        n_control,
        1,
        bsp.scale_half_range,
        bsp.scale_offset,
    ) {
        Some(s[0])
    } else if is_valid_float(bsp.transform.scale) && bsp.transform.scale > 0.001 {
        Some(bsp.transform.scale)
    } else {
        None
    };

    if trans.is_none() && rot.is_none() && scale.is_none() {
        None
    } else {
        Some(BoneTransformOverride {
            translation: trans,
            rotation: rot,
            scale,
        })
    }
}

/// 有効な浮動小数点値であるか判定する（#INV_FLT# や 極大値でないか）。
fn is_valid_float(f: f32) -> bool {
    f.is_finite() && f > -1e30 && f < 1e30
}

/// アニメーションサンプリング用の単一ボーンチャンネル情報。
#[derive(Clone, Debug)]
pub struct BoneChannel {
    pub bone_name: String,
    pub interpolator_index: i32,
}

/// アニメーションのループ種別 (Gamebryo `CycleType`)。
///
/// 参照元: `references/nifxml/nif.xml:L1022` (CycleType enum)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CycleType {
    /// CYCLE_LOOP  (0): 時間が `[start, stop]` を繰り返し再生される。
    Loop,
    /// CYCLE_REVERSE (1): 往復再生（前進→後進を交互に繰り返す）。
    Reverse,
    /// CYCLE_CLAMP (2): 最後のキーフレームで停止する。
    Clamp,
}

impl CycleType {
    /// 生の uint 値から `CycleType` へ変換する。
    /// 参照元: `references/nifxml/nif.xml:L1022-L1026`
    pub fn from_u32(v: u32) -> Self {
        match v {
            0 => CycleType::Loop,
            1 => CycleType::Reverse,
            _ => CycleType::Clamp,
        }
    }
}

/// アニメーションの可視性チャンネル (`NiVisController` -> `NiBoolInterpolator` -> `NiBoolData`)。
///
/// 参照元: `references/nifxml/nif.xml` (`NiVisController`, `NiBoolInterpolator`, `NiBoolData`)
#[derive(Clone, Debug)]
pub struct VisChannel {
    /// キーフレームが無い場合に使う既定の可視性値 (`NiBoolInterpolator::value`)
    pub default_value: bool,
    /// (時刻, 可視フラグ) の昇順キーフレーム列
    pub keys: Vec<(f32, bool)>,
}

impl VisChannel {
    /// 指定時刻での可視フラグをステップ補間でサンプリングする。
    pub fn sample(&self, time: f32) -> bool {
        if self.keys.is_empty() {
            return self.default_value;
        }
        let mut result = self.keys[0].1;
        for &(t, v) in &self.keys {
            if t <= time {
                result = v;
            } else {
                break;
            }
        }
        result
    }
}

/// アニメーションの透明度チャンネル (`NiAlphaController` -> `NiFloatInterpolator` -> `NiFloatData`)。
///
/// 参照元: `references/nifxml/nif.xml` (`NiAlphaController`, `NiFloatInterpolator`, `NiFloatData`)
#[derive(Clone, Debug)]
pub struct AlphaChannel {
    /// キーフレームが無い場合に使う既定の透明度値 (`NiFloatInterpolator::value`)
    pub default_value: f32,
    /// (時刻, 透明度) の昇順キーフレーム列
    pub keys: Vec<(f32, f32)>,
}

impl AlphaChannel {
    /// 指定時刻での透明度/モーフ重み `[0.0, 1.0]` を線形補間でサンプリングする。
    pub fn sample(&self, time: f32) -> f32 {
        if self.keys.is_empty() {
            // Gamebryo #INV_FLT# センチネル (-3.4e38 等) は 0.0 扱いとする
            if !self.default_value.is_finite() || self.default_value.abs() > 1e30 {
                return 0.0;
            }
            return self.default_value.clamp(0.0, 1.0);
        }
        if time <= self.keys[0].0 {
            return self.keys[0].1.clamp(0.0, 1.0);
        }
        for w in self.keys.windows(2) {
            let (t0, v0) = w[0];
            let (t1, v1) = w[1];
            if time <= t1 {
                let dt = (t1 - t0).max(1e-6);
                let frac = ((time - t0) / dt).clamp(0.0, 1.0);
                return (v0 + (v1 - v0) * frac).clamp(0.0, 1.0);
            }
        }
        self.keys.last().map(|k| k.1.clamp(0.0, 1.0)).unwrap_or(1.0)
    }
}

/// ロードされたアニメーションシーケンスプレイヤー。
#[derive(Clone, Debug)]
pub struct AnimationClip {
    pub name: String,
    pub start_time: f32,
    pub stop_time: f32,
    pub duration: f32,
    pub cycle_type: u32,
    pub frequency: f32,
    /// ボーン名ごとの制御チャンネル
    pub channels: HashMap<String, BoneChannel>,
    /// ノード名ごとの可視性制御チャンネル (`NiVisController`)
    pub vis_channels: HashMap<String, VisChannel>,
    /// ノード名ごとの透明度制御チャンネル (`NiAlphaController`)
    pub alpha_channels: HashMap<String, AlphaChannel>,
    /// `(ノード名, モーフターゲット名)` ごとの重みチャンネル (`NiGeomMorpherController`)
    pub morph_channels: HashMap<(String, String), AlphaChannel>,
}

impl AnimationClip {
    /// KF ファイルから最初のアニメーションシーケンスを取り出してクリップを構築する。
    pub fn from_kf(kf: &NifFile) -> Option<Self> {
        let seq = kf.blocks.iter().find_map(|b| match b {
            NifBlock::NiControllerSequence(s) => Some(s),
            _ => None,
        })?;
        Self::from_controller_sequence(kf, seq)
    }

    /// NIF 内の指定名（大文字小文字無視、例: "Open", "Close"）の NiControllerSequence を検索してクリップを構築する。
    /// 参照元: Gamebryo 2.6 `NiControllerManager::GetSequenceByName`
    pub fn from_nif_sequence(nif: &NifFile, target_name: &str) -> Option<Self> {
        let seq = nif.blocks.iter().find_map(|b| match b {
            NifBlock::NiControllerSequence(s) => {
                let name = nif.get_string(s.name_index as u32).unwrap_or("");
                if name.eq_ignore_ascii_case(target_name) {
                    Some(s)
                } else {
                    None
                }
            }
            _ => None,
        })?;
        Self::from_controller_sequence(nif, seq)
    }

    /// `NiControllerSequence` ブロックから `AnimationClip` を構築する。

    /// NIF 内のすべての NiTransformController から、デフォルトのアニメーションクリップを生成する
    pub fn from_transform_controllers(nif: &NifFile) -> Option<Self> {
        let mut channels = HashMap::new();
        let mut min_start = f32::MAX;
        let mut max_stop = f32::MIN;

        for block in &nif.blocks {
            if let NifBlock::NiTransformController(ctrl) = block {
                if ctrl.target >= 0 && (ctrl.target as usize) < nif.blocks.len() {
                    let target_name = match &nif.blocks[ctrl.target as usize] {
                        NifBlock::NiNode(n) => {
                            nif.get_string(n.av.net.name_index as u32).unwrap_or("")
                        }
                        NifBlock::NiTriShape(t) => nif
                            .get_string(t.geom.av.net.name_index as u32)
                            .unwrap_or(""),
                        _ => "",
                    };
                    if !target_name.is_empty() {
                        channels.insert(
                            target_name.to_string(),
                            BoneChannel {
                                bone_name: target_name.to_string(),
                                interpolator_index: ctrl.interpolator,
                            },
                        );
                        if ctrl.start_time < min_start {
                            min_start = ctrl.start_time;
                        }
                        if ctrl.stop_time > max_stop {
                            max_stop = ctrl.stop_time;
                        }
                    }
                }
            }
        }

        if channels.is_empty() {
            return None;
        }

        Some(AnimationClip {
            name: "Default".to_string(),
            start_time: min_start,
            stop_time: max_stop,
            duration: (max_stop - min_start).max(0.0),
            cycle_type: 0,
            frequency: 1.0,
            channels,
            vis_channels: HashMap::new(),
            alpha_channels: HashMap::new(),
            morph_channels: HashMap::new(),
        })
    }

    pub fn from_controller_sequence(
        nif: &NifFile,
        seq: &fo3_nif::NiControllerSequence,
    ) -> Option<Self> {
        let name = nif
            .get_string(seq.name_index as u32)
            .unwrap_or("")
            .to_string();
        let duration = (seq.stop_time - seq.start_time).max(0.0);

        let mut channels: HashMap<String, BoneChannel> = HashMap::new();
        let mut vis_channels: HashMap<String, VisChannel> = HashMap::new();
        let mut alpha_channels: HashMap<String, AlphaChannel> = HashMap::new();
        let mut morph_channels: HashMap<(String, String), AlphaChannel> = HashMap::new();
        for cb in &seq.controlled_blocks {
            if let Some(bone_name) = nif.get_string(cb.node_name_index as u32) {
                // NiVisController の NiBoolInterpolator / NiBoolData を可視性チャンネルとして抽出する。
                // パーティクル発生器の EmitterActive 等 (NiPSysEmitterCtlr) は対象外とする。
                if cb.interpolator >= 0 && (cb.interpolator as usize) < nif.blocks.len() {
                    if let NifBlock::NiBoolInterpolator(bi) = &nif.blocks[cb.interpolator as usize] {
                        let ctrl_type = nif
                            .get_string(cb.controller_type_index as u32)
                            .unwrap_or("");
                        let is_vis_ctrl =
                            ctrl_type.is_empty() || ctrl_type.contains("NiVisController");
                        if is_vis_ctrl {
                            let keys = if bi.data >= 0 && (bi.data as usize) < nif.blocks.len() {
                                match &nif.blocks[bi.data as usize] {
                                    NifBlock::NiBoolData(bd) => bd
                                        .data
                                        .keys
                                        .iter()
                                        .map(|k| (k.time, k.value))
                                        .collect(),
                                    _ => Vec::new(),
                                }
                            } else {
                                Vec::new()
                            };
                            vis_channels.insert(
                                bone_name.to_string(),
                                VisChannel {
                                    default_value: bi.value,
                                    keys,
                                },
                            );
                        }
                        continue;
                    }
                    // NiAlphaController の NiFloatInterpolator / NiFloatData を透明度チャンネルとして抽出する。
                    // 実例: projectorlightfx01.nif / klaxon.nif / vgeardoor01.nif
                    if let NifBlock::NiFloatInterpolator(fi) = &nif.blocks[cb.interpolator as usize] {
                        let ctrl_type = nif
                            .get_string(cb.controller_type_index as u32)
                            .unwrap_or("");
                        if ctrl_type.contains("NiAlphaController") {
                            let keys = if fi.data >= 0 && (fi.data as usize) < nif.blocks.len() {
                                match &nif.blocks[fi.data as usize] {
                                    NifBlock::NiFloatData(fd) => fd
                                        .data
                                        .keys
                                        .iter()
                                        .map(|k| (k.time, k.value))
                                        .collect(),
                                    _ => Vec::new(),
                                }
                            } else {
                                Vec::new()
                            };
                            alpha_channels.insert(
                                bone_name.to_string(),
                                AlphaChannel {
                                    default_value: fi.value,
                                    keys,
                                },
                            );
                            continue;
                        }
                        if ctrl_type.contains("NiGeomMorpherController") {
                            let morph_name = nif
                                .get_string(cb.interpolator_id_index as u32)
                                .unwrap_or("")
                                .to_string();
                            let keys = if fi.data >= 0 && (fi.data as usize) < nif.blocks.len() {
                                match &nif.blocks[fi.data as usize] {
                                    NifBlock::NiFloatData(fd) => fd
                                        .data
                                        .keys
                                        .iter()
                                        .map(|k| (k.time, k.value))
                                        .collect(),
                                    _ => Vec::new(),
                                }
                            } else {
                                Vec::new()
                            };
                            if !morph_name.is_empty() {
                                morph_channels.insert(
                                    (bone_name.to_string(), morph_name),
                                    AlphaChannel {
                                        default_value: fi.value,
                                        keys,
                                    },
                                );
                            }
                            continue;
                        }
                    }
                }
                // 同一ノードに複数の ControlledBlock がある場合 (例:
                // パーティクル発生器ノードへの float/bool 制御と変換制御の
                // 併記)、変換チャンネルとして保持するのは変換補間器のみ。
                // 非変換の後続ブロックが変換チャンネルを潰すと、その
                // ノードの姿勢が永久に止まるため、変換補間器を優先する
                // (同一種別同士では従来どおり後勝ち)。
                // 参照元: Gamebryo 2.6 `NiControllerSequence` (対象ノードの
                // 変換制御は NiTransformController 系が担う)
                let new_is_transform = is_transform_interpolator(nif, cb.interpolator);
                if let Some(existing) = channels.get(bone_name) {
                    let existing_is_transform =
                        is_transform_interpolator(nif, existing.interpolator_index);
                    if existing_is_transform && !new_is_transform {
                        continue;
                    }
                }
                channels.insert(
                    bone_name.to_string(),
                    BoneChannel {
                        bone_name: bone_name.to_string(),
                        interpolator_index: cb.interpolator,
                    },
                );
            }
        }

        Some(AnimationClip {
            name,
            start_time: seq.start_time,
            stop_time: seq.stop_time,
            duration,
            cycle_type: seq.cycle_type,
            frequency: if seq.frequency > 0.01 {
                seq.frequency
            } else {
                1.0
            },
            channels,
            vis_channels,
            alpha_channels,
            morph_channels,
        })
    }

    /// 指定ノード名の可視性を指定時刻でサンプリングする。
    /// 可視性チャンネルが存在しないノードでは `None` を返す。
    pub fn sample_visibility(&self, node_name: &str, time: f32) -> Option<bool> {
        self.vis_channels.get(node_name).map(|ch| ch.sample(time))
    }

    /// 指定ノード名の透明度 `[0.0, 1.0]` を指定時刻でサンプリングする。
    /// 透明度チャンネルが存在しないノードでは `None` を返す。
    pub fn sample_alpha(&self, node_name: &str, time: f32) -> Option<f32> {
        self.alpha_channels.get(node_name).map(|ch| ch.sample(time))
    }

    /// 指定 `(ノード名, モーフターゲット名)` の重み `[0.0, 1.0]` をサンプリングする。
    pub fn sample_morph_weight(&self, node_name: &str, morph_name: &str, time: f32) -> Option<f32> {
        self.morph_channels
            .get(&(node_name.to_string(), morph_name.to_string()))
            .map(|ch| ch.sample(time))
    }

    /// 指定時刻（経過秒数）を `CycleType` に従ってシーケンス内時間へ正規化する。
    ///
    /// - `CycleType::Loop`: `[start, stop]` を繰り返し (`scaled % duration`)。
    /// - `CycleType::Reverse`: 往復再生。周期 `2*duration` で前進・後進を交互に繰り返す。
    /// - `CycleType::Clamp`: 終端で停止 (`scaled.clamp(0, duration)`)。
    ///
    /// 参照元: Gamebryo 2.6 `NiControllerSequence::ComputeScaledTime`,
    /// `references/nifxml/nif.xml:L1022` (CycleType enum)
    pub fn evaluate_time(&self, elapsed_seconds: f32) -> f32 {
        if self.duration <= 1e-5 {
            return self.start_time;
        }
        let scaled_time = (elapsed_seconds * self.frequency).max(0.0);
        match CycleType::from_u32(self.cycle_type) {
            CycleType::Loop => self.start_time + (scaled_time % self.duration),
            CycleType::Reverse => {
                let period = self.duration * 2.0;
                let t = scaled_time % period;
                if t > self.duration {
                    self.start_time + (period - t)
                } else {
                    self.start_time + t
                }
            }
            CycleType::Clamp => self.start_time + scaled_time.min(self.duration),
        }
    }

    /// 指定ボーンの時刻 `time` におけるローカルトランスフォーム上書きを評価する。
    pub fn sample_bone_transform(
        &self,
        bone_name: &str,
        time: f32,
        kf: &NifFile,
    ) -> Option<BoneTransformOverride> {
        let channel = self.channels.get(bone_name)?;
        if channel.interpolator_index < 0 || channel.interpolator_index as usize >= kf.blocks.len()
        {
            return None;
        }

        match &kf.blocks[channel.interpolator_index as usize] {
            NifBlock::NiTransformInterpolator(interp) => {
                sample_transform_interpolator(interp, time, kf)
            }
            NifBlock::NiBSplineCompTransformInterpolator(bsp) => {
                // B-Spline 圧縮補間を評価 (FO3 で主流)
                sample_bspline_transform_interpolator(bsp, time, kf)
                    .or_else(|| sample_quat_transform(&bsp.transform))
            }
            _ => None,
        }
    }
}

/// 単一ループの簡易アニメーションプレイヤー。
///
/// 1 本の `AnimationClip`（KF の `NiControllerSequence`）を再生し、フレーム毎の
/// 経過時間 `dt` からシーケンス内時間を進行・ループ制御し、`SkeletonPose` を更新する。
///
/// 使い方の流れ (Gamebryo 2.6 のボーン適用ループ):
///
/// ```ignore
/// let mut player = AnimationPlayer::new(clip);
/// let mut pose = SkeletonPose::default();
/// loop {
///     let updated = player.update(kf, dt, &mut pose); // ボーン名集合を返す
///     recompute_bone_world_map_with_pose(skeleton_nif, &pose, &mut bone_world_map);
///     // rebind 後のスキニングは apply_skinning_cpu_with_bones へ bone_world_map を渡す
/// }
/// ```
///
/// 参照元:
/// - Gamebryo 2.6 `NiControllerSequence::Update`
/// - Gamebryo 2.6 `NiTimeController::Update` (時間進行)
/// - `knowledge/animation_kf_format.md` (セクション 5)
#[derive(Clone, Debug)]
pub struct AnimationPlayer {
    /// 再生対象のクリップ。
    pub clip: AnimationClip,
    /// ループ種別 (`AnimationClip.cycle_type` から導出)。
    pub cycle_type: CycleType,
    /// 再生中フラグ (`false` で一時停止)。
    pub playing: bool,
    /// 実経過秒数 (`frequency` 適用前)。
    elapsed: f32,
    /// 現在のシーケンス内時間 (最後の `update` で確定)。
    pub current_time: f32,
    /// `CycleType::Clamp` で終端に達したか (再生が完了したか)。
    pub finished: bool,
    /// 完了イベント (`OnAnimationEnd`) を発行済みか (1 回のみ通知するためのラッチ)。
    /// 参照元: `references/openmw/apps/openmw/mwlua/engineevents.hpp:63` (OnAnimationEnded)
    pub end_dispatched: bool,
}

impl AnimationPlayer {
    /// クリップからプレイヤーを構築する。再生は開始状態で、時刻は `start_time` に初期化される。
    pub fn new(clip: AnimationClip) -> Self {
        let cycle_type = CycleType::from_u32(clip.cycle_type);
        let current_time = clip.start_time;
        Self {
            clip,
            cycle_type,
            playing: true,
            elapsed: 0.0,
            current_time,
            finished: false,
            end_dispatched: false,
        }
    }

    /// 経過秒数 `elapsed_seconds` へ直接シークする。以降の `update` はその時刻から進行する。
    pub fn seek(&mut self, elapsed_seconds: f32) {
        self.elapsed = elapsed_seconds.max(0.0);
        self.current_time = self.clip.evaluate_time(self.elapsed);
        self.finished = false;
        self.end_dispatched = false;
    }

    /// 現在の再生位置をクリップ全体に対する割合 (0.0..=1.0) で返す。
    ///
    /// 開閉対シーケンスの反転切替 (姿勢の引き継ぎ) で、切替前の
    /// プレイヤーがどこまで進んだかを測るために使う。
    pub fn fraction(&self) -> f32 {
        if self.clip.duration <= 1e-5 {
            return 0.0;
        }
        ((self.current_time - self.clip.start_time) / self.clip.duration).clamp(0.0, 1.0)
    }

    /// 再生位置をクリップ全体に対する割合 (0.0..=1.0) で指定する。
    ///
    /// `seek` は経過秒数指定だが、こちらは長さの異なる対シーケンス
    /// 間でも同じ姿勢位置へ着地させるための割合指定。
    pub fn seek_fraction(&mut self, fraction: f32) {
        let target = fraction.clamp(0.0, 1.0) * self.clip.duration;
        let elapsed = if self.clip.frequency > 1e-5 {
            target / self.clip.frequency
        } else {
            target
        };
        self.seek(elapsed);
    }

    /// 一時停止／再開を切り替える。
    pub fn set_playing(&mut self, playing: bool) {
        self.playing = playing;
    }

    /// 再生が完了したか (`CycleType::Clamp` で終端に到達済みか) を返す。
    /// `update()` が `finished` フィールドを設定するため、それをそのまま返す。
    pub fn is_finished(&self) -> bool {
        self.finished
    }

    /// フレーム毎の経過時間 `dt` (秒) で時間を進行させ、`pose` を更新する。
    ///
    /// 戻り値はこのフレームで姿勢が変化したボーン名の集合 (`apply_pose` の結果)。
    /// 再生停止中は時間を進めず空の集合を返す。
    pub fn update(&mut self, kf: &NifFile, dt: f32, pose: &mut SkeletonPose) -> Vec<String> {
        if !self.playing {
            return Vec::new();
        }
        self.elapsed += dt.max(0.0);
        let scaled = self.elapsed * self.clip.frequency;
        // CycleType::Clamp では終端 (stop_time) 到達で完了とする
        if self.cycle_type == CycleType::Clamp && scaled >= self.clip.duration {
            self.finished = true;
        }
        self.current_time = self.clip.evaluate_time(self.elapsed);
        // 自クリップのチャンネルを評価する (ファイル先頭シーケンスの
        // 無条件評価ではない)。`NiControllerSequence::Update` が
        // 自シーケンスの ControlledBlock のみを評価する原典仕様に倣う。
        apply_clip_pose(&self.clip, kf, pose, self.current_time)
    }
}

fn sample_transform_interpolator(
    interp: &NiTransformInterpolator,
    time: f32,
    kf: &NifFile,
) -> Option<BoneTransformOverride> {
    let mut trans = None;
    let mut rot = None;
    let mut scale = None;

    // キーフレームデータがある場合は上書きサンプリング
    if interp.data >= 0 && (interp.data as usize) < kf.blocks.len() {
        if let NifBlock::NiTransformData(data) = &kf.blocks[interp.data as usize] {
            // 回転サンプリング
            if let Some(sampled_rot) = sample_quaternion(&data.quaternion_keys, time) {
                rot = Some(sampled_rot);
            }
            // XYZ 回転キー (rotation_type == XYZ_ROTATION) のサンプリング。
            // クォータニオンキーが無い場合、回転は X/Y/Z 各軸の float キー群
            // (`xyz_rotations`) に分離格納される (nif.xml:L4330-L4334)。
            // 合成順序は X → Y → Z (固定軸まわり外因的適用、行列では
            // Rz * Ry * Rx)。実データ検証: Megaton ゲートハウスの
            // gear01 / gear04 は t=0 キー (X=0, Y=-0.6545, Z=π/2 等) の
            // 本合成がノードのバインドポーズ回転行列と一致する。
            // 参照元: Gamebryo 2.6 `NiTransformInterpolator` (XYZ キー評価)
            if rot.is_none() && data.xyz_rotations.iter().any(|g| !g.keys.is_empty()) {
                let axis = |i: usize| {
                    if data.xyz_rotations[i].keys.is_empty() {
                        0.0
                    } else {
                        sample_float(&data.xyz_rotations[i], time).unwrap_or(0.0)
                    }
                };
                rot = Some(
                    Quat::from_rotation_z(axis(2))
                        * Quat::from_rotation_y(axis(1))
                        * Quat::from_rotation_x(axis(0)),
                );
            }
            // 移動サンプリング
            if let Some(sampled_trans) = sample_vector3(&data.translations, time) {
                trans = Some(sampled_trans);
            }
            // スケールサンプリング
            if let Some(sampled_scale) = sample_float(&data.scales, time) {
                scale = Some(sampled_scale);
            }
        }
    }

    // キーフレームデータ未定義時は基礎姿勢からフォールバック
    if trans.is_none()
        && is_valid_float(interp.transform.translation.x)
        && is_valid_float(interp.transform.translation.y)
        && is_valid_float(interp.transform.translation.z)
    {
        trans = Some(Vec3::new(
            interp.transform.translation.x,
            interp.transform.translation.y,
            interp.transform.translation.z,
        ));
    }

    if rot.is_none() && is_valid_float(interp.transform.rotation.w) {
        rot = Some(interp.transform.rotation.to_glam());
    }

    if scale.is_none() && is_valid_float(interp.transform.scale) && interp.transform.scale > 0.001 {
        scale = Some(interp.transform.scale);
    }

    if trans.is_none() && rot.is_none() && scale.is_none() {
        None
    } else {
        Some(BoneTransformOverride {
            translation: trans,
            rotation: rot,
            scale,
        })
    }
}

/// `NiQuatTransform` から `BoneTransformOverride` を抽出する。
fn sample_quat_transform(qt: &NiQuatTransform) -> Option<BoneTransformOverride> {
    let trans = if is_valid_float(qt.translation.x)
        && is_valid_float(qt.translation.y)
        && is_valid_float(qt.translation.z)
    {
        Some(Vec3::new(
            qt.translation.x,
            qt.translation.y,
            qt.translation.z,
        ))
    } else {
        None
    };

    let rot = if is_valid_float(qt.rotation.w) {
        Some(qt.rotation.to_glam())
    } else {
        None
    };

    let scale = if is_valid_float(qt.scale) && qt.scale > 0.001 {
        Some(qt.scale)
    } else {
        None
    };

    if trans.is_none() && rot.is_none() && scale.is_none() {
        None
    } else {
        Some(BoneTransformOverride {
            translation: trans,
            rotation: rot,
            scale,
        })
    }
}

/// 各ボーンのローカルトランスフォーム（バインドポーズからの偏差）を保持する姿勢。
///
/// `NiAnimEvaluator` で各ボーンに設定された値を基準とし、アニメーションで
/// 上書きされるチャンネル（並進・回転・スケール）のみローカル変換を差し替える。
#[derive(Clone, Debug, Default)]
pub struct SkeletonPose {
    /// ノード名 → チャンネル別上書きトランスフォーム
    pub overrides: HashMap<String, BoneTransformOverride>,
}

/// 指定ブロックが変換補間器 (`NiTransformInterpolator` /
/// `NiBSplineCompTransformInterpolator`) であるかを返す。
fn is_transform_interpolator(nif: &NifFile, block_index: i32) -> bool {
    if block_index < 0 || block_index as usize >= nif.blocks.len() {
        return false;
    }
    matches!(
        nif.blocks[block_index as usize],
        NifBlock::NiTransformInterpolator(_)
            | NifBlock::NiBSplineCompTransformInterpolator(_)
    )
}

/// クリップ自身のチャンネルを評価してポーズへ適用するボーン適用ループ。
///
/// 評価対象は「クリップが構築されたシーケンス／コントローラ群」の
/// チャンネルそのものでなければならない。ファイル内の最初の
/// `NiControllerSequence` を無条件に評価すると、PlayGroup で
/// "Backward" を起動しても別シーケンス (例: 先頭の "SpecialIdle") が
/// 再生され、シーケンスを持たないルーズな `NiTransformController`
/// クリップは一切評価されない。
///
/// 参照元:
/// - Gamebryo 2.6 `NiControllerSequence::Update` (自シーケンスの
///   ControlledBlock 群を評価する)
/// - Gamebryo 2.6 `NiTransformController::Update` (ノード付随
///   コントローラの評価)
/// - `knowledge/animation_kf_format.md` (セクション 5: アニメーション更新ループ)
pub fn apply_clip_pose(
    clip: &AnimationClip,
    kf: &NifFile,
    pose: &mut SkeletonPose,
    time: f32,
) -> Vec<String> {
    let mut updated = Vec::new();
    for (node_name, _channel) in &clip.channels {
        if let Some(t) = clip.sample_bone_transform(node_name, time, kf) {
            pose.overrides.insert(node_name.clone(), t);
            updated.push(node_name.clone());
        }
    }
    updated
}

/// `NiControllerSequence` のボーン適用ループ (クリップ未指定時の互換経路)。
///
/// ファイル内の最初の `NiControllerSequence` からクリップを構築して
/// 評価する。再生主体が決まっている箇所では [`apply_clip_pose`] を使う
/// こと (本関数は対象シーケンスを選べない)。
///
/// 参照元:
/// - Gamebryo 2.6 `NiControllerSequence::Update`
/// - `knowledge/animation_kf_format.md` (セクション 5: アニメーション更新ループ)
pub fn apply_pose(kf: &NifFile, pose: &mut SkeletonPose, time: f32) -> Vec<String> {
    match AnimationClip::from_kf(kf) {
        Some(clip) => apply_clip_pose(&clip, kf, pose, time),
        None => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fo3_nif::header::{BSStreamHeader, ExportString, NifHeader};
    use fo3_nif::{NifBlock, NifFile};

    /// 単純な NiTransformInterpolator (キーデータなしの固定姿勢) を持つ KF 上で、
    /// `apply_pose` がボーン名を解決してローカルトランスフォームを評価できることを検証する。
    #[test]
    fn test_apply_pose_from_transform_interpolator() {
        use fo3_nif::blocks::NiTransformInterpolator;
        use fo3_nif::header::{BSStreamHeader, ExportString, NifHeader};
        use fo3_nif::types::{NiQuatTransform, Quaternion, Vector3};
        use fo3_nif::{ControlledBlock, NiControllerSequence, NifFile};

        // NiTransformInterpolator: 固定姿勢 (translation (5, 6, 7), identity rot, scale 1)
        let interp = NiTransformInterpolator {
            transform: NiQuatTransform {
                translation: Vector3 {
                    x: 5.0,
                    y: 6.0,
                    z: 7.0,
                },
                rotation: Quaternion::default(),
                scale: 1.0,
            },
            data: -1,
        };

        // NiControllerSequence: ControlledBlock は "Bip01" (文字列インデックス 1) を指す
        let seq = NiControllerSequence {
            name_index: 0,
            array_grow_by: 1,
            controlled_blocks: vec![ControlledBlock {
                interpolator: 1,
                controller: -1,
                priority: 0,
                node_name_index: 1,
                property_type_index: -1,
                controller_type_index: -1,
                controller_id_index: -1,
                interpolator_id_index: -1,
            }],
            weight: 1.0,
            text_keys: -1,
            cycle_type: 0,
            frequency: 1.0,
            start_time: 0.0,
            stop_time: 1.0,
            manager: -1,
            accum_root_name_index: -1,
            anim_note_arrays: vec![],
        };

        let kf = NifFile {
            header: NifHeader {
                header_string: "Gamebryo File Format, Version 20.2.0.7\n".to_string(),
                version: 0x14020007,
                endian_type: 1,
                user_version: 11,
                num_blocks: 0,
                bs_header: BSStreamHeader {
                    bs_version: 34,
                    author: ExportString {
                        value: String::new(),
                    },
                    process_script: None,
                    export_script: ExportString {
                        value: String::new(),
                    },
                },
                block_types: vec![],
                block_type_indices: vec![],
                block_sizes: vec![],
                strings: vec![String::new(), "Bip01".to_string()],
                groups: vec![],
            },
            blocks: vec![
                NifBlock::NiControllerSequence(seq),
                NifBlock::NiTransformInterpolator(interp),
            ],
        };

        let mut pose = SkeletonPose::default();
        let updated = apply_pose(&kf, &mut pose, 0.25);

        assert_eq!(updated, vec!["Bip01".to_string()]);
        let t = pose
            .overrides
            .get("Bip01")
            .expect("Bip01 should be overridden");
        assert_eq!(t.translation, Some(Vec3::new(5.0, 6.0, 7.0)));
        assert_eq!(t.scale, Some(1.0));
    }

    /// `AnimationClip::evaluate_time` が CycleType に応じてシーケンス内時間を正しく
    /// 正規化 (LOOP / REVERSE / CLAMP) できることを検証する。
    #[test]
    fn test_evaluate_time_cycle_types() {
        // start=0, stop=10, duration=10, frequency=1.0
        let base = AnimationClip {
            name: "t".to_string(),
            start_time: 0.0,
            stop_time: 10.0,
            duration: 10.0,
            cycle_type: 0,
            frequency: 1.0,
            channels: HashMap::new(),
            vis_channels: HashMap::new(),
            alpha_channels: HashMap::new(),
            morph_channels: HashMap::new(),
        };

        // LOOP (0): 25 秒 → 25 % 10 = 5
        let loop_clip = AnimationClip {
            cycle_type: 0,
            ..base.clone()
        };
        assert!((loop_clip.evaluate_time(25.0) - 5.0).abs() < 1e-5);
        assert!((loop_clip.evaluate_time(10.0) - 0.0).abs() < 1e-5);

        // REVERSE (1): 周期 20。15 秒 → 15 > 10 なので 20-15 = 5
        let rev = AnimationClip {
            cycle_type: 1,
            ..base.clone()
        };
        assert!((rev.evaluate_time(5.0) - 5.0).abs() < 1e-5); // 前進
        assert!((rev.evaluate_time(15.0) - 5.0).abs() < 1e-5); // 後進
        assert!((rev.evaluate_time(25.0) - 5.0).abs() < 1e-5); // 再び前進

        // CLAMP (2): 12 秒 → 終端 10 で停止
        let clamp = AnimationClip {
            cycle_type: 2,
            ..base.clone()
        };
        assert!((clamp.evaluate_time(3.0) - 3.0).abs() < 1e-5);
        assert!((clamp.evaluate_time(12.0) - 10.0).abs() < 1e-5);
    }

    /// `AnimationPlayer::update` が dt ごとにシーケンス内時間を進行させ、姿勢を更新することを検証する。
    #[test]
    fn test_animation_player_update_progresses_time() {
        // LOOP, start=0, stop=10
        let clips = AnimationClip {
            name: "idle".to_string(),
            start_time: 0.0,
            stop_time: 10.0,
            duration: 10.0,
            cycle_type: 0,
            frequency: 1.0,
            channels: HashMap::new(),
            vis_channels: HashMap::new(),
            alpha_channels: HashMap::new(),
            morph_channels: HashMap::new(),
        };
        let mut player = AnimationPlayer::new(clips);
        assert!((player.current_time - 0.0).abs() < 1e-5);

        let mut pose = SkeletonPose::default();
        // 空の KF (ボーンなし) でも姿勢更新が空集合を返す
        let kf = NifFile {
            header: NifHeader {
                header_string: "Gamebryo File Format, Version 20.2.0.7\n".to_string(),
                version: 0x14020007,
                endian_type: 1,
                user_version: 11,
                num_blocks: 0,
                bs_header: BSStreamHeader {
                    bs_version: 34,
                    author: ExportString {
                        value: String::new(),
                    },
                    process_script: None,
                    export_script: ExportString {
                        value: String::new(),
                    },
                },
                block_types: vec![],
                block_type_indices: vec![],
                block_sizes: vec![],
                strings: vec![],
                groups: vec![],
            },
            blocks: vec![],
        };

        let updated = player.update(&kf, 2.5, &mut pose);
        assert!(updated.is_empty());
        assert!((player.current_time - 2.5).abs() < 1e-5);
        // 合計 12.5 秒 → LOOP で 12.5 % 10 = 2.5
        player.update(&kf, 10.0, &mut pose);
        assert!((player.current_time - 2.5).abs() < 1e-5);
    }

    /// `AnimationPlayer` が CycleType::CLAMP で終端に達したとき `finished` を立てることを検証する。
    #[test]
    fn test_animation_player_clamp_finishes() {
        let clips = AnimationClip {
            name: "clamp".to_string(),
            start_time: 0.0,
            stop_time: 10.0,
            duration: 10.0,
            cycle_type: 2, // CLAMP
            frequency: 1.0,
            channels: HashMap::new(),
            vis_channels: HashMap::new(),
            alpha_channels: HashMap::new(),
            morph_channels: HashMap::new(),
        };
        let mut player = AnimationPlayer::new(clips);
        let kf = NifFile {
            header: NifHeader {
                header_string: "Gamebryo File Format, Version 20.2.0.7\n".to_string(),
                version: 0x14020007,
                endian_type: 1,
                user_version: 11,
                num_blocks: 0,
                bs_header: BSStreamHeader {
                    bs_version: 34,
                    author: ExportString {
                        value: String::new(),
                    },
                    process_script: None,
                    export_script: ExportString {
                        value: String::new(),
                    },
                },
                block_types: vec![],
                block_type_indices: vec![],
                block_sizes: vec![],
                strings: vec![],
                groups: vec![],
            },
            blocks: vec![],
        };
        let mut pose = SkeletonPose::default();

        player.update(&kf, 4.0, &mut pose);
        assert!(!player.finished);
        assert!((player.current_time - 4.0).abs() < 1e-5);

        player.update(&kf, 8.0, &mut pose); // 合計 12 >= duration 10
        assert!(player.finished);
        // CLAMP なので終端 10 に固定
        assert!((player.current_time - 10.0).abs() < 1e-5);
    }

    /// キー時刻比較の NaN ハードニング回帰テスト。
    /// サンプリング時刻 (またはキー時刻) が NaN の場合でも
    /// `partial_cmp` の unwrap で panic せず、何らかの値を返すこと。
    #[test]
    fn test_sample_quaternion_nan_time_does_not_panic() {
        use fo3_nif::types::Quaternion;
        let keys = vec![
            QuatKey {
                time: 0.0,
                value: Quaternion::default(),
                tbc: None,
            },
            QuatKey {
                time: 1.0,
                value: Quaternion::default(),
                tbc: None,
            },
        ];
        // 従来は binary_search_by 内の unwrap で panic していた
        let _ = sample_quaternion(&keys, f32::NAN);
        let _ = sample_quaternion(&keys, 0.5);
    }

    /// `NiVisController` (`NiBoolInterpolator` + `NiBoolData`) の抽出と
    /// 時刻サンプリング (`true -> false`, `false -> true`) を検証する。
    #[test]
    fn test_vis_controller_channel_sampling() {
        use fo3_nif::blocks::animation::{ControlledBlock, NiControllerSequence};
        use fo3_nif::blocks::particles::{NiBoolData, NiBoolInterpolator};
        use fo3_nif::types::{Key, KeyGroup, KeyType};

        let seq = NiControllerSequence {
            name_index: 0,
            controlled_blocks: vec![
                ControlledBlock {
                    interpolator: 0,
                    controller: -1,
                    priority: 0,
                    node_name_index: 1,
                    property_type_index: -1,
                    controller_type_index: 2,
                    controller_id_index: -1,
                    interpolator_id_index: -1,
                },
                ControlledBlock {
                    interpolator: 2,
                    controller: -1,
                    priority: 0,
                    node_name_index: 3,
                    property_type_index: -1,
                    controller_type_index: 2,
                    controller_id_index: -1,
                    interpolator_id_index: -1,
                },
            ],
            array_grow_by: 0,
            weight: 1.0,
            text_keys: -1,
            cycle_type: 2,
            frequency: 1.0,
            start_time: 0.0,
            stop_time: 7.233,
            manager: -1,
            accum_root_name_index: -1,
            anim_note_arrays: vec![],
        };
        let nif = NifFile {
            header: NifHeader {
                header_string: "Gamebryo File Format, Version 20.2.0.7\n".to_string(),
                version: 0x14020007,
                endian_type: 1,
                user_version: 11,
                num_blocks: 4,
                bs_header: BSStreamHeader {
                    bs_version: 34,
                    author: ExportString {
                        value: String::new(),
                    },
                    process_script: None,
                    export_script: ExportString {
                        value: String::new(),
                    },
                },
                block_types: vec![],
                block_type_indices: vec![],
                block_sizes: vec![],
                strings: vec![
                    "Forward".to_string(),
                    "BirthdayCake02".to_string(),
                    "NiVisController".to_string(),
                    "Morph_UnExplode".to_string(),
                ],
                groups: vec![],
            },
            blocks: vec![
                NifBlock::NiBoolInterpolator(NiBoolInterpolator {
                    value: true,
                    data: 1,
                }),
                NifBlock::NiBoolData(NiBoolData {
                    data: KeyGroup {
                        interpolation: KeyType::Linear,
                        keys: vec![
                            Key {
                                time: 0.0,
                                value: true,
                                forward: None,
                                backward: None,
                                tbc: None,
                            },
                            Key {
                                time: 5.2,
                                value: false,
                                forward: None,
                                backward: None,
                                tbc: None,
                            },
                        ],
                    },
                }),
                NifBlock::NiBoolInterpolator(NiBoolInterpolator {
                    value: false,
                    data: 3,
                }),
                NifBlock::NiBoolData(NiBoolData {
                    data: KeyGroup {
                        interpolation: KeyType::Linear,
                        keys: vec![
                            Key {
                                time: 0.0,
                                value: false,
                                forward: None,
                                backward: None,
                                tbc: None,
                            },
                            Key {
                                time: 5.2,
                                value: true,
                                forward: None,
                                backward: None,
                                tbc: None,
                            },
                        ],
                    },
                }),
            ],
        };

        let clip = AnimationClip::from_controller_sequence(&nif, &seq).expect("clip");
        assert_eq!(clip.sample_visibility("BirthdayCake02", 0.0), Some(true));
        assert_eq!(clip.sample_visibility("BirthdayCake02", 5.167), Some(true));
        assert_eq!(clip.sample_visibility("BirthdayCake02", 5.2), Some(false));
        assert_eq!(clip.sample_visibility("Morph_UnExplode", 0.0), Some(false));
        assert_eq!(clip.sample_visibility("Morph_UnExplode", 5.2), Some(true));
        assert_eq!(clip.sample_visibility("UnknownNode", 0.0), None);
    }

    /// `NiAlphaController` (`NiFloatInterpolator` + `NiFloatData`) の抽出と
    /// 線形補間サンプリング (`0.0 -> 0.5 -> 1.0`) を検証する。
    #[test]
    fn test_alpha_controller_channel_sampling() {
        use fo3_nif::blocks::animation::{ControlledBlock, NiControllerSequence};
        use fo3_nif::blocks::particles::{NiFloatData, NiFloatInterpolator};
        use fo3_nif::types::{Key, KeyGroup, KeyType};

        let seq = NiControllerSequence {
            name_index: 0,
            controlled_blocks: vec![ControlledBlock {
                interpolator: 0,
                controller: -1,
                priority: 0,
                node_name_index: 1,
                property_type_index: -1,
                controller_type_index: 2,
                controller_id_index: -1,
                interpolator_id_index: -1,
            }],
            array_grow_by: 0,
            weight: 1.0,
            text_keys: -1,
            cycle_type: 2,
            frequency: 1.0,
            start_time: 0.0,
            stop_time: 2.0,
            manager: -1,
            accum_root_name_index: -1,
            anim_note_arrays: vec![],
        };
        let nif = NifFile {
            header: NifHeader {
                header_string: "Gamebryo File Format, Version 20.2.0.7\n".to_string(),
                version: 0x14020007,
                endian_type: 1,
                user_version: 11,
                num_blocks: 2,
                bs_header: BSStreamHeader {
                    bs_version: 34,
                    author: ExportString {
                        value: String::new(),
                    },
                    process_script: None,
                    export_script: ExportString {
                        value: String::new(),
                    },
                },
                block_types: vec![],
                block_type_indices: vec![],
                block_sizes: vec![],
                strings: vec![
                    "Forward".to_string(),
                    "LightCone".to_string(),
                    "NiAlphaController".to_string(),
                ],
                groups: vec![],
            },
            blocks: vec![
                NifBlock::NiFloatInterpolator(NiFloatInterpolator {
                    value: 0.0,
                    data: 1,
                }),
                NifBlock::NiFloatData(NiFloatData {
                    data: KeyGroup {
                        interpolation: KeyType::Linear,
                        keys: vec![
                            Key {
                                time: 0.0,
                                value: 0.0,
                                forward: None,
                                backward: None,
                                tbc: None,
                            },
                            Key {
                                time: 2.0,
                                value: 1.0,
                                forward: None,
                                backward: None,
                                tbc: None,
                            },
                        ],
                    },
                }),
            ],
        };

        let clip = AnimationClip::from_controller_sequence(&nif, &seq).expect("clip");
        assert!((clip.sample_alpha("LightCone", 0.0).unwrap() - 0.0).abs() < 1e-5);
        assert!((clip.sample_alpha("LightCone", 1.0).unwrap() - 0.5).abs() < 1e-5);
        assert!((clip.sample_alpha("LightCone", 2.0).unwrap() - 1.0).abs() < 1e-5);
        assert_eq!(clip.sample_alpha("UnknownNode", 0.0), None);
    }

    /// `NiGeomMorpherController` (`NiFloatInterpolator` + `NiFloatData`) の抽出と
    /// `#INV_FLT#` 既定値の安全処理・重み補間を検証する。
    #[test]
    fn test_geom_morpher_channel_sampling() {
        use fo3_nif::blocks::animation::{ControlledBlock, NiControllerSequence};
        use fo3_nif::blocks::particles::{NiFloatData, NiFloatInterpolator};
        use fo3_nif::types::{Key, KeyGroup, KeyType};

        let seq = NiControllerSequence {
            name_index: 0,
            controlled_blocks: vec![
                ControlledBlock {
                    interpolator: 0,
                    controller: -1,
                    priority: 0,
                    node_name_index: 1,
                    property_type_index: -1,
                    controller_type_index: 2,
                    controller_id_index: -1,
                    interpolator_id_index: 3,
                },
                ControlledBlock {
                    interpolator: 1,
                    controller: -1,
                    priority: 0,
                    node_name_index: 1,
                    property_type_index: -1,
                    controller_type_index: 2,
                    controller_id_index: -1,
                    interpolator_id_index: 4,
                },
            ],
            array_grow_by: 0,
            weight: 1.0,
            text_keys: -1,
            cycle_type: 2,
            frequency: 1.0,
            start_time: 0.0,
            stop_time: 6.0,
            manager: -1,
            accum_root_name_index: -1,
            anim_note_arrays: vec![],
        };
        let nif = NifFile {
            header: NifHeader {
                header_string: "Gamebryo File Format, Version 20.2.0.7\n".to_string(),
                version: 0x14020007,
                endian_type: 1,
                user_version: 11,
                num_blocks: 3,
                bs_header: BSStreamHeader {
                    bs_version: 34,
                    author: ExportString {
                        value: String::new(),
                    },
                    process_script: None,
                    export_script: ExportString {
                        value: String::new(),
                    },
                },
                block_types: vec![],
                block_type_indices: vec![],
                block_sizes: vec![],
                strings: vec![
                    "Forward".to_string(),
                    "Morph_UnExplode:0".to_string(),
                    "NiGeomMorpherController".to_string(),
                    "Base".to_string(),
                    "Morph_FullExplode".to_string(),
                ],
                groups: vec![],
            },
            blocks: vec![
                NifBlock::NiFloatInterpolator(NiFloatInterpolator {
                    value: -f32::MAX, // #INV_FLT#
                    data: -1,
                }),
                NifBlock::NiFloatInterpolator(NiFloatInterpolator {
                    value: -f32::MAX,
                    data: 2,
                }),
                NifBlock::NiFloatData(NiFloatData {
                    data: KeyGroup {
                        interpolation: KeyType::Linear,
                        keys: vec![
                            Key {
                                time: 5.0,
                                value: 0.0,
                                forward: None,
                                backward: None,
                                tbc: None,
                            },
                            Key {
                                time: 6.0,
                                value: 1.0,
                                forward: None,
                                backward: None,
                                tbc: None,
                            },
                        ],
                    },
                }),
            ],
        };

        let clip = AnimationClip::from_controller_sequence(&nif, &seq).expect("clip");
        assert_eq!(clip.sample_morph_weight("Morph_UnExplode:0", "Base", 0.0), Some(0.0));
        assert!((clip.sample_morph_weight("Morph_UnExplode:0", "Morph_FullExplode", 5.5).unwrap() - 0.5).abs() < 1e-5);
        assert!((clip.sample_morph_weight("Morph_UnExplode:0", "Morph_FullExplode", 6.0).unwrap() - 1.0).abs() < 1e-5);
    }
}
