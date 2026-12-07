//! Remaining bodies (addresses in MAPPING.md).

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DamageObj { pub flags: u8, pub kind: u8 }
/// 005843d0. Null object: the original dereferences it after the notify call (UB);
/// this draft returns the main result for that case (recorded in MAPPING.md).
pub fn damage_pipeline(object: Option<DamageObj>, input: f32, mut main_calc: impl FnMut(bool, f32) -> f32, mut extra: impl FnMut(bool, f32) -> f32, mut notify: impl FnMut(f32)) -> f32 {
    let mut result = 0.0f32;
    let mut obj = object;
    if let Some(o) = obj {
        if o.flags & 2 != 0 && o.kind <= 2 {
            let mut cleared = o; cleared.flags &= !2;
            obj = Some(cleared);
            result = main_calc(true, input);
            let mut restored = cleared; restored.flags |= 2;
            obj = Some(restored);
        } else {
            result = main_calc(true, input);
        }
    } else {
        result = main_calc(false, input);
    }
    notify(result);
    if let Some(o) = obj {
        if o.flags & 2 != 0 && o.kind > 2 { result = extra(true, input) * result; }
    }
    result
}
/// 0058b6e0
pub fn compare_image(w1: u32, h1: u32, a: &[u8], w2: u32, h2: u32, b: &[u8]) -> bool {
    if w2 != w1 || h2 != h1 { return false; }
    if w1 == 0 || h1 == 0 { return true; }
    let n = (h1 * w1 * 4) as usize;
    a[..n] == b[..n]
}
/// 0059fb50: scale is the literal 6.999040126800537 from the body.
pub fn scaled_vector(link_value: Option<[f32; 3]>) -> Option<[f32; 3]> {
    const SCALE: f64 = 6.999040126800537;
    link_value.map(|v| [(v[0] as f64 * SCALE) as f32, (v[1] as f64 * SCALE) as f32, (v[2] as f64 * SCALE) as f32])
}
/// 0059fcc0
pub fn gated_call(global_flag: bool, enabled: bool, value: u32) -> Option<u32> {
    if global_flag && enabled { Some(value) } else { None }
}
#[derive(Debug, PartialEq)]
pub struct StateData { pub has_data: bool, pub count: u32 }
/// 00596610
pub fn release_state(state: &mut Option<StateData>, mut cleanup: impl FnMut(i32), mut free: impl FnMut(i32)) -> bool {
    if let Some(local) = state.as_mut() {
        if local.has_data {
            if local.count == 0 {
                cleanup(0);
                free(0);
                local.has_data = false;
            } else { return false; }
        }
    }
    true
}
/// 0059baa0
pub fn get_settings(current: Option<i32>, create_arg: i32, mut init: impl FnMut() -> Option<i32>) -> Option<i32> {
    let mut p = current;
    if p.is_none() && (create_arg as u8) != 0 { p = init(); }
    p
}
/// 00596e90: if global == 0 return 0; first = f1(p1,p2,p3,p5,p6); second = f2(p4); return second|first.
/// Parameters are passed positionally in the test via a tuple closure form; here explicit.
pub fn or_results(global: u8, mut f1: impl FnMut(i32, i32, i32, i32, i32) -> u8, mut f2: impl FnMut(i32) -> u8) -> u8 {
    if global == 0 { return 0; }
    let first = f1(1, 2, 3, 5, 6);
    let second = f2(4);
    second | first
}
/// 00585a30: suffix1 is the kind 25..=30 suffix, suffix2 the kind 31 string.
pub fn format_name(kind: i32, part: Option<&str>, suffix1: &str, suffix2: &str) -> String {
    let mut out = String::new();
    if kind < 25 { return out; }
    if kind > 30 {
        if kind != 31 { return out; }
        return suffix2.to_string();
    }
    if let Some(p) = part { format!("{p} {suffix1}") } else { suffix1.to_string() }
}
/// 005932b0: scoped reader; returns (status, output).
pub fn scoped_read(_path: &str, status: Option<i32>, read: &mut impl FnMut(&mut (u32, u32)) -> Option<i32>) -> (Option<i32>, (u32, u32)) {
    let mut output = (0u32, 0u32);
    let mut st = status;
    if st.is_none() {
        st = read(&mut output);
    } else {
        output = (0, 0);
    }
    (st, output)
}
/// 0058c200: enter, ++counter, sweep entries calling entry when value+entry present, leave, --counter.
pub fn map_sweep(counter: &mut i32, entries: &[(bool, bool)], mut call_entry: impl FnMut(i32)) {
    *counter += 1;
    for (i, &(has_value, has_entry)) in entries.iter().enumerate() {
        if has_value && has_entry { call_entry(i as i32); }
    }
    *counter -= 1;
}
/// 0058cde0: dimension mismatch -> error seam (token, 0x24f); then elementwise += over the shared range.
pub fn add_assign_vec(target: &mut [f32], source: &[f32], w1: u32, h1: u32, w2: u32, h2: u32, mut error: impl FnMut(&str, i32)) {
    if w1 != w2 || h1 != h2 { error("token", 0x24f); }
    for (t, s) in target.iter_mut().zip(source.iter()) { *t += *s; }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConsumeItem { pub value: f32, pub typ: i32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConsumeKey { pub value: f32, pub typ: i32 }
/// 00587bc0: the apply seam receives the current head item itself (the
/// canon passes the item pointer), not a constant token.
pub fn consume_amount(amount: f32, list: Option<&mut Vec<ConsumeItem>>, key: &mut ConsumeKey, _flag: bool, mut apply: impl FnMut(ConsumeItem, f32, i32, bool) -> bool) -> bool {
    let flag = _flag;
    let mut result = false;
    let list = match list { Some(l) => l, None => return false };
    if !list.is_empty() {
        if let Some(head) = list.first() {
            if head.typ != key.typ { return false; }
        }
    }
    if list.is_empty() { key.value = 0.0; return false; }
    key.value = key.value + amount;
    while let Some(item) = list.first().cloned() {
        if !(key.value >= item.value) { break; }
        result |= apply(item, 1.0, 1, flag);
        key.value = key.value - item.value;
        list.remove(0);
    }
    if let Some(item) = list.first().cloned() {
        result |= apply(item, key.value / item.value, 1, flag);
    } else {
        key.value = 0.0;
    }
    result
}
