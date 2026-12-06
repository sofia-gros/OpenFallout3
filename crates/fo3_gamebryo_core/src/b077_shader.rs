//! シェーダ定数まわりの下書き群。
use crate::b077_render::FogInput;

/// 霧シェーダ定数の組み立てと送信記録。
/// 霧が有り近遠が共に0なら第1ベクトルは (500000,0,0,0)、第2は外部定数。
/// そうでなければ (far, far-near, density, 0) と (色,0)。
/// 最後に頂点定数14番へ2本を送る (シームで記録)。
pub fn fog_shader_constants(
    fog: Option<FogInput>,
    fallback_second: [f32; 4],
    send: impl FnOnce(u32, &[[f32; 4]; 2]),
) -> [[f32; 4]; 2] {
    let mut out = [[0.0f32; 4]; 2];
    if let Some(f) = fog {
        if f.far == 0.0 && f.near == 0.0 {
            out[0] = [500000.0, 0.0, 0.0, 0.0];
            out[1] = fallback_second;
        } else {
            out[0] = [f.far, f.far - f.near, f.density, 0.0];
            out[1] = [f.color[0], f.color[1], f.color[2], 0.0];
        }
    }
    send(14, &out);
    out
}

/// 環境色の取り出し: 管理→スロット→描画器→状態→RGBと辿り、A=1で全局色へ書く。
/// 途中で辿れない場合は何もしない。
pub fn copy_ambient_color(
    chain: Option<Option<Option<Option<[f32; 3]>>>>,
    global_rgba: &mut [f32; 4],
) {
    if let Some(Some(Some(Some(rgb)))) = chain {
        *global_rgba = [rgb[0], rgb[1], rgb[2], 1.0];
    }
}

/// 光色の計算入力。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightColorInput {
    /// 材質の強さ。
    pub intensity: f32,
    /// 減光係数 (丸めはシーム)。
    pub dimmer_raw: f32,
    /// 材質色。
    pub material_color: [f32; 3],
    /// アルファ。
    pub alpha: f32,
    /// 強さ上限の閾値 (外部定数)。
    pub intensity_threshold: f32,
    /// 全局の色倍率 (条件付きで掛ける)。
    pub global_factor: [f32; 3],
}

/// 光色を計算する: 強さクランプ→色×強さ→丸めた減光を掛ける→条件付きで全局倍率。
pub fn compute_light_color(
    input: &LightColorInput,
    clamp_disabled: bool,
    global_tint_enabled: bool,
    suppress_flag: bool,
    round_scale: impl FnOnce(f32) -> f32,
) -> [f32; 4] {
    let mut intensity = input.intensity;
    if !clamp_disabled && intensity > input.intensity_threshold {
        intensity = 1.0;
    }
    let dimmer = round_scale(input.dimmer_raw);
    let mut color = [
        input.material_color[0] * intensity,
        input.material_color[1] * intensity,
        input.material_color[2] * intensity,
    ];
    for c in color.iter_mut() {
        *c *= dimmer;
    }
    if global_tint_enabled && !suppress_flag {
        for (c, f) in color.iter_mut().zip(input.global_factor.iter()) {
            *c *= f;
        }
    }
    [color[0], color[1], color[2], input.alpha]
}

/// 1つの光源の入力。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightEntry {
    /// 位置。
    pub position: [f32; 3],
    /// 半径。
    pub radius: f32,
    /// 減光。
    pub dimmer: f32,
    /// 拡散色。
    pub diffuse: [f32; 3],
    /// 形状側アルファ。
    pub alpha: f32,
}

/// 光シェーダ定数の中核計算 (部分着地: 行列変換と定数送信は名前つきシーム)。
/// 先頭定数25番へ (9,9,9, 総数) を送り、添字1..総数の光源ごとに
/// 位置+オフセット→変換→(変換後xyz, 半径/スケール) を作業配列へ、
/// 色 (拡散×強さ×アルファ, w=総数-1の浮動小数) を色配列へ書く。
#[allow(clippy::too_many_arguments)]
pub fn light_shader_constants_core(
    entries: &[LightEntry],
    offset: [f32; 3],
    scale: f32,
    clamp_disabled: bool,
    intensity_threshold: f32,
    transform: impl Fn([f32; 3]) -> [f32; 3],
    mut send_base: impl FnMut(u32, [f32; 4]),
    mut send_per_light: impl FnMut(u32, usize),
) -> (Vec<[f32; 4]>, Vec<[f32; 4]>) {
    let count = entries.len();
    let total = count as f32 - 1.0;
    send_base(25, [9.0, 9.0, 9.0, total]);
    let mut positions = vec![[0.0f32; 4]; count];
    let mut colors = vec![[0.0f32; 4]; count];
    for i in 1..count {
        let light = &entries[i];
        let pos = [
            light.position[0] + offset[0],
            light.position[1] + offset[1],
            light.position[2] + offset[2],
        ];
        let t = transform(pos);
        let radius = light.radius / scale;
        positions[i] = [t[0], t[1], t[2], radius];
        send_per_light(25 + i as u32, i);
        let mut intensity = light.dimmer;
        if !clamp_disabled && intensity > intensity_threshold {
            intensity = 1.0;
        }
        colors[i] = [
            light.diffuse[0] * intensity * light.alpha,
            light.diffuse[1] * intensity * light.alpha,
            light.diffuse[2] * intensity * light.alpha,
            total,
        ];
    }
    (positions, colors)
}

/// シェーダ色の選択入力 (部分着地: 光寄与の詳細計算は名前つきシーム)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShaderColorInput {
    /// 現在色 RGB。
    pub current_rgb: [f32; 3],
    /// プロパティのアルファ。
    pub property_alpha: f32,
    /// シェーダ種別。
    pub shader_type: u32,
    /// 描画器有効フラグ。
    pub renderer_enabled: bool,
    /// 白で上書きするフラグ。
    pub force_white: bool,
    /// 特殊条件 (フラグ2つの組み合わせ＋添字範囲)。
    pub special_condition: bool,
    /// 特殊条件時の光寄与 x。
    pub special_x: f32,
    /// モード。
    pub mode: i32,
    /// モード8時の有効値。
    pub mode8_active: f32,
    /// モード8時の青値。
    pub mode8_blue: f32,
    /// プロパティ代替色が使える条件。
    pub alt_color_condition: bool,
    /// プロパティ代替色。
    pub alt_color: [f32; 4],
}

/// シェーダ色の決定順序を再現する。
/// 現在色→(種別範囲外なら源色適用/範囲内含め蓄積シーム)→白上書き→特殊条件→モード8→代替色。
pub fn select_shader_color(
    input: &ShaderColorInput,
    mut apply_source: impl FnMut(),
    mut accumulate: impl FnMut(),
) -> [f32; 4] {
    let mut c0 = [input.current_rgb[0], input.current_rgb[1], input.current_rgb[2], input.property_alpha];
    if input.renderer_enabled && !(195..=214).contains(&input.shader_type) {
        apply_source();
    } else {
        accumulate();
    }
    if input.force_white {
        c0 = [1.0, 1.0, 1.0, 1.0];
    }
    if input.special_condition {
        c0 = [input.special_x, input.special_x, input.special_x, input.special_x];
    }
    if input.mode == 8 {
        c0 = [0.0, 0.0, input.mode8_blue, input.mode8_active];
    }
    if input.alt_color_condition && input.mode != 10 {
        c0 = input.alt_color;
    }
    c0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fog_constants() {
        let fog = FogInput { near: 0.0, far: 0.0, density: 1.0, color: [0.0; 3] };
        let sent = std::cell::RefCell::new(0u32);
        let out = fog_shader_constants(Some(fog), [7.0, 8.0, 9.0, 10.0], |slot, _| {
            *sent.borrow_mut() = slot;
        });
        assert_eq!(out[0], [500000.0, 0.0, 0.0, 0.0]);
        assert_eq!(out[1], [7.0, 8.0, 9.0, 10.0]);
        assert_eq!(*sent.borrow(), 14);
        let fog2 = FogInput { near: 10.0, far: 60.0, density: 0.25, color: [1.0, 0.5, 0.0] };
        let out2 = fog_shader_constants(Some(fog2), [0.0; 4], |_, _| {});
        assert_eq!(out2[0], [60.0, 50.0, 0.25, 0.0]);
        assert_eq!(out2[1], [1.0, 0.5, 0.0, 0.0]);
    }
    #[test]
    fn ambient() {
        let mut g = [0.0; 4];
        copy_ambient_color(Some(Some(Some(Some([0.2, 0.4, 0.6])))), &mut g);
        assert_eq!(g, [0.2, 0.4, 0.6, 1.0]);
        copy_ambient_color(None, &mut g);
        assert_eq!(g, [0.2, 0.4, 0.6, 1.0]);
    }
    #[test]
    fn light_color() {
        let input = LightColorInput {
            intensity: 5.0,
            dimmer_raw: 0.5,
            material_color: [1.0, 0.5, 0.25],
            alpha: 0.75,
            intensity_threshold: 2.0,
            global_factor: [2.0, 2.0, 2.0],
        };
        // クランプで intensity=1、減光0.5、全局倍率は条件成立で x2
        let out = compute_light_color(&input, false, true, false, |v| v);
        assert_eq!(out, [1.0, 0.5, 0.25, 0.75]);
        let out2 = compute_light_color(&input, false, true, true, |v| v);
        assert_eq!(out2, [0.5, 0.25, 0.125, 0.75]);
    }
    #[test]
    fn light_constants_core() {
        let entries = vec![
            LightEntry { position: [0.0; 3], radius: 0.0, dimmer: 0.0, diffuse: [0.0; 3], alpha: 0.0 },
            LightEntry { position: [1.0, 2.0, 3.0], radius: 10.0, dimmer: 0.5, diffuse: [1.0, 0.0, 0.0], alpha: 0.5 },
        ];
        let (pos, col) = light_shader_constants_core(
            &entries,
            [10.0, 0.0, 0.0],
            2.0,
            false,
            100.0,
            |p| p,
            |_, _| {},
            |_, _| {},
        );
        assert_eq!(pos[1], [11.0, 2.0, 3.0, 5.0]);
        assert_eq!(col[1], [0.25, 0.0, 0.0, 1.0]);
    }
    #[test]
    fn shader_color_order() {
        let mut input = ShaderColorInput {
            current_rgb: [0.1, 0.2, 0.3],
            property_alpha: 0.4,
            shader_type: 100,
            renderer_enabled: true,
            force_white: false,
            special_condition: false,
            special_x: 0.0,
            mode: 0,
            mode8_active: 0.0,
            mode8_blue: 0.0,
            alt_color_condition: false,
            alt_color: [0.0; 4],
        };
        let calls = std::cell::RefCell::new(Vec::new());
        let out = select_shader_color(&input, || calls.borrow_mut().push("src"), || calls.borrow_mut().push("acc"));
        assert_eq!(out, [0.1, 0.2, 0.3, 0.4]);
        assert_eq!(*calls.borrow(), vec!["src"]);
        input.mode = 8;
        input.mode8_blue = 1.0;
        input.mode8_active = 0.5;
        let out2 = select_shader_color(&input, || {}, || {});
        assert_eq!(out2, [0.0, 0.0, 1.0, 0.5]);
        input.force_white = true;
        input.mode = 0;
        let out3 = select_shader_color(&input, || {}, || {});
        assert_eq!(out3, [1.0, 1.0, 1.0, 1.0]);
    }
}
