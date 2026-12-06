//! アルファプロパティの状態・比較・名前整形・複製・保存。
//!
//! フラグ語のビットフィールドからブレンド関数とテスト条件を取り出し、
//! 閲覧用文字列の整形や大域デフォルトの保持を行う。

/// アルファプロパティの状態。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AlphaPropertyState {
    /// オブジェクトフラグ（ビットフィールドで各種モードを保持）
    pub object_flags: u32,
    /// プロパティフラグ語（オフセット 0x18）
    pub flags_word: u16,
    /// アルファテストの参照値（オフセット 0x1a）
    pub alpha_threshold: u8,
    /// 保存時のモードバイト
    pub mode: u8,
    /// 追加フィールド A（生成時に 0）
    pub extra_a: i32,
    /// 追加フィールド B（生成時に -1）
    pub extra_b: i32,
    /// 複製可否を決める語（オフセット 0x0c、0 でなければ複製を作る）
    pub clone_blocker: u32,
}

impl Default for AlphaPropertyState {
    fn default() -> Self {
        Self {
            object_flags: 0,
            flags_word: 0,
            alpha_threshold: 0,
            mode: 0,
            extra_a: 0,
            extra_b: 0,
            clone_blocker: 0,
        }
    }
}

impl AlphaPropertyState {
    /// アルファブレンディング有効か（フラグ bit0）。
    pub fn alpha_blending(&self) -> bool {
        self.object_flags & 1 != 0
    }

    /// 送信元ブレンド関数（フラグ bits1-4）。
    pub fn src_blend(&self) -> i32 {
        ((self.object_flags & 0x1e) >> 1) as i32
    }

    /// 送信先ブレンド関数（フラグ bits5-8）。
    pub fn dest_blend(&self) -> i32 {
        ((self.object_flags & 0x1e0) >> 5) as i32
    }

    /// アルファテスト有効か（フラグ bit9）。
    pub fn alpha_testing(&self) -> bool {
        ((self.object_flags >> 9) & 1) != 0
    }

    /// テストモード（フラグ bits10-12）。
    pub fn test_mode(&self) -> i32 {
        ((self.object_flags & 0x1c00) >> 10) as i32
    }

    /// テスト参照値。
    pub fn test_ref(&self) -> u32 {
        self.alpha_threshold as u32
    }

    /// ソーター無効か（フラグ bit13）。
    pub fn no_sorter(&self) -> bool {
        ((self.object_flags >> 13) & 1) != 0
    }
}

/// 等価比較。基底の等価シーム (`base_equal`) が偽なら即座に偽。
/// フラグはマスク 0x1 / 0x1e / 0x1e0 / bit9 / 0x1c00 / bit13 の
/// 部分だけを比べ、最後にしきい値を比べる。
pub fn alpha_property_is_equal(
    a: &AlphaPropertyState,
    b: &AlphaPropertyState,
    base_equal: bool,
) -> bool {
    base_equal
        && ((a.object_flags & 1) as u8) == ((b.object_flags & 1) as u8)
        && (a.object_flags & 0x1e) == (b.object_flags & 0x1e)
        && (a.object_flags & 0x1e0) == (b.object_flags & 0x1e0)
        && ((a.object_flags >> 9) & 1) as u8 == ((b.object_flags >> 9) & 1) as u8
        && (a.object_flags & 0x1c00) == (b.object_flags & 0x1c00)
        && a.alpha_threshold == b.alpha_threshold
        && ((a.object_flags >> 13) & 1) as u8 == ((b.object_flags >> 13) & 1) as u8
}

/// ブレンド関数の名前文字列を「接頭辞 = 名前」の形で作る。
/// 割当てサイズは接頭辞の長さ + 0x16。未知の添字は UNKNOWN!!!。
pub fn alpha_blend_func_name(prefix: &str, func_index: i32) -> String {
    let name = match func_index {
        0 => "ALPHA_ONE",
        1 => "ALPHA_ZERO",
        2 => "ALPHA_SRCCOLOR",
        3 => "ALPHA_INVSRCCOLOR",
        4 => "ALPHA_DESTCOLOR",
        5 => "ALPHA_INVDESTCOLOR",
        6 => "ALPHA_SRCALPHA",
        7 => "ALPHA_INVSRCALPHA",
        8 => "ALPHA_DESTALPHA",
        9 => "ALPHA_INVDESTALPHA",
        10 => "ALPHA_SRCALPHASAT",
        _ => "UNKNOWN!!!",
    };
    format!("{} = {}", prefix, name)
}

/// テスト条件の名前文字列を「名前 = 条件名」の形で作る。
/// 割当てサイズは名前の長さ + 0x16。未知の値は UNKNOWN!!!。
pub fn format_test_condition(name: &str, test: i32) -> String {
    let cond = match test {
        0 => "TEST_ALWAYS",
        1 => "TEST_LESS",
        2 => "TEST_EQUAL",
        3 => "TEST_LESSEQUAL",
        4 => "TEST_GREATER",
        5 => "TEST_NOTEQUAL",
        6 => "TEST_GREATEREQUAL",
        7 => "TEST_NEVER",
        _ => "UNKNOWN!!!",
    };
    format!("{} = {}", name, cond)
}

/// 複製の結果。
pub enum AlphaClone {
    /// その場で構築し直す経路（呼び出し側シームで処理する）
    InPlace,
    /// 新規に作られた複製
    New(Box<AlphaPropertyState>),
}

/// アルファプロパティの複製。
///
/// 複製可否の語が 0 で大域フラグも 0 ならその場経路を返す。
/// そうでなければ既定値（フラグ語 0xec、しきい値 0）で作り、
/// 基底複写シームを経た後で自前のフラグ語としきい値を写す。
pub fn clone_alpha_property(
    state: &AlphaPropertyState,
    global_clone_flag: u32,
    arg: i32,
    base_copy: &mut dyn FnMut(&AlphaPropertyState, i32) -> AlphaPropertyState,
) -> AlphaClone {
    if state.clone_blocker == 0 && global_clone_flag == 0 {
        return AlphaClone::InPlace;
    }
    let mut created = AlphaPropertyState {
        flags_word: 0xec,
        alpha_threshold: 0,
        ..Default::default()
    };
    created = base_copy(&created, arg);
    created.flags_word = state.flags_word;
    created.alpha_threshold = state.alpha_threshold;
    AlphaClone::New(Box::new(created))
}

/// 生成ファクトリ。既定フラグ 0x4180、追加フィールドは 0 と -1。
pub fn create_alpha_property() -> AlphaPropertyState {
    AlphaPropertyState {
        object_flags: 0x4180,
        extra_a: 0,
        extra_b: -1,
        ..Default::default()
    }
}

/// 大域デフォルトのアルファプロパティ（フラグ語 0xec、しきい値 0）。
pub fn create_default_alpha_property() -> AlphaPropertyState {
    AlphaPropertyState {
        flags_word: 0xec,
        alpha_threshold: 0,
        ..Default::default()
    }
}

/// 大域デフォルトの保持者。参照カウントは所有権シームとして数値で表す。
#[derive(Default)]
pub struct DefaultAlphaProperty {
    /// 現在のデフォルト（なし = 未生成）
    pub current: Option<Box<AlphaPropertyState>>,
    /// 参照カウント
    pub ref_count: u32,
}

impl DefaultAlphaProperty {
    /// デフォルトを生成して差し替える。旧デフォルトは先に手放される。
    pub fn install_default(&mut self) {
        let new = create_default_alpha_property();
        if self.current.is_some() {
            self.ref_count = self.ref_count.saturating_sub(1);
        }
        self.current = Some(Box::new(new));
        self.ref_count += 1;
    }

    /// デフォルトを解放する。
    pub fn release_default(&mut self) {
        if self.current.is_some() {
            self.ref_count = self.ref_count.saturating_sub(1);
            self.current = None;
        }
    }
}

/// バイナリ保存。基底保存は呼び出し側シームに置く。
/// フラグ語 (u16) とモードバイトを書く。
pub fn save_alpha_property(state: &AlphaPropertyState, out: &mut Vec<u8>) {
    out.extend_from_slice(&state.flags_word.to_le_bytes());
    out.push(state.mode);
}

/// 閲覧用文字列。基底項目は呼び出し側シームで先に追加される。
pub fn alpha_viewer_strings(state: &AlphaPropertyState) -> Vec<String> {
    vec![
        "NiAlphaProperty".to_string(),
        format!("m_bAlpha = {}", state.alpha_blending()),
        alpha_blend_func_name("m_eSrcBlend", state.src_blend()),
        alpha_blend_func_name("m_eDestBlend", state.dest_blend()),
        format!("m_bAlphaTest = {}", state.alpha_testing()),
        format_test_condition("m_eTestMode", state.test_mode()),
        format!("m_ucTestRef = {}", state.test_ref()),
        format!("m_bNoSorter = {}", state.no_sorter()),
    ]
}

/// 静的データ管理の派生オブジェクト生成。
///
/// 割当てが成功すれば保持あり、失敗すれば保持なし。
/// どちらの場合も初期化フラグは偽になる。
pub struct SdmDerivedSlot {
    /// オブジェクトを保持しているか
    pub present: bool,
    /// 初期化フラグ
    pub flag: bool,
}

/// 静的データ管理の派生オブジェクトを作る。
pub fn create_sdm_derived(allocation_succeeds: bool) -> SdmDerivedSlot {
    if allocation_succeeds {
        SdmDerivedSlot {
            present: true,
            flag: false,
        }
    } else {
        SdmDerivedSlot {
            present: false,
            flag: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blend_names() {
        assert_eq!(
            alpha_blend_func_name("m_eSrcBlend", 6),
            "m_eSrcBlend = ALPHA_SRCALPHA"
        );
        assert_eq!(alpha_blend_func_name("x", 99), "x = UNKNOWN!!!");
        assert_eq!(format_test_condition("m", 3), "m = TEST_LESSEQUAL");
    }

    #[test]
    fn equality_uses_masks() {
        let mut a = AlphaPropertyState::default();
        a.object_flags = 0x4180;
        a.alpha_threshold = 4;
        let mut b = a;
        assert!(alpha_property_is_equal(&a, &b, true));
        // マスク外のビット (bit14) は比較に影響しない
        b.object_flags |= 1 << 14;
        assert!(alpha_property_is_equal(&a, &b, true));
        b.alpha_threshold = 5;
        assert!(!alpha_property_is_equal(&a, &b, true));
        assert!(!alpha_property_is_equal(&a, &b, false));
    }

    #[test]
    fn accessors_decode_fields() {
        let mut s = AlphaPropertyState::default();
        // src=6 (bits1-4), dest=9 (bits5-8), test mode=5 (bits10-12), bit13
        s.object_flags = (6 << 1) | (9 << 5) | (5 << 10) | (1 << 13) | 1;
        assert!(s.alpha_blending());
        assert_eq!(s.src_blend(), 6);
        assert_eq!(s.dest_blend(), 9);
        assert_eq!(s.test_mode(), 5);
        assert!(s.no_sorter());
    }

    #[test]
    fn factory_defaults() {
        let s = create_alpha_property();
        assert_eq!(s.object_flags, 0x4180);
        assert_eq!(s.extra_b, -1);
        let d = create_default_alpha_property();
        assert_eq!(d.flags_word, 0xec);
    }

    #[test]
    fn clone_paths() {
        let mut state = AlphaPropertyState::default();
        state.flags_word = 0x12;
        state.alpha_threshold = 3;
        let mut copy = |s: &AlphaPropertyState, _: i32| *s;
        match clone_alpha_property(&state, 0, 0, &mut copy) {
            AlphaClone::InPlace => {}
            _ => panic!("その場経路のはず"),
        }
        state.clone_blocker = 1;
        match clone_alpha_property(&state, 0, 0, &mut copy) {
            AlphaClone::New(n) => {
                assert_eq!(n.flags_word, 0x12);
                assert_eq!(n.alpha_threshold, 3);
            }
            _ => panic!("新規経路のはず"),
        }
    }

    #[test]
    fn default_holder_install_release() {
        let mut holder = DefaultAlphaProperty::default();
        holder.install_default();
        assert!(holder.current.is_some());
        assert_eq!(holder.ref_count, 1);
        holder.release_default();
        assert!(holder.current.is_none());
    }

    #[test]
    fn save_layout() {
        let mut s = AlphaPropertyState::default();
        s.flags_word = 0xec;
        s.mode = 2;
        let mut out = Vec::new();
        save_alpha_property(&s, &mut out);
        assert_eq!(out, vec![0xec, 0x00, 0x02]);
    }
}
