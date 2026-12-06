//! Pure value computations drafted from canon bodies (no external callees).

/// VA 00501240: returns (x << 16) | (unsigned short) y.
pub fn pack_pair(x: i16, y: i16) -> u32 {
    ((x as i32) << 16) as u32 | (y as u16) as u32
}

/// VA 00501330: *x = (short)(key >> 16); *y = (short) key, in that order.
pub fn unpack_pair(key: u32, x: &mut i16, y: &mut i16) {
    *x = (key >> 16) as i16;
    *y = key as i16;
}

/// VA 005063a0: flag byte bit0 and bit1; true only when both are clear.
/// Canon order: if flag0 is set return false path first via nested checks;
/// the result is true exactly when flag0 == 0 and flag1 == 0.
pub fn flags_pair_clear(flags: u8) -> bool {
    let flag0 = flags & 1;
    if flag0 == 0 {
        let flag1 = (flags >> 1) & 1;
        if flag1 == 0 {
            return true;
        }
    }
    false
}

/// VA 00512350: *result = 0.0; return true. The three leading parameters
/// are unused by the canon body.
pub fn stub_query(_a: u32, _b: u32, _c: u32, result: &mut f64) -> bool {
    *result = 0.0;
    true
}

/// VA 005167a0: *output = *input.
pub fn copy_u32(input: &u32, output: &mut u32) {
    *output = *input;
}

/// VA 00501190: value = flags >> 6; value = !value; value &= 1.
pub fn flag_bit6_inverted(flags: u8) -> u8 {
    let mut value = flags >> 6;
    value = !value;
    value &= 1;
    value
}

/// VA 005011a0 helper semantics: type <= 5 -> test bit `type` of the parent
/// flags byte; type > 5 -> true.
pub fn has_parent_flag(parent_flags: u8, type_: u32) -> bool {
    if type_ <= 5 {
        let bit = (1u8) << type_;
        return (parent_flags & bit) != 0;
    }
    true
}

/// VA 005011d0 helper semantics: if a parent exists and type <= 5 and the
/// corresponding parent-flag bit is clear, the result is none; otherwise
/// the parent is returned (including when there is no parent).
pub fn parent_lookup<T: Copy>(parent: Option<T>, parent_flags: u8, type_: u32) -> Option<T> {
    if let Some(p) = parent {
        if type_ <= 5 {
            let bit = (1u8) << type_;
            if (parent_flags & bit) == 0 {
                return None;
            }
        }
        let _ = p;
    }
    parent
}

/// VA 0051df00: index < count ? data[index] promoted to double : 0.0.
/// `count` is the canon count field; `data` backs it.
pub fn scalar_at(data: &[f32], count: u32, index: u32) -> f64 {
    if index < count {
        data[index as usize] as f64
    } else {
        0.0
    }
}

/// Holder for VA 0050c980.
pub struct FieldPtr {
    pub value30: u32,
}

/// VA 0050c980: a present receiver yields a reference to its field at
/// offset 0x30; an absent receiver yields none.
pub fn field_ptr(receiver: Option<&FieldPtr>) -> Option<&u32> {
    match receiver {
        Some(r) => Some(&r.value30),
        None => None,
    }
}
