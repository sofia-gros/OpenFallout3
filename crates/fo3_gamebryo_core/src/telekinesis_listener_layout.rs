//! テレキネシスリスナー派生型 (第 2 バリアント) のレイアウト
//! 定数群。実バイナリの RTTI から裏付けた値だけを置く。
//!
//! 派生型は基底サブオブジェクト (+0) と、第 2 基底サブ
//! オブジェクト (+8) を持つ。基底のサイズは 8 バイト
//! (テーブル語 1 個 + 4 バイトフィールド 1 個)。完全オブジェクト
//! ロケータのオフセット欄が 0 と 8 であることがこの配置を
//! 裏付ける。なお台帳トレースが主張した派生テーブルアドレスは
//! バイナリ空間では対話字幕文字列の領域であり誤りで、ここには
//! 実バイナリで確認したアドレスを置く。

/// 型記述子のアドレス (RTTI 名文字列の位置)。
pub const TELEKINESIS_LISTENER_TYPE_DESCRIPTOR_ADDRESS: usize = 0xf6ba64;
/// 完全オブジェクトロケータ: オフセット 0 のもの (1 件目)。
pub const TELEKINESIS_LISTENER_LOCATOR_A_ADDRESS: usize = 0xed1980;
/// 完全オブジェクトロケータ: もう 1 件。
pub const TELEKINESIS_LISTENER_LOCATOR_B_ADDRESS: usize = 0xed19b0;
/// 完全オブジェクトロケータ: オフセット 0 のもの (2 件目)。
pub const TELEKINESIS_LISTENER_LOCATOR_C_ADDRESS: usize = 0xed19f4;
/// 完全オブジェクトロケータ: オフセット 8 のもの。
pub const TELEKINESIS_LISTENER_LOCATOR_D_ADDRESS: usize = 0xed1a08;

/// 基底サブオブジェクトのオフセット。
pub const TELEKINESIS_LISTENER_BASE_OFFSET: usize = 0;
/// 第 2 基底サブオブジェクトのオフセット。
pub const TELEKINESIS_LISTENER_SECONDARY_BASE_OFFSET: usize = 8;
/// 基底のサイズ: テーブル語 4 バイト + フィールド 4 バイト。
pub const TELEKINESIS_LISTENER_BASE_SIZE: usize = 8;

/// オフセット +8 サブオブジェクトのテーブルアドレス
/// (直前の語はロケータ C へのポインタ)。
pub const TELEKINESIS_LISTENER_SECONDARY_TABLE_ADDRESS: usize = 0xe09f54;
/// オフセット +8 テーブルの確認済みエントリ (先頭 3 個)。
pub const TELEKINESIS_LISTENER_SECONDARY_TABLE_ENTRIES: [usize; 3] =
    [0x6a3730, 0x6a3880, 0x78c030];
/// オフセット +0 サブオブジェクトのテーブルアドレス。
pub const TELEKINESIS_LISTENER_PRIMARY_TABLE_ADDRESS: usize = 0xe09f64;
/// オフセット +0 テーブルの確認済みエントリ (先頭 4 個)。
pub const TELEKINESIS_LISTENER_PRIMARY_TABLE_ENTRIES: [usize; 4] =
    [0x6a3740, 0x78c030, 0x78c030, 0x4d31c0];
/// 第 3 テーブルのアドレス。確認済みエントリはすべて
/// 共有スタブ 0x78c030 である。
pub const TELEKINESIS_LISTENER_THIRD_TABLE_ADDRESS: usize = 0xe09f7c;
/// 第 3 テーブルのエントリ値 (全エントリ共通)。
pub const TELEKINESIS_LISTENER_THIRD_TABLE_ENTRY: usize = 0x78c030;

/// 基底サブオブジェクトのメモリ配置: テーブル語 + 4 バイト
/// フィールドで合計 8 バイト。
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct TelekinesisListenerBaseLayout {
    /// テーブル語 (+0)。
    pub table_word: u32,
    /// 唯一のフィールド (+4)。
    pub field_0x4: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_layout_is_eight_bytes_with_field_at_four() {
        assert_eq!(std::mem::size_of::<TelekinesisListenerBaseLayout>(), 8);
        assert_eq!(std::mem::offset_of!(TelekinesisListenerBaseLayout, table_word), 0);
        assert_eq!(std::mem::offset_of!(TelekinesisListenerBaseLayout, field_0x4), 4);
    }

    #[test]
    fn layout_constants_match_the_binary_rtti() {
        assert_eq!(TELEKINESIS_LISTENER_TYPE_DESCRIPTOR_ADDRESS, 0xf6ba64);
        assert_eq!(TELEKINESIS_LISTENER_LOCATOR_A_ADDRESS, 0xed1980);
        assert_eq!(TELEKINESIS_LISTENER_LOCATOR_B_ADDRESS, 0xed19b0);
        assert_eq!(TELEKINESIS_LISTENER_LOCATOR_C_ADDRESS, 0xed19f4);
        assert_eq!(TELEKINESIS_LISTENER_LOCATOR_D_ADDRESS, 0xed1a08);
        assert_eq!(TELEKINESIS_LISTENER_SECONDARY_BASE_OFFSET, 8);
        assert_eq!(TELEKINESIS_LISTENER_BASE_SIZE, 8);
        assert_eq!(TELEKINESIS_LISTENER_SECONDARY_TABLE_ADDRESS, 0xe09f54);
        assert_eq!(
            TELEKINESIS_LISTENER_SECONDARY_TABLE_ENTRIES,
            [0x6a3730, 0x6a3880, 0x78c030]
        );
        assert_eq!(TELEKINESIS_LISTENER_PRIMARY_TABLE_ADDRESS, 0xe09f64);
        assert_eq!(
            TELEKINESIS_LISTENER_PRIMARY_TABLE_ENTRIES,
            [0x6a3740, 0x78c030, 0x78c030, 0x4d31c0]
        );
        assert_eq!(TELEKINESIS_LISTENER_THIRD_TABLE_ADDRESS, 0xe09f7c);
        assert_eq!(TELEKINESIS_LISTENER_THIRD_TABLE_ENTRY, 0x78c030);
    }
}
