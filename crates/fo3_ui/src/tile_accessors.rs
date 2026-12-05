//! Tile class type identifiers: each tile class carries a
//! virtual member that returns its own type identifier in the
//! shared tile/menu identifier space. The identifiers are the
//! values the originals return: 901 for the rectangle tile, 903
//! for the text tile, 904 for the 3D tile and 905 for the menu
//! tile.

/// Rectangle tile state (RTTI class TileRect). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct TileRectState;

impl TileRectState {
    /// Constant integer member: returns 901.
    pub fn constant_int_901(&self) -> i32 {
        901
    }
}

/// Text tile state (RTTI class TileText). Its proven member is
/// a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct TileTextState;

impl TileTextState {
    /// Constant integer member: returns 903.
    pub fn constant_int_903(&self) -> i32 {
        903
    }
}

/// 3D tile state (RTTI class Tile3D). Its proven member is a
/// constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct Tile3DState;

impl Tile3DState {
    /// Constant integer member: returns 904.
    pub fn constant_int_904(&self) -> i32 {
        904
    }
}

/// Menu tile state (RTTI class TileMenu). Its proven member is
/// a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct TileMenuState;

impl TileMenuState {
    /// Constant integer member: returns 905.
    pub fn constant_int_905(&self) -> i32 {
        905
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_type_identifiers() {
        assert_eq!(TileRectState.constant_int_901(), 901);
        assert_eq!(TileTextState.constant_int_903(), 903);
        assert_eq!(Tile3DState.constant_int_904(), 904);
        assert_eq!(TileMenuState.constant_int_905(), 905);
    }
}

/// Float action state (RTTI class FloatAction in the tile
/// system). Its proven field is the float at 0xc.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct TileFloatActionState {
    _pad_0x0: [u8; 12],
    /// Field at byte offset 0xc.
    pub field_0xc: f32,
}

impl Default for TileFloatActionState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl TileFloatActionState {
    /// Float field at byte offset 0xc.
    pub fn field_0xc(&self) -> f32 {
        self.field_0xc
    }
}

#[cfg(test)]
mod acc5_tests {
    use super::*;

    #[test]
    fn acc5_float_action_field() {
        let mut s = TileFloatActionState::default();
        s.field_0xc = -2.5;
        assert_eq!(s.field_0xc().to_bits(), 0xc020_0000);
        s.field_0xc = 1.5;
        assert_eq!(s.field_0xc(), 1.5);
        assert_eq!(std::mem::offset_of!(TileFloatActionState, field_0xc), 0xc);
        assert_eq!(std::mem::size_of::<TileFloatActionState>(), 0x10);
    }
}
