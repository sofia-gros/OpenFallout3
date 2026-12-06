//! ステンシルプロパティの等価判定・表示文字列・複製・読み書き。
//!
//! モード値のビット配置は読み込みトレースで確定している:
//! bit0 = 有効、bits1-3 = 失敗時動作、bits4-6 = 深度失敗時動作、
//! bits7-9 = 合格時動作、bits10-11 = 描画モード、bits12-15 = テスト関数。

/// ステンシルプロパティの保持値。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StencilFields {
    /// モードビット列（オフセット 0x18、16 ビット）
    pub mode: u16,
    /// フラグ（オフセット 0x1c）
    pub flags: u32,
    /// マスク（オフセット 0x20）
    pub mask: u32,
    /// 参照値（表示専用に保持）
    pub reference: u32,
}

/// 基底の等価判定シームが真で、モード・フラグ・マスクが全て一致すれば真。
pub fn stencil_equals(base_equal: bool, a: &StencilFields, b: &StencilFields) -> bool {
    base_equal && a.mode == b.mode && a.flags == b.flags && a.mask == b.mask
}

/// テスト関数の表示文字列。容量は名前長 + 22。
pub fn test_function_string(name: &str, test: i32) -> String {
    let label = match test {
        0 => "TEST_NEVER",
        1 => "TEST_LESS",
        2 => "TEST_EQUAL",
        3 => "TEST_LESSEQUAL",
        4 => "TEST_GREATER",
        5 => "TEST_NOTEQUAL",
        6 => "TEST_GREATEREQUAL",
        7 => "TEST_ALWAYS",
        _ => "UNKNOWN!!!",
    };
    format!("{name} = {label}")
}

/// ステンシル動作の表示文字列。容量は名前長 + 22。
pub fn stencil_action_string(name: &str, action: i32) -> String {
    let label = match action {
        0 => "ACTION_KEEP",
        1 => "ACTION_ZERO",
        2 => "ACTION_REPLACE",
        3 => "ACTION_INCREMENT",
        4 => "ACTION_DECREMENT",
        5 => "ACTION_INVERT",
        _ => "UNKNOWN!!!",
    };
    format!("{name} = {label}")
}

/// 描画モードの表示文字列。容量は名前長 + 0x16。
pub fn draw_mode_string(name: &str, draw: i32) -> String {
    let label = match draw {
        0 => "DRAW_CCW_OR_BOTH",
        1 => "DRAW_CCW",
        2 => "DRAW_CW",
        3 => "DRAW_BOTH",
        _ => "UNKNOWN!!!",
    };
    format!("{name} = {label}")
}

/// 複製時の既定値で初期化されたステンシルフィールド。
/// モード既定 0x4180、フラグ 0、マスク 0xffffffff。
pub fn stencil_clone_defaults() -> StencilFields {
    StencilFields { mode: 0x4180, flags: 0, mask: 0xffff_ffff, reference: 0 }
}

/// 複製の中核計算: 既定で作った複製先へ自フィールドを上書きする。
/// 割当と基底コピーは呼び出し側シーム（部分着地）。
pub fn stencil_clone_fields(src: &StencilFields) -> StencilFields {
    let mut dst = stencil_clone_defaults();
    dst.mode = src.mode;
    dst.flags = src.flags;
    dst.mask = src.mask;
    dst
}

/// 参照カウント付き単例スロットの差し替えで起きる参照操作。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefOp {
    /// 旧値の参照を減らす
    DecrementOld,
    /// 新値の参照を増やす
    IncrementNew,
}

/// 単例へ新しい値を設定する際の参照操作列を返す。
/// 同一値なら何もしない。旧値があれば先に減算し、代入後に新値を加算する。
pub fn singleton_replace_ops<T: PartialEq>(current: &Option<T>, new_value: &Option<T>) -> Vec<RefOp> {
    if current == new_value {
        return Vec::new();
    }
    let mut ops = Vec::new();
    if current.is_some() {
        ops.push(RefOp::DecrementOld);
    }
    if new_value.is_some() {
        ops.push(RefOp::IncrementNew);
    }
    ops
}

/// 単例の破棄: 値があれば参照を減らして空にする手順を表す。
pub fn singleton_clear_ops<T>(current: &Option<T>) -> bool {
    current.is_some()
}

/// バージョン境界 0x14010002 未満の旧形式読み込みで得た部品。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LegacyStencilParts {
    /// 有効フラグ
    pub enabled: bool,
    /// 比較（テスト関数）
    pub compare: u16,
    /// フラグ
    pub flags: u32,
    /// マスク
    pub mask: u32,
    /// 失敗時動作
    pub fail: u16,
    /// 深度失敗時動作
    pub zfail: u16,
    /// 合格時動作
    pub pass: u16,
    /// 描画モード
    pub draw: u16,
}

/// 旧形式の部品からモードを組み立てる。
/// 有効ビットを立てた後、比較・失敗・深度失敗・合格・描画を
/// それぞれのマスクで切り取って順に合成する。
pub fn assemble_legacy_mode(p: &LegacyStencilParts) -> u16 {
    let mut mode: u16 = if p.enabled { 1 } else { 0 };
    mode = (mode & 0x0fff) | (p.compare << 12);
    mode = (mode & 0xfff1) | (p.fail << 1);
    mode = (mode & 0xff8f) | (p.zfail << 4);
    mode = (mode & 0xfc7f) | (p.pass << 7);
    mode = (mode & 0xf3ff) | (p.draw << 10);
    mode
}

/// 新形式読み込み: モード・フラグ・マスクをそのまま読む前提の保持。
pub fn load_current_fields(mode: u16, flags: u32, mask: u32) -> StencilFields {
    StencilFields { mode, flags, mask, reference: 0 }
}

/// バージョンが旧形式境界未満かどうか。
pub fn is_legacy_version(version: u32) -> bool {
    version < 0x1401_0002
}

/// 保存の中核: モード 2 バイト、フラグ 4 バイト、マスク 4 バイトの順に書く。
pub fn save_fields(f: &StencilFields, out: &mut Vec<u8>) {
    out.extend_from_slice(&f.mode.to_le_bytes());
    out.extend_from_slice(&f.flags.to_le_bytes());
    out.extend_from_slice(&f.mask.to_le_bytes());
}

/// デバッグ表示文字列列の中核計算。
/// 先頭の見出し文字列は呼び出し側シーム、ここでは各項目の整形順序を担う。
pub fn debug_strings(f: &StencilFields) -> Vec<String> {
    let mode = f.mode as u32;
    vec![
        crate::b040_viewer_strings::format_bool_assignment("Enabled", (mode & 1) != 0),
        crate::b040_viewer_strings::format_u32_assignment("m_uiRef", f.reference),
        crate::b040_viewer_strings::format_u32_assignment("m_uiMask", f.mask),
        test_function_string("Test Funtion", (mode >> 12) as i32),
        stencil_action_string("Test Fail Action", ((mode >> 1) & 7) as i32),
        stencil_action_string("Depth Fail Action", ((mode >> 4) & 7) as i32),
        stencil_action_string("Test Pass Action", ((mode >> 7) & 7) as i32),
        draw_mode_string("Draw Mode", ((mode >> 10) & 3) as i32),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_literals() {
        assert_eq!(test_function_string("Test", 0), "Test = TEST_NEVER");
        assert_eq!(test_function_string("Test", 7), "Test = TEST_ALWAYS");
        assert_eq!(test_function_string("Test", 9), "Test = UNKNOWN!!!");
        assert_eq!(stencil_action_string("A", 3), "A = ACTION_INCREMENT");
        assert_eq!(stencil_action_string("A", 6), "A = UNKNOWN!!!");
        assert_eq!(draw_mode_string("D", 0), "D = DRAW_CCW_OR_BOTH");
        assert_eq!(draw_mode_string("D", 3), "D = DRAW_BOTH");
    }

    #[test]
    fn legacy_mode_assembly() {
        let p = LegacyStencilParts {
            enabled: true,
            compare: 2,
            flags: 0,
            mask: 0,
            fail: 1,
            zfail: 2,
            pass: 3,
            draw: 1,
        };
        // 1 | 2<<12 | 1<<1 | 2<<4 | 3<<7 | 1<<10 = 0x25A3
        assert_eq!(assemble_legacy_mode(&p), 0x25a3);
        let off = LegacyStencilParts { enabled: false, ..p };
        assert_eq!(assemble_legacy_mode(&off) & 1, 0);
    }

    #[test]
    fn clone_defaults_and_fields() {
        let d = stencil_clone_defaults();
        assert_eq!((d.mode, d.flags, d.mask), (0x4180, 0, 0xffff_ffff));
        let src = StencilFields { mode: 5, flags: 6, mask: 7, reference: 9 };
        let c = stencil_clone_fields(&src);
        assert_eq!((c.mode, c.flags, c.mask), (5, 6, 7));
    }

    #[test]
    fn save_layout_and_debug() {
        let f = StencilFields { mode: 0x4180, flags: 1, mask: 2, reference: 3 };
        let mut out = Vec::new();
        save_fields(&f, &mut out);
        assert_eq!(out.len(), 10);
        assert_eq!(&out[0..2], &[0x80, 0x41]);
        let s = debug_strings(&f);
        assert_eq!(s[0], "Enabled = false");
        assert_eq!(s[3], "Test Funtion = TEST_GREATER");
        assert_eq!(s[7], "Draw Mode = DRAW_CCW_OR_BOTH");
    }

    #[test]
    fn equals_and_singleton_ops() {
        let a = StencilFields::default();
        let b = StencilFields::default();
        assert!(stencil_equals(true, &a, &b));
        assert!(!stencil_equals(false, &a, &b));
        assert_eq!(singleton_replace_ops(&Some(1), &Some(1)), Vec::<RefOp>::new());
        assert_eq!(
            singleton_replace_ops(&Some(1), &Some(2)),
            vec![RefOp::DecrementOld, RefOp::IncrementNew]
        );
        assert!(singleton_clear_ops(&Some(1)));
        assert!(!singleton_clear_ops::<i32>(&None));
        assert!(is_legacy_version(0x1401_0001));
        assert!(!is_legacy_version(0x1401_0002));
    }
}
