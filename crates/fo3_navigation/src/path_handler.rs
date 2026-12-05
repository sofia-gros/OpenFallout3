//! Detailed actor path handler state (RTTI class
//! DetailedActorPathHandler). Its proven field is the byte at
//! 0xde.


/// Detailed actor path handler state. Its proven field is the signed byte at 0xde.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DetailedActorPathHandlerState {
    _pad_0x0: [u8; 96],
    /// Field at byte offset 0x60.
    pub field_0x60: i32,
    _pad_0x64: [u8; 122],
    /// Field at byte offset 0xde.
    pub field_0xde: i8,
}

impl Default for DetailedActorPathHandlerState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl DetailedActorPathHandlerState {
    /// Signed byte field at byte offset 0xde.
    pub fn field_0xde(&self) -> i8 {
        self.field_0xde
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_handler_field() {
        let mut s = DetailedActorPathHandlerState::default();
        s.field_0xde = -128;
        assert_eq!(s.field_0xde(), -128);
        s.field_0xde = 127;
        assert_eq!(s.field_0xde(), 127);
        assert_eq!(std::mem::size_of::<DetailedActorPathHandlerState>(), 0xe0);
    }
}

impl DetailedActorPathHandlerState {
    /// Stores the dword argument into the field at byte offset 0x60.
    pub fn set_field_0x60(&mut self, value: i32) {
        self.field_0x60 = value;
    }
}

#[cfg(test)]
mod gen_setters_tests {
    use super::*;
    #[test]
    fn detailedactorpathhandlerstate_setters() {
        let mut s = DetailedActorPathHandlerState::default();
        s.set_field_0x60(-987_654_321);
        assert_eq!(s.field_0x60, -987_654_321);
        assert_eq!(std::mem::offset_of!(DetailedActorPathHandlerState, field_0x60), 0x60);
    }
}
