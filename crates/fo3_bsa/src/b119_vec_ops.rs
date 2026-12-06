//! Vector/container patterns (B119).

/// VA 00ba3420
pub fn clear_buffers_3420(indices: &mut Vec<u8>, bytes: &mut Vec<u8>) { indices.clear(); bytes.clear(); }
/// VA 00ba34c0: guarded free seam, then zero first/last/end (length reset)
pub fn clear_buffer_34c0<F: FnMut()>(first: Option<&mut Vec<u8>>, free: &mut F, last_len: &mut usize, end_len: &mut usize) {
    if let Some(f) = first { free(); f.clear(); *last_len = 0; *end_len = 0; }
}
/// VA 00ba3540
pub fn clear_outer_3540<F: FnMut()>(inner: Option<&mut F>) { if let Some(i) = inner { i(); } }
/// VA 00ba3550
pub fn clear_model_3550<F: FnMut()>(named: &mut Option<Vec<u8>>, first_indices: Option<&mut Vec<u8>>, second_indices: Option<&mut Vec<u8>>, _delete_named: &mut F) {
    if named.is_some() { *named = None; }
    if let Some(f) = first_indices { f.clear(); }
    if let Some(s) = second_indices { s.clear(); }
}
/// VA 00ba1990 / 00baa280: checked index; on failure call error seam, then index
pub fn checked_index<'a, T, F: FnMut()>(buf: &'a [T], index: usize, on_error: &mut F) -> &'a T {
    if index >= buf.len() { on_error(); }
    &buf[index]
}
/// VA 00ba28e0: (*this)[index] delegation
pub fn index_28e0<T>(buf: &[T], index: usize) -> &T { &buf[index] }
/// VA 00bb4630
pub fn index_4630<T>(items: &[T], index: usize) -> &T { &items[index] }
/// VA 00baa2c0 / 00bb4600: first==0 ? 0 : last-first
pub fn size_diff_a2c0(first_is_null: bool, len: usize) -> usize { if first_is_null { 0 } else { len } }
/// VA 00baa310 / 00bb4670: !begin ? 0 : end-begin
pub fn size_diff_a310(begin_is_null: bool, len: usize) -> usize { if begin_is_null { 0 } else { len } }
/// VA 00ba7350: insert single through seam, returns begin+off modelled as off
pub fn insert_single_7350<F: FnMut(usize, usize)>(len: usize, where_off: usize, insert_n: &mut F) -> usize {
    let off = if len == 0 { 0 } else { where_off };
    insert_n(where_off, 1);
    off
}
/// VA 00ba7470 / 00bb0110 / 00bba810 / 00bbab80 / 00bbc270: same insert-single shape
pub fn insert_single_generic<F: FnMut(usize, usize)>(len: usize, where_off: usize, insert_n: &mut F) -> usize {
    insert_single_7350(len, where_off, insert_n)
}
/// Push-back pattern (VA 00ba80d0, 00ba81b0, 00babdc0, 00babe60, 00babf00, 00bb9cc0, 00bbbaa0, 00bbc520):
/// if size < capacity, ufill seam appends; else insert-at-end seam appends.
pub fn push_back_pattern<T: Clone, FU: FnMut(&mut Vec<T>, &T), FI: FnMut(&mut Vec<T>, &T)>(
    buf: &mut Vec<T>, capacity: usize, value: &T, ufill: &mut FU, insert_end: &mut FI,
) {
    if buf.len() < capacity { ufill(buf, value); } else { insert_end(buf, value); }
}
/// Resize pattern (VA 00baff10, 00bb0060, 00bb1fd0):
/// size<new: insert_n(end, new-size, value); new<size: erase(begin+new, end)
pub fn resize_pattern<T: Clone>(buf: &mut Vec<T>, new_size: usize, value: &T) {
    if buf.len() < new_size {
        let extra = new_size - buf.len();
        for _ in 0..extra { buf.push(value.clone()); }
    } else if new_size < buf.len() {
        buf.truncate(new_size);
    }
}
/// VA 00bb57d0: buy/grow check
pub fn buy_57d0<F: FnMut()>(n: usize, on_error: &mut F) -> Option<usize> {
    if n == 0 { return Some(0); }
    if 0x4924924 < n { on_error(); }
    Some(n)
}
/// VA 00bb55c0: erase(begin,end)
pub fn erase_all_55c0<T>(buf: &mut Vec<T>) { buf.clear(); }
/// VA 00bb9900
pub fn destroy_vec_9900<T, F: FnMut(&mut [T]), G: FnMut()>(buf: &mut Vec<T>, has_first: bool, destroy: &mut F, free: &mut G) {
    if has_first { destroy(buf.as_mut_slice()); free(); }
    buf.clear();
}
/// VA 00bbdcd0
pub fn clear_ptr_dcd0<F: FnMut()>(unk04: &mut usize, unk08: &mut usize, unk0c: &mut usize, free: &mut F) {
    if *unk04 != 0 { free(); }
    *unk04 = 0; *unk08 = 0; *unk0c = 0;
}
/// VA 00ba3bb0: destroying delete pattern
pub fn destroying_delete_3bb0<F: FnMut(), G: FnMut()>(flags: u32, dtor: &mut F, free: &mut G) -> bool {
    dtor();
    if flags & 1 != 0 { free(); }
    true
}
/// VA 00bb45d0: replace pointer if different; delete old through seam modelled by dropping Option
pub fn replace_ptr_45d0<T>(slot: &mut Option<T>, p: Option<T>) -> bool {
    // pointer identity cannot be modelled for generic T; caller supplies inequality via distinct Option presence:
    // This wrapper is used only when caller has already established inequality in its model.
    *slot = p; true
}
/// VA 00bbd1e0: if ptr, delete ptr->decref() modelled as seam call
pub fn dtor_ref_ptr_d1e0<F: FnMut()>(has_ptr: bool, decref_delete: &mut F) { if has_ptr { decref_delete(); } }
/// VA 00bbd690
pub fn cleanup_d690<F: FnMut()>(seam: &mut F) { seam(); }
/// VA 00bab300: clear global list through seam
pub fn clear_global_b300<F: FnMut()>(clear: &mut F) { clear(); }
/// VA 00ba3d50: log seam with (p, strlen(p))
pub fn log_str_3d50<F: FnMut(&str, i32)>(p: &str, seam: &mut F) { seam(p, p.len() as i32); }
/// VA 00bab240: validation guards then copy-assign seam
pub fn validate_vec_b240<F: FnMut(), G: FnMut()>(myfirst_gt_last: bool, first_gt_mylast: bool, on_error: &mut F, assign: &mut G) {
    if myfirst_gt_last { on_error(); }
    if first_gt_mylast { on_error(); }
    assign();
}
/// VA 00bbd160: guard seam, conditional increment, guard release seam
pub fn guarded_inc_d160<FB: FnMut(), FE: FnMut()>(count04: &mut u32, begin: &mut FB, end: &mut FE) {
    begin();
    if *count04 < u32::MAX { *count04 += 1; end(); }
}
/// VA 00bbbe30: construct query and append through seam
pub fn append_query_be30<F: FnMut(u32)>(append: &mut F) { let q: u32 = 0; append(q); }
/// VA 00babf70: register self, then recurse into children in order
pub fn register_tree_bf70<F: FnMut(usize)>(self_id: usize, children: &[usize], register: &mut F, recurse: &mut dyn FnMut(usize, &mut F)) {
    register(self_id);
    for i in 0..children.len() { recurse(children[i], register); }
}
/// VA 00bb03b0: assign value to each element through seam, advancing in order
pub fn assign_range_03b0<T, V, F: FnMut(&mut T, &V)>(buf: &mut [T], value: &V, assign: &mut F) {
    let mut i = 0; while i != buf.len() { assign(&mut buf[i], value); i += 1; }
}
/// VA 00ba16a0: allocate child through seam, then initialise it with value
pub fn make_child_16a0<F: FnMut(i32)>(value: i32, init_child: &mut F) { init_child(value); }
/// VA 00bb0fa0 / 00bb5600 / 00bb91e0 / 00bba4a0: destroy-range delegation through seam
pub fn destroy_delegate<F: FnMut()>(seam: &mut F) { seam(); }
/// VA 00ba33f0 / 00bab390 / 00bafeb0: copy delegation through seam, returns dest end offset
pub fn copy_delegate<T: Clone, F: FnMut(&[T], &mut [T])>(src: &[T], dest: &mut [T], seam: &mut F) -> usize { seam(src, dest); src.len() }
/// VA 00bb6b60: assign-range delegation through seam
pub fn assign_delegate<F: FnMut()>(seam: &mut F) { seam(); }
/// VA 00bb5380: begin iterator modelled as offset 0
pub fn begin_offset_5380() -> usize { 0 }
/// VA 00bb6500 / 00bb5670: placement construct through seam
pub fn construct_6500<T: Clone>(dest: &mut T, source: &T) { *dest = source.clone(); }
/// VA 00ba3640: String(left) then append-method seam (right, 0, -1 modelled as full append)
pub fn concat_3640(left: &str, right: &str) -> String { let mut s = left.to_string(); s.push_str(right); s }
/// VA 00ba3700: append(s, length(s))
pub fn append_str_3700<'a>(buf: &'a mut String, s: &str) -> &'a mut String { buf.push_str(s); buf }
/// VA 00ba3820: assign(s, length(s))
pub fn assign_str_3820(buf: &mut String, s: &str) { buf.clear(); buf.push_str(s); }
/// VA 00ba3850: String(left) += right
pub fn concat_3850(left: &str, right: &str) -> String { let mut s = left.to_string(); s += right; s }
/// VA 00bbdaf0-adjacent string assign: VA 00bbea40 Str tmp(s); name = tmp
pub fn assign_name_ea40(name: &mut String, s: &str) { let tmp = s.to_string(); *name = tmp; }
/// VA 00bbe990: destroy item text through seam
pub fn destroy_text_e990<F: FnMut()>(seam: &mut F) { seam(); }
/// VA 00bb0980: pack colour, then push it
pub fn pack_and_push_0980<F: FnMut(u32)>(value: u32, pack: &dyn Fn(u32) -> u32, push: &mut F) { let v = pack(value); push(v); }
/// VA 00bb0a40 / 00bb0d30: append x, y, z in order through seam
pub fn track_vec3<F: FnMut(f32)>(v: [f32; 3], append: &mut F) { append(v[0]); append(v[1]); append(v[2]); }
/// VA 00bb0c90
pub struct Obj0c90 { pub count: u32, pub base: u32 }
pub fn add_key_0c90<F: FnMut(f32), G: FnMut(u8)>(info: &Obj0c90, t: f32, index: u8, weight_append: &mut F, frame_push: &mut G) {
    let index = ((index as u32 % info.count + info.base) & 0xff) as u8;
    weight_append(1.0 - t);
    frame_push(index);
}
/// VA 00ba8260
pub fn buffer_from_8260(source: &[u8], length: usize) -> Vec<u8> {
    let mut data = vec![0u8; length];
    for i in 0..length { data[i] = source[i]; }
    data
}
/// VA 00ba9560: copy-assign if other is not this (identity supplied by caller)
pub fn copy_assign_9560<T: Clone>(dst: &mut Vec<T>, other: &[T], same_object: bool) {
    if !same_object { *dst = other.to_vec(); }
}
/// VA 00bb1c50: delete buffer, zero it, then cleanup seam
pub fn dtor_1c50<F: FnMut()>(buffer: &mut Option<Vec<u8>>, cleanup: &mut F) { *buffer = None; cleanup(); }
/// VA 00bbbf00: delegation through seam with (first, count, count)
pub fn delegate_bf00<F: FnMut(usize, u32, u32) -> usize>(first: usize, count: u32, seam: &mut F) -> usize { seam(first, count, count) }
/// VA 00bbc300: construct object from string seam value supplied by caller
pub fn make_named_c300(name: String) -> String { name }
/// VA 00baed70: for i in 0..Count(idx): free groups[idx][i] through seam, set to 0
pub fn clear_group_ed70<F: FnMut(usize)>(groups_row: &mut [usize], free: &mut F) {
    for i in 0..groups_row.len() { free(groups_row[i]); groups_row[i] = 0; }
}
