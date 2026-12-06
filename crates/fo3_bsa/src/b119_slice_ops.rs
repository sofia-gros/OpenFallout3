//! Generic slice copy/fill operations (B119).

/// VA 00ba2d60: fill [first,last) with *value (single char dereferenced each time)
pub fn fill_chars_2d60(buf: &mut [u8], value: u8) { let mut i = 0; while i != buf.len() { buf[i] = value; i += 1; } }
/// VA 00ba2db0
pub fn fill_range_2db0<T: Clone>(buf: &mut [T], value: &T) { let mut i = 0; while i != buf.len() { buf[i] = value.clone(); i += 1; } }
/// VA 00ba32c0: unchecked fill, returns ptr+count modelled as count
pub fn fill_n_32c0<T: Clone>(buf: &mut [T], value: &T) -> usize { for i in 0..buf.len() { buf[i] = value.clone(); } buf.len() }
/// VA 00ba3610
pub fn fill_n_3610(buf: &mut [u8], ch: u8) -> usize { let n = buf.len(); for i in 0..n { buf[i] = ch; } n }
/// VA 00bab360
pub fn fill_n_b360(buf: &mut [u32], value: u32) { let mut i = 0; let mut count = buf.len(); while count != 0 { buf[i] = value; i += 1; count -= 1; } }
/// VA 00bbdcb0
pub fn fill_range_dcb0(buf: &mut [u32], value: u32) { for i in 0..buf.len() { buf[i] = value; } }
/// VA 00ba4820-equivalent forward copy: VA 00bb4820
pub fn copy_forward_4820<T: Clone>(src: &[T], dest: &mut [T]) -> usize { let mut i = 0; while i != src.len() { dest[i] = src[i].clone(); i += 1; } src.len() }
/// VA 00bb5ea0
pub fn copy_forward_5ea0<T: Clone>(src: &[T], dest: &mut [T]) -> usize { copy_forward_4820(src, dest) }
/// VA 00bb6430
pub fn copy_forward_6430<T: Clone>(src: &[T], dest: &mut [T]) -> usize { copy_forward_4820(src, dest) }
/// VA 00baa390: backward copy *--dest = *--last
pub fn copy_backward_a390<T: Clone>(src: &[T], dest: &mut [T]) {
    let mut i = src.len();
    while i != 0 { i -= 1; dest[i] = src[i].clone(); }
}
/// VA 00bb6590: backward copy (tagged overload, same trace shape)
pub fn copy_backward_6590<T: Clone>(src: &[T], dest: &mut [T]) { copy_backward_a390(src, dest); }
/// VA 00baab10: result = dest-(last-first); copy loop through seam; returns start offset 0 in slice model
pub fn copy_ab10<T: Clone, F: FnMut(&[T], &mut [T])>(src: &[T], dest: &mut [T], copy_loop: &mut F) -> isize {
    let result = 0isize - 0isize; copy_loop(src, dest); result + (src.len() as isize) - (src.len() as isize)
}
/// VA 00bb5220: result = dest+(last-first); forward copy; return that end offset
pub fn copy_5220<T: Clone>(src: &[T], dest: &mut [T]) -> usize { let result = src.len(); copy_forward_4820(src, dest); result }
/// VA 00bb6b80
pub fn copy_6b80<T: Clone>(src: &[T], dest: &mut [T]) -> usize { let result = src.len(); copy_forward_4820(src, dest); result }
/// VA 00bbef90
pub fn copy_ef90<T: Clone, F: FnMut(&[T], &mut [T])>(src: &[T], dest: &mut [T], fwd: &mut F) -> usize { let result = src.len(); fwd(src, dest); result }
/// VA 00bb64a0: copy through seam, return dest-(last-first) modelled as 0 offset start
pub fn copy_64a0<T: Clone, F: FnMut(&[T], &mut [T])>(src: &[T], dest: &mut [T], fwd: &mut F) -> usize { fwd(src, dest); 0 }
/// VA 00bb6c10: copy through seam, return dest+(last-first)
pub fn copy_6c10<T: Clone, F: FnMut(&[T], &mut [T])>(src: &[T], dest: &mut [T], fwd: &mut F) -> usize { fwd(src, dest); src.len() }
/// VA 00bb5280: *first = *value for each (value is a single dereferenced element)
pub fn fill_deref_5280<T: Clone>(buf: &mut [T], value: &T) { for i in 0..buf.len() { buf[i] = value.clone(); } }
/// VA 00bb52b0
pub fn fill_value_52b0<T: Clone>(buf: &mut [T], value: &T) { fill_deref_5280(buf, value); }
/// VA 00bb63e0
pub fn fill_value_63e0<T: Clone>(buf: &mut [T], value: &T) { fill_deref_5280(buf, value); }
/// VA 00bb6c70
pub fn fill_value_6c70<T: Clone>(buf: &mut [T], value: &T) { fill_deref_5280(buf, value); }
/// VA 00bb6600: swap through temporary
pub fn swap_6600<T: Clone>(left: &mut T, right: &mut T) { let tmp = left.clone(); *left = right.clone(); *right = tmp; }
/// VA 00baf580: memmove-style copy of shorts, returns dest+off
pub fn copy_shorts_f580(src: &[i16], dest: &mut [i16]) -> usize {
    let off = src.len();
    if (off as i32) > 0 { dest[..off].copy_from_slice(src); }
    off
}
/// VA 00baf5b0: per trace, source pointer never advances
pub fn copy_ushorts_f5b0(dest: &mut [u16], src_value: u16) { let mut i = 0; while i != dest.len() { dest[i] = src_value; i += 1; } }
/// VA 00bb1060: unchecked fill, returns p+n modelled as n
pub fn fill_n_b060<T: Clone>(buf: &mut [T], value: &T) -> usize { fill_n_32c0(buf, value) }
/// VA 00bb10a0: unchecked copy through seam
pub fn copy_b0a0<T: Clone, F: FnMut(&[T], &mut [T])>(src: &[T], dest: &mut [T], seam: &mut F) -> usize { seam(src, dest); src.len() }
/// VA 00bb0f40: unchecked uninitialized copy through seam
pub fn copy_bf40<T: Clone, F: FnMut(&[T], &mut [T])>(src: &[T], dest: &mut [T], seam: &mut F) -> usize { seam(src, dest); src.len() }
/// VA 00bb54f0: destroy each element through seam, in order
pub fn destroy_range_54f0<T, F: FnMut(&mut T)>(buf: &mut [T], destroy: &mut F) { let mut i = 0; while i != buf.len() { destroy(&mut buf[i]); i += 1; } }
/// VA 00bb8e80: same loop shape, allocator destroy seam
pub fn destroy_range_8e80<T, F: FnMut(&mut T)>(buf: &mut [T], destroy: &mut F) { destroy_range_54f0(buf, destroy); }
/// VA 00bb6be0: call setter seam on each element in order
pub fn apply_value_6be0<T, F: FnMut(&mut T, u32)>(buf: &mut [T], value: u32, apply: &mut F) { let mut i = 0; while i != buf.len() { apply(&mut buf[i], value); i += 1; } }
/// VA 00bb70c0: *destination = *first, then seam(first, 0, len, value, compare)
pub fn head_and_seam_70c0<T: Clone, F: FnMut(&[T], usize, usize, &T, u32)>(src: &[T], destination: &mut T, value: &T, compare: u32, seam: &mut F) {
    *destination = src[0].clone();
    seam(src, 0, src.len(), value, compare);
}
/// VA 00bb9ba0: pop-heap loop through seam
pub fn pop_heap_all_9ba0<T, F: FnMut(&mut [T], u32)>(buf: &mut [T], compare: u32, pop_heap: &mut F) {
    let mut last = buf.len();
    while 1 < last { pop_heap(&mut buf[..last], compare); last -= 1; }
}
