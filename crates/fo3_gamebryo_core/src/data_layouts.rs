//! データレイアウトの下書き: メニュー可視フラグ、Menu レイアウト、Tile レイアウト。

/// メニュー可視フラグ (60 件)。メニュー ID 1001..=1060 が添字 0..59 に対応する。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuVisibilityFlags {
    /// 可視フラグ列。
    pub flags: [bool; 60],
}

impl Default for MenuVisibilityFlags {
    fn default() -> Self {
        MenuVisibilityFlags { flags: [false; 60] }
    }
}

impl MenuVisibilityFlags {
    /// 可視を設定する。ID が 1001 以上 1060 以下のときだけ、ID - 1001 の位置へ書く。
    pub fn set_visible(&mut self, menu_id: i32, visible: bool) {
        if menu_id >= 1001 && menu_id <= 1060 {
            self.flags[(menu_id - 1001) as usize] = visible;
        }
    }

    /// 可視を取得する。範囲外は false。
    pub fn is_visible(&self, menu_id: i32) -> bool {
        if menu_id >= 1001 && menu_id <= 1060 {
            return self.flags[(menu_id - 1001) as usize];
        }
        false
    }
}

/// Menu のレイアウト記録: 仮想関数スロット 15 件 (0x00..0x38) の後に
/// フィールドが続き、メニュー ID はオフセット 0x20 にある。
/// スロット順: 0x00, 0x04, 0x08, 0x0c, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24,
/// 0x28, 0x2c, 0x30, GetID (0x34), 0x38, 0x3c, OnUpdateUserTrait (0x40)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MenuLayout {
    /// フィールド 0x04。
    pub field_04: i32,
    /// フィールド 0x08。
    pub field_08: i32,
    /// フィールド 0x0c。
    pub field_0c: i32,
    /// フィールド 0x10。
    pub field_10: i32,
    /// フィールド 0x14。
    pub field_14: i32,
    /// フィールド 0x18。
    pub field_18: i32,
    /// フィールド 0x1c。
    pub field_1c: i32,
    /// メニュー ID (オフセット 0x20)。
    pub menu_id: i32,
}

impl MenuLayout {
    /// メニュー ID のオフセット。
    pub const MENU_ID_OFFSET: usize = 0x20;
    /// 仮想関数スロット数 (GetID と OnUpdateUserTrait を含む)。
    pub const VTABLE_SLOTS: usize = 17;
}

/// Tile のレイアウト記録: 仮想デストラクタの後にフィールド 0x04..0x38 (14 件) が続く。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TileLayout {
    /// フィールド列 (0x04 から 4 バイト間隔で 14 件)。
    pub fields: [i32; 14],
}

impl TileLayout {
    /// フィールド数。
    pub const FIELD_COUNT: usize = 14;
    /// 最初のフィールドのオフセット。
    pub const FIRST_FIELD_OFFSET: usize = 0x04;
    /// 最後のフィールドのオフセット。
    pub const LAST_FIELD_OFFSET: usize = 0x38;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visibility_range() {
        let mut flags = MenuVisibilityFlags::default();
        flags.set_visible(1001, true);
        flags.set_visible(1060, true);
        flags.set_visible(1000, true);
        flags.set_visible(1061, true);
        assert!(flags.is_visible(1001));
        assert!(flags.is_visible(1060));
        assert!(!flags.is_visible(1030));
        flags.set_visible(1001, false);
        assert!(!flags.is_visible(1001));
    }

    #[test]
    fn layout_constants() {
        assert_eq!(MenuLayout::MENU_ID_OFFSET, 0x20);
        assert_eq!(TileLayout::FIELD_COUNT, 14);
        assert_eq!(
            TileLayout::FIRST_FIELD_OFFSET + 4 * (TileLayout::FIELD_COUNT - 1),
            TileLayout::LAST_FIELD_OFFSET
        );
    }
}
