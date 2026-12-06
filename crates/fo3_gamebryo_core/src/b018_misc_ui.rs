//! レイアウト・表示オブジェクト・音量ビュー等の初期化の下書き。

/// テキストバッファのモデル。初期化シームでバッファが用意され、
/// テキストポインタはそのバッファ先頭を指す。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextBuffer {
    /// バッファが初期化されたか。
    pub initialized: bool,
}

/// レイアウトのモデル。
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutState {
    /// 幅（0.0 初期化）。
    pub width: f32,
    /// 高さ（0.0 初期化）。
    pub height: f32,
    /// 第 1 テキストバッファ。
    pub first_buffer: TextBuffer,
    /// 第 2 テキストバッファ。
    pub second_buffer: TextBuffer,
    /// 第 1 テキストが自バッファを指すか。
    pub first_text_is_own_buffer: bool,
    /// 第 2 テキストが自バッファを指すか。
    pub second_text_is_own_buffer: bool,
    /// 寸法トークン（大域定数シーム）。
    pub dimensions_token: u64,
    /// フラグ（0）。
    pub flags: u32,
    /// 水平値（0.0）。
    pub horizontal: f32,
    /// 垂直値（0.0）。
    pub vertical: f32,
    /// 文脈トークン（0）。
    pub context: u64,
    /// 個数（0）。
    pub count: u32,
    /// 容量（0）。
    pub capacity: u32,
}

impl LayoutState {
    /// 構築: 幅・高さを 0 にし、両バッファを初期化してテキストを自バッファへ向け、
    /// 寸法トークンを設定し、残りを 0 で初期化する順序を再現する。
    pub fn new(dimensions_token: u64) -> Self {
        Self {
            width: 0.0,
            height: 0.0,
            first_buffer: TextBuffer { initialized: true },
            second_buffer: TextBuffer { initialized: true },
            first_text_is_own_buffer: true,
            second_text_is_own_buffer: true,
            dimensions_token,
            flags: 0,
            horizontal: 0.0,
            vertical: 0.0,
            context: 0,
            count: 0,
            capacity: 0,
        }
    }
}

/// 表示オブジェクトの初期化値群。
#[derive(Debug, Clone, PartialEq)]
pub struct DisplayObjectState {
    /// 1.0 を入れるフィールド。
    pub field_24: f32,
    /// 0 を入れるフィールド群の代表値。
    pub zeroed_count: usize,
    /// 1500.0 を入れるフィールド。
    pub field_13c: f32,
    /// 50.0 を入れるフィールド。
    pub field_140: f32,
    /// 最大値を入れるフィールド。
    pub field_150: f32,
    /// 0x100 を入れるフィールド。
    pub field_10: u32,
}

/// 表示オブジェクトを初期状態へ戻す。各フィールドへの代入順はトレース通り。
pub fn reset_display_object() -> DisplayObjectState {
    // ゼロ代入されるフィールド数（トレースで数えた 0 代入の件数）。
    let zeroed = [
        "04", "08", "28f", "0c", "2cf", "14", "18", "1a", "1c", "1e", "20", "30", "34", "14c",
        "154", "160", "15c", "144", "148", "158", "174", "178", "164", "168", "16c", "170",
    ]
    .len();
    DisplayObjectState {
        field_24: 1.0,
        zeroed_count: zeroed,
        field_13c: 1500.0,
        field_140: 50.0,
        field_150: f32::MAX,
        field_10: 0x100,
    }
}

/// 音量ビュー: 値を保存し、保持する補助値で更新シームを呼ぶ。
pub fn set_volume(volume_field: &mut u16, aux: u32, value: u16, events: &mut Vec<String>) {
    *volume_field = value;
    events.push(format!("update:{aux}"));
}

/// 音声ファイルのクローズ（末尾断片のみが残る行）。
/// ファイルが無ければ警告シームを呼んで 0x104 を返し、あれば成功コードの
/// シーム結果を返す。トレースは末尾断片のみのため部分着地とする。
pub fn close_audio_file(has_file: bool, events: &mut Vec<String>) -> i32 {
    if !has_file {
        events.push("warn:Audio: Could not close file.".into());
        return 0x104;
    }
    events.push("close_file".into());
    0
}

/// テーブル保持オブジェクトの構築。テーブルをゼロクリアし、
/// ダーティフラグを偽に、個数を 0 にする。
#[derive(Debug, Clone, PartialEq)]
pub struct TableHolder<const N: usize> {
    /// ゼロクリアされるテーブル。
    pub table: [u32; N],
    /// ダーティフラグ。
    pub dirty: bool,
    /// 個数。
    pub count: u32,
    /// 初期化リスト由来の 2 フィールド。
    pub init_fields: (u32, u32),
}

impl<const N: usize> Default for TableHolder<N> {
    fn default() -> Self {
        Self { table: [0; N], dirty: false, count: 0, init_fields: (0, 0) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_defaults() {
        let l = LayoutState::new(123);
        assert_eq!(l.width, 0.0);
        assert!(l.first_buffer.initialized && l.second_text_is_own_buffer);
        assert_eq!(l.dimensions_token, 123);
        assert_eq!(l.count, 0);
    }

    #[test]
    fn display_reset_values() {
        let s = reset_display_object();
        assert_eq!(s.field_24, 1.0);
        assert_eq!(s.field_13c, 1500.0);
        assert_eq!(s.field_140, 50.0);
        assert_eq!(s.field_150, f32::MAX);
        assert_eq!(s.field_10, 0x100);
    }

    #[test]
    fn volume_and_close() {
        let mut v = 0u16;
        let mut ev = Vec::new();
        set_volume(&mut v, 9, 42, &mut ev);
        assert_eq!(v, 42);
        assert_eq!(ev, vec!["update:9".to_string()]);
        assert_eq!(close_audio_file(false, &mut ev), 0x104);
    }

    #[test]
    fn table_holder_zeroed() {
        let t = TableHolder::<4>::default();
        assert_eq!(t.table, [0; 4]);
        assert!(!t.dirty);
    }
}
