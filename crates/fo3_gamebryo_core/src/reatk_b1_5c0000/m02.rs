//! Copy / assignment bodies. Callees are seam parameters.

/// 005c4280: copy first, second, third and the vector, in that order; returns the copy.
pub fn v005c4280(other: (i32, i32, i32, Vec<i32>)) -> (i32, i32, i32, Vec<i32>) { other }
/// 005c4340: copy four floats then flags, in field order.
pub fn v005c4340(source: (f32, f32, f32, f32, i32)) -> (f32, f32, f32, f32, i32) { source }
/// 005c4570: copy all fourteen fields in field order.
pub fn v005c4570(source: [i32; 14]) -> [i32; 14] { source }
/// 005c4190: form is replaced by the seam result on the source form, then u16, u32 and position copied.
pub fn v005c4190(form: i32, mut clone_form: impl FnMut(i32) -> i32, rest: (u16, u32, (f32, f32, f32))) -> (i32, u16, u32, (f32, f32, f32)) { (clone_form(form), rest.0, rest.1, rest.2) }
/// 005d4a70: entry is built from (a, b, field2104, field20f4) and appended; returns the entry.
pub fn v005d4a70(a: i32, b: i32, field2104: i32, field20f4: i32) -> (i32, i32, i32, i32) { (a, b, field2104, field20f4) }
/// 005d4830: index seam runs first, then the slot at that index receives the copy of arg; returns (index, arg).
pub fn v005d4830(arg: i32, mut next_index: impl FnMut() -> i32) -> (i32, i32) { let v = next_index(); (v, arg) }
/// 005d4800: index seam runs first, element stored at that index; returns (index, element).
pub fn v005d4800(elem: (i32, i32), mut next_index: impl FnMut() -> i32) -> (i32, (i32, i32)) { let idx = next_index(); (idx, elem) }
/// 005c16b0: wraps the value in a reference seam and inserts it via the container seam; returns its result.
pub fn v005c16b0(value: i32, mut insert: impl FnMut(i32) -> i32) -> i32 { insert(value) }
/// 005c5cf0: append-index seam runs first, entry (a,b) constructed in that slot; returns (index, entry).
pub fn v005c5cf0(a: i32, b: i32, mut append_index: impl FnMut() -> usize) -> (usize, (i32, i32)) { let i = append_index(); (i, (a, b)) }
/// 005d4860: index seam runs first, value stored at that index; returns (index, value).
pub fn v005d4860(value: i32, mut next_index: impl FnMut() -> usize) -> (usize, i32) { let i = next_index(); (i, value) }
/// 005d96e0: if a cell is already present it is returned (cast seam is identity here); otherwise the lookup seam resolves the stored id and its result is returned.
pub fn v005d96e0(cell: Option<i32>, cell_id: i32, mut lookup: impl FnMut(i32) -> i32) -> i32 { if let Some(c) = cell { c } else { lookup(cell_id) } }
/// 005d9080 is NOT in the first group (it sits in named_holds); see MAPPING.md.
pub fn bounds_copy_marker() -> bool { true }
