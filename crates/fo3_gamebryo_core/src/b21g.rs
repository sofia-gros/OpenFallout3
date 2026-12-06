//! Seventh batch: entry append, element shift, binary flag load,
//! guarded global update, INI write, and keyword flag strings.

// 00c47ae0: append entry 6: grow (capacity + 10, true) when
// count + 1 reaches capacity; write 6 at the count slot; the
// count increments.
pub struct AppendSix {
    pub base: usize,
    pub capacity: i32,
    pub count: i32,
}

pub fn append_entry_six(
    state: &mut AppendSix,
    grow: &mut dyn FnMut(i32, bool),
    write: &mut dyn FnMut(usize, i32, i32),
) {
    let cap = state.capacity;
    if state.count + 1 >= cap {
        grow(state.capacity + 10, true);
    }
    write(state.base, state.count, 6);
    state.count += 1;
}

// 00c48a10: shift elements: a positive delta grows when
// length + shift reaches capacity (by max(shift, 10)), copies
// backwards, optionally clears slots down to index 1 (slot 0 is
// not cleared), and adds the shift to the length. A negative
// delta copies forwards and subtracts, or zeroes the length when
// it does not exceed the shift.
pub struct ShiftArray {
    pub data: Vec<Option<usize>>,
    pub length: i32,
    pub capacity: i32,
}

pub fn shift_elements(state: &mut ShiftArray, delta: i32, clear: bool, grow: &mut dyn FnMut(i32, bool)) {
    if delta > 0 {
        let shift = delta;
        if state.length + shift >= state.capacity {
            let grow_by = if shift > 10 { shift } else { 10 };
            grow(state.capacity + grow_by, true);
            state.capacity += grow_by;
        }
        let needed = (state.length + shift) as usize;
        if state.data.len() < needed {
            state.data.resize(needed, None);
        }
        let mut i = state.length + shift - 1;
        while i >= shift {
            let v = state.data[(i - shift) as usize];
            state.data[i as usize] = v;
            i -= 1;
        }
        if clear {
            while i > 0 {
                state.data[i as usize] = None;
                i -= 1;
            }
        }
        state.length += shift;
    } else if delta < 0 {
        let neg = -delta;
        if state.length > neg {
            let mut j = 0;
            while j < state.length - neg {
                let v = state.data[(j + neg) as usize];
                state.data[j as usize] = v;
                j += 1;
            }
            state.length -= neg;
        } else {
            state.length = 0;
        }
    }
}

// 00c45220: load binary flags: base load; two booleans read into
// the flag fields; a third boolean feeds the flag setter.
pub struct LoadFlags {
    pub flag_ae: bool,
    pub flag_af: bool,
}

pub fn load_binary_flags(
    state: &mut LoadFlags,
    stream: usize,
    base_load: &mut dyn FnMut(usize),
    read_bool: &mut dyn FnMut(usize) -> bool,
    set_flag: &mut dyn FnMut(bool),
) {
    base_load(stream);
    state.flag_ae = read_bool(stream);
    state.flag_af = read_bool(stream);
    let third = read_bool(stream);
    set_flag(third);
}

// 00c454c0: serialise named values: base seam; three byte values
// format with their names and add in order ae, af, ad; the bool
// (ac != 0) formats with its name and adds last.
pub fn serialise_named_values(
    stream: usize,
    byte_ae: u8,
    byte_af: u8,
    byte_ad: u8,
    byte_ac: u8,
    base: &mut dyn FnMut(usize),
    format_byte: &mut dyn FnMut(&str, u8) -> u32,
    format_bool: &mut dyn FnMut(&str, bool) -> u32,
    add: &mut dyn FnMut(usize, u32),
) {
    base(stream);
    let a = format_byte("flag_ae_name", byte_ae);
    add(stream, a);
    let b = format_byte("flag_af_name", byte_af);
    add(stream, b);
    let c = format_byte("flag_ad_name", byte_ad);
    add(stream, c);
    let d = format_bool("flag_ac_name", byte_ac != 0);
    add(stream, d);
}

// 00c459d0: guarded global update: the flag starts true; with a
// non-zero argument the check seam decides it, otherwise the
// reset seam runs with 0. When the flag holds, the critical
// section is entered; failure decrements the counter and clears
// the object's first word when it reaches zero, then returns.
// Success runs the update and the truncate, leaves the section,
// and applies the same counter step.
pub struct GuardState {
    pub counter: i32,
    pub object_word: u32,
}

pub fn guarded_global_update(
    state: &mut GuardState,
    a1: u8,
    check: &mut dyn FnMut() -> bool,
    reset: &mut dyn FnMut(i32),
    try_enter: &mut dyn FnMut() -> bool,
    update: &mut dyn FnMut(),
    truncate: &mut dyn FnMut(),
    leave: &mut dyn FnMut(),
) {
    let mut flag = true;
    if a1 != 0 {
        flag = check();
    } else {
        reset(0);
    }
    if flag {
        let got = try_enter();
        if !got {
            state.counter -= 1;
            if state.counter == 0 {
                state.object_word = 0;
            }
            return;
        }
    }
    if flag {
        update();
        truncate();
        leave();
        state.counter -= 1;
        if state.counter == 0 {
            state.object_word = 0;
        }
    }
}

// line443: INI write setting: no name returns false. A missing
// handle opens (mode 1) and is closed afterwards only when this
// call opened it. The value formats by type: 6 raw string, 1/3
// "%d", 5 "%.4f", 7 three colour bytes "%u,%u,%u" (top three),
// 8 four bytes "%u,%u,%u,%u", 2/4/other "%u". The write seam's
// non-zero result is the return.
pub struct IniSetting<'a> {
    pub name: Option<&'a str>,
    pub ty: i32,
    pub data_str: Option<&'a str>,
    pub data_int: i32,
    pub data_float: f32,
    pub data_uint: u32,
}

pub struct IniFileState {
    pub handle_open: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn write_ini_setting(
    file: &mut IniFileState,
    setting: &IniSetting,
    open: &mut dyn FnMut(&mut IniFileState, i32),
    close: &mut dyn FnMut(&mut IniFileState),
    type_of: &mut dyn FnMut(&str) -> i32,
    main_name: &mut dyn FnMut(&IniSetting) -> String,
    before_colon: &mut dyn FnMut(&IniSetting) -> String,
    write: &mut dyn FnMut(&str, &str, Option<&str>) -> i32,
) -> bool {
    let mut result = false;
    if setting.name.is_some() {
        let opened_here = !file.handle_open;
        if opened_here {
            open(file, 1);
        }
        if file.handle_open {
            let ty = type_of(setting.name.unwrap());
            let dir = main_name(setting);
            let left = before_colon(setting);
            let text;
            let value: Option<&str> = match ty {
                6 => setting.data_str,
                1 | 3 => {
                    text = format!("{}", setting.data_int);
                    Some(text.as_str())
                }
                5 => {
                    text = format!("{:.4}", setting.data_float);
                    Some(text.as_str())
                }
                7 => {
                    let u = setting.data_uint;
                    text = format!("{},{},{}", (u >> 24) & 0xff, (u >> 16) & 0xff, (u >> 8) & 0xff);
                    Some(text.as_str())
                }
                8 => {
                    let u = setting.data_uint;
                    text = format!("{},{},{},{}", (u >> 24) & 0xff, (u >> 16) & 0xff, (u >> 8) & 0xff, u & 0xff);
                    Some(text.as_str())
                }
                _ => {
                    text = format!("{}", setting.data_uint);
                    Some(text.as_str())
                }
            };
            result = write(&dir, &left, value) != 0;
        }
        if opened_here {
            close(file);
        }
    }
    result
}

// 00c43220: keyword flags: base seam; the global token interns
// and inserts at the size position; nine flag names format with
// their bit values and add in order.
pub fn append_keyword_flags(
    flags: u32,
    arr: usize,
    global_token: usize,
    base: &mut dyn FnMut(usize),
    intern_ref: &mut dyn FnMut(usize) -> u32,
    insert_at: &mut dyn FnMut(usize, u32),
    intern_bool: &mut dyn FnMut(&str, bool) -> u32,
    add: &mut dyn FnMut(usize, u32),
) {
    base(arr);
    let v = intern_ref(global_token);
    insert_at(arr, v);
    let names: [(&str, u32); 9] = [
        ("bAnimated", 1),
        ("bHavok", 2),
        ("bRagDoll", 4),
        ("bComplex", 8),
        ("bAddon", 0x10),
        ("bEditorMarker", 0x20),
        ("bDynamic", 0x40),
        ("bArticulated", 0x80),
        ("bIKTarget", 0x100),
    ];
    // the second entry also inserts at the size position in the
    // original; the remaining entries use the plain add
    let mut first = true;
    for (name, bit) in names {
        let e = intern_bool(name, (flags & bit) != 0);
        if first {
            insert_at(arr, e);
            first = false;
        } else {
            add(arr, e);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_positive_and_clear() {
        let mut s = ShiftArray { data: vec![Some(1), Some(2), None, None, None], length: 2, capacity: 8 };
        shift_elements(&mut s, 2, true, &mut |_, _| {});
        assert_eq!(s.length, 4);
        assert_eq!(s.data[2], Some(1));
        assert_eq!(s.data[3], Some(2));
        assert_eq!(s.data[1], None);
        assert_eq!(s.data[0], Some(1)); // slot 0 keeps its value
    }

    #[test]
    fn shift_negative() {
        let mut s = ShiftArray { data: vec![Some(1), Some(2), Some(3)], length: 3, capacity: 8 };
        shift_elements(&mut s, -1, false, &mut |_, _| {});
        assert_eq!(s.length, 2);
        assert_eq!(s.data[0], Some(2));
        assert_eq!(s.data[1], Some(3));
    }

    #[test]
    fn guard_counter_paths() {
        let mut st = GuardState { counter: 1, object_word: 9 };
        guarded_global_update(&mut st, 1, &mut || true, &mut |_| {}, &mut || false, &mut || {}, &mut || {}, &mut || {});
        assert_eq!(st.counter, 0);
        assert_eq!(st.object_word, 0);
    }
}
