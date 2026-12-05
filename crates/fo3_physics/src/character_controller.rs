//! Character controller state (RTTI class
//! bhkCharacterController): the Havok-side character controller
//! carries a virtual member that returns the constant 192. No
//! field is proven yet.

/// Character controller state. Its proven member is a constant
/// return, so it carries no fields.
#[derive(Debug, Clone, Copy, Default)]
pub struct BhkCharacterControllerState;

impl BhkCharacterControllerState {
    /// Constant integer member: returns 192.
    pub fn constant_int_192(&self) -> i32 {
        192
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn character_controller_constant() {
        assert_eq!(BhkCharacterControllerState.constant_int_192(), 192);
    }
}
