//! Vector / array / chain bodies (addresses in MAPPING.md).

/// 00587540: case 0 -> field at 0xc4, 2 -> 0x90, 3 -> 0xf8; each ==0; default 1 (true).
pub fn field_zero_check(kind: i32, f_c4: i32, f_90: i32, f_f8: i32) -> bool {
    match kind { 0 => f_c4 == 0, 2 => f_90 == 0, 3 => f_f8 == 0, _ => true }
}
/// 00587ef0 and 00588010 (identical bodies, two VAs): if index < 15 { values[index] = value }
/// Negative index is UB in the original and is not reproduced (guarded here).
pub fn bounded_set(values: &mut [f32; 15], index: i32, value: f32) {
    if index >= 0 && index < 15 { values[index as usize] = value; }
}
/// 00593400
pub fn vec_len<T>(values: &[T]) -> usize { values.len() }
/// 0058ab30 and 00593440 (identical bodies, two VAs)
pub fn vec_index<T: Copy>(values: &[T], index: usize) -> T { values[index] }
/// 0058db20 copy ctor: returns (rows, columns, values, log).
pub fn matrix_copy_ctor(rows: usize, columns: usize, source: &[f32]) -> (usize, usize, Vec<f32>, Vec<String>) {
    let mut log = Vec::new();
    log.push(format!("resize:{}", rows * columns));
    let mut values = vec![0.0f32; rows * columns];
    if !values.is_empty() && !source.is_empty() {
        let n = rows * columns;
        values[..n].copy_from_slice(&source[..n]);
    }
    (rows, columns, values, log)
}
#[derive(Debug, PartialEq)]
pub struct MatrixState { pub rows: usize, pub columns: usize, pub values: Vec<f32> }
/// 0058daa0 assign: no-op when self == other (modelled by `same`).
pub fn matrix_assign(state: &mut MatrixState, same: bool, rows: usize, columns: usize, source: &[f32], log: &mut Vec<String>) {
    if !same {
        state.rows = rows;
        state.columns = columns;
        log.push(format!("resize:{}", rows * columns));
        state.values = vec![0.0f32; rows * columns];
        if !state.values.is_empty() && !source.is_empty() {
            let n = rows * columns;
            state.values[..n].copy_from_slice(&source[..n]);
        }
    }
}
/// 00593ca0: total = pair_size if link+data; per group: count*record_size + sum(3*values_len).
pub fn total_size_calc(groups: Option<&[Vec<usize>; 2]>, pair_size: usize, record_size: usize) -> usize {
    let mut total = 0usize;
    if let Some(groups) = groups {
        total = pair_size;
        for i in 0..2 {
            total += groups[i].len() * record_size;
            for j in 0..groups[i].len() { total += 3 * groups[i][j]; }
        }
    }
    total
}
/// 0059ff40
pub fn indexed_get(count: Option<usize>, table: Option<&[i32]>, index: usize) -> Option<i32> {
    if let (Some(c), Some(t)) = (count, table) {
        if index < c { return Some(t[index]); }
    }
    None
}
/// 0058f8a0: if b && a { if the manager is absent, run the ensure-manager
/// init seam; then call(value, a, b) }
pub fn gated_forward(has_b: bool, has_a: bool, manager_present: bool, value: f32, mut init: impl FnMut(), mut call: impl FnMut(f32, i32, i32)) {
    if has_b && has_a {
        if !manager_present { init(); }
        call(value, 1, 2);
    }
}
/// 00597850: if target && object && !(value < 0) { call }
pub fn gated_call_target(has_target: bool, has_object: bool, value: f32, mut call: impl FnMut(i32, i32, f32)) {
    if has_target && has_object && !(value < 0.0) { call(1, 0, value); }
}
/// 0059a2b0: face-gen call, then base update, in order.
pub fn update_chain(mut face: impl FnMut(), mut base: impl FnMut()) { face(); base(); }
/// 0059a280: if !(flags & 1) face-gen; then base downward pass, which
/// receives the flags argument unchanged.
pub fn downward_chain(flags: u8, mut face: impl FnMut(), mut base: impl FnMut(u32)) {
    if flags & 1 == 0 { face(); }
    base(flags as u32);
}
#[derive(Debug, PartialEq)]
pub struct BlendState { pub m: [f32; 8] }
/// 0059f8a0: m00..m0c = a, m10..m18 = b.xyz, m1c = b.w then m1c = w (stored twice).
pub fn blend_assign(state: &mut BlendState, a: [f32; 4], b: [f32; 4], w: f32) {
    state.m[0] = a[0]; state.m[1] = a[1]; state.m[2] = a[2]; state.m[3] = a[3];
    state.m[4] = b[0]; state.m[5] = b[1]; state.m[6] = b[2];
    state.m[7] = b[3];
    state.m[7] = w;
}
/// 00581b10: value = av(7); scaled = scale(7, value); apply(scaled).
pub fn av_pipeline(mut av: impl FnMut(i32) -> f32, mut scale: impl FnMut(i32, f32) -> f32, mut apply: impl FnMut(f32)) {
    let value = av(7);
    let scaled = scale(7, value);
    apply(scaled);
}
