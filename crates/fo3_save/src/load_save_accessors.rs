//! Accessors of the save/load family: the save manager's
//! version constant, the load form buffer's byte field, and the
//! seen-data class's constant. Each struct carries only what
//! its accessor body proves.

/// Save manager state (RTTI-era singleton behind the save/load
/// calls; the class name SaveGameManager is the one the
/// original's own call sites use for this object). Every call
/// site loads this singleton as the call's object and pushes
/// the returned value as the version field of a save record, so
/// the member below is the save version. No field is proven by
/// this member, so the struct carries none.
#[derive(Debug, Clone, Copy, Default)]
pub struct SaveGameManagerState;

impl SaveGameManagerState {
    /// The save version: returns 21.
    pub fn save_version(&self) -> i32 {
        21
    }
}


/// Load form buffer state (RTTI class BGSLoadFormBuffer). Its proven field is the byte at 0x1c.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct BgsLoadFormBufferState {
    _pad_0x0: [u8; 28],
    /// Field at byte offset 0x1c.
    pub field_0x1c: i8,
}

impl Default for BgsLoadFormBufferState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl BgsLoadFormBufferState {
    /// Signed byte field at byte offset 0x1c.
    pub fn field_0x1c(&self) -> i8 {
        self.field_0x1c
    }
}

/// Seen-data state (RTTI class SeenData). Its proven member is
/// a constant return with one stack argument, so no field is
/// proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct SeenDataState;

impl SeenDataState {
    /// Constant short member: ignores its argument and returns 32.
    pub fn constant_short_32(&self, _arg: i32) -> i16 {
        32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_version_constant() {
        assert_eq!(SaveGameManagerState.save_version(), 21);
    }

    #[test]
    fn load_form_buffer_field() {
        let mut s = BgsLoadFormBufferState::default();
        s.field_0x1c = -5;
        assert_eq!(s.field_0x1c(), -5);
        s.field_0x1c = 127;
        assert_eq!(s.field_0x1c(), 127);
        assert_eq!(std::mem::size_of::<BgsLoadFormBufferState>(), 0x1d);
    }

    #[test]
    fn seen_data_constant() {
        assert_eq!(SeenDataState.constant_short_32(999), 32i16);
    }
}
