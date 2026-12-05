//! Field setters for the engine utility and particle
//! classes whose virtual setters are single field
//! stores: the audio listener, the system information
//! utility, the Win32 file cache and the particle
//! system modifier. Each struct carries only the
//! fields proven by the setter bodies that write
//! them, at the exact byte offsets those bodies use.

/// Audio listener state (RTTI class BSAudioListener). Its proven fields are the setter targets below.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct BsAudioListenerState {
    _pad_0x0: [u8; 60],
    /// Field at byte offset 0x3c.
    pub field_0x3c: f32,
    /// Field at byte offset 0x40.
    pub field_0x40: f32,
}

impl Default for BsAudioListenerState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl BsAudioListenerState {
    /// Stores the float argument into the field at byte offset 0x3c.
    pub fn set_field_0x3c(&mut self, value: f32) {
        self.field_0x3c = value;
    }
    /// Stores the float argument into the field at byte offset 0x40.
    pub fn set_field_0x40(&mut self, value: f32) {
        self.field_0x40 = value;
    }
}

/// System information utility state (RTTI class BSSysInfoSystemUtility). Its proven fields are the setter targets below.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct BsSysInfoSystemUtilityState {
    _pad_0x0: [u8; 4],
    /// Field at byte offset 0x4.
    pub field_0x4: i32,
}

impl Default for BsSysInfoSystemUtilityState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl BsSysInfoSystemUtilityState {
    /// Stores the constant 16 into the field at byte offset 0x4.
    pub fn set_field_0x4_to_16(&mut self) {
        self.field_0x4 = 16;
    }
}

/// Win32 file cache state (RTTI class BSWin32FileCache). Its proven fields are the setter targets below.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct BsWin32FileCacheState {
    _pad_0x0: [u8; 69],
    /// Field at byte offset 0x45.
    pub field_0x45: u8,
}

impl Default for BsWin32FileCacheState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl BsWin32FileCacheState {
    /// Stores the byte argument into the field at byte offset 0x45.
    pub fn set_field_0x45(&mut self, value: u8) {
        self.field_0x45 = value;
    }
}

/// Particle system modifier state (RTTI class NiPSysModifier). Its proven fields are the setter targets below.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct NiPSysModifierState {
    _pad_0x0: [u8; 20],
    /// Field at byte offset 0x14.
    pub field_0x14: u8,
}

impl Default for NiPSysModifierState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl NiPSysModifierState {
    /// Stores the byte argument into the field at byte offset 0x14.
    pub fn set_field_0x14(&mut self, value: u8) {
        self.field_0x14 = value;
    }
}

#[cfg(test)]
mod gen_setters_tests {
    use super::*;
    #[test]
    fn bsaudiolistenerstate_setters() {
        let mut s = BsAudioListenerState::default();
        s.set_field_0x3c(-5.25);
        assert_eq!(s.field_0x3c.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(BsAudioListenerState, field_0x3c), 0x3c);
        s.set_field_0x40(-5.25);
        assert_eq!(s.field_0x40.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(BsAudioListenerState, field_0x40), 0x40);
    }

    #[test]
    fn bssysinfosystemutilitystate_setters() {
        let mut s = BsSysInfoSystemUtilityState::default();
        s.set_field_0x4_to_16();
        assert_eq!(s.field_0x4, 16);
        assert_eq!(std::mem::offset_of!(BsSysInfoSystemUtilityState, field_0x4), 0x4);
    }

    #[test]
    fn bswin32filecachestate_setters() {
        let mut s = BsWin32FileCacheState::default();
        s.set_field_0x45(0xa5);
        assert_eq!(s.field_0x45, 0xa5);
        assert_eq!(std::mem::offset_of!(BsWin32FileCacheState, field_0x45), 0x45);
    }

    #[test]
    fn nipsysmodifierstate_setters() {
        let mut s = NiPSysModifierState::default();
        s.set_field_0x14(0xa5);
        assert_eq!(s.field_0x14, 0xa5);
        assert_eq!(std::mem::offset_of!(NiPSysModifierState, field_0x14), 0x14);
    }
}
