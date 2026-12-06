//! B028 ドラフト: カリング属性と頂点カラー属性 (原典トレース準拠の下書き)。
//! 検証は後段フェーズで行う。本モジュールは合格を主張しない。

use crate::b028_collision::StringArray;

/// 参照カウント付きグローバルのモデル。
#[derive(Clone, Debug, Default)]
pub struct RefGlobal {
    /// 現在のトークン (None は空)。
    pub token: Option<u32>,
    /// 参照カウント。
    pub ref_count: i32,
}

/// 単体生成: 確保できれば生成物のトークンをグローバルへ、できなければ 0 を入れる。
pub fn create_culling_singleton(alloc_ok: bool, global: &mut Option<u32>, events: &mut Vec<String>) {
    if alloc_ok {
        events.push("construct_singleton".to_string());
        *global = Some(1);
    } else {
        *global = None;
    }
}

/// グローバル解放: 非空なら参照カウントを減らし、0 になれば破棄し、最後に空にする。
pub fn release_ref_global(global: &mut RefGlobal, events: &mut Vec<String>) {
    if let Some(tok) = global.token {
        global.ref_count -= 1;
        if global.ref_count == 0 {
            events.push(format!("destroy:{}", tok));
        }
        global.token = None;
    }
}

/// カリング属性のコンストラクタ状態: 3 フィールドは 0、内部配列は
/// length=4, capacity=4, allocated=0, size=0, data は 16 バイト確保。
#[derive(Clone, Debug)]
pub struct CullingPropertyState {
    /// フィールド 0x58。
    pub unk58: u8,
    /// フィールド 0x59。
    pub unk59: u8,
    /// フィールド 0x5c。
    pub unk5c: u32,
    /// 内部配列の length。
    pub array_length: usize,
    /// 内部配列の capacity。
    pub array_capacity: usize,
    /// 内部配列の allocated。
    pub array_allocated: usize,
    /// 内部配列の size。
    pub array_size: usize,
    /// 内部配列データの確保バイト数。
    pub array_data_bytes: usize,
    /// 属性フラグ。
    pub flags: u16,
}

impl Default for CullingPropertyState {
    fn default() -> Self {
        Self {
            unk58: 0, unk59: 0, unk5c: 0,
            array_length: 4, array_capacity: 4, array_allocated: 0, array_size: 0,
            array_data_bytes: 16, flags: 0,
        }
    }
}

impl CullingPropertyState {
    /// 表示文字列: 基底の後、型名と "bCulled" (フラグ bit0) を追加する。
    pub fn add_viewer_strings(&self, type_name: &str, strings: &mut StringArray, events: &mut Vec<String>) {
        events.push("base_viewer_strings".to_string());
        strings.add(type_name.to_string());
        strings.add(format!("bCulled = {}", (self.flags & 1) != 0));
    }

    /// 複製: 確保できれば基底初期化しフラグ bit0 を落として型トークンを付け、
    /// 複製シームの後でフラグ全体をコピーする。確保失敗時は None。
    pub fn clone_property(&self, alloc_ok: bool, events: &mut Vec<String>) -> Option<CullingPropertyState> {
        if !alloc_ok {
            return None;
        }
        let mut p = CullingPropertyState::default();
        p.flags = self.flags & 0xfffe;
        events.push("clone_seam".to_string());
        p.flags = self.flags;
        Some(p)
    }

    /// バイナリ読み込み: 基底読み込みの後、2 バイトのフラグを読む。
    pub fn load_binary(&mut self, read_value: u16, events: &mut Vec<String>) {
        events.push("base_load_binary".to_string());
        self.flags = read_value;
    }
}

/// 属性生成 (自由関数版): 確保できれば基底初期化し、+0x18 の語の bit0 を落とし、
/// 型トークンを付けて返す。失敗時は None。
pub fn create_property_free(alloc_ok: bool) -> Option<u16> {
    if alloc_ok {
        Some(0u16 & 0xfffe)
    } else {
        None
    }
}

/// 頂点カラー属性のフラグモデル。
#[derive(Clone, Debug, Default)]
pub struct VertexColorProperty {
    /// オブジェクトフラグ。
    pub object_flags: u32,
    /// フラグ語 (+0x18)。
    pub flags_word: u16,
    /// バイト +0x1a。
    pub byte_1a: u8,
    /// フィールド +0x0c。
    pub field_0c: u32,
    /// フィールド +0x18 (複製時のコピー元)。
    pub field_18: u32,
}

impl VertexColorProperty {
    /// 生成: 型トークンを付け、+0x18 の語へ 0xec、+0x1a へ 0 を書く。
    pub fn create(alloc_ok: bool) -> Option<Self> {
        if !alloc_ok {
            return None;
        }
        Some(Self { object_flags: 0, flags_word: 0xec, byte_1a: 0, field_0c: 0, field_18: 0 })
    }

    /// 等価判定: 基底が等しく、フラグの 0x30 ビットと 8 ビットが一致すれば true。
    pub fn is_equal(&self, base_equal: bool, other_flags: u32) -> bool {
        if base_equal
            && (other_flags & 0x30) == (self.object_flags & 0x30)
            && (other_flags & 8) == (self.object_flags & 8)
        {
            return true;
        }
        false
    }

    /// 複製分岐: フィールド +0x0c が非 0 なら新規ノード (内部値 8 で初期化) を作り
    /// 複製シームの後に +0x18 を自値で上書きして返す。0 ならバッファ集合生成シームを
    /// 呼んで自分を返す。
    pub fn clone_or_self(&self, arg: u32, events: &mut Vec<String>) -> (bool, u32) {
        if self.field_0c != 0 {
            events.push(format!("copy_member_data:{}", arg));
            return (true, self.field_18);
        }
        events.push(format!("create_vertex_buffer_set:{}", arg));
        (false, self.field_18)
    }

    /// ストリーム読み込み: 基底読み込みの後、版数で分岐する。
    /// 0xa000102 未満ならストリーム側フラグの低 3 ビット、以上なら実読み。
    /// 0x14010002 未満なら追加で 2 回読み、SetBits (0x30 へ shift 4、0x08 へ shift 3) を適用。
    pub fn read_from_stream(&mut self, format_version: u32, stream_flags: u16, read1: u16, read2: u32, read3: u8, events: &mut Vec<String>) {
        events.push("base_read".to_string());
        if format_version < 0xa000102 {
            self.flags_word = stream_flags & 7;
        } else {
            self.flags_word = read1;
        }
        if format_version < 0x14010002 {
            self.flags_word = set_bits(self.flags_word, read2, 0x30, 4);
            self.flags_word = set_bits(self.flags_word, read3 as u32, 0x08, 3);
        }
    }

    /// 表示文字列: 基底追加の後、型名、Source Mode 文字列、Lighting Mode 文字列を
    /// それぞれ追加 (容量不足時は拡張) する。モードはフラグから抽出する。
    pub fn append_viewer_strings(&self, type_name: &str, strings: &mut StringArray, events: &mut Vec<String>) {
        events.push("base_append".to_string());
        strings.add(type_name.to_string());
        let source_mode = ((self.object_flags >> 4) & 3) as i32;
        strings.add(build_source_string("Source Mode", source_mode));
        let lighting_mode = (self.object_flags >> 3) & 1;
        strings.add(build_lighting_string("Lighting Mode", lighting_mode));
    }
}

/// SetBits: (f & ~mask) | (v << shift) を u16 で行う。
pub fn set_bits(f: u16, v: u32, mask: u16, shift: u32) -> u16 {
    ((f & !mask) as u32 | (v << shift)) as u16 & 0xffff
}

/// Source Mode 文字列: 確保長は接頭辞長 + 0x1a。モードで分岐する。
pub fn build_source_string(prefix: &str, mode: i32) -> String {
    match mode {
        0 => format!("{} = SOURCE_IGNORE", prefix),
        1 => format!("{} = SOURCE_EMISSIVE", prefix),
        2 => format!("{} = SOURCE_AMB_DIFF", prefix),
        _ => format!("{} = UNKNOWN!!!", prefix),
    }
}

/// Source Mode 文字列の確保長。
pub fn source_string_buffer_len(prefix: &str) -> usize {
    prefix.len() + 0x1a
}

/// Lighting Mode 文字列: 確保長は名前長 + 0x1a。値で分岐する。
pub fn build_lighting_string(name: &str, value: u32) -> String {
    match value {
        0 => format!("{} = LIGHTING_E", name),
        1 => format!("{} = LIGHTING_E_A_D", name),
        _ => format!("{} = UNKNOWN!!!", name),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn culling_ctor_state() {
        let s = CullingPropertyState::default();
        assert_eq!((s.array_length, s.array_capacity, s.array_allocated, s.array_size, s.array_data_bytes), (4, 4, 0, 0, 16));
    }

    #[test]
    fn source_strings() {
        assert_eq!(build_source_string("Source Mode", 1), "Source Mode = SOURCE_EMISSIVE");
        assert_eq!(build_source_string("Source Mode", 7), "Source Mode = UNKNOWN!!!");
        assert_eq!(source_string_buffer_len("Source Mode"), 11 + 0x1a);
        assert_eq!(build_lighting_string("Lighting Mode", 1), "Lighting Mode = LIGHTING_E_A_D");
        assert_eq!(build_lighting_string("Lighting Mode", 5), "Lighting Mode = UNKNOWN!!!");
    }

    #[test]
    fn vertex_color_equal_bits() {
        let p = VertexColorProperty { object_flags: 0x38, ..Default::default() };
        assert!(p.is_equal(true, 0x38));
        assert!(!p.is_equal(true, 0x08));
        assert!(!p.is_equal(false, 0x38));
    }

    #[test]
    fn read_from_stream_old_version() {
        let mut p = VertexColorProperty::default();
        let mut ev = vec![];
        p.read_from_stream(0x0a000101, 0b111, 0, 0b10, 1, &mut ev);
        // flags = 7 & ~0x30 | (2<<4)=0x20 -> 0x27 ; then & ~0x08 | (1<<3)=8 -> 0x2f
        assert_eq!(p.flags_word, 0x2f);
    }

    #[test]
    fn read_from_stream_new_version() {
        let mut p = VertexColorProperty::default();
        let mut ev = vec![];
        p.read_from_stream(0x14010002, 0, 0x123, 0, 0, &mut ev);
        assert_eq!(p.flags_word, 0x123);
    }

    #[test]
    fn release_global_destroys_at_zero() {
        let mut g = RefGlobal { token: Some(9), ref_count: 1 };
        let mut ev = vec![];
        release_ref_global(&mut g, &mut ev);
        assert_eq!(ev, vec!["destroy:9"]);
        assert_eq!(g.token, None);
    }
}
