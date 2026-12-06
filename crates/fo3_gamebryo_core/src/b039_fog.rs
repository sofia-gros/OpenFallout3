//! フォグプロパティの状態・比較・複製・読み込みと、
//! プロパティ基底の読み込み時のフラグ変換。
//!
//! 旧バージョンのストリームではフラグが旧形式で格納されており、
//! バージョンゲートに応じてビットの並べ替えが行われる。

/// フォグ関数の名前文字列を「接頭辞 = 名前」の形で作る。
/// 割当てサイズは接頭辞の長さ + 20。原典に既定分岐はなく、
/// 0..=2 以外の値は未書き込み（未定義）であるため空文字列を返す。
pub fn format_fog_function(prefix: &str, func: i32) -> String {
    let name = match func {
        0 => "FOG_Z_LINEAR",
        1 => "FOG_RANGE_SQ",
        2 => "FOG_VERTEX_ALPHA",
        _ => return String::new(),
    };
    format!("{} = {}", prefix, name)
}

/// フォグプロパティの状態。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FogPropertyState {
    /// オブジェクトフラグ
    pub object_flags: u32,
    /// プロパティフラグ語（オフセット 0x18）
    pub flags_word: u16,
    /// フォグ深度（オフセット 0x1c）
    pub fog_depth: f32,
    /// フォグ色（オフセット 0x20、黒が既定）
    pub fog_tint: [f32; 3],
    /// 複製可否を決める語（オフセット 0x0c、0 でなければ複製を作る）
    pub clone_blocker: u32,
}

impl Default for FogPropertyState {
    fn default() -> Self {
        Self::new()
    }
}

impl FogPropertyState {
    /// コンストラクタ。フラグ 0、深度 1.0、色は黒。
    pub fn new() -> Self {
        Self {
            object_flags: 0,
            flags_word: 0,
            fog_depth: 1.0,
            fog_tint: [0.0, 0.0, 0.0],
            clone_blocker: 0,
        }
    }

    /// フォグ有効か（フラグ語 bit0）。
    pub fn fog_enabled(&self) -> bool {
        self.flags_word & 1 != 0
    }

    /// フォグ関数（フラグ語 bits1-2）。
    pub fn fog_function(&self) -> i32 {
        ((self.flags_word >> 1) & 3) as i32
    }
}

/// 生成ファクトリ。コンストラクタと同じ既定値で作る。
pub fn create_fog_property() -> FogPropertyState {
    FogPropertyState::new()
}

/// 複製の結果。
pub enum FogClone {
    /// その場で構築し直す経路（呼び出し側シームで処理する）
    InPlace,
    /// 新規に作られた複製
    New(Box<FogPropertyState>),
}

/// フォグプロパティの複製。
///
/// 複製可否の語が 0 でなければ、コンストラクタ既定値で新規に作り、
/// 基底複写シームを経た後でフラグ語・深度・色を自前から写す。
/// 0 ならその場経路を返す。
pub fn clone_fog_property(
    state: &FogPropertyState,
    arg: i32,
    base_copy: &mut dyn FnMut(&FogPropertyState, i32) -> FogPropertyState,
) -> FogClone {
    if state.clone_blocker != 0 {
        let mut created = FogPropertyState::new();
        created = base_copy(&created, arg);
        created.object_flags = state.flags_word as u32;
        created.fog_depth = state.fog_depth;
        created.fog_tint = state.fog_tint;
        FogClone::New(Box::new(created))
    } else {
        FogClone::InPlace
    }
}

/// 等価比較。基底の等価シーム (`base_equal`) が偽なら即座に偽。
/// フラグ語の最下位バイト同士で bit0 と bits1-2 の差がなく、
/// 深度が一致し、色比較シームが「異なる」を返した場合に真になる
/// （色比較は原典で否定形で使われる）。
pub fn fog_property_is_equal(
    a: &FogPropertyState,
    b: &FogPropertyState,
    base_equal: bool,
    color_differs: &dyn Fn(&[f32; 3], &[f32; 3]) -> bool,
) -> bool {
    if base_equal {
        let own = (a.flags_word & 0xff) as u8;
        let other = (b.flags_word & 0xff) as u8;
        if (own ^ other) & 1 == 0 {
            if a.fog_depth == b.fog_depth {
                if (own ^ other) & 6 == 0 {
                    if color_differs(&a.fog_tint, &b.fog_tint) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// 大域デフォルトのフォグプロパティ保持者。
#[derive(Default)]
pub struct DefaultFogProperty {
    /// 現在のデフォルト（なし = 未生成）
    pub current: Option<Box<FogPropertyState>>,
    /// 参照カウント
    pub ref_count: u32,
}

impl DefaultFogProperty {
    /// デフォルトを生成して差し替える。
    pub fn install_default(&mut self) {
        let new = FogPropertyState::new();
        if self.current.is_some() {
            self.ref_count = self.ref_count.saturating_sub(1);
        }
        self.current = Some(Box::new(new));
        self.ref_count += 1;
    }

    /// デフォルトを解放する。解放時に参照が尽きたら破棄シームが呼ばれる想定で、
    /// ここでは保持を外すところまでを行う。
    pub fn release_default(&mut self) {
        if self.current.is_some() {
            self.ref_count = self.ref_count.saturating_sub(1);
            self.current = None;
        }
    }
}

/// プロパティ基底読み込みの結果。
pub struct PropertyLoadOutcome {
    /// 変換後のフラグ語
    pub flags: u16,
    /// 追加で読まれた 4 バイト値
    pub extra: u32,
}

/// プロパティ基底の読み込み時のフラグ変換。
///
/// バージョンが 0x0a000102 未満なら旧形式フラグ (`legacy_raw`) を使い、
/// さらに 0x05000016 未満なら bit1 を有効ビット、bits3-4 を関数として
/// 並べ替える（関数は flags & 0xfff9 | func*2 の形で合成する）。
/// 中間バージョンでは下位 3 ビットだけを取る。
/// それ以外はストリームから読んだフラグ語をそのまま使う。
/// 追加の 4 バイト値は常時読み取られる。
pub fn load_property_flags(
    stream_version: u32,
    legacy_raw: u32,
    streamed_flags: u16,
    streamed_extra: u32,
) -> PropertyLoadOutcome {
    let flags = if stream_version < 0x0a00_0102 {
        if stream_version < 0x0500_0016 {
            let bit = (legacy_raw >> 1) & 1;
            let func = (legacy_raw >> 3) & 3;
            let base: u16 = if bit != 0 { 1 } else { 0 };
            (base & 0xfff9) | ((func as u16) * 2)
        } else {
            (legacy_raw & 7) as u16
        }
    } else {
        streamed_flags
    };
    PropertyLoadOutcome {
        flags,
        extra: streamed_extra,
    }
}

impl FogPropertyState {
    /// バイナリ読み込み。基底読み込み（フラグ変換含む）は
    /// `load_property_flags` シームとして呼び出し側で先に行われる。
    /// フラグ語 (u16)、深度 (f32)、色 (f32×3) の順に読む。
    pub fn load_binary(&mut self, cursor: &mut crate::b039_blend_io::BlendStreamCursor) {
        let lo = cursor.read_u8() as u16;
        let hi = cursor.read_u8() as u16;
        self.flags_word = lo | (hi << 8);
        self.fog_depth = cursor.read_f32();
        self.fog_tint = [
            cursor.read_f32(),
            cursor.read_f32(),
            cursor.read_f32(),
        ];
    }

    /// 閲覧用文字列。基底項目は呼び出し側シームで先に追加される。
    pub fn viewer_strings(&self) -> Vec<String> {
        vec![
            "NiFogProperty".to_string(),
            format!("Enable = {}", self.fog_enabled()),
            format!("Depth = {}", self.fog_depth),
            format_fog_function("Function", self.fog_function()),
            format!(
                "Color = ({}, {}, {})",
                self.fog_tint[0], self.fog_tint[1], self.fog_tint[2]
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fog_names() {
        assert_eq!(format_fog_function("Function", 1), "Function = FOG_RANGE_SQ");
        assert_eq!(format_fog_function("Function", 9), "");
    }

    #[test]
    fn ctor_defaults() {
        let s = FogPropertyState::new();
        assert_eq!(s.fog_depth, 1.0);
        assert_eq!(s.fog_tint, [0.0, 0.0, 0.0]);
        assert_eq!(s.object_flags, 0);
    }

    #[test]
    fn legacy_flag_remap() {
        // raw: bit1=1, func(bits3-4)=2 → flags = 1 | (2*2) = 5
        let raw = (1 << 1) | (2 << 3);
        let out = load_property_flags(0x0400_0000, raw, 0xffff, 42);
        assert_eq!(out.flags, 5);
        assert_eq!(out.extra, 42);
        // 中間バージョン: 下位 3 ビット
        let out = load_property_flags(0x0600_0000, 0b1101, 0xffff, 0);
        assert_eq!(out.flags, 0b101);
        // 現行バージョン: ストリーム値そのまま
        let out = load_property_flags(0x0a00_0102, 0, 0x1234, 0);
        assert_eq!(out.flags, 0x1234);
    }

    #[test]
    fn fog_equality_follows_negated_color_compare() {
        let a = FogPropertyState::new();
        let b = FogPropertyState::new();
        assert!(fog_property_is_equal(&a, &b, true, &|_, _| true));
        assert!(!fog_property_is_equal(&a, &b, true, &|_, _| false));
        let mut c = FogPropertyState::new();
        c.fog_depth = 2.0;
        assert!(!fog_property_is_equal(&a, &c, true, &|_, _| true));
    }

    #[test]
    fn fog_load_binary_layout() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&0x0005u16.to_le_bytes());
        bytes.extend_from_slice(&0.5f32.to_le_bytes());
        bytes.extend_from_slice(&1.0f32.to_le_bytes());
        bytes.extend_from_slice(&0.5f32.to_le_bytes());
        bytes.extend_from_slice(&0.25f32.to_le_bytes());
        let mut cursor = crate::b039_blend_io::BlendStreamCursor::new(&bytes);
        let mut s = FogPropertyState::new();
        s.load_binary(&mut cursor);
        assert_eq!(s.flags_word, 5);
        assert_eq!(s.fog_depth, 0.5);
        assert_eq!(s.fog_tint, [1.0, 0.5, 0.25]);
        assert!(s.fog_enabled());
        assert_eq!(s.fog_function(), 2);
    }

    #[test]
    fn fog_clone_paths() {
        let mut state = FogPropertyState::new();
        state.fog_depth = 3.0;
        let mut copy = |s: &FogPropertyState, _: i32| *s;
        match clone_fog_property(&state, 0, &mut copy) {
            FogClone::InPlace => {}
            _ => panic!("その場経路のはず"),
        }
        state.clone_blocker = 2;
        match clone_fog_property(&state, 0, &mut copy) {
            FogClone::New(n) => assert_eq!(n.fog_depth, 3.0),
            _ => panic!("新規経路のはず"),
        }
    }
}
