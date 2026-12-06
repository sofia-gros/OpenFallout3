// Flag / predicate drafts. Canon addresses in comments are evidence only.

// 0x004e5f60: if data present: enabled ? flags |= mask : flags &= !mask.
pub fn apply_mask(data_flags: Option<&mut u32>, mask: u32, enabled: bool) {
    if let Some(f) = data_flags {
        if enabled { *f |= mask; } else { *f &= !mask; }
    }
}

// 0x004e63b0: a = !tls; if a&1: b = !field244; if b&1 return 1; else 0.
pub fn tls_negated_flag(tls: u8, field: u8) -> i32 {
    let a = !tls;
    if a & 1 != 0 {
        let b = !field;
        if b & 1 != 0 { return 1; }
    }
    0
}

// Shared container offset rule used by several canon bodies (type 0x1b -> +0x30, 0x2a/0x2b -> +0x64).
pub fn container_offset(form_type: u8) -> Option<usize> {
    match form_type {
        0x1b => Some(0x30),
        0x2a | 0x2b => Some(0x64),
        _ => None,
    }
}

// 0x004e6810: if manager predicate (flag 0x400000) true return !extra_bit8() else extra_bit8().
pub fn manager_gated_bit(manager_pred: bool, extra_bit8: impl Fn() -> bool) -> bool {
    if manager_pred { !extra_bit8() } else { extra_bit8() }
}

// 0x004e6850: default 0x3a; type 0x2a->0x3b, 0x2b->0x3c; type 0x33: masked field selects 0x3d..0x40.
pub fn form_type_value(form: Option<(u8, i32)>) -> i32 {
    let mut result = 0x3a;
    if let Some((t, field)) = form {
        match t {
            0x2a => result = 0x3b,
            0x2b => result = 0x3c,
            0x33 => match field & 0xf0000 {
                0x10000 => result = 0x3d,
                0x20000 => result = 0x3e,
                0x40000 => result = 0x3f,
                0x80000 => result = 0x40,
                _ => {}
            },
            _ => {}
        }
    }
    result
}

// 0x004e6980: only when target byte == 0x22 ('"'): value!=0 sets bit 0x200 else clears it.
pub fn apply_quote_flag(target_byte: u8, flags: u32, value: u8) -> u32 {
    let mut flags = flags;
    if target_byte == 0x22 {
        if value != 0 { flags |= 0x200; } else { flags &= 0xFFFF_FDFF; }
    }
    flags
}

// 0x004e6ab0: node present and (node_word >> 15) & 1 -> true.
pub fn node_bit15(node_word: Option<u32>) -> bool {
    let mut result = false;
    if let Some(w) = node_word {
        if ((w >> 15) as u8) & 1 != 0 { result = true; }
    }
    result
}

// 0x004e6ad0: own flags & 0x8000 -> true; else parent bit15 -> true; else false.
pub fn flag15_or_parent(flags: u32, parent_flags: Option<u32>) -> bool {
    if flags & 0x8000 != 0 { return true; }
    if let Some(p) = parent_flags {
        if ((p >> 15) & 1) != 0 { return true; }
    }
    false
}

// 0x004e6bc0: inner present -> inner virtual result (seam), else 0.
pub fn inner_char(inner: Option<impl Fn() -> i8>) -> i8 {
    match inner { Some(f) => f(), None => 0 }
}

// 0x004e8050: only arg==4 computes set/clear of flag 0x800000 via manager-gated bit; always forwards arg to sub.
pub fn apply_arg4_flag(arg: i32, manager_pred: bool, extra_bit8: impl Fn() -> bool, mut set_flag: impl FnMut(u32), mut clear_flag: impl FnMut(u32), mut forward: impl FnMut(i32)) {
    if arg == 4 {
        let set = if manager_pred { !extra_bit8() } else { extra_bit8() };
        if set { set_flag(0x800000); } else { clear_flag(0x800000); }
    }
    forward(arg);
}

// 0x004e8f90: form present and type in {0x0d,0x15,0x17,0x1c,0x1e,0x22,0x23} -> true.
pub fn is_listed_form_type(form_type: Option<u8>) -> bool {
    if let Some(t) = form_type {
        match t { 0x0d | 0x15 | 0x17 | 0x1c | 0x1e | 0x22 | 0x23 => return true, _ => {} }
    }
    false
}

// 0x004e91d0: item absent -> false; else manager check(item, 0).
pub fn manager_check_item(item: Option<u32>, check: impl Fn(u32, i32) -> bool) -> bool {
    match item { None => false, Some(it) => check(it, 0) }
}

// 0x004eb790: only form type 0x1e: compute updated flags (bit 0x200 by enabled); if extra object:
// when disabling run cleanup first, then manager set(*object, enabled); store flags last.
pub fn light_flag_update(form_type: u8, flags: u32, enabled: bool, extra_object: Option<u32>, mut cleanup: impl FnMut(), mut manager_set: impl FnMut(u32, bool)) -> u32 {
    let mut flags = flags;
    if form_type == 0x1e {
        let mut updated = flags;
        if enabled { updated |= 0x200; } else { updated &= !0x200; }
        if let Some(obj) = extra_object {
            if !enabled { cleanup(); }
            manager_set(obj, enabled);
        }
        flags = updated;
    }
    flags
}

// 0x004eb8f0: file present and all four gates clear and not master -> true; else persistent (flags & 0x400).
pub fn is_loadable_or_persistent(file: Option<(bool, bool, bool, bool)>, flags: u32) -> bool {
    if let Some((handler_busy, loading, handler_flag, is_master)) = file {
        if !handler_busy && !loading && !handler_flag && !is_master { return true; }
    }
    flags & 0x400 != 0
}

// 0x004e8a70: if byte0b&1: resolve chain; bl = chain byte5 &1; if flags bit26 set return bl==0; else bl.
pub fn chained_bit(byte0b: u8, flags: u32, chain_byte5: Option<u8>) -> u8 {
    let mut bl: u8 = 0;
    if byte0b & 1 != 0 {
        if let Some(b) = chain_byte5 { bl = b & 1; }
        if ((flags >> 0x1a) as u8) & 1 != 0 { return (bl == 0) as u8; }
    }
    bl
}

// 0x004e8790: store cell; if no extra: state value = cell value rule; if self==global player: global flag=false.
// Then if actor and process present: process update. Returns (state_value_written, global_flag_after, process_called).
pub fn assign_cell_state(
    has_extra: bool,
    has_state: bool,
    cell_value: Option<f32>,
    is_player: bool,
    global_flag: bool,
    is_actor: bool,
    has_process: bool,
) -> (Option<f32>, bool, bool) {
    let mut global_flag = global_flag;
    let mut written = None;
    if !has_extra {
        if has_state {
            written = Some(cell_value.unwrap_or(-f32::MAX));
        }
        if is_player { global_flag = false; }
    }
    let process_called = is_actor && has_process;
    (written, global_flag, process_called)
}

// Cell value helper from the same canon body: cell present and flags&2 -> callee value else -FLT_MAX.
pub fn cell_value_rule(cell: Option<(u32, f32)>) -> f32 {
    match cell {
        Some((flags, v)) if flags & 2 != 0 => v,
        _ => -f32::MAX,
    }
}

// 0x004edf90: manager id check true -> true; types 0x21,0x25,0x26,0x27 -> false;
// type 0x20 requires marker (base present and virtual true); otherwise true.
pub fn type_gate(id_check: bool, base_type: Option<u8>, marker: bool) -> bool {
    if id_check { return true; }
    match base_type {
        Some(0x21) | Some(0x25) | Some(0x26) | Some(0x27) => return false,
        Some(0x20) => { if !marker { return false; } }
        _ => {}
    }
    true
}

// 0x004f4000: if state absent: create it with zeroed fields, cell value rule, global float constant,
// and both smart pointers cleared. Model returns the initialised field tuple.
pub fn ensure_state(state_present: bool, cell: Option<(u32, f32)>, global_const: f32) -> Option<(i32, i32, f32, f32, i32)> {
    if state_present { return None; }
    Some((0, 0, cell_value_rule(cell), global_const, 0))
}

// 0x004f6ad0: zero 28 bytes starting at type field (type..scale region model: 6 floats + type),
// scale=1.0, restore type; target: word0=0, float=+8 = -FLT_MAX; if not (global && tls bit2) run sub call.
pub fn reset_values(type_id: i32, target: Option<&mut (i32, f32)>, global_present: bool, tls_flags: u32, mut sub_call: impl FnMut()) -> (i32, [f32; 6], f32) {
    let values = [0.0f32; 6];
    let scale = 1.0f32;
    if let Some(t) = target {
        t.0 = 0;
        t.1 = -f32::MAX;
    }
    if !(global_present && (((tls_flags >> 2) as u8) & 1) != 0) {
        sub_call();
    }
    (type_id, values, scale)
}
