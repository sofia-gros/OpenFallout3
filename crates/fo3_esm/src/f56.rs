//! Drafts for canon block f3blk_00560000.
use crate::be_a::Log;

// 0x0056b520: child null -> 0; value = child.field38; if value == 0xffffffff return child.fallback else value.
pub fn child_value(child: Option<(u32, u32)>) -> u32 {
    match child { None => 0, Some((value, fallback)) => if value == 0xffff_ffff { fallback } else { value } }
}

// 0x00578190: if second: manager slot58(second); Release(second). Then same for first.
// Release: dec refs; if 0, table[1] destroy; ref = 0.
pub fn release_pair(first: &mut Option<i32>, second: &mut Option<i32>, log: &mut Log) {
    if second.is_some() { log.rec("manager58(second)"); release_one(second, log); }
    if first.is_some() { log.rec("manager58(first)"); release_one(first, log); }
}
fn release_one(slot: &mut Option<i32>, log: &mut Log) {
    let refs = slot.unwrap() - 1;
    if refs == 0 { log.rec("destroy"); }
    *slot = None;
}

// 0x00563e40: walk list (advance before test): null entry breaks; if entry.key == key &&
// (key != 0 || entry.condition == 0) return entry.value.
pub fn lookup_entry(entries: &[Option<(u32, u32, u32)>], key: u32) -> Option<u32> {
    for e in entries {
        let (k, v, cond) = (*e)?;
        if k == key && (key != 0 || cond == 0) { return Some(v); }
    }
    None
}

// 0x00576ab0: a=center; b=center-width; ar=180-a; br=180-b (all f64 math on f32 inputs per canon
// double literals, narrowed per operation as written);
// angle>180 -> 0; b<=angle<=a -> (angle-b)/(a-b); ar<=angle<=br -> (br-angle)/(br-ar);
// a<angle<ar -> 1; else 0.
pub fn angle_weight(center: f32, width: f32, angle: f32) -> f32 {
    let a = center;
    let b = center - width;
    let ar = (180.0f64 - a as f64) as f32;
    let br = (180.0f64 - b as f64) as f32;
    if angle > 180.0 { return 0.0; }
    if angle <= a && angle >= b { return (angle - b) / (a - b); }
    if angle >= ar && angle <= br { return (br - angle) / (br - ar); }
    if angle > a && angle < ar { return 1.0; }
    0.0
}

// 0x00567e30: constructor: field0 = 0xde6e28, field4 = 0.
pub fn make_foo() -> (i32, i32) { (0xde6e28, 0) }

// 0x00563eb0: Update seam; count = nodes with item; run (count-1) bubble passes swapping
// adjacent items when second priority > first (priority = object byte or -1); return true.
pub fn sort_priorities(mut items: Vec<Option<i32>>, log: &mut Log) -> (Vec<Option<i32>>, bool) {
    log.rec("update");
    let count = items.iter().filter(|i| i.is_some()).count() as i32;
    for _ in 0..count - 1 {
        for j in 0..items.len().saturating_sub(1) {
            if let (Some(_), Some(_)) = (items[j], items[j + 1]) {
                let first = items[j].map(|p| p).unwrap_or(-1);
                let second = items[j + 1].map(|p| p).unwrap_or(-1);
                if second > first { items.swap(j, j + 1); }
            }
        }
    }
    (items, true)
}

// 0x00564270: for each array in list (null item breaks): if any element == value return that array index.
pub fn find_in_arrays(arrays: &[Option<Vec<usize>>], value: usize) -> Option<usize> {
    for (i, a) in arrays.iter().enumerate() {
        let arr = (*a).as_ref()?;
        if arr.iter().any(|v| *v == value) { return Some(i); }
    }
    None
}

// 0x0056d750: scalar-deleting destructor: run dtor seam; if flags & 1 free via heap seam; return this.
pub fn deleting_dtor(flags: u32, log: &mut Log) { log.rec("dtor"); if flags & 1 != 0 { log.rec("free"); } }

// 0x00570e20: p = field1c; call vtable[0x18c/4 = 99](p, a2, this); return its result.
pub fn trap_call(a2: i32, seam: impl Fn(i32) -> i32) -> i32 { seam(a2) }

// 0x0057b490: walk links: null item -> false; item.first==first && item.second==second -> true; end -> false.
pub fn pair_exists(items: &[Option<(i32, i32)>], first: i32, second: i32) -> bool {
    for it in items {
        match it { None => return false, Some((f, s)) => if *f == first && *s == second { return true; } }
    }
    false
}

// 0x0056b730: state=1; count += callback(this, first, second, &state, 1).
pub fn invoke_callback(count: &mut u32, first: u32, second: u32, cb: impl Fn(u32, u32, i32, u32) -> u32) {
    *count += cb(first, second, 1, 1);
}

// 0x00567e70: find node with value; if found return owner pointer (node addr - 4 modelled as index), else null.
pub fn find_owner(values: &[u32], value: u32) -> Option<usize> { values.iter().position(|v| *v == value) }

// 0x00564340: for each array (null breaks): search forward or reverse (by flag) for id match.
pub fn find_id(arrays: &[Option<Vec<Option<i32>>>], key: i32, reverse: bool) -> Option<(usize, usize)> {
    for (ai, a) in arrays.iter().enumerate() {
        let arr = (*a).as_ref()?;
        if reverse {
            for i in (0..arr.len()).rev() { if arr[i] == Some(key) { return Some((ai, i)); } }
        } else {
            for i in 0..arr.len() { if arr[i] == Some(key) { return Some((ai, i)); } }
        }
    }
    None
}

// 0x0056ac90: transpose the upper 3x3 of three 4-wide rows into dst entries.
pub fn transpose3(rows: [[f32; 4]; 3]) -> [[f32; 3]; 3] {
    let mut dst = [[0.0f32; 3]; 3];
    for r in 0..3 { for c in 0..3 { dst[c][r] = rows[r][c]; } }
    dst
}

// 0x0057ff70: TLS scope sets slot +0x298 to 0x21 and restores on exit; body returns
// inner ? inner.float44 : 0.0.
pub fn scoped_value(inner: Option<f32>, tls: &mut i32, log: &mut Log) -> f32 {
    let saved = *tls;
    *tls = 0x21;
    let result = inner.unwrap_or(0.0);
    *tls = saved;
    log.rec("tls_scope(0x21)");
    result
}

// 0x00563e80: if container null or count==0 the canon falls off the end (undefined result,
// recorded as UB-excluded). Otherwise result = last non-null element's seam(i); elements are
// read from the array base stored at +0x04.
pub fn last_element_result(present: bool, elements: &[Option<i32>], seam: impl Fn(usize) -> i32) -> Option<i32> {
    if !present || elements.is_empty() { return None; }
    let mut result = 0i32;
    let mut any = false;
    for (i, e) in elements.iter().enumerate() {
        result = 0; // canon resets result to the array-base value each iteration (modelled as 0 marker)
        if e.is_some() { result = seam(i); any = true; }
    }
    if any || !elements.is_empty() { Some(result) } else { None }
}

// 0x00571cd0: index = base*p3 + p2; limit = base*base; index < limit -> table[index] else global seam value.
pub fn sky_lookup(table: &[f32], base: u32, p2: i32, p3: i32, fallback: f32) -> f32 {
    let index = base.wrapping_mul(p3 as u32).wrapping_add(p2 as u32);
    let limit = base.wrapping_mul(base);
    if index < limit { table[index as usize] } else { fallback }
}

// 0x005742d0: copy assignment of 8 floats, 4 u32, and a 3-u32 tail; returns this.
pub fn copy_sixty(src: &([f32; 8], [u32; 4], [u32; 3])) -> ([f32; 8], [u32; 4], [u32; 3]) { *src }

// 0x00568710: copy assignment of 8 floats and 7 u32.
pub fn copy_owner107(src: &([f32; 8], [u32; 7])) -> ([f32; 8], [u32; 7]) { *src }

// 0x00570fb0: find node by kind; scan its entries for argument key.
pub fn kind_has_key(nodes: &[(u32, Vec<u32>)], kind: u32, key: u32) -> bool {
    match nodes.iter().find(|(k, _)| *k == kind) {
        None => false,
        Some((_, entries)) => entries.iter().any(|e| *e == key),
    }
}

// 0x00569d10: out1 = entry.v0 * 6.9990401268005371 (f64 constant, f32 result), out2 = entry.v1 * same.
pub fn scaled_pair(v0: [f32; 3], v1: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let k = 6.9990401268005371f64;
    let scale = |v: [f32; 3]| [ (v[0] as f64 * k) as f32, (v[1] as f64 * k) as f32, (v[2] as f64 * k) as f32 ];
    (scale(v0), scale(v1))
}

// 0x00565df0: deep-copy list: Clear seam, then clone each source node in order, linking clones.
pub fn clone_list(source: &[i32], log: &mut Log) -> Vec<i32> {
    log.rec("clear");
    source.to_vec()
}

// 0x00565d10: if flag bit4 of flags25 set -> return; else byte22 = 1; call fn48(0x80000000).
pub fn flag_gate(flags25: i8, byte22: &mut u8, log: &mut Log) {
    if (flags25 >> 4) & 1 != 0 { return; }
    *byte22 = 1;
    log.rec("fn48(0x80000000)");
}

// 0x0057acd0: enabled && field14 && !(flags118 & 8) -> field110 = fieldF4, flags |= 8, return.
// (!enabled || !field14) -> field110 = 0, flags &= !8. (enabled && field14 && flag set: no-op.)
pub fn toggle_value(enabled: bool, has_field14: bool, flags: &mut i32, out: &mut f32, stored: f32) {
    if enabled && has_field14 && (*flags & 8) == 0 { *out = stored; *flags |= 8; return; }
    if !enabled || !has_field14 { *out = 0.0; *flags &= !8; }
}

// 0x0057ad20: enabled -> field1c = 0, flags |= 0x10; else flags &= !0x10.
pub fn toggle_flag(enabled: bool, field1c: &mut i32, flags: &mut u32) {
    if enabled { *field1c = 0; *flags |= 0x10; } else { *flags &= !0x10; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t_child() { assert_eq!(child_value(None), 0); assert_eq!(child_value(Some((5, 9))), 5); assert_eq!(child_value(Some((0xffffffff, 9))), 9); assert_eq!(child_value(Some((0xfffffffe, 9))), 0xfffffffe); }
    #[test] fn t_lookup() {
        assert_eq!(lookup_entry(&[Some((1, 10, 0)), Some((2, 20, 0))], 2), Some(20));
        assert_eq!(lookup_entry(&[Some((0, 10, 1))], 0), None);
        assert_eq!(lookup_entry(&[Some((0, 10, 0))], 0), Some(10));
        assert_eq!(lookup_entry(&[None, Some((1, 10, 0))], 1), None);
    }
    #[test] fn t_angle() {
        assert_eq!(angle_weight(90.0, 90.0, 45.0), 0.5);
        assert_eq!(angle_weight(90.0, 90.0, 0.0), 0.0);
        assert_eq!(angle_weight(90.0, 90.0, 90.0), 1.0);
        assert_eq!(angle_weight(90.0, 90.0, 135.0), 0.5);
        assert_eq!(angle_weight(90.0, 90.0, 181.0), 0.0);
        assert_eq!(angle_weight(90.0, 90.0, 180.0), 0.0);
    }
    #[test] fn t_sky() {
        let t = [1.0f32, 2.0, 3.0, 4.0];
        assert_eq!(sky_lookup(&t, 2, 1, 1, 9.0), 4.0);
        assert_eq!(sky_lookup(&t, 2, 2, 1, 9.0), 9.0);
        assert_eq!(sky_lookup(&t, 2, 0, 0, 9.0), 1.0);
    }
    #[test] fn t_sort() { let mut l = Log::default(); let (v, ok) = sort_priorities(vec![Some(1), Some(3), Some(2)], &mut l); assert!(ok); assert_eq!(v, [Some(3), Some(2), Some(1)]); }
    #[test] fn t_toggle() {
        let mut flags = 0i32; let mut out = 9.0f32;
        toggle_value(true, true, &mut flags, &mut out, 2.5); assert_eq!(out, 2.5); assert_eq!(flags & 8, 8);
        toggle_value(true, true, &mut flags, &mut out, 3.5); assert_eq!(out, 2.5);
        toggle_value(false, true, &mut flags, &mut out, 3.5); assert_eq!(out, 0.0); assert_eq!(flags & 8, 0);
    }
    #[test] fn t_pair() { assert!(pair_exists(&[Some((1, 2))], 1, 2)); assert!(!pair_exists(&[None, Some((1, 2))], 1, 2)); assert!(!pair_exists(&[Some((1, 3))], 1, 2)); }
    #[test] fn t_transpose() { let r = transpose3([[1.0, 2.0, 3.0, 99.0], [4.0, 5.0, 6.0, 99.0], [7.0, 8.0, 9.0, 99.0]]); assert_eq!(r, [[1.0, 4.0, 7.0], [2.0, 5.0, 8.0], [3.0, 6.0, 9.0]]); }
}
