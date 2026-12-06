//! B014 下書き: 連続 GJK のセットアップ、変換ペア、形状ペア距離、
//! マウス掴み動作、ファントムの重なり配信、制約インスタンスの複製。
//!
//! 純計算の部分は台帳トレースどおりに写し、エンジン内部の呼び出しは
//! 手順順序を保った名前つきシームにする。

use crate::b014_havok_math::Vec4;

/// 連続 GJK セットアップの入力。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContinuousSetupInput {
    /// 統計 A への参照 ID。
    pub stat_a: usize,
    /// 統計 B への参照 ID。
    pub stat_b: usize,
    /// A の角速度係数。
    pub stat_a_factor: f32,
    /// B の角速度係数。
    pub stat_b_factor: f32,
    /// 制御 A の角パラメータ。
    pub ctrl_a_param: f32,
    /// 制御 B の角パラメータ。
    pub ctrl_b_param: f32,
    /// 入力ベクトル（60 オフセットのベクトル）。
    pub vector: Vec4,
    /// 作業領域の元アドレス（バッファ先頭計算用）。
    pub arena_base: usize,
    /// A の要素数取得シームの戻りを受ける前の既存値 6c 側係数。
    pub coeff_a: f32,
    /// 既存値 7c 側係数。
    pub coeff_b: f32,
}

/// 連続 GJK セットアップの出力。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ContinuousSetupOutput {
    /// 統計 A。
    pub stat_a: usize,
    /// 統計 B。
    pub stat_b: usize,
    /// バッファポインタ。
    pub buffer: usize,
    /// 要素数（2 か所へ同じ値）。
    pub count: i32,
    /// 要素数の複写。
    pub count_copy: i32,
    /// 角パラメータ合計。
    pub param_sum: f32,
    /// 逆数重み。
    pub inv_weight: f32,
    /// 重み。
    pub weight: f32,
    /// バッファアドレス（+0x50）。
    pub buffer_plus: usize,
    /// 出力ベクトル。
    pub vector: Vec4,
}

/// 連続 GJK セットアップのシーム。
pub trait ContinuousSetupSeam {
    /// 制御 A の要素数。
    fn control_count(&mut self) -> i32;
    /// 要素数ぶんの作業領域を確保する。
    fn alloc(&mut self, size: usize) -> usize;
    /// 制御 A へバッファを設定する。
    fn set_buffer(&mut self, ptr: usize);
}

/// 連続 GJK のセットアップ本体: 統計・合計の代入 → 要素数取得 →
/// 16 境界へそろえた確保 → 重み t = B係数×7c² + A係数×6c² と逆数の算出。
pub fn continuous_gsk_setup(
    seam: &mut dyn ContinuousSetupSeam,
    input: &ContinuousSetupInput,
) -> ContinuousSetupOutput {
    let mut out = ContinuousSetupOutput::default();
    out.stat_a = input.stat_a;
    out.stat_b = input.stat_b;
    out.param_sum = input.ctrl_b_param + input.ctrl_a_param;
    out.vector = input.vector;
    out.buffer_plus = input.arena_base + 0x50;
    let count = seam.control_count();
    out.count = count;
    out.count_copy = count;
    let p = seam.alloc(((count as usize * 16 + 16) & !15) as usize);
    out.buffer = p;
    seam.set_buffer(p);
    let t1 = input.stat_b_factor * input.coeff_b * input.coeff_b;
    let t2 = input.stat_a_factor * input.coeff_a * input.coeff_a;
    let t = t1 + t2;
    out.weight = t;
    out.inv_weight = 1.0 / (t + 1.192_092_9e-7);
    out
}

/// 変換ペア構築のシーム（元の小関数群の呼び出し順序を保つ）。
pub trait TransformPairSeam {
    /// 変換合成その 1（平行移動つき合成）。
    fn compose(&mut self, slot: usize, src: usize, scale: f32);
    /// 部分変換その 1（out と out+0x40 の組）。
    fn sub_transform_a(&mut self, out_slot: usize);
    /// 部分変換その 2（out+0x80 への逆回転）。
    fn sub_transform_b(&mut self, out_slot: usize);
    /// 部分変換その 3（out+0xc0）。
    fn sub_transform_c(&mut self, out_slot: usize);
    /// 部分変換その 4（out+0xd0）。
    fn sub_transform_d(&mut self, out_slot: usize);
    /// 部分変換その 5（out+0x120）。
    fn sub_transform_e(&mut self, out_slot: usize);
    /// 部分変換その 6（out+0xe0）。
    fn sub_transform_f(&mut self, out_slot: usize);
}

/// 変換ペア構築の本体手順: 2 回の合成 → 各部分変換を順に適用 →
/// 符号反転した係数の書き込み → 回転行列ブロックのコピー → 逆回転など残部。
pub fn build_transform_pair<S: TransformPairSeam>(
    seam: &mut S,
    a_factor: f32,
    negated_factor_out: &mut f32,
    rotation_block_out: &mut Vec4,
    rotation_block_in: Vec4,
) {
    seam.compose(0, 0, a_factor);
    seam.compose(1, 0, a_factor);
    seam.sub_transform_a(2);
    seam.sub_transform_b(3);
    seam.sub_transform_c(4);
    seam.sub_transform_d(5);
    *negated_factor_out = -a_factor;
    *rotation_block_out = rotation_block_in;
    seam.sub_transform_e(6);
    seam.sub_transform_f(7);
}

/// 形状ペア距離のシーム。
pub trait ShapePairSeam {
    /// 局所変換（mat × other の逆相当）を得る。
    fn local_transform(&mut self) -> [Vec4; 4];
    /// 形状問い合わせ: (方向ベクトル, 距離) を返す。
    fn query_shape(&mut self, local: &[Vec4; 4]) -> (Vec4, f32);
    /// 結果の後計算（局所変換と残差ベクトルから）。
    fn finalize(&mut self, local: &[Vec4; 4], residual: Vec4) -> f32;
}

/// 形状ペア距離の本体: 局所変換 → 形状問い合わせ → 方向を行列で戻す
/// （成分混合順序: y 成分項 → x 成分項 → z 成分項）→ 種別ごとの補助ベクトル
/// 選択 → 残差計算 → 後計算 → 半径を引いた距離を書く。
#[allow(clippy::too_many_arguments)]
pub fn shape_pair_distance(
    seam: &mut dyn ShapePairSeam,
    matrix: &[Vec4; 4],
    kind_a: i32,
    kind_b: i32,
    vector20: Vec4,
    vectora0: Vec4,
    vector130: Vec4,
    radius_a: f32,
    radius_b: f32,
    out_point: &mut Vec4,
    out_distance: &mut f32,
    result_slot: &mut Vec4,
) {
    let local = seam.local_transform();
    let (v, distance) = seam.query_shape(&local);
    let mut p = [0.0f32; 4];
    for i in 0..4 {
        p[i] = v[1] * matrix[1][i] + v[0] * matrix[0][i] + v[2] * matrix[2][i];
    }
    *out_point = p;
    let q = if kind_a == 1 {
        vector20
    } else if kind_b == 1 {
        let w = [v[3]; 4];
        let mut qq = [0.0f32; 4];
        for i in 0..4 {
            qq[i] = w[i] * v[i] + vectora0[i];
        }
        qq
    } else {
        vector130
    };
    let w2 = [v[3]; 4];
    let mut r = [0.0f32; 4];
    for i in 0..4 {
        r[i] = q[i] - w2[i] * v[i] - local[3][i];
    }
    let _ = seam.finalize(&local, r);
    *result_slot = r;
    *out_distance = (distance - radius_a) - radius_b;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn continuous_setup_weight() {
        struct Seam;
        impl ContinuousSetupSeam for Seam {
            fn control_count(&mut self) -> i32 { 4 }
            fn alloc(&mut self, size: usize) -> usize { size + 0x1000 }
            fn set_buffer(&mut self, _p: usize) {}
        }
        let input = ContinuousSetupInput {
            stat_a: 1,
            stat_b: 2,
            stat_a_factor: 2.0,
            stat_b_factor: 3.0,
            ctrl_a_param: 0.5,
            ctrl_b_param: 0.25,
            vector: [1.0, 2.0, 3.0, 4.0],
            arena_base: 0x2000,
            coeff_a: 1.0,
            coeff_b: 2.0,
        };
        let out = continuous_gsk_setup(&mut Seam, &input);
        assert_eq!(out.param_sum, 0.75);
        assert_eq!(out.count, 4);
        // t = 3*2^2 + 2*1^2 = 14
        assert_eq!(out.weight, 14.0);
        assert!((out.inv_weight - 1.0 / (14.0 + 1.192_092_9e-7)).abs() < 1e-9);
        assert_eq!(out.buffer, ((4 * 16 + 16) & !15) + 0x1000);
        assert_eq!(out.buffer_plus, 0x2050);
    }


}
