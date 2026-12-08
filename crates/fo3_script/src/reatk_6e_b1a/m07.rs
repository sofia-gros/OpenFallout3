//! m07: 0x006f9ef0, 0x006f9f20, 0x006f9fd0, 0x006fa000, 0x006fa030,
//! 0x006fa060, 0x006fa0e0, 0x006faa60.
use crate::reatk_6e_b1a::{e, Log};

// ---- 0x006f9ef0: child dispatch if active, else the embedded table ----
pub fn dispatch_child_or_table(
    child: Option<i32>,
    log: &mut Log,
    child_call: &mut dyn FnMut() -> i32,
    table_invoke: &mut dyn FnMut() -> i32,
) -> i32 {
    if let Some(active) = child {
        if active != 0 {
            let r = child_call();
            e(log, format!("child_call(table)->{r}"));
            return r;
        }
    }
    let r = table_invoke();
    e(log, format!("table_invoke(table)->{r}"));
    r
}

// ---- 0x006f9f20: child dispatch if its field is set, else the table ----
pub fn dispatch_child_or_table_b(
    child_field: Option<i32>,
    log: &mut Log,
    child_call: &mut dyn FnMut() -> i32,
    table_invoke: &mut dyn FnMut() -> i32,
) -> i32 {
    if let Some(f) = child_field {
        if f != 0 {
            let r = child_call();
            e(log, format!("child_call_b(table)->{r}"));
            return r;
        }
    }
    let r = table_invoke();
    e(log, format!("table_invoke_b(table)->{r}"));
    r
}

// ---- 0x006f9fd0: forward to the owner, or call the sub-object ----
pub fn forward_or_virtual(owner: Option<i32>, log: &mut Log) {
    match owner {
        Some(f) if f != 0 => {
            e(log, "owner_forward(sub)".into());
        }
        _ => {
            e(log, "sub_virtual10()".into());
        }
    }
}

// ---- 0x006fa000: context value if available, else the cache ----
pub fn context_or_cache(
    context_available: Option<u32>,
    log: &mut Log,
    context_get: &mut dyn FnMut() -> u32,
    cache_get: &mut dyn FnMut() -> u32,
) -> u32 {
    if let Some(a) = context_available {
        if a != 0 {
            let r = context_get();
            e(log, format!("context_get(cache)->{r}"));
            return r;
        }
    }
    let r = cache_get();
    e(log, format!("cache_get()->{r}"));
    r
}

// ---- 0x006fa030: same dispatch shape as 0x006f9f20, other callees ----
pub fn dispatch_child_or_table_c(
    child_field: Option<i32>,
    log: &mut Log,
    child_call: &mut dyn FnMut() -> i32,
    table_invoke: &mut dyn FnMut() -> i32,
) -> i32 {
    if let Some(f) = child_field {
        if f != 0 {
            let r = child_call();
            e(log, format!("child_call_c(table)->{r}"));
            return r;
        }
    }
    let r = table_invoke();
    e(log, format!("table_invoke_c(table)->{r}"));
    r
}

// ---- 0x006fa060: process value if enabled, else the values object ----
pub fn process_or_values(
    process_enabled: Option<bool>,
    log: &mut Log,
    process_value: &mut dyn FnMut() -> f32,
    values_value: &mut dyn FnMut() -> f32,
) -> f32 {
    if let Some(enabled) = process_enabled {
        if enabled {
            let r = process_value();
            e(log, format!("process_value(values)->{r}"));
            return r;
        }
    }
    let r = values_value();
    e(log, format!("values_slot28()->{r}"));
    r
}

// ---- 0x006fa0e0: process value unless its flag bit redirects ----
#[derive(Clone, Copy)]
pub struct ProcVal {
    pub flags: u32,
    pub inner: u32,
}

pub fn process_value_or_sub(
    process_val: Option<ProcVal>,
    log: &mut Log,
    reread: &mut dyn FnMut() -> Option<ProcVal>,
    sub_call: &mut dyn FnMut() -> u32,
) -> u32 {
    if let Some(first) = process_val {
        let _ = first;
        // The field is volatile in the original: it is tested, then loaded
        // again for use.
        let v = reread();
        e(log, "value_reread()".into());
        match v {
            None => return 0,
            Some(val) => {
                if (val.flags >> 11) & 1 != 0 {
                    e(log, format!("value_inner({})", val.inner));
                    return val.inner;
                }
            }
        }
    }
    let r = sub_call();
    e(log, format!("sub_virtual12()->{r}"));
    r
}

// ---- 0x006faa60: find an amount by key in a linked list ----
pub fn find_amount(list: &[Option<(i32, u32)>], key: u32) -> f32 {
    for node in list {
        match node {
            None => break,
            Some((amount, k)) => {
                if *k == key {
                    return *amount as f32;
                }
            }
        }
    }
    0.0
}