//! Flag-bit getters on the byte at offset 0x30 and null-checked
//! linked-value getters, drafted from the 0x00720000 canon block.

/// Original address 0x0073ae30: bit 1 of the byte at offset 0x30,
/// returned as an int.
pub fn flag_bit1_at_30(byte30: u8) -> i32 {
    ((byte30 >> 1) & 1) as i32
}

/// Original address 0x0073ae40: bit 4 of the byte at offset 0x30,
/// returned as an int.
pub fn flag_bit4_at_30(byte30: u8) -> i32 {
    ((byte30 >> 4) & 1) as i32
}

/// Original address 0x0073ae70: bit 2 of the byte at offset 0x30,
/// returned as an unsigned int.
pub fn flag_bit2_at_30(byte30: u8) -> u32 {
    ((byte30 >> 2) & 1) as u32
}

/// Original address 0x0073af70: bit 3 of the byte at offset 0x30,
/// returned as an int.
pub fn flag_bit3_at_30(byte30: u8) -> i32 {
    ((byte30 >> 3) & 1) as i32
}

/// Original address 0x0073af10: bit 5 of the byte at offset 0x30,
/// returned as an int.
pub fn flag_bit5_at_30(byte30: u8) -> i32 {
    ((byte30 >> 5) & 1) as i32
}

/// Inner object reached through the pointer at offset 0x38 of the
/// owner; its int value sits at offset 0x8 of the inner object.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LinkedValue {
    pub value: i32,
}

/// Original address 0x00728c30: if the pointer at offset 0x38 is
/// non-null, return the inner object's value; otherwise return 0.
pub fn linked_value_or_zero(field38: Option<&LinkedValue>) -> i32 {
    if let Some(inner) = field38 {
        return inner.value;
    }
    0
}

/// Original address 0x00731a50: if the int pointer at offset 0x118 is
/// non-null, return the int at byte offset 0x2c from it (element 11);
/// otherwise return 0.
pub fn pointed_value_or_zero(field118: Option<&[i32; 12]>) -> i32 {
    if let Some(p) = field118 {
        return p[0x2c / 4];
    }
    0
}
