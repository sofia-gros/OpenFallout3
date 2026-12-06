/// 抽出済み定数に基づく物理まわりの選択値と既定値。
/// 値はバイナリ抽出器の出力から生成器が機械生成したもので、手入力ではない。

/// 索引 (1..=4) に対応する百分率。
pub const PERCENT_BY_INDEX: [i32; 4] = [25, 50, 75, 100];

/// 索引から百分率を引く。索引 0 は 0、それ以外 (表の範囲外を含む) は 100。
pub fn percent_for_index(index: i32) -> i32 {
    match index {
        0 => 0,
        1..=4 => PERCENT_BY_INDEX[(index - 1) as usize],
        _ => 100,
    }
}

/// 樹木カプセルの寸法計算に使う倍率 (倍精度)。
pub const CAPSULE_SCALE: f64 = 0.1428767293691635f64;

/// 樹木カプセルの寸法パラメータ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CapsuleParams {
    /// 半径。
    pub radius: f64,
    /// 一端の中心座標 (z のみ非ゼロ)。
    pub endpoint0: [f64; 3],
    /// 他端の中心座標 (z のみ非ゼロ)。
    pub endpoint1: [f64; 3],
    /// フラグ (常に 0)。
    pub flags: u32,
}

/// 樹木カプセルの寸法を計算する。
/// 長さ a が 2*b 以下なら a = 2*b + 1 に引き上げる。
/// 記述子とノードの生成は未モデル化のため、この寸法計算までが本関数の範囲。
pub fn capsule_params(a_in: f32, b: f32) -> CapsuleParams {
    let mut a = a_in as f64;
    let b64 = b as f64;
    if a <= b64 * 2.0 {
        a = b64 * 2.0 + 1.0;
    }
    let radius = b64 * CAPSULE_SCALE;
    CapsuleParams {
        radius,
        endpoint0: [0.0, 0.0, (a - b64) * CAPSULE_SCALE],
        endpoint1: [0.0, 0.0, radius],
        flags: 0,
    }
}

/// 字形メトリクスの半径半分係数 (倍精度)。
pub const GLYPH_HALF_FACTOR: f64 = 0.5f64;

/// 字形メトリクスの事前計算結果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlyphMetrics {
    /// 外接半径。
    pub bound_radius: f32,
    /// 半分の半径。
    pub half_radius: f32,
    /// 原点の高さ。
    pub origin_z: f32,
    /// 高さ / 半径。
    pub height_over_radius: f32,
    /// 高さ / 半分の半径。
    pub height_over_half_radius: f32,
    /// 半径 / 高さ (4要素に複製)。
    pub radius_over_height: [f32; 4],
    /// 高さ / 半径 (4要素に複製)。
    pub height_over_radius_vec: [f32; 4],
}

/// 字形メトリクスを事前計算する。丸め関数は恒等 (元の定義が値をそのまま返す)。
pub fn glyph_metrics(radius: f32, glyph_extent: f32) -> GlyphMetrics {
    let half_radius = (GLYPH_HALF_FACTOR * radius as f64) as f32;
    let height_over_radius = glyph_extent / radius;
    let radius_over_height = radius / glyph_extent;
    GlyphMetrics {
        bound_radius: radius,
        half_radius,
        origin_z: glyph_extent,
        height_over_radius,
        height_over_half_radius: glyph_extent / half_radius,
        radius_over_height: [radius_over_height; 4],
        height_over_radius_vec: [height_over_radius; 4],
    }
}

/// 連続衝突の反復で使う許容誤差の係数 (倍精度)。
pub const GSK_EPS_FACTOR: f64 = 0.25f64;
/// 連続衝突の反復で使う上限 (倍精度)。
pub const GSK_UPPER: f64 = 0.10000000149011612f64;
/// 連続衝突の反復で使う下限 (倍精度)。
pub const GSK_LOWER: f64 = 0.8999999761581421f64;
/// 連続衝突の反復で上限を超えた場合の代替値。
pub const GSK_FALLBACK_UPPER: f32 = 0.10000000149011612f32;
/// 連続衝突の反復で下限を下回った場合の代替値。
pub const GSK_FALLBACK_LOWER: f32 = 0.8999999761581421f32;

/// 量子化セルの伸長係数: 非零軸が2つの場合 (倍精度)。
pub const MOPP_STRETCH_2: f64 = 1.4142135381698608f64;
/// 量子化セルの伸長係数: 非零軸が3つの場合 (倍精度)。
pub const MOPP_STRETCH_3: f64 = 1.7320507764816284f64;

/// 非零軸の数から伸長係数と正規化係数を引く。
/// 1軸は伸長なし、2軸は (伸長2, 0.5)、3軸は (伸長3, 1/3 の単精度値)。
pub fn mopp_stretch(nonzero_axes: u32) -> (f64, f32) {
    match nonzero_axes {
        2 => (MOPP_STRETCH_2, 0.5),
        3 => (MOPP_STRETCH_3, 0.3333333432674408),
        _ => (1.0, 1.0),
    }
}

/// ダッシュポットの既定のばね強さ。
pub const DASHPOT_SPRING_STRENGTH: f32 = 0.10000000149011612f32;
/// ダッシュポットの既定の減衰。
pub const DASHPOT_MOTOR_DAMPING: f32 = 0.009999999776482582f32;
/// ダッシュポットの時間刻み倍率 (倍精度)。
pub const DASHPOT_DT_SCALE: f64 = 151.0f64;
/// ダッシュポットで衝撃を反転させる係数 (倍精度)。
pub const DASHPOT_NEGATE: f64 = -1.0f64;

/// ダッシュポットの既定状態。基底の初期化は呼出側の責務。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DashpotDefaults {
    /// ばね強さ。
    pub spring_strength: f32,
    /// 減衰。
    pub motor_damping: f32,
    /// 2つの作用点 (初期値は全て 0)。
    pub points: [[f32; 4]; 2],
}

/// ダッシュポットの既定状態を作る。
pub fn dashpot_defaults() -> DashpotDefaults {
    DashpotDefaults {
        spring_strength: DASHPOT_SPRING_STRENGTH,
        motor_damping: DASHPOT_MOTOR_DAMPING,
        points: [[0.0; 4]; 2],
    }
}

/// ばね作用の長さ下限。これより短い場合は作用しない。
pub const SPRING_LENGTH_EPSILON: f32 = 0.0010000000474974513f32;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_match_extracted_literals() {
        assert_eq!(percent_for_index(0), 0);
        assert_eq!(percent_for_index(1), 25);
        assert_eq!(percent_for_index(2), 50);
        assert_eq!(percent_for_index(3), 75);
        assert_eq!(percent_for_index(4), 100);
        assert_eq!(percent_for_index(5), 100);
        assert_eq!(percent_for_index(-1), 100);
    }

    #[test]
    fn capsule_match_extracted_literals() {
        assert_eq!(CAPSULE_SCALE.to_bits(), 0x3fc2_49c8_e000_0000);
        let p = capsule_params(10.0, 2.0);
        assert_eq!(p.radius, 2.0 * CAPSULE_SCALE);
        assert_eq!(p.endpoint0[2], 8.0 * CAPSULE_SCALE);
        assert_eq!(p.endpoint1[2], p.radius);
        let q = capsule_params(3.0, 2.0);
        assert_eq!(q.endpoint0[2], 3.0 * CAPSULE_SCALE);
    }

    #[test]
    fn glyph_match_extracted_literals() {
        assert_eq!(GLYPH_HALF_FACTOR, 0.5);
        let m = glyph_metrics(4.0, 2.0);
        assert_eq!(m.half_radius, 2.0);
        assert_eq!(m.height_over_radius, 0.5);
        assert_eq!(m.radius_over_height, [2.0; 4]);
    }

    #[test]
    fn physics_constants_match_extracted_literals() {
        assert_eq!(GSK_EPS_FACTOR, 0.25);
        assert_eq!(GSK_UPPER.to_bits(), 0x3fb9_9999_a000_0000);
        assert_eq!(GSK_LOWER.to_bits(), 0x3fec_cccc_c000_0000);
        assert_eq!(GSK_FALLBACK_UPPER.to_bits(), 0x3dcc_cccd);
        assert_eq!(GSK_FALLBACK_LOWER.to_bits(), 0x3f66_6666);
        assert_eq!(MOPP_STRETCH_2.to_bits(), 0x3ff6_a09e_6000_0000);
        assert_eq!(MOPP_STRETCH_3.to_bits(), 0x3ffb_b67a_e000_0000);
        assert_eq!(DASHPOT_SPRING_STRENGTH.to_bits(), 0x3dcc_cccd);
        assert_eq!(DASHPOT_MOTOR_DAMPING.to_bits(), 0x3c23_d70a);
        assert_eq!(DASHPOT_DT_SCALE, 151.0);
        assert_eq!(DASHPOT_NEGATE, -1.0);
        assert_eq!(SPRING_LENGTH_EPSILON.to_bits(), 0x3a83_126f);
        let d = dashpot_defaults();
        assert_eq!(d.points, [[0.0; 4]; 2]);
    }
}

