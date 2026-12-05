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
    _pad_0x2c: [u8; 83],
    /// Field at byte offset 0x7f.
    pub field_0x7f: u8,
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
        assert_eq!(std::mem::size_of::<MobileObjectState>(), 0x80);
    }
}

/// Projectile state (RTTI class Projectile, the base of the beam, flame, grenade, missile and magic projectile family). Its proven field is the unsigned dword at 0x118.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ProjectileState {
    _pad_0x0: [u8; 280],
    /// Field at byte offset 0x118.
    pub field_0x118: u32,
}

impl Default for ProjectileState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl ProjectileState {
    /// Unsigned dword field at byte offset 0x118.
    pub fn field_0x118(&self) -> u32 {
        self.field_0x118
    }
}

#[cfg(test)]
mod acc4_tests {
    use super::*;

    #[test]
    fn projectile_unsigned_dword_field() {
        let mut s = ProjectileState::default();
        s.field_0x118 = 0xdead_beef;
        assert_eq!(s.field_0x118(), 0xdead_beef);
        assert_eq!(std::mem::offset_of!(ProjectileState, field_0x118), 0x118);
        assert_eq!(std::mem::size_of::<ProjectileState>(), 0x11c);
    }
}

impl MobileObjectState {
    /// Stores the byte argument into the field at byte offset 0x7f.
    pub fn set_field_0x7f(&mut self, value: u8) {
        self.field_0x7f = value;
    }
}

#[cfg(test)]
mod gen_setters_tests {
    use super::*;
    #[test]
    fn mobileobjectstate_setters() {
        let mut s = MobileObjectState::default();
        s.set_field_0x7f(0xa5);
        assert_eq!(s.field_0x7f, 0xa5);
        assert_eq!(std::mem::offset_of!(MobileObjectState, field_0x7f), 0x7f);
    }
}
