//! Face-generation class state: the field-access layer of the
//! face-generation animation data and node classes.
//!
//! Each struct carries only the fields proven by the accessor
//! bodies that read them, at the exact byte offsets those bodies
//! use. Every accessor below is a single byte or dword load
//! exactly as its body performs it.

/// Face-generation animation data state (RTTI class
/// BSFaceGenAnimationData). Its proven field is the byte at
/// 0x18e.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct BsFaceGenAnimationDataState {
    _pad_0x0: [u8; 396],
    /// Field at byte offset 0x18c.
    pub field_0x18c: u8,
    _pad_0x18d: [u8; 1],
    /// Field at byte offset 0x18e.
    pub field_0x18e: u8,
    _pad_0x18f: [u8; 1],
}

impl Default for BsFaceGenAnimationDataState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl BsFaceGenAnimationDataState {
    /// Byte field at byte offset 0x18e.
    pub fn field_0x18e(&self) -> u8 {
        self.field_0x18e
    }
}

/// Face-generation node state (RTTI class BSFaceGenNiNode). Its
/// proven fields are the dword at 0xac and the bytes at 0xd5,
/// 0xd6 and 0xd8.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct BsFaceGenNiNodeState {
    _pad_0x0: [u8; 172],
    /// Field at byte offset 0xac.
    pub field_0xac: i32,
    _pad_0xb0: [u8; 37],
    /// Field at byte offset 0xd5.
    pub field_0xd5: u8,
    /// Field at byte offset 0xd6.
    pub field_0xd6: u8,
    _pad_0xd7: [u8; 1],
    /// Field at byte offset 0xd8.
    pub field_0xd8: u8,
    _pad_0xd9: [u8; 3],
}

impl Default for BsFaceGenNiNodeState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl BsFaceGenNiNodeState {
    /// Dword field at byte offset 0xac.
    pub fn field_0xac(&self) -> i32 {
        self.field_0xac
    }
    /// Byte field at byte offset 0xd5.
    pub fn field_0xd5(&self) -> u8 {
        self.field_0xd5
    }
    /// Byte field at byte offset 0xd6.
    pub fn field_0xd6(&self) -> u8 {
        self.field_0xd6
    }
    /// Byte field at byte offset 0xd8.
    pub fn field_0xd8(&self) -> u8 {
        self.field_0xd8
    }
}

#[cfg(test)]
mod acc5_tests {
    use super::*;

    #[test]
    fn acc5_facegen_animation_data_field() {
        let mut s = BsFaceGenAnimationDataState::default();
        s.field_0x18e = 0xa5;
        assert_eq!(s.field_0x18e(), 0xa5);
        assert_eq!(std::mem::offset_of!(BsFaceGenAnimationDataState, field_0x18e), 0x18e);
        assert_eq!(std::mem::size_of::<BsFaceGenAnimationDataState>(), 0x190);
    }

    #[test]
    fn acc5_facegen_node_fields() {
        let mut s = BsFaceGenNiNodeState::default();
        s.field_0xac = -987_654;
        assert_eq!(s.field_0xac(), -987_654);
        s.field_0xd5 = 0x11;
        s.field_0xd6 = 0x22;
        s.field_0xd8 = 0x33;
        assert_eq!(s.field_0xd5(), 0x11);
        assert_eq!(s.field_0xd6(), 0x22);
        assert_eq!(s.field_0xd8(), 0x33);
        assert_eq!(std::mem::offset_of!(BsFaceGenNiNodeState, field_0xac), 0xac);
        assert_eq!(std::mem::offset_of!(BsFaceGenNiNodeState, field_0xd5), 0xd5);
        assert_eq!(std::mem::offset_of!(BsFaceGenNiNodeState, field_0xd8), 0xd8);
        assert_eq!(std::mem::size_of::<BsFaceGenNiNodeState>(), 0xdc);
    }
}

impl BsFaceGenAnimationDataState {
    /// Stores the byte argument into the field at byte offset 0x18c.
    pub fn set_field_0x18c(&mut self, value: u8) {
        self.field_0x18c = value;
    }
}

impl BsFaceGenNiNodeState {
    /// Stores the byte argument into the field at byte offset 0xd5.
    pub fn set_field_0xd5(&mut self, value: u8) {
        self.field_0xd5 = value;
    }
    /// Stores the byte argument into the field at byte offset 0xd6.
    pub fn set_field_0xd6(&mut self, value: u8) {
        self.field_0xd6 = value;
    }
    /// Stores the byte argument into the field at byte offset 0xd8.
    pub fn set_field_0xd8(&mut self, value: u8) {
        self.field_0xd8 = value;
    }
}

#[cfg(test)]
mod gen_setters_tests {
    use super::*;
    #[test]
    fn bsfacegenanimationdatastate_setters() {
        let mut s = BsFaceGenAnimationDataState::default();
        s.set_field_0x18c(0xa5);
        assert_eq!(s.field_0x18c, 0xa5);
        assert_eq!(std::mem::offset_of!(BsFaceGenAnimationDataState, field_0x18c), 0x18c);
    }

    #[test]
    fn bsfacegenninodestate_setters() {
        let mut s = BsFaceGenNiNodeState::default();
        s.set_field_0xd5(0xa5);
        assert_eq!(s.field_0xd5, 0xa5);
        assert_eq!(std::mem::offset_of!(BsFaceGenNiNodeState, field_0xd5), 0xd5);
        s.set_field_0xd6(0xa5);
        assert_eq!(s.field_0xd6, 0xa5);
        assert_eq!(std::mem::offset_of!(BsFaceGenNiNodeState, field_0xd6), 0xd6);
        s.set_field_0xd8(0xa5);
        assert_eq!(s.field_0xd8, 0xa5);
        assert_eq!(std::mem::offset_of!(BsFaceGenNiNodeState, field_0xd8), 0xd8);
    }
}
