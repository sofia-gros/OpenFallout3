//! Detailed actor path handler state (RTTI class
//! DetailedActorPathHandler). Its proven field is the byte at
//! 0xde.


/// Detailed actor path handler state. Its proven field is the signed byte at 0xde.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DetailedActorPathHandlerState {
    _pad_0x0: [u8; 222],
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
        assert_eq!(std::mem::size_of::<DetailedActorPathHandlerState>(), 0xdf);
    }
}
