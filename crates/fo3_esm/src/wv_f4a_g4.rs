//! Third group of the 004a0000 block: cast-and-compare bodies,
//! constructors, and small serialize/notify behaviours.

/// 0x004ae840: resolves the input through the cast seam; on success it
/// registers the resolved form and copies its 8-word data block at
/// offset 0x48 into this form's block.
pub fn resolve_and_copy_block(
    cast_result: Option<[i32; 8]>,
    own_block: &mut [i32; 8],
    events: &mut Vec<&'static str>,
) {
    if let Some(typed) = cast_result {
        events.push("register_resolved");
        *own_block = typed;
    }
}

/// 0x004aee10: save sequence: reset, write the sub-object at offset
/// 0x30, open the model on the sub-object at offset 0x4c with the three
/// chunk tags in order, and finish.
pub fn save_sequence(events: &mut Vec<(&'static str, u32)>) {
    events.push(("reset", 0));
    events.push(("write_sub_30", 0));
    events.push(("model_begin_a", 0x4C44_4F4D));
    events.push(("model_begin_b", 0x5444_4F4D));
    events.push(("model_begin_c", 0x5344_4F4D));
    events.push(("finish", 0));
}

/// 0x004afde0: when the source is of the derived type (seam), the base
/// form data is copied from it.
pub fn copy_base_if_derived(is_derived: bool, events: &mut Vec<&'static str>) {
    if is_derived {
        events.push("copy_base");
    }
}

/// 0x004afe10: unresolved cast returns 1; otherwise the check seam's
/// byte decides, as an unsigned byte result.
pub fn cast_check_byte(cast_ok: bool, check: &dyn Fn() -> u8) -> u8 {
    if !cast_ok {
        return 1;
    }
    (check() != 0) as u8
}

/// 0x004b4380: unresolved cast returns true; a passing check seam
/// returns true; otherwise the field at offset 0x38 decides by
/// inequality with the resolved form's field.
pub fn cast_check_field38(
    cast_result: Option<i32>,
    check: &dyn Fn() -> bool,
    own_field38: i32,
) -> bool {
    let typed = match cast_result {
        None => return true,
        Some(v) => v,
    };
    if check() {
        return true;
    }
    own_field38 != typed
}

/// 0x004b5f00: unresolved cast returns true; a passing check seam
/// returns true; otherwise the two packed bytes at offset 0xc0 decide
/// by inequality.
pub fn cast_check_packed2(
    cast_result: Option<[u8; 2]>,
    check: &dyn Fn() -> bool,
    own_packed: [u8; 2],
) -> bool {
    let other = match cast_result {
        None => return true,
        Some(v) => v,
    };
    if check() {
        return true;
    }
    own_packed != other
}

/// 0x004ba350: cast-or-true shape (see g3) against its own seam pair.
pub fn cast_or_true_d(cast_ok: bool, check: &dyn Fn() -> u8) -> bool {
    if !cast_ok {
        return true;
    }
    check() != 0
}

/// 0x004ba320: when the cast resolves, the resolved value is registered.
pub fn cast_and_register_resolved(cast_ok: bool, events: &mut Vec<&'static str>) {
    if cast_ok {
        events.push("register_resolved");
    }
}

/// 0x004b7570: when the form exists and the reference is the player
/// (token seam), a type-1 notification fires, then the handler runs.
pub fn notify_player_form(
    form_present: bool,
    reference: u64,
    player_token: u64,
    events: &mut Vec<(&'static str, i32)>,
) {
    if form_present && reference == player_token {
        events.push(("notify", 1));
        events.push(("handle", 0));
    }
}

/// 0x004bffe0: when bit 3 of the flags word is not set, the flag seam
/// is invoked with 1.
pub fn ensure_flag_bit3(flags: u32, events: &mut Vec<i32>) {
    let is_set = ((flags >> 3) & 1) as u8;
    if is_set == 0 {
        events.push(1);
    }
}

/// 0x004a7d70: construction sets the form type to 0x16, zeroes the
/// value at offset 0x88, and registers through the register seam.
pub fn construct_form_16(events: &mut Vec<&'static str>) -> (u8, u32) {
    events.push("register_form");
    (0x16, 0)
}

/// 0x004ae190: construction sets the form type to 0x27, zeroes the
/// field at offset 0x84, registers, and sets the flag seam with 1.
pub fn construct_form_27(events: &mut Vec<&'static str>) -> (u8, i32) {
    events.push("register_form");
    events.push("set_flag_1");
    (0x27, 0)
}

/// 0x004b0020: resolves a form through the resolve seam (which fills
/// the form slot), then resolves the spell item through the cast seam
/// when a form was found.
pub fn resolve_spell_item(
    resolve: &dyn Fn(&mut Option<u64>),
    cast: &dyn Fn(u64) -> Option<u64>,
) -> Option<u64> {
    let mut form: Option<u64> = None;
    resolve(&mut form);
    match form {
        Some(f) => cast(f),
        None => None,
    }
}

/// 0x004b80e0: returns the sub-object's byte at offset 0xd8 when both
/// the object and its sub-object exist; otherwise returns 7.
pub fn sub_byte_or_seven(sub_value: Option<u8>) -> i32 {
    match sub_value {
        Some(v) => v as i32,
        None => 7,
    }
}

/// 0x004a18d0: adds the item through the list seam, then increments
/// the count (wrapping, as an unsigned counter).
pub fn list_add_count(count: &mut u32, events: &mut Vec<&'static str>) {
    events.push("list_add");
    *count = count.wrapping_add(1);
}

/// Event record for the buffer-serialize body.
#[derive(PartialEq, Debug)]
pub enum WriteEvent {
    EmitState,
    WriteByte(u8),
    WriteState([i32; 4]),
}

/// 0x004bfc20: emits the buffer state through the emit seam; when the
/// buffer flags word (read unaligned from offset 0x17 in the original)
/// has bit 1 set, writes one byte holding this owner's flag bit 0;
/// when the flags word's top bit is set, writes the 16-byte state.
pub fn serialize_buffer(
    buffer_flags: u32,
    own_flag_byte: u8,
    state: [i32; 4],
    events: &mut Vec<WriteEvent>,
) {
    events.push(WriteEvent::EmitState);
    if (buffer_flags >> 1) & 1 != 0 {
        events.push(WriteEvent::WriteByte(own_flag_byte & 1));
    }
    if buffer_flags & 0x8000_0000 != 0 {
        events.push(WriteEvent::WriteState(state));
    }
}
