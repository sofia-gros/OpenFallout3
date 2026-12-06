// Form/actor query rows. The forwarded getter (canon 0x00766020,
// landed in wave A6) is a named seam: callers pass its result in.

// 0x006f6fd0
pub fn form_type_is_24(form_type: Option<u8>) -> bool {
    match form_type { Some(t) => t == 24, None => false }
}

// 0x006f7020: table is the global pointer table (canon 0x00f6ee80);
// table[index][type_id] compared against 13. Short-circuit: the
// table is only read when the flags bit is clear.
pub fn model_flag_query(
    data: Option<(i32, u8)>,
    type_id: usize,
    table: &[Vec<i32>],
) -> bool {
    if let Some((index, flags)) = data {
        if index != -1 {
            if (flags & 1) != 0 { return true; }
            if table[index as usize][type_id] == 13 { return true; }
        }
    }
    false
}

// 0x006f9c70
pub fn actor_ready_query(
    blocked: bool,
    value_at_14: f32,
    threshold: f32,
    form: Option<(u32, u8)>,
) -> bool {
    if blocked { return false; }
    let mut result = true;
    if value_at_14 > threshold {
        result = false;
    } else if let Some((flags, flags23)) = form {
        if ((flags >> 12) & 1) != 0 && (flags23 & 1) == 0 { result = false; }
    }
    result
}

// 0x005a3d30: kind seam is canon 0x005ad6b0 (landed IDENT146 lane);
// canon calls it twice on the nonzero path (short-circuit ||), and
// that call pattern is preserved via FnMut.
pub fn item_stack_count(
    has_item: bool,
    kind: &mut dyn FnMut() -> i32,
    count: &dyn Fn() -> i32,
    form_type: i32,
) -> i32 {
    if !has_item { return 0; }
    if kind() == 0 || kind() == 3 { return 1; }
    let c = count();
    if c > 0 { return c; }
    if form_type == 0x1c { return 1; }
    if form_type == 2 || form_type == 3 || form_type == 0x1a { return i32::MAX; }
    0
}
