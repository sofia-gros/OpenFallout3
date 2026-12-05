//! Mobile object state (RTTI class MobileObject): the moving
//! object base carries a float field at 0x28 whose getter takes
//! one float argument it ignores (the original's stack cleanup
//! covers that one argument).


/// Mobile object state. Its proven field is the float at 0x28.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MobileObjectState {
    _pad_0x0: [u8; 40],
    /// Field at byte offset 0x28.
    pub field_0x28: f32,
}

impl Default for MobileObjectState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl MobileObjectState {
    /// Float field at byte offset 0x28; takes one float argument the original ignores.
    pub fn field_0x28(&self, _arg: f32) -> f32 {
        self.field_0x28
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mobile_object_field() {
        let mut s = MobileObjectState::default();
        s.field_0x28 = 2.75;
        assert_eq!(s.field_0x28(123.5), 2.75);
        assert_eq!(std::mem::size_of::<MobileObjectState>(), 0x2c);
    }
}
