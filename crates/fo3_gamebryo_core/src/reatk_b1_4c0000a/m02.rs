//! Dispatch, forwarding and fallback-value bodies (addresses in
//! MAPPING.md).

/// Resolves the parent form: a null parent yields 0. A cell-typed
/// parent (0x39) is returned itself. A worldspace parent (0x41) is
/// resolved through the lookup seam with the coordinates converted
/// by the float-to-int seam and arithmetic-shifted right by 12,
/// evaluated x first, then y. Any other type yields 0.
pub fn resolve_form<FF, FL>(parent: Option<(u8, usize)>, x: f32, y: f32,
    float_to_int: FF, mut lookup: FL) -> usize
where FF: Fn(f32) -> i32, FL: FnMut(i32, i32) -> usize {
    match parent {
        None => 0,
        Some((0x39, token)) => token,
        Some((0x41, _)) => {
            let cell_x = float_to_int(x);
            let cell_y = float_to_int(y);
            lookup(cell_x >> 12, cell_y >> 12)
        }
        Some(_) => 0,
    }
}

/// Forwards this holder to the argument object: first the setup call
/// with (holder, 0x0C, 0), then the apply call with the holder's
/// word at offset 0x0C and 0, in that order.
pub fn forward_pair<FS, FA>(holder: usize, field0c: i32, mut setup: FS, mut apply: FA)
where FS: FnMut(usize, i32, i32), FA: FnMut(i32, i32) {
    setup(holder, 0x0C, 0);
    apply(field0c, 0);
}

/// Calls the callee seam with the item's words at offsets 0x18 and
/// 0x3C and the caller's third argument, in that order, then
/// returns 1 unconditionally.
pub fn forward_item<FC>(field18: i32, field3c: i32, third: i32, mut call: FC) -> u8
where FC: FnMut(i32, i32, i32) {
    call(field18, field3c, third);
    1
}

/// Value resolution with fallback: when the fetch seam (called
/// with flag 0) fails, the output is -2048.0 unless the source seam
/// yields a value (the source object and its value call are both
/// behind the seam; absent at either level keeps -2048.0), and the
/// result is false. When the fetch succeeds, the interpolation
/// seam's (ok, value) pair is returned verbatim.
pub fn resolve_value<FF, FS, FI>(key: i32, mut fetch: FF, mut source: FS, mut interp: FI) -> (bool, f32)
where FF: FnMut(i32, i32) -> bool, FS: FnMut() -> Option<f32>, FI: FnMut(i32) -> (bool, f32) {
    if !fetch(key, 0) {
        let mut value = -2048.0f32;
        if let Some(v) = source() {
            value = v;
        }
        return (false, value);
    }
    interp(key)
}

/// Picks the display name: the name seam is called once for the
/// emptiness test and, when it yields a string, a second time for
/// the return value, exactly as in the body. Otherwise the global
/// fallback string is used, replaced by the flagged string when
/// flag bit 0 is set.
pub fn pick_name<'a, FN>(mut name: FN, flags: u8, global: &'a str, flagged: &'a str) -> &'a str
where FN: FnMut() -> Option<&'a str> {
    if name().is_some() {
        return name().unwrap();
    }
    let mut result = global;
    if flags & 1 != 0 {
        result = flagged;
    }
    result
}

/// Bit test on the linked node's signed byte: only when the
/// owner's flag bit 0 is clear and the node exists. The byte is
/// sign-extended to a 32-bit int before the AND with (1 << bit),
/// as in the body.
pub fn bit_flag_check(flags: u8, bit: i32, node: Option<i8>) -> bool {
    if flags & 1 == 0 {
        if let Some(byte) = node {
            if ((1i32 << bit) & (byte as i32)) != 0 {
                return true;
            }
        }
    }
    false
}
