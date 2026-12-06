//! m22: sound construction, typed item activation, cached stage text, widget construction.
use crate::common::*;

// ---- 00541c70: sound construction ----

#[derive(Default)]
pub struct SoundState {
    pub vptr_main: u32,
    pub vptr_secondary: u32,
    pub f34: u32,
    pub w38: u16,
    pub w3a: u16,
    pub f3c: u32,
    pub w40: u16,
    pub w42: u16,
    pub f48: u32,
    pub b44: u8,
    pub b45: u8,
    pub b46: u8,
    pub b47: u8,
    pub w4c: u16,
    pub w4e: u16,
    pub w58: u16,
    pub f5c: u32,
    pub f60: u32,
    pub f64: u32,
    pub b04: u8,
    pub w50: u16,
    pub w52: u16,
    pub w54: u16,
    pub w56: u16,
    pub w5a: u16,
}

/// Canon order: base construction; the secondary table pointer takes
/// its first value, fields 34/38/3A zero; then both table pointers
/// take their final values; the zero run; byte 04 = 0x0D; the defaults
/// 100, 50, 20, 5, 80 and field 5C = 0x80.
pub fn construct_sound(state: &mut SoundState, trace: &mut Trace) {
    ev(trace, "base-construct".into());
    state.vptr_secondary = 0x00dd_18e4;
    state.f34 = 0;
    state.w38 = 0;
    state.w3a = 0;
    state.vptr_main = 0x00de_078c;
    state.vptr_secondary = 0x00de_0774;
    state.f3c = 0;
    state.w40 = 0;
    state.w42 = 0;
    state.f48 = 0;
    state.b45 = 0;
    state.b44 = 0;
    state.b46 = 0;
    state.w4c = 0;
    state.b47 = 0;
    state.w4e = 0;
    state.w58 = 0;
    state.f60 = 0;
    state.f64 = 0;
    state.b04 = 0x0d;
    state.w50 = 100;
    state.w52 = 50;
    state.w54 = 20;
    state.w56 = 5;
    state.w5a = 80;
    state.f5c = 0x80;
}

// ---- 0055c9c0: activate item by type ----

/// Walk the item list: the terminal node returns false. On a type
/// match: when flag f1 is clear or f3 is set, set f0 and call v48(2);
/// raise the max byte to arg when larger; run the item's apply with 0;
/// call v48 with the sign-bit value; return true.
pub fn activate_item_by_type(
    items: &[u8],
    arg: u8,
    flags: (bool, bool),
    max_byte: &mut u8,
    flag_f0: &mut bool,
    trace: &mut Trace,
) -> bool {
    for ty in items {
        if *ty == arg {
            if !flags.0 || flags.1 {
                *flag_f0 = true;
                ev(trace, "v48:2".into());
            }
            if arg > *max_byte {
                *max_byte = arg;
            }
            ev(trace, format!("item-apply:{}", arg));
            ev(trace, "v48:sign-bit".into());
            return true;
        }
    }
    false
}

// ---- 0055e990: cached quest stage text ----

/// Null quest returns null. A different stage item refreshes the
/// global cache: clear the cached string, resolve the quest's source
/// file (missing source or zero offset returns null), seek to the
/// offset, and verify the first chunk's type byte against the quest
/// type's code. Then scan chunks: QSTD chunks count up to the item's
/// index (setting the found flag on equality); a CNAM chunk while
/// found reads its text into the cache. The cached text returns as
/// soon as it exists; exhausting the chunks returns whatever the
/// cache holds (null when empty).
pub fn stage_item_text(
    has_quest: bool,
    is_cached_item: bool,
    source_ok: bool,
    file_offset: u32,
    seek_ok: bool,
    type_code_ok: bool,
    index: u8,
    chunks: &[u32],
    cnam_text: Option<&str>,
    cached_text: &mut Option<String>,
) -> Option<String> {
    if !has_quest {
        return None;
    }
    if !is_cached_item {
        *cached_text = None;
        if !source_ok || file_offset == 0 {
            return None;
        }
        if !seek_ok {
            return None;
        }
        if !type_code_ok {
            return None;
        }
        let mut found = false;
        let mut current: u8 = 0;
        for chunk in chunks {
            match *chunk {
                0x5444_5351 => {
                    if current == index {
                        found = true;
                    }
                    current = current.wrapping_add(1);
                }
                0x4d41_4e43 => {
                    if found {
                        *cached_text = cnam_text.map(|s| s.to_string());
                    }
                }
                _ => {}
            }
            if cached_text.is_some() {
                return cached_text.clone();
            }
        }
    }
    cached_text.clone()
}

// ---- 005507d0: widget form construction ----

/// Sixteen table-pointer stores (opaque global tables), byte 04 =
/// 0x2B, the owner init call, four setter calls on the +0x90 widget
/// ((0x32,0), (1,0), (2,0), (2,0)), and — when the manager byte at
/// 0x5A6 is zero — one setter on the +0x30 widget with the global
/// value.
pub fn construct_widget_form(manager_byte_zero: bool, global_value: i32, trace: &mut Trace) {
    ev(trace, "store-vtables:16".into());
    ev(trace, "byte04:0x2b".into());
    ev(trace, "owner-init".into());
    ev(trace, "widget90-set:0x32:0".into());
    ev(trace, "widget90-set:1:0".into());
    ev(trace, "widget90-set:2:0".into());
    ev(trace, "widget90-set:2:0".into());
    if manager_byte_zero {
        ev(trace, format!("widget30-set:{}", global_value));
    }
}
