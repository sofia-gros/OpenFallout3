//! 水面の色合い更新・ライト色設定・パスエントリ構築の下書き。
//!
//! グローバルな色テーブルへの書き込み順序と分岐は原典の計算
//! トレースどおりに保ち、未モデル化の呼び出し先はシームにする。

/// RGBA 色。
pub type Rgba = [f32; 4];

/// 水面データの読み取りモデル。
#[derive(Debug, Clone, Copy)]
pub struct WaterData {
    /// ワールド位置。
    pub world_position: [f32; 3],
    /// 色合い。
    pub tint: [f32; 3],
    /// 係数 C4。
    pub factor_c4: f32,
    /// 基本色。
    pub color: [f32; 3],
    /// 深水色。
    pub deep_color: [f32; 3],
    /// E0 ベクトル（x だけを使う）。
    pub e0: [f32; 3],
}

/// 水面スタブの読み取りモデル。
#[derive(Debug, Clone, Copy)]
pub struct WaterView {
    /// 表面フラグ（F4）。
    pub is_surface: bool,
    /// 代替フラグ（F5）。
    pub use_alt: bool,
    /// データ（無い場合もある）。
    pub data: Option<WaterData>,
    /// アルファ値（D4）。
    pub alpha: f32,
    /// 深さ係数（取得関数 D0 の戻り）。
    pub depth_factor: f32,
}

/// 水面色合いまわりのグローバル状態。
#[derive(Debug, Clone)]
pub struct WaterTintGlobals {
    /// 色テーブル（添字は 8 未満）。
    pub records: [Rgba; 8],
    /// 既定色。
    pub default_color: Rgba,
    /// 深水色テーブル。
    pub deep_records: [Rgba; 8],
    /// 最後に書いた色。
    pub last_color: Rgba,
    /// 輝度リミット（0 以下なら補正なし）。
    pub limit: f32,
    /// モードフラグテーブル（1 か 2）。
    pub mode_flags: [u8; 8],
    /// 最後に処理した水面が表面だったか。
    pub last_was_surface: bool,
    /// 全体乗算色。
    pub global_mul: [f32; 3],
    /// 深水の既定色。
    pub default_deep: Rgba,
    /// 係数テーブルが無効かどうかを示す全体フラグ。
    pub table_disabled: bool,
    /// クランプを迂回する全体フラグ。
    pub skip_clamp: bool,
    /// もう一つの全体フラグ（深水色の乗算条件）。
    pub flag_alt_path: bool,
    /// 現在のパス識別子（u16 として範囲判定する）。
    pub pass_id: u32,
    /// 輝度係数その 1。
    pub lum_coeff_a: f32,
    /// 輝度係数その 2。
    pub lum_coeff_b: f32,
}

/// 色レコード書き込みシームの記録。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterRecordCall {
    /// 書き込み先インデックス。
    pub index: u32,
    /// 書く値。
    pub value: Rgba,
}

/// 3 成分ベクトルを正規化する（原典の ComputeMagnitude 相当）。
fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len == 0.0 {
        v
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

/// 水面の色合いを更新する。
///
/// 添字 8 以上は即終了。水面が無ければ既定色を書いて終了。表面で
/// ない場合は正規化した位置とシェーダ係数（シーム、無ければ 1.0）を
/// +0x13 のレコードへ、表面の場合は色合いを +0xb へ書く。続いて
/// 基本色の輝度補正（リミット超過時の再スケール、+0.10000000149011612
/// の底上げを含む）を経て last_color へ書き、最後に深水色を計算して
/// 色テーブルへ書く。データが無い場合、原典は後段で参照するため
/// 実質到達不能であり、ここではレコード書き込みまでで止める。
#[allow(clippy::too_many_arguments)]
pub fn update_water_tint<Record, ShaderFactor, ClampUnit>(
    globals: &mut WaterTintGlobals,
    index: u32,
    water: Option<&WaterView>,
    scene_shader_type: Option<i32>,
    scale: f32,
    record: &mut Record,
    shader_factor: ShaderFactor,
    clamp_unit: ClampUnit,
) where
    Record: FnMut(WaterRecordCall),
    ShaderFactor: Fn() -> f32,
    ClampUnit: Fn(f32, f32) -> f32,
{
    if index >= 8 {
        return;
    }
    let i = index as usize;
    let Some(water) = water else {
        globals.records[i] = globals.default_color;
        return;
    };
    let has_shader = matches!(scene_shader_type, Some(t) if (7..=11).contains(&t));
    let data = water.data;
    if !water.is_surface {
        if let Some(d) = data {
            let pos = normalize3(d.world_position);
            let f = if has_shader { shader_factor() } else { 1.0 };
            record(WaterRecordCall {
                index: index + 0x13,
                value: [pos[0], pos[1], pos[2], f],
            });
        }
    } else if let Some(d) = data {
        record(WaterRecordCall {
            index: index + 0xb,
            value: [d.tint[0], d.tint[1], d.tint[2], 1.0],
        });
    }
    let Some(d) = data else {
        return;
    };
    if !water.is_surface && (!globals.table_disabled || water.use_alt) {
        let mut fa = d.factor_c4;
        if !globals.skip_clamp {
            fa = clamp_unit(1.0, fa);
        }
        let mut color = [d.color[0] * fa, d.color[1] * fa, d.color[2] * fa];
        let limit = globals.limit;
        if limit > 0.0 {
            // トレースの式どおり: r*A + g*B + b + A。
            let lum = color[0] * globals.lum_coeff_a + color[1] * globals.lum_coeff_b
                + color[2]
                + globals.lum_coeff_a;
            if lum <= 0.0 {
                color = [limit, limit, limit];
            } else {
                let factor = if lum > limit { 1.0 } else { limit / lum };
                color = [
                    (color[0] + 0.10000000149011612) * factor,
                    (color[1] + 0.10000000149011612) * factor,
                    (color[2] + 0.10000000149011612) * factor,
                ];
            }
        }
        color = [color[0] * scale, color[1] * scale, color[2] * scale];
        globals.last_color = [color[0], color[1], color[2], 1.0];
    }
    let mut fv = d.factor_c4;
    if !globals.skip_clamp && 1.0 < fv {
        fv = 1.0;
    }
    let mut deep = [
        d.deep_color[0] * fv * scale * water.depth_factor,
        d.deep_color[1] * fv * scale * water.depth_factor,
        d.deep_color[2] * fv * scale * water.depth_factor,
    ];
    if water.is_surface {
        if scale < 1.0 {
            deep = [globals.default_deep[0], globals.default_deep[1], globals.default_deep[2]];
        }
    } else if globals.skip_clamp && !globals.flag_alt_path {
        deep = [
            deep[0] * globals.global_mul[0],
            deep[1] * globals.global_mul[1],
            deep[2] * globals.global_mul[2],
        ];
    }
    let us_id = globals.pass_id as u16;
    if (0x154..=0x177).contains(&us_id) && has_shader {
        let f = shader_factor();
        deep = [deep[0] * f, deep[1] * f, deep[2] * f];
    }
    globals.records[i] = [deep[0], deep[1], deep[2], water.alpha];
    if water.is_surface {
        globals.deep_records[i] = [d.e0[0], 0.0, 0.0, 1.0];
    }
    globals.last_was_surface = water.is_surface;
    globals.mode_flags[i] = if water.is_surface { 2 } else { 1 };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn globals() -> WaterTintGlobals {
        WaterTintGlobals {
            records: [[0.0; 4]; 8],
            default_color: [9.0, 9.0, 9.0, 1.0],
            deep_records: [[0.0; 4]; 8],
            last_color: [0.0; 4],
            limit: 0.0,
            mode_flags: [0; 8],
            last_was_surface: false,
            global_mul: [1.0, 1.0, 1.0],
            default_deep: [5.0, 6.0, 7.0, 1.0],
            table_disabled: true,
            skip_clamp: true,
            flag_alt_path: false,
            pass_id: 0,
            lum_coeff_a: 0.5,
            lum_coeff_b: 0.25,
        }
    }

    #[test]
    fn water_index_out_of_range_and_missing() {
        let mut g = globals();
        let mut calls = Vec::new();
        update_water_tint(&mut g, 8, None, None, 1.0, &mut |c| calls.push(c), || 1.0, |_, v| v);
        assert!(calls.is_empty());
        update_water_tint(&mut g, 3, None, None, 1.0, &mut |c| calls.push(c), || 1.0, |_, v| v);
        assert_eq!(g.records[3], [9.0, 9.0, 9.0, 1.0]);
    }

    #[test]
    fn water_deep_color_written() {
        let mut g = globals();
        let view = WaterView {
            is_surface: false,
            use_alt: false,
            data: Some(WaterData {
                world_position: [0.0, 3.0, 4.0],
                tint: [0.0; 3],
                factor_c4: 0.5,
                color: [0.0; 3],
                deep_color: [2.0, 4.0, 6.0],
                e0: [0.0; 3],
            }),
            alpha: 0.75,
            depth_factor: 2.0,
        };
        let mut calls = Vec::new();
        update_water_tint(&mut g, 1, Some(&view), None, 1.0, &mut |c| calls.push(c), || 1.0, |_, v| v);
        // 位置レコード: 正規化 (0, 0.6, 0.8)、係数 1.0。
        assert_eq!(calls[0].index, 1 + 0x13);
        assert_eq!(calls[0].value, [0.0, 0.6, 0.8, 1.0]);
        // 深水色: deep * 0.5 * 1.0 * 2.0 = deep そのまま、alpha 0.75。
        assert_eq!(g.records[1], [2.0, 4.0, 6.0, 0.75]);
        assert_eq!(g.mode_flags[1], 1);
    }
}
