//! # NiAlphaProperty ブレンド係数の wgpu 変換
//!
//! 原典 Gamebryo の `NiAlphaProperty` はプロパティごとに
//! src/dst ブレンド係数 (AlphaFunction 列挙) を保持し、描画時に
//! その係数で合成する。移植は係数をパースしながら描画側で
//! 一切消費しておらず、全パイプラインが固定ブレンドだった
//! (SEAMS S-RND-2)。本モジュールは係数を `wgpu::BlendState` へ
//! 変換し、材質ごとのパイプラインバリアント生成に使う。
//!
//! ## AlphaFunction 列挙の正典値
//!
//! 係数番号の意味は以下の 2 正典が一致する:
//! - `references/nifxml/nif.xml` の `AlphaFunction` 列挙:
//!   0=ONE, 1=ZERO, 2=SRC_COLOR, 3=INV_SRC_COLOR, 4=DEST_COLOR,
//!   5=INV_DEST_COLOR, 6=SRC_ALPHA, 7=INV_SRC_ALPHA, 8=DEST_ALPHA,
//!   9=INV_DEST_ALPHA, 10=SRC_ALPHA_SATURATE
//! - 逆コンパイル `gamebryo2.2/corelibs/nimain/nialphaproperty.cpp`
//!   の `NiAlphaProperty::GetAlphaBlendFuncName`
//!   (exe アドレス 0x00a5cb90) が返す名前テーブルも同一順序。
//!
//! 注意: 過去の棚卸し資料 (`knowledge/alpha_blending_and_sorting.md`)
//! は NifSkope の OpenGL 係数表 (6=GL_DST_COLOR 等) を流用しており
//! 解釈が誤っていた。出荷データの支配的な組 (6,7) は正典では
//! SrcAlpha / InvSrcAlpha (= 標準アルファブレンド) であり、
//! (6,0) は SrcAlpha / One (加算)、(1,2) は Zero / SrcColor
//! (乗算) を意味する。
//!
//! ## カラー係数とアルファ係数
//!
//! 原典レンダラは Direct3D 9 で、`D3DRS_SEPARATEALPHABLENDENABLE`
//! を有効化しないため、アルファチャンネルのブレンド係数は
//! カラー係数と同一になる。wgpu でも color / alpha の両
//! コンポーネントに同じ係数を設定する。

use fo3_nif::NiAlphaProperty;

/// AlphaFunction 列挙値 (0..=10) を wgpu のブレンド係数へ変換する。
///
/// 範囲外の値は Gamebryo 既定 (src = SRC_ALPHA,
/// dst = INV_SRC_ALPHA) に倒す。
/// 参照元: `nialphaproperty.cpp` `GetAlphaBlendFuncName`
/// (0x00a5cb90) の名前テーブルと nif.xml `AlphaFunction`。
pub fn alpha_function_factor(func: u8, is_src: bool) -> wgpu::BlendFactor {
    match func {
        0 => wgpu::BlendFactor::One,
        1 => wgpu::BlendFactor::Zero,
        2 => wgpu::BlendFactor::Src,
        3 => wgpu::BlendFactor::OneMinusSrc,
        4 => wgpu::BlendFactor::Dst,
        5 => wgpu::BlendFactor::OneMinusDst,
        6 => wgpu::BlendFactor::SrcAlpha,
        7 => wgpu::BlendFactor::OneMinusSrcAlpha,
        8 => wgpu::BlendFactor::DstAlpha,
        9 => wgpu::BlendFactor::OneMinusDstAlpha,
        10 => wgpu::BlendFactor::SrcAlphaSaturated,
        _ if is_src => wgpu::BlendFactor::SrcAlpha,
        _ => wgpu::BlendFactor::OneMinusSrcAlpha,
    }
}

/// NiAlphaProperty から wgpu のブレンド状態を構築する。
///
/// ブレンド無効 (flags bit 0 落ち) の場合は `None` を返し、
/// 呼び出し側はブレンド無しのパイプラインを使う。
/// 参照元: `NiAlphaProperty` の Flags bit 0 = Alpha Blend Enable
/// (nif.xml `AlphaFlags`)。
pub fn blend_state_from_alpha(alpha: &NiAlphaProperty) -> Option<wgpu::BlendState> {
    if !alpha.is_blend_enabled() {
        return None;
    }
    let component = wgpu::BlendComponent {
        src_factor: alpha_function_factor(alpha.src_blend_mode(), true),
        dst_factor: alpha_function_factor(alpha.dst_blend_mode(), false),
        operation: wgpu::BlendOperation::Add,
    };
    Some(wgpu::BlendState {
        color: component,
        alpha: component,
    })
}

/// パイプラインバリアントのキャッシュキー。
///
/// ブレンド状態は (src 係数番号, dst 係数番号) の純関数なので、
/// キーは係数番号で表す (wgpu の列挙型の Hash 実装に依存しない)。
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlendVariantKey {
    pub skinned: bool,
    pub depth_write: bool,
    pub src_func: u8,
    pub dst_func: u8,
    /// `NiStencilProperty::is_double_sided()` が偽の片面半透明メッシュは
    /// 背面カリングを有効化し、Vault 101 ドアの「101」等の片面デカールが
    /// 裏側から鏡像反転して透けて見える現象を防ぐ。
    pub cull_back: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use fo3_nif::NiObjectNET;

    fn alpha_prop(flags: u16) -> NiAlphaProperty {
        NiAlphaProperty {
            net: NiObjectNET {
                name_index: 0,
                extra_data_list: Vec::new(),
                controller: -1,
            },
            flags,
            threshold: 0,
        }
    }

    #[test]
    fn test_factor_table_matches_canon() {
        // nif.xml AlphaFunction / GetAlphaBlendFuncName (0x00a5cb90)
        assert_eq!(alpha_function_factor(0, true), wgpu::BlendFactor::One);
        assert_eq!(alpha_function_factor(1, true), wgpu::BlendFactor::Zero);
        assert_eq!(alpha_function_factor(2, true), wgpu::BlendFactor::Src);
        assert_eq!(
            alpha_function_factor(3, true),
            wgpu::BlendFactor::OneMinusSrc
        );
        assert_eq!(alpha_function_factor(4, true), wgpu::BlendFactor::Dst);
        assert_eq!(
            alpha_function_factor(5, true),
            wgpu::BlendFactor::OneMinusDst
        );
        assert_eq!(
            alpha_function_factor(6, true),
            wgpu::BlendFactor::SrcAlpha
        );
        assert_eq!(
            alpha_function_factor(7, false),
            wgpu::BlendFactor::OneMinusSrcAlpha
        );
        assert_eq!(
            alpha_function_factor(8, true),
            wgpu::BlendFactor::DstAlpha
        );
        assert_eq!(
            alpha_function_factor(9, false),
            wgpu::BlendFactor::OneMinusDstAlpha
        );
        assert_eq!(
            alpha_function_factor(10, true),
            wgpu::BlendFactor::SrcAlphaSaturated
        );
    }

    #[test]
    fn test_blend_state_pairs() {
        // (6,7) = SrcAlpha / InvSrcAlpha (出荷データの支配的組)
        let flags = 1 | (6 << 1) | (7 << 5);
        let state = blend_state_from_alpha(&alpha_prop(flags)).expect("enabled");
        assert_eq!(state.color.src_factor, wgpu::BlendFactor::SrcAlpha);
        assert_eq!(
            state.color.dst_factor,
            wgpu::BlendFactor::OneMinusSrcAlpha
        );
        // (6,0) = SrcAlpha / One (加算)
        let flags = 1 | (6 << 1);
        let state = blend_state_from_alpha(&alpha_prop(flags)).expect("enabled");
        assert_eq!(state.color.dst_factor, wgpu::BlendFactor::One);
        // (1,2) = Zero / SrcColor (乗算)
        let flags = 1 | (1 << 1) | (2 << 5);
        let state = blend_state_from_alpha(&alpha_prop(flags)).expect("enabled");
        assert_eq!(state.color.src_factor, wgpu::BlendFactor::Zero);
        assert_eq!(state.color.dst_factor, wgpu::BlendFactor::Src);
        // ブレンド無効ビット落ち → None
        let flags = (6 << 1) | (7 << 5);
        assert!(blend_state_from_alpha(&alpha_prop(flags)).is_none());
    }
}
