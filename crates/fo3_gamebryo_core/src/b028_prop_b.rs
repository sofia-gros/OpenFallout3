//! B028 ドラフト: Z バッファ属性とアルファ属性 (原典トレース準拠の下書き)。
//! 検証は後段フェーズで行う。本モジュールは合格を主張しない。
//! 保留行: 固定値 9 を返すだけの行は prep 指定の保留のため実装しない。

use crate::b028_collision::StringArray;

/// フラグ語 (+0x18) の等価判定: 基底が等しい前提で、bit0 の差、
/// (語 >> 1) の bit0 の差を順に調べ、最後に低バイト差分の 0x3c ビットが
/// 全て 0 なら等しい。
pub fn flags_word_equivalent(base_equal: bool, self_word: u16, rhs_word: u16) -> bool {
    if !base_equal {
        return false;
    }
    if ((rhs_word ^ self_word) & 1) != 0 {
        return false;
    }
    let self_shift = ((self_word as u8) >> 1) & 1;
    let rhs_shift = ((rhs_word >> 1) as u8) & 1;
    if (rhs_shift ^ self_shift) & 1 != 0 {
        return false;
    }
    let diff_lo = (rhs_word ^ self_word) as u8;
    (diff_lo & 0x3c) == 0
}

/// フラグ属性の複製分岐: 複製先が既にあれば新規 (フラグ 0xf で初期化) を作り
/// 複製シームの後でフラグをコピーして返す。無ければバッファ集合生成シームを
/// 呼んで自分を返す。
pub fn flag_property_clone(has_cloned_target: bool, self_flags: u16, events: &mut Vec<String>) -> (bool, u16) {
    if has_cloned_target {
        events.push("copy_member_data".to_string());
        return (true, self_flags);
    }
    events.push("create_vertex_buffer_set".to_string());
    (false, self_flags)
}

/// 値のストリーム読み込み: 版数で分岐する。
/// 0xa000102 未満ならストリーム側フラグ & 3、以上なら実読み。
/// 0x4010005 以上 0x14010002 未満なら追加読みし、
/// value = (value & 0xffc3) | (追加値 * 4) とする。
pub fn read_flag_value(format_version: u32, stream_flags: u16, read_value: u16, extra_value: u32) -> u16 {
    let mut value = if format_version < 0xa000102 {
        stream_flags & 3
    } else {
        read_value
    };
    if format_version >= 0x4010005 && format_version < 0x14010002 {
        value = ((value & 0xffc3) as u32 | extra_value.wrapping_mul(4)) as u16;
    }
    value
}

/// テスト関数の名称表。
pub const TEST_FUNCTION_NAMES: [&str; 8] = [
    "TEST_ALWAYS", "TEST_LESS", "TEST_EQUAL", "TEST_LESSEQUAL",
    "TEST_GREATER", "TEST_NOTEQUAL", "TEST_GREATEREQUAL", "TEST_NEVER",
];

/// レンダーステート表示文字列: 基底追加、型名、m_bZTest、m_bZWrite、
/// Test Function (名称表引き) の順に追加する。
pub fn append_render_state_strings(
    type_name: &str,
    z_test: bool,
    z_write: bool,
    test_func: usize,
    strings: &mut StringArray,
    events: &mut Vec<String>,
) {
    events.push("base_append".to_string());
    strings.add(type_name.to_string());
    strings.add(format!("m_bZTest = {}", z_test));
    strings.add(format!("m_bZWrite = {}", z_write));
    strings.add(format!("Test Function = {}", TEST_FUNCTION_NAMES[test_func]));
}

/// アルファ属性の初期化状態。
#[derive(Clone, Debug, Default)]
pub struct AlphaPropertyInit {
    /// フィールド +0x18。
    pub m_18: u32,
    /// フィールド +0x1c。
    pub m_1c: u32,
    /// フィールド +0x20。
    pub m_20: u32,
    /// フィールド +0x24。
    pub m_24: i32,
    /// フィールド +0x30 (グローバル定数トークン)。
    pub m_30: u32,
    /// フィールド +0x34 (グローバル定数トークン)。
    pub m_34: u32,
    /// フィールド +0x38。
    pub m_38: i32,
    /// フィールド +0x3c。
    pub m_3c: i32,
    /// バイト +0x40。
    pub m_40: u8,
    /// バイト +0x41。
    pub m_41: u8,
    /// バイト +0x42。
    pub m_42: u8,
    /// バイト +0x43。
    pub m_43: u8,
    /// フィールド +0x44。
    pub m_44: i32,
}

impl AlphaPropertyInit {
    /// 初期化: 基底初期化シームの後、6, 3, 2 を順に代入し、+0x24 へ 0、
    /// 補助初期化シームの後、定数トークン 2 つ、0, 0、バイト 1, 1, 0, 0、
    /// 最後に 0 を代入する。
    pub fn initialize(global_token: u32, events: &mut Vec<String>) -> Self {
        events.push("base_init".to_string());
        let mut s = Self { m_18: 6, m_1c: 3, m_20: 2, m_24: 0, ..Default::default() };
        events.push("aux_init".to_string());
        s.m_30 = global_token;
        s.m_34 = global_token;
        s.m_38 = 0;
        s.m_3c = 0;
        s.m_40 = 1;
        s.m_41 = 1;
        s.m_42 = 0;
        s.m_43 = 0;
        s.m_44 = 0;
        s
    }
}

/// アルファ属性コンストラクタの結果: 2 フラグは 0、有効フラグは 1。
#[derive(Clone, Debug)]
pub struct AlphaPropertyCtor {
    /// フラグ 1。
    pub flag1: u8,
    /// フラグ 2。
    pub flag2: u8,
    /// 有効フラグ。
    pub enabled: u8,
}

impl Default for AlphaPropertyCtor {
    fn default() -> Self {
        Self { flag1: 0, flag2: 0, enabled: 1 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_equivalent_cases() {
        assert!(flags_word_equivalent(true, 0x00, 0x00));
        assert!(!flags_word_equivalent(false, 0x00, 0x00));
        assert!(!flags_word_equivalent(true, 0x00, 0x01));
        assert!(!flags_word_equivalent(true, 0x00, 0x02));
        assert!(!flags_word_equivalent(true, 0x00, 0x04));
        assert!(flags_word_equivalent(true, 0x00, 0x40));
    }

    #[test]
    fn read_flag_value_branches() {
        assert_eq!(read_flag_value(0x0a000101, 0b111, 0, 0), 3);
        // 0x0a000102 は追加読み区間内: (0x55 & 0xffc3) | (0*4) = 0x41
        assert_eq!(read_flag_value(0x0a000102, 0, 0x55, 0), 0x41);
        // (0x55 & 0xffc3) | (2*4) = 0x41 | 0x08 = 0x49
        assert_eq!(read_flag_value(0x0a000102, 0, 0x55, 2), 0x49);
        assert_eq!(read_flag_value(0x14010002, 0, 0x55, 2), 0x55);
    }

    #[test]
    fn render_state_strings() {
        let mut s = StringArray { items: vec![], capacity: 8, grow_by: 2 };
        let mut ev = vec![];
        append_render_state_strings("ZBuf", true, false, 1, &mut s, &mut ev);
        assert_eq!(s.items[3], "Test Function = TEST_LESS");
    }

    #[test]
    fn alpha_init_values() {
        let mut ev = vec![];
        let a = AlphaPropertyInit::initialize(77, &mut ev);
        assert_eq!((a.m_18, a.m_1c, a.m_20, a.m_40, a.m_41), (6, 3, 2, 1, 1));
        assert_eq!((a.m_30, a.m_34), (77, 77));
        assert_eq!(ev, vec!["base_init", "aux_init"]);
    }
}
