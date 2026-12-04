//! Form flag setters: the single-bit flag setters that operate on a
//! form's stored flags word, each setting or clearing exactly one
//! mask bit according to its boolean argument, together with the
//! byte-field ordering comparison that precedes them in the original
//! code.
//!
//! Every setter in this module writes the same stored flags word;
//! the rows differ only in their mask bit and in whether — and how —
//! they call the form's virtual flag hooks afterwards. Those hooks,
//! and the global manager's blocked test that one row consults, are
//! reached through the small host trait below.

/// A stored byte field, as the ordering comparison sees it (the byte
/// at the object's second field).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OrderedByteField {
    /// The stored byte value.
    pub value: u8,
}

impl OrderedByteField {
    /// Whether this field's byte is unsigned-less than another
    /// field's byte.
    pub fn is_less_than(&self, other: &OrderedByteField) -> bool {
        self.value < other.value
    }
}

/// A form's stored flags word, as the flag setters see it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FormFlags {
    /// The stored flags word.
    pub flags: u32,
}

/// The virtual flag hooks and the global manager test the flag
/// setters use.
pub trait FormFlagHost {
    /// The form's virtual flag-set hook (vtable slot +0x48), called
    /// with the given value.
    fn flag_hook_set(&mut self, value: u32);
    /// The form's virtual flag-clear hook (vtable slot +0x4C), called
    /// with the given value.
    fn flag_hook_clear(&mut self, value: u32);
    /// Whether the global manager reports the gated setter's action
    /// as blocked (the manager's own blocked test).
    fn manager_blocked(&mut self) -> bool;
}

impl FormFlags {
    fn set_bit(&mut self, mask: u32, enable: bool) {
        if enable {
            self.flags |= mask;
        } else {
            self.flags &= !mask;
        }
    }

    /// Set or clear flag bit 0x00000001.
    pub fn set_flag_00000001(&mut self, enable: bool) {
        self.set_bit(0x0000_0001, enable);
    }

    /// Set or clear flag bit 0x00000010.
    pub fn set_flag_00000010(&mut self, enable: bool) {
        self.set_bit(0x0000_0010, enable);
    }

    /// Set or clear flag bit 0x00000020, then call the flag-set hook
    /// with the value 1 (in both cases).
    pub fn set_flag_00000020(&mut self, enable: bool, host: &mut dyn FormFlagHost) {
        self.set_bit(0x0000_0020, enable);
        host.flag_hook_set(1);
    }

    /// Set or clear flag bit 0x00002000 under the global manager's
    /// gate: when the manager does not report the action as blocked,
    /// the flag-set hook is called with 0x200000 when enabling and
    /// the flag-clear hook is called with 0x200000 when disabling,
    /// before the bit itself is updated; the bit is updated either
    /// way.
    pub fn set_flag_00002000_gated(&mut self, enable: bool, host: &mut dyn FormFlagHost) {
        let blocked = host.manager_blocked();
        if enable {
            if !blocked {
                host.flag_hook_set(0x0020_0000);
            }
            self.flags |= 0x0000_2000;
        } else {
            if !blocked {
                host.flag_hook_clear(0x0020_0000);
            }
            self.flags &= !0x0000_2000u32;
        }
    }

    /// Set or clear flag bit 0x00002000 (the plain variant: no hooks,
    /// no gate).
    pub fn set_flag_00002000(&mut self, enable: bool) {
        self.set_bit(0x0000_2000, enable);
    }

    /// Set or clear flag bit 0x00800000, then call the flag-set hook
    /// with the value 1 (in both cases).
    pub fn set_flag_00800000(&mut self, enable: bool, host: &mut dyn FormFlagHost) {
        self.set_bit(0x0080_0000, enable);
        host.flag_hook_set(1);
    }

    /// Set or clear flag bit 0x01000000.
    pub fn set_flag_01000000(&mut self, enable: bool) {
        self.set_bit(0x0100_0000, enable);
    }

    /// Set or clear flag bit 0x04000000, then call the flag-set hook
    /// with the value 1 (in both cases).
    pub fn set_flag_04000000(&mut self, enable: bool, host: &mut dyn FormFlagHost) {
        self.set_bit(0x0400_0000, enable);
        host.flag_hook_set(1);
    }

    /// Set or clear flag bit 0x00000400, then call the flag-set hook
    /// with the value 1 (in both cases).
    pub fn set_flag_00000400(&mut self, enable: bool, host: &mut dyn FormFlagHost) {
        self.set_bit(0x0000_0400, enable);
        host.flag_hook_set(1);
    }

    /// Set or clear flag bit 0x00010000, then call the flag-set hook
    /// with the value 1 (in both cases).
    pub fn set_flag_00010000(&mut self, enable: bool, host: &mut dyn FormFlagHost) {
        self.set_bit(0x0001_0000, enable);
        host.flag_hook_set(1);
    }

    /// Set or clear flag bit 0x00020000.
    pub fn set_flag_00020000(&mut self, enable: bool) {
        self.set_bit(0x0002_0000, enable);
    }

    /// Set or clear flag bit 0x00100000.
    pub fn set_flag_00100000(&mut self, enable: bool) {
        self.set_bit(0x0010_0000, enable);
    }

    /// Set or clear flag bit 0x00000200.
    pub fn set_flag_00000200(&mut self, enable: bool) {
        self.set_bit(0x0000_0200, enable);
    }

    /// Set or clear flag bit 0x00000040, then call the flag-set hook
    /// with the value 1 (in both cases).
    pub fn set_flag_00000040(&mut self, enable: bool, host: &mut dyn FormFlagHost) {
        self.set_bit(0x0000_0040, enable);
        host.flag_hook_set(1);
    }

    /// Set or clear flag bit 0x00000080.
    pub fn set_flag_00000080(&mut self, enable: bool) {
        self.set_bit(0x0000_0080, enable);
    }

    /// Set or clear flag bit 0x00000008.
    pub fn set_flag_00000008(&mut self, enable: bool) {
        self.set_bit(0x0000_0008, enable);
    }

    /// Set or clear flag bit 0x00000800, then call the flag-set hook
    /// with the value 1 (in both cases).
    pub fn set_flag_00000800(&mut self, enable: bool, host: &mut dyn FormFlagHost) {
        self.set_bit(0x0000_0800, enable);
        host.flag_hook_set(1);
    }
}
