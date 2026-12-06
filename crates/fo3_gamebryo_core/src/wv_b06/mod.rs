use std::ffi::c_void;

// Small flag and value accessors from the 00420000 block: each function
// reproduces the exact condition evaluation, masking and return trace of
// its original counterpart.

/// Holder whose single flag byte carries a lowest-bit toggle.
pub struct ByteFlagHolder {
    pub flags: u8,
}

impl ByteFlagHolder {
    pub fn set_lowest_flag(&mut self, enabled: bool) {
        if enabled {
            self.flags |= 1;
        } else {
            self.flags &= 0xfe;
        }
    }
}

/// Owner whose flag byte is read through its second bit.
pub struct SecondBitOwner {
    pub flags_byte: u8,
}

impl SecondBitOwner {
    pub fn second_bit(&self) -> u8 {
        (self.flags_byte >> 1) & 1
    }
}

/// Holder whose single flag byte carries a second-bit toggle.
pub struct ByteSecondFlagHolder {
    pub flags: u8,
}

impl ByteSecondFlagHolder {
    pub fn set_second_flag(&mut self, set: bool) {
        if set {
            self.flags |= 2;
        } else {
            self.flags &= !2;
        }
    }
}

/// Stub whose flag byte is read through its third bit.
pub struct ThirdBitStub {
    pub flags_byte: u8,
}

impl ThirdBitStub {
    pub fn third_bit(&self) -> u8 {
        (self.flags_byte >> 2) & 1
    }
}

/// Owner whose two-byte flag field carries a lowest-bit toggle.
pub struct ShortFlagOwner {
    pub flags: u16,
}

impl ShortFlagOwner {
    pub fn set_lowest_flag(&mut self, enabled: bool) {
        if enabled {
            self.flags |= 1;
        } else {
            self.flags &= 0xfffe;
        }
    }
}

/// Holder whose two-byte flag field carries a high-bit toggle.
pub struct ShortHighFlagHolder {
    pub flags: u16,
}

impl ShortHighFlagHolder {
    pub fn set_high_flag(&mut self, set: bool) {
        if set {
            self.flags |= 0x200;
        } else {
            self.flags &= !0x200;
        }
    }
}

/// Record holding a single unsigned value read through its owner.
pub struct ValueRecord {
    pub value: u32,
}

/// Owner that may or may not point at a value record.
pub struct ValueOwner<'a> {
    pub data: Option<&'a ValueRecord>,
}

impl ValueOwner<'_> {
    pub fn value_or_zero(&self) -> u32 {
        match self.data {
            Some(record) => record.value,
            None => 0,
        }
    }
}

/// Holder whose four-byte flag field carries a lowest-bit toggle.
pub struct WordFlagHolder {
    pub flags: u32,
}

impl WordFlagHolder {
    pub fn set_lowest_flag(&mut self, set: bool) {
        if set {
            self.flags |= 1;
        } else {
            self.flags &= !1;
        }
    }
}

/// Global record holding a single unsigned value.
pub struct GlobalValueRecord {
    pub value: u32,
}

/// Reads the global record's value, or zero when no global record exists.
pub fn global_value_or_zero(owner: Option<&GlobalValueRecord>) -> u32 {
    match owner {
        Some(record) => record.value,
        None => 0,
    }
}

/// Pair of texture-side entries; the first entry is the one handed out.
pub struct TexturePair {
    pub first: *mut c_void,
    pub second: *mut c_void,
}

impl TexturePair {
    pub fn first_entry(&self) -> *mut c_void {
        self.first
    }
}

#[cfg(test)]
mod wv_b06_tests;
