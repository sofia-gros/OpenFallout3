//! GPU 世代判定の下書き。逆アセンブリトレースから、バージョンの上位バイト
//! 比較、ベンダー文字列照合、命令数による段階付け、共有エピローグを写す。

/// GPU 判定の対象状態（大域変数群のモデル）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GpuState {
    /// 世代レベル。
    pub level: u32,
    /// 補助レベル値。
    pub level_aux: u32,
    /// フラグ群（0x2f / 0xf 等が入る）。
    pub flags: u32,
    /// 高機能フラグ。
    pub flag_294: bool,
    /// 高命令数フラグ。
    pub flag_296: bool,
    /// 区分値（1 / 2 / 3）。
    pub category: u32,
    /// 低機能フラグ（バイト）。
    pub flag_20e: u8,
    /// 固定値フィールド。
    pub field_bac: u32,
    /// シェーダ使用可否の入力側フラグ。
    pub shader_capable_in: bool,
    /// 追加条件フラグ群（エピローグの分岐材料）。
    pub flag_2c8: bool,
    /// 出力へ転記されるバイト値。
    pub flag_2d4: u8,
    /// エピローグで決まる有効フラグ。
    pub enabled_out: bool,
    /// エピローグで書かれる出力バイト。
    pub out_byte: u8,
    /// 浮動小数定数の転記先（エピローグ先頭で書かれる）。
    pub float_slot: f32,
}

/// エピローグへの入口種別。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EpilogueEntry {
    /// 先頭から（浮動小数定数の転記を含む）。
    Head,
    /// 浮動小数転記を飛ばした位置から。
    SkipFloatStore,
    /// 浮動小数転記と比較の両方を飛ばした位置から。
    SkipToShaderCheck,
}

/// 共有エピローグ。入口に応じて先頭処理を省略する。
/// レベルが 2 未満ならフラグの bit4 を落とし、シェーダ使用バイトが非ゼロで
/// レベルが非ゼロならレベルを 1 にする。最後に 3 条件が揃えば有効化して
/// 転記し、揃わなければ無効化して転記する。
pub fn gpu_epilogue(state: &mut GpuState, use_shader_byte: u8, entry: EpilogueEntry, float_const: f32) {
    if entry == EpilogueEntry::Head {
        state.float_slot = float_const;
    }
    if entry != EpilogueEntry::SkipToShaderCheck && state.level < 2 {
        state.flags &= 0xffff_ffef;
    }
    if use_shader_byte != 0 && state.level != 0 {
        state.level = 1;
    }
    if state.shader_capable_in && state.flag_294 && state.flag_2c8 {
        state.enabled_out = true;
        state.out_byte = state.flag_2d4;
    } else {
        state.enabled_out = false;
        state.out_byte = state.flag_2d4;
    }
}

/// ベンダー判定（第 3 のベンダー）。文字列先頭 2 文字を小文字化して
/// "ig" と一致するかで分岐し、命令数で段階を上げる。
/// 戻り値: エピローグへ渡すレベル値。
pub fn gpu_vendor_third(state: &mut GpuState, vendor: &[u8], instructions: i32) -> u32 {
    let first2 = if vendor.len() >= 2 {
        u16::from_le_bytes([vendor[0], vendor[1]]) | 0x2020
    } else {
        0
    };
    if first2 == 0x6769 {
        let mut eax: u32 = 3;
        state.category = 3;
        if instructions > 0x60 {
            eax = 5;
            state.level = eax;
            state.level_aux = eax;
            if instructions > 0xff {
                state.flag_296 = true;
            }
        } else {
            state.level_aux = 5;
        }
        state.level = eax;
        eax
    } else {
        state.level_aux = 2;
        state.level = 2;
        2
    }
}

/// GPU 世代判定の本体。引数: ピクセル版数、頂点版数、シェーダ使用バイト、
/// ベンダー文字列、命令数。ベンダーは "ati"（3 文字）→ "nv"（2 文字）→
/// その他の順に照合する。
pub fn detect_gpu_generation(
    state: &mut GpuState,
    pixel_version: u32,
    vertex_version: u32,
    use_shader_byte: u8,
    device_present: bool,
    vendor: &[u8],
    instructions: i32,
    float_const: f32,
) {
    let ch = (pixel_version >> 8) & 0xff;
    let dh = (vertex_version >> 8) & 0xff;
    if ch < 2 || dh < 2 {
        // 低バージョンパス。
        if ch >= 1 && dh >= 1 {
            state.level = 1;
            state.flag_20e = 0;
            state.flags = 0xf;
        } else {
            state.level = 0;
            state.flag_20e = 0;
        }
        gpu_epilogue(state, use_shader_byte, EpilogueEntry::SkipFloatStore, float_const);
        return;
    }
    state.level = 2;
    state.flags = 0x2f;
    if ch >= 3 && dh >= 3 {
        state.flag_294 = true;
    }
    if !device_present {
        gpu_epilogue(state, use_shader_byte, EpilogueEntry::SkipToShaderCheck, float_const);
        return;
    }
    if vendor.is_empty() {
        gpu_epilogue(state, use_shader_byte, EpilogueEntry::SkipToShaderCheck, float_const);
        return;
    }
    if vendor.starts_with(b"ati") {
        let mut eax = state.level;
        if instructions <= 0x60 {
            if eax == 2 {
                eax = 4;
                state.level = eax;
            }
            state.level_aux = 6;
        } else {
            if eax == 2 {
                eax = 6;
                state.level = eax;
            }
            state.level_aux = 6;
            if instructions > 0xff {
                state.flag_296 = true;
            }
        }
        state.field_bac = 0x15;
        state.category = 2;
        gpu_epilogue(state, use_shader_byte, EpilogueEntry::Head, float_const);
        return;
    }
    if vendor.starts_with(b"nv") {
        let mut eax = state.level;
        if instructions <= 0x60 {
            if eax == 2 {
                eax = 3;
                state.level = eax;
            }
            state.level_aux = 5;
        } else {
            if eax == 2 {
                eax = 5;
                state.level = eax;
            }
            state.level_aux = 5;
            if instructions > 0xff {
                state.flag_296 = true;
            }
        }
        state.category = 1;
        gpu_epilogue(state, use_shader_byte, EpilogueEntry::Head, float_const);
        return;
    }
    gpu_vendor_third(state, vendor, instructions);
    gpu_epilogue(state, use_shader_byte, EpilogueEntry::Head, float_const);
}

/// メニュー項目登録（部分着地）。各項目は 0x10 バイト確保シームで作られ、
/// 名前トークン・ハンドラトークン・種別を [1] [2] [3] へ入れて登録シームへ渡す。
/// 確保に失敗した項目は登録されない。項目列そのものはシーム（引数）。
pub fn register_menu_items(
    items: &[(u64, u64, u32)],
    alloc: &mut dyn FnMut(u32) -> bool,
    events: &mut Vec<String>,
) {
    for (name, handler, kind) in items {
        if alloc(0x10) {
            events.push(format!("register_item:{name}:{handler}:{kind}"));
        } else {
            events.push("alloc_failed".into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> GpuState {
        GpuState {
            level: 0,
            level_aux: 0,
            flags: 0,
            flag_294: false,
            flag_296: false,
            category: 0,
            flag_20e: 9,
            field_bac: 0,
            shader_capable_in: false,
            flag_2c8: false,
            flag_2d4: 7,
            enabled_out: false,
            out_byte: 0,
            float_slot: 0.0,
        }
    }

    #[test]
    fn low_version_paths() {
        let mut s = state();
        detect_gpu_generation(&mut s, 0x100, 0x100, 0, true, b"ati", 0, 1.5);
        assert_eq!(s.level, 1);
        assert_eq!(s.flags, 0xf & 0xffff_ffef);
        let mut s2 = state();
        detect_gpu_generation(&mut s2, 0x000, 0x100, 0, true, b"ati", 0, 1.5);
        assert_eq!(s2.level, 0);
    }

    #[test]
    fn ati_high_instructions() {
        let mut s = state();
        detect_gpu_generation(&mut s, 0x300, 0x300, 0, true, b"ati", 0x100, 2.5);
        assert_eq!(s.level, 6);
        assert_eq!(s.level_aux, 6);
        assert!(s.flag_296);
        assert_eq!(s.field_bac, 0x15);
        assert_eq!(s.category, 2);
        assert_eq!(s.float_slot, 2.5);
    }

    #[test]
    fn nv_low_instructions() {
        let mut s = state();
        detect_gpu_generation(&mut s, 0x200, 0x200, 0, true, b"nv", 0x60, 0.0);
        assert_eq!(s.level, 3);
        assert_eq!(s.level_aux, 5);
        assert_eq!(s.category, 1);
    }

    #[test]
    fn intel_vendor() {
        let mut s = state();
        detect_gpu_generation(&mut s, 0x200, 0x200, 0, true, b"IG", 0x61, 0.0);
        assert_eq!(s.level, 5);
        assert_eq!(s.category, 3);
        let mut s2 = state();
        detect_gpu_generation(&mut s2, 0x200, 0x200, 0, true, b"xx", 0, 0.0);
        assert_eq!(s2.level, 2);
        assert_eq!(s2.level_aux, 2);
    }

    #[test]
    fn epilogue_shader_forces_level_one() {
        let mut s = state();
        s.level = 5;
        gpu_epilogue(&mut s, 1, EpilogueEntry::Head, 3.0);
        assert_eq!(s.level, 1);
        assert!(!s.enabled_out);
        assert_eq!(s.out_byte, 7);
    }
}
